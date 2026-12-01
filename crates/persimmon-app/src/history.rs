// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Persimmon contributors

//! History (spec D3): the batches of the last 30 days, one JSON line each
//! in `~/Library/Application Support/Persimmon/history.jsonl`, and undo,
//! which moves a batch's outputs to the Trash. Nothing is deleted for good.

use std::path::{Path, PathBuf};

use persimmon_core::original::{Moved, NotRestored, restore};

use crate::queue::QueueMode;
use crate::watch::record::FileStamp;
use crate::wording::Shown;

/// Where a batch came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Window,
    Drop,
    Opened,
    /// A watch rule's burst (spec D8).
    Watch,
    /// Finder's Convert with Persimmon (spec D8).
    Finder,
    /// A drop on the format wheel (spec D8).
    Wheel,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "outcome", rename_all = "camelCase")]
pub enum ItemOutcome {
    Done,
    NotSmaller,
    Failed { error: Shown },
    Cancelled,
}

/// One row of a batch.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub inputs: Vec<PathBuf>,
    pub output: Option<PathBuf>,
    pub output_size: Option<u64>,
    /// The output's modification time when written, in nanoseconds.
    pub output_mtime: Option<u64>,
    pub size: u64,
    #[serde(flatten)]
    pub outcome: ItemOutcome,
    #[serde(default)]
    pub undone: bool,
    /// The row's target and mode, so Retry from History makes the same
    /// row; older lines have neither.
    #[serde(default)]
    pub to: Option<persimmon_core::format::FormatId>,
    #[serde(default)]
    pub mode: Option<QueueMode>,
    /// The original a watch rule moved to its done folder after this
    /// item converted.
    #[serde(default)]
    pub moved: Option<MovedOriginal>,
    /// Whether undo put that original back.
    #[serde(default)]
    pub restored: bool,
    /// The engine's note beside the result, such as a fallback to software
    /// encoding; older lines have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// An original a watch rule moved, as History keeps it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MovedOriginal {
    pub from: PathBuf,
    pub to: PathBuf,
    /// The file as it was at `to` right after the move.
    pub stamp: FileStamp,
}

impl MovedOriginal {
    pub fn from_core(m: &Moved) -> MovedOriginal {
        MovedOriginal {
            from: m.from.clone(),
            to: m.to.clone(),
            stamp: FileStamp::from_core(&m.stamp),
        }
    }

    pub fn to_core(&self) -> Moved {
        Moved {
            from: self.from.clone(),
            to: self.to.clone(),
            stamp: self.stamp.to_core(),
        }
    }
}

/// The rows one Start (or one drop) ran.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Batch {
    pub id: String,
    /// Unix seconds.
    pub started: u64,
    pub finished: u64,
    pub source: Source,
    pub preset: Option<String>,
    pub mode: QueueMode,
    pub items: Vec<Item>,
    #[serde(default)]
    pub undone: bool,
    /// The watch rule whose burst this was.
    #[serde(default)]
    pub rule: Option<String>,
    /// That rule's folder, as History shows it.
    #[serde(default)]
    pub folder: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Filter {
    All,
    Undoable,
    Failed,
}

/// What undo did.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UndoReport {
    pub trashed: usize,
    /// Originals put back where they were.
    pub restored: usize,
    pub skipped: Vec<String>,
}

/// Moving a path to the Trash.
pub trait Trasher {
    fn trash(&self, path: &Path) -> std::io::Result<()>;
}

/// The system Trash, through macOS's file manager.
pub struct SystemTrash;

impl Trasher for SystemTrash {
    /// Through `NSFileManager`, never by scripting Finder: no Automation
    /// prompt. Finder's "Put Back" may not be offered; the item can be
    /// dragged out of the Trash instead (owner ruling, 2026-11-13).
    fn trash(&self, path: &Path) -> std::io::Result<()> {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        let mut ctx = trash::TrashContext::default();
        ctx.set_delete_method(DeleteMethod::NsFileManager);
        ctx.delete(path).map_err(std::io::Error::other)
    }
}

/// How long history keeps a batch.
pub const KEEP_SECONDS: u64 = 30 * 24 * 60 * 60;

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// What tells an output apart from a later edit of it: a file's
/// modification time in nanoseconds, or for a folder a digest of every
/// file and folder inside it (names, sizes and file times). Finder's
/// `.DS_Store` files are left out, and so are folder times, which change
/// whenever Finder writes one.
pub fn stamp(path: &Path) -> Option<u64> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_dir() {
        return nanos(&meta);
    }
    let mut digest = Fnv::default();
    tree(path, Path::new(""), &mut digest).ok()?;
    Some(digest.0)
}

