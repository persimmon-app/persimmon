// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Persimmon contributors

//! A watch rule's files become History batches (spec D8): a batch is a
//! burst, the files a rule converts until it has been quiet for 30
//! seconds. Pure: the time is always passed in.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::history::{self, Batch, Item, ItemOutcome, Source};
use crate::notice::{Notice, NoticeKind};
use crate::queue::{QueueMode, tilde};

/// How long a rule is quiet before its burst becomes a batch.
pub const QUIET: Duration = Duration::from_secs(30);

static BATCHES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

struct Open {
    id: String,
    started: u64,
    last: Instant,
    /// A file is converting: the burst can't end yet.
    busy: bool,
    items: Vec<Item>,
}

/// One rule's open burst.
pub struct Bursts {
    rule: String,
    folder: PathBuf,
    /// The preset's name, as History shows it.
    preset: Option<String>,
    quiet: Duration,
    open: Option<Open>,
}

impl Bursts {
    pub fn new(rule: String, folder: PathBuf, preset: Option<String>, quiet: Duration) -> Bursts {
        Bursts {
            rule,
            folder,
            preset,
            quiet,
            open: None,
        }
    }

    /// The open burst's batch id, opening one if none is open. A file is
    /// starting: the burst stays open until it's pushed.
    pub fn open_id(&mut self, now: Instant) -> String {
        let open = self.open.get_or_insert_with(|| {
            let started = history::now();
            let n = BATCHES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Open {
                id: format!("w{started}-{n}"),
                started,
                last: now,
                busy: false,
                items: Vec::new(),
            }
        });
        open.last = open.last.max(now);
        open.busy = true;
        open.id.clone()
    }

    pub fn push(&mut self, item: Item, now: Instant) {
        self.open_id(now);
        if let Some(open) = self.open.as_mut() {
            open.items.push(item);
            open.last = now;
            open.busy = false;
        }
    }

    /// The file that started didn't make an item (it was cancelled).
    pub fn idle(&mut self) {
        if let Some(open) = self.open.as_mut() {
            open.busy = false;
        }
    }

    /// The burst as a batch, once it has been quiet long enough.
    pub fn due(&mut self, now: Instant) -> Option<Batch> {
        let quiet = self
            .open
            .as_ref()
            .is_some_and(|o| !o.busy && now.saturating_duration_since(o.last) >= self.quiet);
        if quiet { self.close() } else { None }
    }

    /// The open burst as a batch now: for a pause, a change or quitting.
    /// A burst with no files makes no batch.
    pub fn close(&mut self) -> Option<Batch> {
        let open = self.open.take()?;
        if open.items.is_empty() {
            return None;
        }
        Some(Batch {
            id: open.id,
            started: open.started,
            finished: history::now().max(open.started),
            source: Source::Watch,
            preset: self.preset.clone(),
            mode: QueueMode::Convert,
            items: open.items,
            undone: false,
            rule: Some(self.rule.clone()),
            folder: Some(self.folder.clone()),
        })
    }

    /// Files converted in the open burst.
    pub fn done(&self) -> usize {
        self.open.as_ref().map_or(0, |o| {
            o.items
                .iter()
                .filter(|i| i.outcome == ItemOutcome::Done)
                .count()
        })
    }