fn nanos(meta: &std::fs::Metadata) -> Option<u64> {
    let since = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    u64::try_from(since.as_nanos()).ok()
}

/// FNV-1a, 64-bit: stable across Rust releases, unlike `DefaultHasher`,
/// since the digest is kept in the history file.
struct Fnv(u64);
impl Default for Fnv {
    fn default() -> Fnv {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
}
impl Fnv {
    fn eat(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
}

fn tree(dir: &Path, rel: &Path, digest: &mut Fnv) -> std::io::Result<()> {
    let mut entries = std::fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        if entry.file_name() == ".DS_Store" {
            continue;
        }
        let rel = rel.join(entry.file_name());
        let meta = entry.path().symlink_metadata()?;
        digest.eat(rel.as_os_str().as_encoded_bytes());
        digest.eat(&[0]);
        if meta.is_dir() {
            digest.eat(b"/");
            tree(&entry.path(), &rel, digest)?;
        } else {
            digest.eat(&meta.len().to_le_bytes());
            digest.eat(&nanos(&meta).unwrap_or(0).to_le_bytes());
        }
    }
    Ok(())
}

pub struct History {
    path: PathBuf,
    batches: Vec<Batch>,
    /// False when the file exists but couldn't be read: then nothing is
    /// written, so the history it holds isn't overwritten.
    readable: bool,
}

/// What undo says when the history file couldn't be read.
pub const UNREADABLE: &str = "Persimmon couldn't read its history file, so nothing was undone";

fn unreadable() -> std::io::Error {
    std::io::Error::other("the history file couldn't be read")
}

impl History {
    /// Load the history: batches older than 30 days are dropped, and a line
    /// that doesn't read as a batch (a write cut short) is kept in
    /// `history.jsonl.bad`. The file is rewritten when anything was dropped.
    pub fn open(path: &Path) -> History {
        let text = match std::fs::read(path) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            // There, but unreadable (permissions, a disk error): start empty
            // and never write, so its batches survive.
            Err(_) => {
                return History {
                    path: path.to_path_buf(),
                    batches: Vec::new(),
                    readable: false,
                };
            }
        };
        let cutoff = now().saturating_sub(KEEP_SECONDS);
        let mut batches = Vec::new();
        let mut bad = Vec::new();
        let mut dropped = false;
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            match serde_json::from_str::<Batch>(line) {
                Ok(mut b) if b.finished >= cutoff => {
                    // Notes kept in the CLI's words by 0.5 read as sentences.
                    for item in &mut b.items {
                        item.note = item.note.as_deref().map(crate::wording::legacy_note);
                    }
                    batches.push(b);
                }
                Ok(_) => dropped = true,
                Err(_) => {
                    bad.push(line.to_string());
                    dropped = true;
                }
            }
        }
        if !bad.is_empty() {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path.with_extension("jsonl.bad"))
            {
                for line in &bad {
                    let _ = writeln!(f, "{line}");
                }
            }
        }
        let history = History {
            path: path.to_path_buf(),
            batches,
            readable: true,
        };
        if dropped {
            let _ = history.rewrite();
        }
        history
    }

    /// Write every batch through a temporary file renamed into place.
    fn rewrite(&self) -> std::io::Result<()> {
        if !self.readable {
            return Err(unreadable());
        }
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut text = String::new();
        for b in &self.batches {
            text.push_str(&serde_json::to_string(b).map_err(std::io::Error::other)?);
            text.push('\n');
        }
        let temp = self.path.with_extension("jsonl.part");
        std::fs::write(&temp, text)?;
        std::fs::rename(&temp, &self.path)
    }

    /// Whether the history file could be read, so it may be written.
    pub fn writable(&self) -> bool {
        self.readable
    }

    pub fn append(&mut self, batch: Batch) -> std::io::Result<()> {
        use std::io::Write;
        if !self.readable {
            return Err(unreadable());
        }
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let line = serde_json::to_string(&batch).map_err(std::io::Error::other)?;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(f, "{line}")?;
        f.sync_all()?;
        self.batches.push(batch);
        Ok(())
    }

    /// Newest first.
    pub fn batches(&self) -> Vec<&Batch> {
        let mut v: Vec<&Batch> = self.batches.iter().collect();
        v.sort_by(|a, b| b.finished.cmp(&a.finished).then(b.id.cmp(&a.id)));
        v
    }

    /// The newest batch you started, while it can still be undone; never
    /// an older one, so a repeated Undo Last Batch stops after one batch.
    /// Watch batches are undone from History only (DD-58).
    pub fn newest_undoable(&self) -> Option<&Batch> {
        self.batches()
            .into_iter()
            .find(|b| b.source != Source::Watch)
            .filter(|b| undoable(b))
    }

    /// How many files rule `rule` converted in batches finished at or
    /// after `since` (Unix seconds).
    pub fn converted_since(&self, rule: &str, since: u64) -> usize {
        self.batches
            .iter()
            .filter(|b| b.rule.as_deref() == Some(rule) && b.finished >= since)
            .flat_map(|b| &b.items)
            .filter(|i| i.outcome == ItemOutcome::Done)
            .count()
    }

    pub fn get(&self, id: &str) -> Option<&Batch> {
        self.batches.iter().find(|b| b.id == id)
    }

    /// Batches whose file names or preset contain `text` (any case).
    pub fn search(&self, text: &str, filter: Filter) -> Vec<&Batch> {
        let needle = text.trim().to_lowercase();
        let name = |p: &Path| {
            p.file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default()
        };
        self.batches()
            .into_iter()
            .filter(|b| match filter {
                Filter::All => true,
                Filter::Undoable => undoable(b),
                Filter::Failed => b
                    .items
                    .iter()
                    .any(|i| matches!(i.outcome, ItemOutcome::Failed { .. })),
            })
            .filter(|b| {
                needle.is_empty()
                    || b.preset
                        .as_deref()
                        .is_some_and(|p| p.to_lowercase().contains(&needle))
                    || b.items.iter().any(|i| {
                        i.inputs.iter().any(|p| name(p).contains(&needle))
                            || i.output
                                .as_deref()
                                .is_some_and(|p| name(p).contains(&needle))
                    })
            })
            .collect()
    }

    /// Forget every batch. The files stay where they are.
    pub fn clear(&mut self) -> std::io::Result<()> {
        self.batches.clear();
        self.rewrite()
    }

    /// Move the batch's outputs to the Trash. An output changed or moved
    /// since it was written is left alone and named; inputs are never
    /// touched.
    pub fn undo(&mut self, id: &str, trash: &dyn Trasher) -> UndoReport {
        self.undo_restoring(id, trash, &mut |_, _, _| {})
    }

    /// Undo, telling `before_restore` (the rule, the original's old place
    /// and its stamp) just before each moved original goes back, so the
    /// rule's record holds it before it reappears.
    pub fn undo_restoring(
        &mut self,
        id: &str,
        trash: &dyn Trasher,
        before_restore: &mut dyn FnMut(&str, &Path, FileStamp),
    ) -> UndoReport {
        let mut report = UndoReport {
            trashed: 0,
            restored: 0,
            skipped: Vec::new(),
        };
        if !self.readable {
            report.skipped.push(UNREADABLE.into());
            return report;
        }
        let Some(batch) = self.batches.iter_mut().find(|b| b.id == id) else {
            return report;
        };
        for item in batch.items.iter_mut() {
            if item.undone || item.outcome != ItemOutcome::Done {
                continue;
            }
            let Some(output) = item.output.clone() else {
                continue;
            };
            let name = output
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if !unchanged(item, &output) {
                report.skipped.push(format!(
                    "{name} was changed or moved since it was converted, so it was left alone"
                ));
                continue;
            }
            match trash.trash(&output) {
                Ok(()) => {
                    item.undone = true;
                    report.trashed += 1;
                }
                Err(e) => report
                    .skipped
                    .push(format!("{name} couldn't be moved to the Trash ({e})")),
            }
        }
        let rule = batch.rule.clone().unwrap_or_default();
        for item in batch.items.iter_mut() {
            let Some(m) = item.moved.as_ref().filter(|_| !item.restored) else {
                continue;
            };
            let name = m
                .from
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            before_restore(&rule, &m.from, m.stamp);
            match restore(&m.to_core()) {
                Ok(()) => {
                    item.restored = true;
                    report.restored += 1;
                }
                Err(NotRestored::Taken) => report.skipped.push(format!(
                    "{name} wasn't put back: something else is at its old place now"
                )),
                Err(NotRestored::Changed) => report.skipped.push(format!(
                    "{name} changed since it was moved, so it was left in the done folder"
                )),
                Err(NotRestored::Gone) => report.skipped.push(format!(
                    "{name} is no longer in the done folder, so it wasn't put back"
                )),
                Err(NotRestored::Failed(e)) => report
                    .skipped
                    .push(format!("{name} couldn't be put back ({})", e.reason)),
            }
        }
        batch.undone = batch
            .items
            .iter()
            .filter(|i| i.outcome == ItemOutcome::Done)
            .all(|i| i.undone && (i.moved.is_none() || i.restored));
        let _ = self.rewrite();
        report
    }
}

/// The output is still the file (or folder) the batch wrote.
fn unchanged(item: &Item, output: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(output) else {
        return false;
    };
    let size_ok = match item.output_size {
        Some(size) => meta.is_file() && meta.len() == size,
        None => meta.is_dir(),
    };
    size_ok && item.output_mtime.is_none_or(|t| stamp(output) == Some(t))
}

/// How Retry from History queues `item` again: with the batch's preset if
/// it still exists and is for the item's mode, else in that mode.
pub fn retry_recipe(
    batch: &Batch,
    item: &Item,
    presets: &crate::presets::Presets,
) -> crate::queue::Recipe {
    use crate::queue::Recipe;
    let mode = item.mode.unwrap_or(batch.mode);
    batch
        .preset
        .as_deref()
        .and_then(|name| presets.all().iter().find(|p| p.name == name))
        .filter(|p| p.mode == mode)
        .map_or(Recipe::Mode(mode), |p| Recipe::Preset(p.clone()))
}

/// A batch can be undone while one of its outputs is not yet undone and
/// is still the file (or folder) the batch wrote.
pub fn undoable(batch: &Batch) -> bool {
    batch.items.iter().any(|i| {
        (!i.undone
            && i.outcome == ItemOutcome::Done
            && i.output.as_deref().is_some_and(|o| unchanged(i, o)))
            || restorable(i)
    })
}