    /// Files in the open burst.
    pub fn len(&self) -> usize {
        self.open.as_ref().map_or(0, |o| o.items.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// How many of a batch's files converted, failed and were stopped.
pub(crate) struct Counts {
    pub n: usize,
    pub done: usize,
    pub failed: usize,
    pub stopped: usize,
}

pub(crate) fn counts(items: &[Item]) -> Counts {
    let count = |f: fn(&ItemOutcome) -> bool| items.iter().filter(|i| f(&i.outcome)).count();
    Counts {
        n: items.len(),
        done: count(|o| *o == ItemOutcome::Done),
        failed: count(|o| matches!(o, ItemOutcome::Failed { .. })),
        stopped: count(|o| matches!(o, ItemOutcome::Cancelled)),
    }
}

/// "{name} couldn’t be converted — {clause}": one failed file (UI-37).
pub(crate) fn failed_line(item: &Item) -> Option<String> {
    let ItemOutcome::Failed { error } = &item.outcome else {
        return None;
    };
    let input = item.inputs.first().map(|p| name(p)).unwrap_or_default();
    Some(format!(
        "{input} couldn’t be converted — {}",
        crate::wording::failure_clause(error.code)
    ))
}

/// What the notification at the end of a burst says; `None` when nothing
/// converted and nothing failed (the person stopped it).
pub fn summary(batch: &Batch) -> Option<Notice> {
    let c = counts(&batch.items);
    if c.done == 0 && c.failed == 0 {
        return None;
    }
    let body = if c.done == c.n {
        if c.n == 1 {
            "1 file converted".to_string()
        } else {
            format!("All {} converted", c.n)
        }
    } else {
        let mut body = format!("{} of {} converted", c.done, c.n);
        if c.failed > 0 {
            body += &format!(" · {} failed", c.failed);
            if c.failed == 1
                && let Some(item) = batch
                    .items
                    .iter()
                    .find(|i| matches!(i.outcome, ItemOutcome::Failed { .. }))
                && let ItemOutcome::Failed { error } = &item.outcome
            {
                let input = item.inputs.first().map(|p| name(p)).unwrap_or_default();
                body += &format!(": {input} — {}", crate::wording::failure_clause(error.code));
            }
        }
        if c.stopped > 0 {
            body += &format!(" · {} stopped", c.stopped);
        }
        body
    };
    Some(Notice {
        subtitle: batch.folder.as_deref().map(tilde).unwrap_or_default(),
        body,
        kind: NoticeKind::Batch,
        reveal: batch.items.iter().rev().find_map(|i| i.output.clone()),
    })
}

fn name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// What a per-file notification says; `folder` is the rule's, as shown.
pub fn file_note(item: &Item, folder: &str) -> Notice {
    let input = item.inputs.first().map(|p| name(p)).unwrap_or_default();
    let (body, kind, reveal) = match (&item.outcome, &item.output) {
        (ItemOutcome::Failed { .. }, _) => (
            failed_line(item).unwrap_or_default(),
            NoticeKind::Failed,
            None,
        ),
        (ItemOutcome::Cancelled, _) => (
            format!("{input}: stopped when the rule was paused"),
            NoticeKind::File,
            None,
        ),
        (_, Some(out)) => (
            match &item.note {
                Some(note) => format!(
                    "{input} → {}, {}",
                    name(out),
                    crate::wording::note_clause(note)
                ),
                None => format!("{input} → {}", name(out)),
            },
            NoticeKind::File,
            Some(out.clone()),
        ),
        _ => (format!("{input}: nothing written"), NoticeKind::File, None),
    };
    Notice {
        subtitle: folder.to_string(),
        body,
        kind,
        reveal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wording::Shown;
    use persimmon_core::error::ErrorCode;

    #[test]
    fn file_note_appends_the_note() {
        let mut i = item("clip.mov", Some("clip.mp4"));
        i.note = Some("Encoded in software — this Mac’s hardware encoder isn’t available.".into());
        assert_eq!(
            file_note(&i, "").body,
            "clip.mov → clip.mp4, encoded in software"
        );
        assert_eq!(
            file_note(&item("a.png", Some("a.webp")), "").body,
            "a.png → a.webp"
        );
    }

    fn item(name: &str, out: Option<&str>) -> Item {
        Item {
            inputs: vec![PathBuf::from("/in").join(name)],
            output: out.map(|o| PathBuf::from("/in/converted").join(o)),
            output_size: out.map(|_| 1),
            output_mtime: None,
            size: 2,
            outcome: match out {
                Some(_) => ItemOutcome::Done,
                None => ItemOutcome::Failed {
                    error: Shown {
                        code: ErrorCode::CorruptInput,
                        file: None,
                        reason: "it's damaged".into(),
                        fix: None,
                        action: None,
                    },
                },
            },
            undone: false,
            to: None,
            mode: None,
            moved: None,
            restored: false,
            note: None,
        }
    }

    fn bursts() -> Bursts {
        Bursts::new(
            "r1".into(),
            PathBuf::from("/in"),
            Some("Web image".into()),
            QUIET,
        )
    }

    #[test]
    fn a_burst_ends_after_quiet() {
        let t = Instant::now();
        let mut b = bursts();
        let id = b.open_id(t);
        b.push(item("a.jpg", Some("a.webp")), t);
        b.push(item("b.jpg", Some("b.webp")), t + Duration::from_secs(10));
        assert_eq!((b.len(), b.done()), (2, 2));
        assert!(b.due(t + Duration::from_secs(39)).is_none());
        let batch = b.due(t + Duration::from_secs(40)).unwrap();
        assert_eq!(batch.id, id);
        assert_eq!(batch.items.len(), 2);
        assert_eq!(batch.source, Source::Watch);
        assert_eq!(batch.mode, QueueMode::Convert);
        assert_eq!(batch.rule.as_deref(), Some("r1"));
        assert_eq!(batch.folder.as_deref(), Some(std::path::Path::new("/in")));
        assert_eq!(batch.preset.as_deref(), Some("Web image"));
        assert!(batch.finished >= batch.started);
        assert_eq!(b.len(), 0);
    }

    #[test]
    fn a_new_file_after_the_end_opens_a_new_batch() {
        let t = Instant::now();
        let mut b = bursts();
        let first = b.open_id(t);
        b.push(item("a.jpg", Some("a.webp")), t);
        // A file starting keeps the burst open until it's pushed.
        assert_eq!(b.open_id(t + Duration::from_secs(5)), first);
        assert!(b.due(t + Duration::from_secs(120)).is_none());
        b.push(item("a2.jpg", Some("a2.webp")), t + Duration::from_secs(6));
        assert_eq!(
            b.due(t + Duration::from_secs(6) + QUIET)
                .unwrap()
                .items
                .len(),
            2
        );
        let t = t + Duration::from_secs(6);
        let later = t + QUIET + Duration::from_secs(1);
        let second = b.open_id(later);
        assert_ne!(second, first);
        b.push(item("b.jpg", Some("b.webp")), later);
        assert_eq!(b.due(later + QUIET).unwrap().items.len(), 1);
    }

    #[test]
    fn close_returns_the_open_burst_once() {
        let t = Instant::now();
        let mut b = bursts();
        b.open_id(t);
        b.push(item("a.jpg", None), t);
        assert_eq!(b.close().unwrap().items.len(), 1);
        assert!(b.close().is_none());
    }

    #[test]
    fn nothing_open_closes_to_nothing() {
        let mut b = bursts();
        assert!(b.close().is_none());
        assert!(b.due(Instant::now() + QUIET).is_none());
        // Opened for a file that then wasn't recorded: no empty batch.
        b.open_id(Instant::now());
        assert!(b.close().is_none());
        // A file that started and was cancelled doesn't hold the burst open.
        let t = Instant::now();
        b.push(item("a.jpg", Some("a.webp")), t);
        b.open_id(t);
        assert!(b.due(t + QUIET).is_none());
        b.idle();
        assert_eq!(b.due(t + QUIET).unwrap().items.len(), 1);
    }

    fn batch_of(items: Vec<Item>) -> Batch {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap());
        let t = Instant::now();
        let mut b = Bursts::new("r1".into(), home.join("Inbox"), None, QUIET);
        b.open_id(t);
        for i in items {
            b.push(i, t);
        }
        b.close().unwrap()
    }

    fn done(n: usize) -> Vec<Item> {
        (0..n)
            .map(|i| item(&format!("{i}.jpg"), Some(&format!("{i}.webp"))))
            .collect()
    }

    fn cancelled(name: &str) -> Item {
        let mut i = item(name, None);
        i.outcome = ItemOutcome::Cancelled;
        i
    }

    #[test]
    fn a_burst_names_its_one_failure() {
        let mut items = done(23);
        items.push(item("scan.tif", None));
        let n = summary(&batch_of(items)).unwrap();
        assert_eq!(n.subtitle, "~/Inbox");
        assert_eq!(
            n.body,
            "23 of 24 converted · 1 failed: scan.tif — it’s damaged"
        );
        assert_eq!(n.kind, NoticeKind::Batch);
        assert!(n.reveal.is_some());
    }

    #[test]
    fn a_clean_burst_says_all() {
        assert_eq!(
            summary(&batch_of(done(24))).unwrap().body,
            "All 24 converted"
        );
        assert_eq!(
            summary(&batch_of(done(1))).unwrap().body,
            "1 file converted"
        );
    }

    #[test]
    fn several_failures_are_counted() {
        let mut items = done(3);
        items.push(item("a.tif", None));
        items.push(item("b.tif", None));
        assert_eq!(
            summary(&batch_of(items)).unwrap().body,
            "3 of 5 converted · 2 failed"
        );
    }

    #[test]
    fn a_burst_that_converted_nothing_says_nothing() {
        assert!(summary(&batch_of(vec![cancelled("a.png"), cancelled("b.png")])).is_none());
    }

    #[test]
    fn stopped_files_are_counted_apart() {
        let mut items = done(3);
        items.push(cancelled("a.png"));
        assert_eq!(
            summary(&batch_of(items)).unwrap().body,
            "3 of 4 converted · 1 stopped"
        );
    }

    #[test]
    fn a_failed_file_leads_to_history() {
        let n = file_note(&item("scan.tif", None), "~/Inbox");
        assert_eq!(n.body, "scan.tif couldn’t be converted — it’s damaged");
        assert_eq!(n.kind, NoticeKind::Failed);
        assert_eq!(n.subtitle, "~/Inbox");
        assert!(n.reveal.is_none());
    }

    #[test]
    fn a_stopped_file_says_why() {
        let n = file_note(&cancelled("a.png"), "~/Inbox");
        assert_eq!(n.body, "a.png: stopped when the rule was paused");
        assert_eq!(n.kind, NoticeKind::File);
        assert!(n.reveal.is_none());
    }

    #[test]
    fn a_converted_file_shows_its_output() {
        let n = file_note(&item("a.jpg", Some("a.webp")), "~/Inbox");
        assert_eq!(n.body, "a.jpg → a.webp");
        assert_eq!(n.kind, NoticeKind::File);
        assert_eq!(n.reveal, Some(PathBuf::from("/in/converted/a.webp")));
    }
}