/// A moved original that can still go back: not put back yet, still in
/// the done folder as it was moved, and nothing at its old place.
fn restorable(item: &Item) -> bool {
    item.moved.as_ref().is_some_and(|m| {
        !item.restored
            && std::fs::metadata(&m.to)
                .ok()
                .and_then(|meta| FileStamp::of(&meta))
                == Some(m.stamp)
            && std::fs::symlink_metadata(&m.from).is_err()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use persimmon_core::error::ErrorCode;

    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Dir {
            let d = std::env::temp_dir()
                .join(format!("prsm-app-history-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            Dir(d)
        }
        fn put(&self, name: &str, bytes: &[u8]) -> PathBuf {
            let p = self.0.join(name);
            std::fs::write(&p, bytes).unwrap();
            p
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Moves into a folder of its own instead of the real Trash.
    struct FakeTrash(PathBuf);
    impl Trasher for FakeTrash {
        fn trash(&self, path: &Path) -> std::io::Result<()> {
            std::fs::create_dir_all(&self.0)?;
            std::fs::rename(path, self.0.join(path.file_name().unwrap()))
        }
    }

    fn done(input: &Path, output: &Path) -> Item {
        let meta = std::fs::metadata(output).unwrap();
        Item {
            inputs: vec![input.to_path_buf()],
            output: Some(output.to_path_buf()),
            output_size: meta.is_file().then_some(meta.len()),
            output_mtime: stamp(output),
            size: 10,
            outcome: ItemOutcome::Done,
            undone: false,
            to: None,
            mode: None,
            moved: None,
            restored: false,
            note: None,
        }
    }

    fn batch(id: &str, finished: u64, items: Vec<Item>) -> Batch {
        Batch {
            id: id.into(),
            started: finished.saturating_sub(5),
            finished,
            source: Source::Window,
            preset: Some("Web image".into()),
            mode: QueueMode::Convert,
            items,
            undone: false,
            rule: None,
            folder: None,
        }
    }

    #[test]
    fn batches_round_trip_and_load_newest_first() {
        let d = Dir::new("round");
        let path = d.0.join("history.jsonl");
        let mut h = History::open(&path);
        h.append(batch("a", now() - 100, vec![])).unwrap();
        h.append(batch("b", now() - 10, vec![])).unwrap();
        let ids: Vec<String> = History::open(&path)
            .batches()
            .iter()
            .map(|b| b.id.clone())
            .collect();
        assert_eq!(ids, ["b", "a"]);
    }

    #[test]
    fn old_batches_are_pruned_on_open() {
        let d = Dir::new("prune");
        let path = d.0.join("history.jsonl");
        let mut h = History::open(&path);
        h.append(batch("old", now() - KEEP_SECONDS - 60, vec![]))
            .unwrap();
        h.append(batch("new", now(), vec![])).unwrap();
        assert_eq!(History::open(&path).batches().len(), 1);
        assert_eq!(
            std::fs::read_to_string(&path).unwrap().lines().count(),
            1,
            "the file is rewritten"
        );
    }

    #[test]
    fn a_torn_last_line_is_skipped() {
        let d = Dir::new("torn");
        let path = d.0.join("history.jsonl");
        let mut h = History::open(&path);
        h.append(batch("a", now(), vec![])).unwrap();
        let mut text = std::fs::read_to_string(&path).unwrap();
        text.push_str(r#"{"id":"x","sta"#);
        std::fs::write(&path, text).unwrap();
        let mut h = History::open(&path);
        assert_eq!(h.batches().len(), 1);
        assert!(
            std::fs::read_to_string(d.0.join("history.jsonl.bad"))
                .unwrap()
                .contains(r#""sta"#)
        );
        h.append(batch("b", now(), vec![])).unwrap();
        assert_eq!(History::open(&path).batches().len(), 2);
    }

    #[test]
    fn undo_trashes_unchanged_outputs() {
        let d = Dir::new("undo");
        let input = d.put("a.png", b"in");
        let output = d.put("a.jpg", b"out");
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(batch("a", now(), vec![done(&input, &output)]))
            .unwrap();
        assert!(undoable(h.batches()[0]));
        let report = h.undo("a", &FakeTrash(d.0.join("trash")));
        assert_eq!(
            report,
            UndoReport {
                trashed: 1,
                restored: 0,
                skipped: vec![]
            }
        );
        assert!(!output.exists() && d.0.join("trash/a.jpg").exists());
        let reopened = History::open(&d.0.join("history.jsonl"));
        assert!(reopened.batches()[0].undone);
        assert!(!undoable(reopened.batches()[0]));
    }

    #[test]
    fn undo_skips_changed_outputs() {
        let d = Dir::new("skip");
        let input = d.put("a.png", b"in");
        let edited = d.put("edited.jpg", b"out");
        let moved = d.put("moved.jpg", b"out");
        let kept = d.put("kept.jpg", b"out");
        let items = vec![
            done(&input, &edited),
            done(&input, &moved),
            done(&input, &kept),
        ];
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(batch("a", now(), items)).unwrap();
        std::fs::write(&edited, b"edited since, longer").unwrap();
        std::fs::rename(&moved, d.0.join("elsewhere.jpg")).unwrap();
        let report = h.undo("a", &FakeTrash(d.0.join("trash")));
        assert_eq!(report.trashed, 1);
        assert_eq!(
            report.skipped,
            vec![
                "edited.jpg was changed or moved since it was converted, so it was left alone"
                    .to_string(),
                "moved.jpg was changed or moved since it was converted, so it was left alone"
                    .to_string(),
            ]
        );
        assert!(edited.exists());
    }

    #[test]
    fn undo_trashes_a_folder_output_whole() {
        let d = Dir::new("folder");
        let input = d.put("a.zip", b"zip");
        let folder = d.0.join("a");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("x.txt"), b"x").unwrap();
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(batch("a", now(), vec![done(&input, &folder)]))
            .unwrap();
        let report = h.undo("a", &FakeTrash(d.0.join("trash")));
        assert_eq!(report.trashed, 1);
        assert!(!folder.exists() && d.0.join("trash/a/x.txt").exists());
    }

    #[test]
    fn a_ds_store_in_a_folder_output_does_not_block_undo() {
        let d = Dir::new("dsstore");
        let input = d.put("a.zip", b"zip");
        let folder = d.0.join("a");
        std::fs::create_dir_all(folder.join("sub")).unwrap();
        std::fs::write(folder.join("sub/x.txt"), b"x").unwrap();
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(batch("a", now(), vec![done(&input, &folder)]))
            .unwrap();
        // Finder writes these when the folder is opened and looked at.
        std::fs::write(folder.join(".DS_Store"), b"finder").unwrap();
        std::fs::write(folder.join("sub/.DS_Store"), b"finder").unwrap();
        let report = h.undo("a", &FakeTrash(d.0.join("trash")));
        assert_eq!(report.trashed, 1, "{:?}", report.skipped);
        assert!(!folder.exists());
    }

    #[test]
    fn a_file_added_to_a_folder_output_blocks_undo() {
        let d = Dir::new("added");
        let input = d.put("a.zip", b"zip");
        let folder = d.0.join("a");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("x.txt"), b"x").unwrap();
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(batch("a", now(), vec![done(&input, &folder)]))
            .unwrap();
        std::fs::write(folder.join("mine.txt"), b"the user's").unwrap();
        let report = h.undo("a", &FakeTrash(d.0.join("trash")));
        assert_eq!(report.trashed, 0);
        assert_eq!(
            report.skipped,
            vec!["a was changed or moved since it was converted, so it was left alone".to_string()]
        );
        assert!(folder.join("mine.txt").exists());
    }

    #[test]
    fn a_batch_with_only_changed_outputs_left_is_not_undoable() {
        let d = Dir::new("stale");
        let input = d.put("a.png", b"in");
        let edited = d.put("edited.jpg", b"out");
        let kept = d.put("kept.jpg", b"out");
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(batch(
            "a",
            now(),
            vec![done(&input, &edited), done(&input, &kept)],
        ))
        .unwrap();
        std::fs::write(&edited, b"edited since, longer").unwrap();
        assert!(undoable(h.batches()[0]));
        h.undo("a", &FakeTrash(d.0.join("trash")));
        assert!(!undoable(h.batches()[0]));
        assert!(h.search("", Filter::Undoable).is_empty());
    }

    #[test]
    fn only_the_newest_batch_is_undone_last() {
        let d = Dir::new("last");
        let input = d.put("a.png", b"in");
        let older = d.put("older.jpg", b"out");
        let newer = d.put("newer.jpg", b"out");
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(batch("old", now() - 60, vec![done(&input, &older)]))
            .unwrap();
        h.append(batch("new", now(), vec![done(&input, &newer)]))
            .unwrap();
        assert_eq!(h.newest_undoable().map(|b| b.id.as_str()), Some("new"));
        h.undo("new", &FakeTrash(d.0.join("trash")));
        assert!(h.newest_undoable().is_none());
        assert!(older.exists());
    }

    #[test]
    fn an_unreadable_history_isnt_overwritten() {
        use std::os::unix::fs::PermissionsExt;
        let d = Dir::new("unreadable");
        let input = d.put("a.png", b"in");
        let output = d.put("a.jpg", b"out");
        let path = d.0.join("history.jsonl");
        let mut h = History::open(&path);
        h.append(batch("a", now(), vec![done(&input, &output)]))
            .unwrap();
        let before = std::fs::read(&path).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
        struct Restore(PathBuf);
        impl Drop for Restore {
            fn drop(&mut self) {
                let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o644));
            }
        }
        let restore = Restore(path.clone());
        let mut h = History::open(&path);
        assert!(!h.writable());
        assert!(h.append(batch("b", now(), vec![])).is_err());
        assert!(h.clear().is_err());
        let report = h.undo("a", &FakeTrash(d.0.join("trash")));
        assert_eq!(report.trashed, 0);
        assert!(output.exists());
        drop(restore);
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[test]
    fn a_line_without_a_note_still_loads() {
        let line = r#"{"inputs":["/a.png"],"output":"/a.webp","outputSize":1,"outputMtime":null,"size":1,"outcome":"done"}"#;
        let item: Item = serde_json::from_str(line).unwrap();
        assert_eq!(item.note, None);
        let written = serde_json::to_string(&item).unwrap();
        assert!(!written.contains("\"note\""), "{written}");
        let noted = Item {
            note: Some("hardware encoder unavailable — used software".into()),
            ..item
        };
        let back: Item = serde_json::from_str(&serde_json::to_string(&noted).unwrap()).unwrap();
        assert_eq!(back.note, noted.note);
    }

    #[test]
    fn an_old_history_line_loads_without_a_target() {
        let line = r#"{"inputs":["/a.png"],"output":null,"outputSize":null,"outputMtime":null,"size":1,"outcome":"cancelled"}"#;
        let item: Item = serde_json::from_str(line).unwrap();
        assert_eq!((item.to, item.mode), (None, None));
    }

    #[test]
    fn undo_never_touches_inputs() {
        let d = Dir::new("inputs");
        let input = d.put("a.png", b"in");
        let output = d.put("a.jpg", b"out");
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(batch("a", now(), vec![done(&input, &output)]))
            .unwrap();
        h.undo("a", &FakeTrash(d.0.join("trash")));
        assert!(input.exists());
    }

    #[test]
    fn search_and_filters() {
        let d = Dir::new("search");
        let input = d.put("holiday.png", b"in");
        let output = d.put("holiday.jpg", b"out");
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(batch("ok", now() - 5, vec![done(&input, &output)]))
            .unwrap();
        let failed = Item {
            inputs: vec![d.0.join("broken.png")],
            output: None,
            output_size: None,
            output_mtime: None,
            size: 1,
            outcome: ItemOutcome::Failed {
                error: Shown {
                    code: ErrorCode::CorruptInput,
                    file: None,
                    reason: "x".into(),
                    fix: None,
                    action: None,
                },
            },
            undone: false,
            to: None,
            mode: None,
            moved: None,
            restored: false,
            note: None,
        };
        h.append(batch("bad", now(), vec![failed])).unwrap();
        let ids = |v: Vec<&Batch>| v.iter().map(|b| b.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(h.search("", Filter::All)), ["bad", "ok"]);
        assert_eq!(ids(h.search("", Filter::Failed)), ["bad"]);
        assert_eq!(ids(h.search("", Filter::Undoable)), ["ok"]);
        assert_eq!(ids(h.search("HOLIDAY", Filter::All)), ["ok"]);
        assert_eq!(ids(h.search("web image", Filter::All)).len(), 2);
    }

    #[test]
    fn clear_keeps_files() {
        let d = Dir::new("clear");
        let input = d.put("a.png", b"in");
        let output = d.put("a.jpg", b"out");
        let path = d.0.join("history.jsonl");
        let mut h = History::open(&path);
        h.append(batch("a", now(), vec![done(&input, &output)]))
            .unwrap();
        h.clear().unwrap();
        assert!(h.batches().is_empty() && History::open(&path).batches().is_empty());
        assert!(output.exists() && input.exists());
    }

    fn watch_batch(id: &str, finished: u64, items: Vec<Item>) -> Batch {
        Batch {
            source: Source::Watch,
            rule: Some("r1".into()),
            folder: Some(PathBuf::from("/in")),
            ..batch(id, finished, items)
        }
    }

    /// A watch item whose original was moved into `done` by the engine.
    fn moved(d: &Dir) -> (Item, PathBuf) {
        let original = d.put("a.png", b"in");
        let output = d.put("a.jpg", b"out");
        let m =
            persimmon_core::original::move_original(&original, &d.0, &d.0.join("done")).unwrap();
        let item = Item {
            moved: Some(MovedOriginal::from_core(&m)),
            ..done(&original, &output)
        };
        (item, original)
    }

    #[test]
    fn undo_puts_moved_originals_back() {
        let d = Dir::new("restore");
        let (item, original) = moved(&d);
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(watch_batch("w", now(), vec![item])).unwrap();
        assert!(!original.exists());
        let mut seen = Vec::new();
        let report = h.undo_restoring(
            "w",
            &FakeTrash(d.0.join("trash")),
            &mut |rule, from, stamp| {
                seen.push((rule.to_string(), from.to_path_buf(), stamp));
            },
        );
        assert_eq!((report.trashed, report.restored), (1, 1));
        assert!(report.skipped.is_empty(), "{:?}", report.skipped);
        assert_eq!(std::fs::read(&original).unwrap(), b"in");
        let b = h.get("w").unwrap();
        assert!(b.items[0].restored && b.undone);
        assert_eq!(seen.len(), 1);
        assert_eq!((seen[0].0.as_str(), &seen[0].1), ("r1", &original));
        assert_eq!(seen[0].2.size, 2);
        assert!(!undoable(b));
    }

    #[test]
    fn undo_names_an_original_it_couldnt_put_back() {
        type Spoil = fn(&Path, &Path);
        let cases: [(&str, Spoil, &str); 3] = [
            (
                "taken",
                |from, _| std::fs::write(from, b"someone else").unwrap(),
                "a.png wasn't put back: something else is at its old place now",
            ),
            (
                "changed",
                |_, to| std::fs::write(to, b"edited since").unwrap(),
                "a.png changed since it was moved, so it was left in the done folder",
            ),
            (
                "gone",
                |_, to| std::fs::remove_file(to).unwrap(),
                "a.png is no longer in the done folder, so it wasn't put back",
            ),
        ];
        for (name, spoil, said) in cases {
            let d = Dir::new(&format!("restore-{name}"));
            let (item, original) = moved(&d);
            let to = item.moved.as_ref().unwrap().to.clone();
            let mut h = History::open(&d.0.join("history.jsonl"));
            h.append(watch_batch("w", now(), vec![item])).unwrap();
            spoil(&original, &to);
            let report = h.undo_restoring("w", &FakeTrash(d.0.join("trash")), &mut |_, _, _| {});
            assert_eq!(report.restored, 0, "{name}");
            assert_eq!(report.skipped, [said.to_string()], "{name}");
            assert!(!h.get("w").unwrap().items[0].restored, "{name}");
        }
    }

    #[test]
    fn a_moved_original_alone_keeps_a_batch_undoable() {
        let d = Dir::new("restore-only");
        let (item, _) = moved(&d);
        let out = item.output.clone().unwrap();
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(watch_batch("w", now(), vec![item])).unwrap();
        std::fs::write(&out, b"edited output").unwrap();
        assert!(undoable(h.get("w").unwrap()));
        let report = h.undo_restoring("w", &FakeTrash(d.0.join("trash")), &mut |_, _, _| {});
        assert_eq!((report.trashed, report.restored), (0, 1));
    }

    #[test]
    fn undo_last_skips_watch_batches() {
        let d = Dir::new("last-watch");
        let i1 = d.put("a.png", b"in");
        let o1 = d.put("a.jpg", b"out");
        let i2 = d.put("b.png", b"in");
        let o2 = d.put("b.jpg", b"out");
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(batch("mine", now() - 10, vec![done(&i1, &o1)]))
            .unwrap();
        h.append(watch_batch("watch", now(), vec![done(&i2, &o2)]))
            .unwrap();
        assert_eq!(h.newest_undoable().map(|b| b.id.as_str()), Some("mine"));
    }

    #[test]
    fn notes_kept_in_the_clis_words_read_as_sentences() {
        let d = Dir::new("legacy-note");
        let path = d.0.join("history.jsonl");
        let line = format!(
            r#"{{"id":"a","started":{t},"finished":{t},"source":"window","preset":null,"mode":"convert","items":[{{"inputs":["/a.mov"],"output":"/a.mp4","outputSize":1,"outputMtime":null,"size":1,"outcome":"done","note":"hardware encoder unavailable — used software"}}]}}"#,
            t = now()
        );
        std::fs::write(&path, format!("{line}\n")).unwrap();
        let h = History::open(&path);
        assert_eq!(
            h.batches[0].items[0].note.as_deref(),
            Some("Encoded in software — this Mac’s hardware encoder isn’t available.")
        );
    }

    #[test]
    fn older_lines_still_read() {
        let line = r#"{"id":"a","started":1,"finished":2,"source":"window","preset":null,"mode":"convert","items":[{"inputs":["/a.png"],"output":null,"outputSize":null,"outputMtime":null,"size":1,"outcome":"cancelled"}]}"#;
        let b: Batch = serde_json::from_str(line).unwrap();
        assert_eq!((b.rule.as_deref(), b.folder.as_deref()), (None, None));
        assert_eq!(b.items[0].moved, None);
        assert!(!b.items[0].restored);
    }

    #[test]
    fn converted_since_counts_a_rules_done_items() {
        let d = Dir::new("since");
        let i = d.put("a.png", b"in");
        let o = d.put("a.jpg", b"out");
        let mut h = History::open(&d.0.join("history.jsonl"));
        let failed = Item {
            outcome: ItemOutcome::Cancelled,
            ..done(&i, &o)
        };
        h.append(watch_batch("old", 100, vec![done(&i, &o)]))
            .unwrap_or(());
        h.append(watch_batch(
            "new",
            now(),
            vec![done(&i, &o), done(&i, &o), failed],
        ))
        .unwrap();
        h.append(batch("mine", now(), vec![done(&i, &o)])).unwrap();
        assert_eq!(h.converted_since("r1", now() - 60), 2);
        assert_eq!(h.converted_since("r2", 0), 0);
    }

    #[test]
    fn wheel_batches_are_tagged_and_undoable_last() {
        let d = Dir::new("last-wheel");
        let i1 = d.put("a.png", b"in");
        let o1 = d.put("a.jpg", b"out");
        let i2 = d.put("b.png", b"in");
        let o2 = d.put("b.jpg", b"out");
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(batch("mine", now() - 10, vec![done(&i1, &o1)]))
            .unwrap();
        h.append(Batch {
            source: Source::Wheel,
            ..batch("wheel", now(), vec![done(&i2, &o2)])
        })
        .unwrap();
        assert_eq!(h.newest_undoable().map(|b| b.id.as_str()), Some("wheel"));
        assert_eq!(serde_json::to_string(&Source::Wheel).unwrap(), "\"wheel\"");
    }

    #[test]
    fn undo_last_counts_finder_batches() {
        let d = Dir::new("last-finder");
        let i1 = d.put("a.png", b"in");
        let o1 = d.put("a.jpg", b"out");
        let i2 = d.put("b.png", b"in");
        let o2 = d.put("b.jpg", b"out");
        let mut h = History::open(&d.0.join("history.jsonl"));
        h.append(batch("mine", now() - 10, vec![done(&i1, &o1)]))
            .unwrap();
        h.append(Batch {
            source: Source::Finder,
            ..batch("finder", now(), vec![done(&i2, &o2)])
        })
        .unwrap();
        assert_eq!(h.newest_undoable().map(|b| b.id.as_str()), Some("finder"));
        assert_eq!(
            serde_json::to_string(&Source::Finder).unwrap(),
            "\"finder\""
        );
    }
}
