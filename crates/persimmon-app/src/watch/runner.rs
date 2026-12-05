// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Persimmon contributors

//! The watch runner (spec D2, "The Tauri shell"): each enabled rule runs a
//! watcher thread and a worker thread. The worker converts one file at a
//! time in the shared pool, behind work you started (DD-56), records it,
//! moves the original, and adds it to the rule's burst. A clock thread
//! turns quiet bursts into History batches and summary notifications.

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use persimmon_core::backend::Run;
use persimmon_core::error::{Error, ErrorCode};
use persimmon_core::exec::{CancelToken, Outcome, execute};
use persimmon_core::original::move_original;
use persimmon_core::output::Claims;
use persimmon_core::pool::{Lane, Pool, Priority};
use persimmon_core::registry::Registry;
use persimmon_core::watch::{Change, Timing, WatchSpec, Watcher, files_in};

use crate::history::{self, Batch, Item, ItemOutcome, MovedOriginal};
use crate::notice::Notice;
use crate::queue::QueueMode;
use crate::watch::burst::{Bursts, file_note, summary};
use crate::watch::record::{FileStamp, Record, record_path};
use crate::watch::rule::{ALLOW, CANT_READ, Rule};
use crate::wording::{Shown, app_error, shown};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// Telling the person about unattended work (spec D9).
pub trait Notifier: Send + Sync {
    /// Whether notifications may be shown now: read before each one.
    fn allowed(&self) -> bool;
    fn post(&self, id: &str, notice: &Notice);
}

/// What the runner works with.
pub struct Deps {
    pub reg: Registry,
    pub engine: Arc<dyn Run + Send + Sync>,
    /// The queue's pool: watch files take its slots as background work.
    pub pool: Pool,
    /// The queue's output-name claims, so a watch output and a row never
    /// share a name.
    pub claims: Claims,
    /// `~/Library/Application Support/Persimmon`.
    pub data: PathBuf,
    /// How often a missing or unreadable folder is tried again.
    pub timing: Timing,
    /// How long a rule is quiet before its burst becomes a batch.
    pub quiet: Duration,
    pub on_batch: Box<dyn Fn(Batch) + Send + Sync>,
    pub on_status: Box<dyn Fn(RuleStatus) + Send + Sync>,
    pub notifier: Arc<dyn Notifier>,
}

/// A rule as it runs: the rule, its spec, and its preset's name.
#[derive(Debug, Clone)]
pub struct Running {
    pub rule: Rule,
    pub spec: WatchSpec,
    pub preset_name: Option<String>,
}

impl PartialEq for Running {
    fn eq(&self, other: &Running) -> bool {
        self.rule == other.rule
            && self.spec.options == other.spec.options
            && self.preset_name == other.preset_name
    }
}

impl Running {
    /// Whether `other` converts the same files the same way: they differ
    /// at most in whether each file is notified, which a running rule takes
    /// without starting again.
    pub fn same_work(&self, other: &Running) -> bool {
        let mut a = self.clone();
        a.rule.notify_each = other.rule.notify_each;
        a == *other
    }
}

/// What a rule is doing, for its line in the Watch folders view.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum WatchState {
    Watching,
    Converting { done: usize, total: usize },
    Missing,
    Unreadable { error: Shown },
    Paused,
}

/// The last file a rule couldn't convert (or move).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Failure {
    pub name: String,
    pub reason: String,
    /// When, in Unix seconds (UI-39's "Last failed at 14:02").
    pub at: u64,
    /// The file, so the failure clears once it converts or is gone.
    #[serde(skip)]
    pub path: PathBuf,
}

impl Failure {
    fn now(path: &Path, reason: String) -> Failure {
        Failure {
            name: name_of(path),
            reason,
            at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs()),
            path: path.to_path_buf(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleStatus {
    pub id: String,
    #[serde(flatten)]
    pub state: WatchState,
    /// Files converted in the burst not yet in History.
    pub burst_done: usize,
    pub last_failed: Option<Failure>,
    pub note: Option<String>,
}

impl RuleStatus {
    fn new(id: &str, state: WatchState) -> RuleStatus {
        RuleStatus {
            id: id.into(),
            state,
            burst_done: 0,
            last_failed: None,
            note: None,
        }
    }
}

/// What a rule offers when watching its folder failed for a reason other
/// than the folder being away or unreadable.
pub(crate) const RULE_FIX: &str =
    "Press Scan now to try again, or choose another folder for this rule.";

/// A rule's state when watching `folder` couldn't start.
fn start_state(e: &Error, folder: &Path) -> WatchState {
    match e.code {
        ErrorCode::InputNotFound => WatchState::Missing,
        ErrorCode::UnsupportedInput => WatchState::Unreadable {
            error: app_error(ErrorCode::UnsupportedInput, folder, CANT_READ, Some(ALLOW)),
        },
        _ => WatchState::Unreadable {
            error: {
                let raw = shown(e);
                Shown {
                    file: Some(folder.to_path_buf()),
                    reason: format!("Couldn\u{2019}t watch this folder: {}", raw.reason),
                    fix: Some(RULE_FIX.to_string()),
                    // A rule's fix is Scan now or another folder, not a row's.
                    action: None,
                    ..raw
                }
            },
        },
    }
}

/// What a damaged record leaves the rule's line saying.
pub const DAMAGED_NOTE: &str =
    "Couldn't read what this rule had converted, so files already here were left alone";

/// One running rule's shared parts.
struct RuleShared {
    running: Running,
    cancel: CancelToken,
    record: Mutex<Record>,
    bursts: Mutex<Bursts>,
    queue: Mutex<VecDeque<PathBuf>>,
    wake: Condvar,
    /// The watched folder, resolved, once watching has started.
    root: Mutex<Option<PathBuf>>,
    /// Files converted since the queue was last empty.
    streak: Mutex<usize>,
    /// The rule's `notify_each`, which an edit changes in place.
    notify_each: AtomicBool,
    /// The watcher thread's token: cancelled with the rule, or by Scan now
    /// to start the watcher again.
    watching: Mutex<CancelToken>,
    /// The file being converted, which a new watcher mustn't queue again.
    current: Mutex<Option<PathBuf>>,
    /// Watcher threads alive now, and the most there have been at once.
    #[cfg(test)]
    live_watchers: std::sync::atomic::AtomicUsize,
    #[cfg(test)]
    peak_watchers: std::sync::atomic::AtomicUsize,
}

struct RuleRun {
    shared: Arc<RuleShared>,
    /// The watcher thread, which Scan now replaces.
    watcher: JoinHandle<()>,
    worker: JoinHandle<()>,
}

struct Shared {
    deps: Deps,
    runs: Mutex<BTreeMap<String, RuleRun>>,
    statuses: Mutex<BTreeMap<String, RuleStatus>>,
    stop: CancelToken,
}

/// Runs the enabled watch rules.
pub struct WatchRunner {
    shared: Arc<Shared>,
    clock: Mutex<Option<JoinHandle<()>>>,
}

impl WatchRunner {
    pub fn new(deps: Deps) -> WatchRunner {
        let shared = Arc::new(Shared {
            deps,
            runs: Mutex::new(BTreeMap::new()),
            statuses: Mutex::new(BTreeMap::new()),
            stop: CancelToken::new(),
        });
        let clock = {
            let shared = Arc::clone(&shared);
            std::thread::spawn(move || shared.clock())
        };
        WatchRunner {
            shared,
            clock: Mutex::new(Some(clock)),
        }
    }

    /// Run exactly these rules: enabled ones that are new or changed
    /// (re)start; disabled, removed or changed ones stop first, their open
    /// burst becoming a batch.
    pub fn apply(&self, rules: Vec<Running>) {
        let mut ended = Vec::new();
        let mut runs = lock(&self.shared.runs);
        let ids: Vec<String> = runs.keys().cloned().collect();
        for id in ids {
            let keep = rules.iter().any(|r| {
                r.rule.id == id
                    && r.rule.enabled
                    && runs
                        .get(&id)
                        .is_some_and(|run| run.shared.running.same_work(r))
            });
            if !keep && let Some(run) = runs.remove(&id) {
                ended.extend(self.shared.stop_run(run));
            }
        }
        lock(&self.shared.statuses).retain(|id, _| rules.iter().any(|r| r.rule.id == *id));
        for r in rules {
            if !r.rule.enabled {
                self.shared
                    .set_status(RuleStatus::new(&r.rule.id, WatchState::Paused));
            } else if let Some(run) = runs.get(&r.rule.id) {
                run.shared
                    .notify_each
                    .store(r.rule.notify_each, Ordering::Relaxed);
            } else {
                let run = self.shared.start_run(r);
                let id = run.shared.running.rule.id.clone();
                runs.insert(id, run);
            }
        }
        drop(runs);
        // Handed on with no lock held: History takes its own lock.
        for batch in ended {
            self.shared.deliver(batch);
        }
    }

    /// Mark the files in the rule's folder now as handled, so they're left
    /// alone; how many there were.
    pub fn baseline(&self, rule_id: &str, spec: &WatchSpec) -> usize {
        let files = files_in(spec).unwrap_or_default();
        self.baseline_files(rule_id, &files);
        files.len()
    }

    /// Mark `files` in the rule's record as they are now, so they're left
    /// alone.
    pub fn baseline_files(&self, rule_id: &str, files: &[PathBuf]) {
        let runs = lock(&self.shared.runs);
        match runs.get(rule_id) {
            Some(run) => {
                let mut record = lock(&run.shared.record);
                record.baseline(files);
                let _ = record.save();
            }
            None => {
                let mut record = Record::open(&record_path(&self.shared.deps.data, rule_id));
                record.baseline(files);
                let _ = record.save();
            }
        }
    }

    /// Look at the rule's folder again now: its watcher starts again, and
    /// the file being converted, the queue, the burst and the rule's last
    /// failure carry on as they are. How many files it found that weren't
    /// already queued, converting or done (UI-52); None for a rule that
    /// isn't running (paused, or unknown).
    pub fn scan(&self, id: &str) -> Option<usize> {
        let mut runs = lock(&self.shared.runs);
        let run = runs.get_mut(id)?;
        let found = {
            let rs = &run.shared;
            let files = files_in(&rs.running.spec).unwrap_or_default();
            let record = lock(&rs.record);
            let queue = lock(&rs.queue);
            let current = lock(&rs.current);
            files
                .iter()
                .filter(|p| current.as_deref() != Some(p.as_path()) && !queue.contains(p))
                .filter(|p| {
                    std::fs::metadata(p)
                        .ok()
                        .and_then(|m| FileStamp::of(&m))
                        .is_some_and(|st| !record.handled(p, st))
                })
                .count()
        };
        // The old watcher ends before the new one starts, so the two never
        // overlap (D9).
        lock(&run.shared.watching).cancel();
        let old = std::mem::replace(&mut run.watcher, std::thread::spawn(|| {}));
        let _ = old.join();
        *lock(&run.shared.watching) = CancelToken::new();
        run.watcher = self.shared.spawn_watcher(&run.shared);
        Some(found)
    }

    pub fn statuses(&self) -> Vec<RuleStatus> {
        lock(&self.shared.statuses).values().cloned().collect()
    }

    /// How many rules are running.
    pub fn active(&self) -> usize {
        lock(&self.shared.runs).len()
    }

    /// An undo is about to put `from` back as `stamp`: the rule must not
    /// take it for a new file.
    pub fn mark_restored(&self, rule: &str, from: &Path, stamp: FileStamp) {
        let runs = lock(&self.shared.runs);
        match runs.get(rule) {
            Some(run) => {
                let mut record = lock(&run.shared.record);
                record.mark(from, stamp);
                let _ = record.save();
            }
            // A paused rule's record learns it too; a removed rule's,
            // deleted with it, isn't made again.
            None if !rule.is_empty() && record_path(&self.shared.deps.data, rule).exists() => {
                let mut record = Record::open(&record_path(&self.shared.deps.data, rule));
                record.mark(from, stamp);
                let _ = record.save();
            }
            None => {}
        }
    }

    /// Stop every rule (a file mid-way is cancelled, leaving nothing, and
    /// isn't recorded), turn open bursts into batches, and stop the clock.
    pub fn shutdown(&self) {
        self.shared.stop.cancel();
        if let Some(clock) = lock(&self.clock).take() {
            let _ = clock.join();
        }
        let runs: Vec<RuleRun> = std::mem::take(&mut *lock(&self.shared.runs))
            .into_values()
            .collect();
        for run in runs {
            if let Some(batch) = self.shared.stop_run(run) {
                self.shared.deliver(batch);
            }
        }
    }
}

impl Drop for WatchRunner {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Sleep for `d`, or less if `cancel` fires; false if it fired.
fn nap(cancel: &CancelToken, d: Duration) -> bool {
    let end = Instant::now() + d;
    while Instant::now() < end {
        if cancel.is_cancelled() {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20).min(d));
    }
    !cancel.is_cancelled()
}

fn name_of(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

impl Shared {
    fn set_status(&self, status: RuleStatus) {
        lock(&self.statuses).insert(status.id.clone(), status.clone());
        (self.deps.on_status)(status);
    }

    /// Change a running rule's status; a removed rule's stays gone.
    fn update(&self, rs: &RuleShared, f: impl FnOnce(&mut RuleStatus)) {
        let id = &rs.running.rule.id;
        let status = {
            let mut statuses = lock(&self.statuses);
            let Some(s) = statuses.get_mut(id) else {
                return;
            };
            f(s);
            s.clone()
        };
        (self.deps.on_status)(status);
    }

    fn start_run(self: &Arc<Self>, running: Running) -> RuleRun {
        let id = running.rule.id.clone();
        // Pruned and, when damaged, baselined only once the folder can be
        // read (in the watcher thread): a folder that's away must not
        // empty the record.
        let record = Record::open(&record_path(&self.deps.data, &id));
        let damaged = record.damaged();
        let rs = Arc::new(RuleShared {
            bursts: Mutex::new(Bursts::new(
                id.clone(),
                running.rule.folder.clone(),
                running.preset_name.clone(),
                self.deps.quiet,
            )),
            cancel: CancelToken::new(),
            record: Mutex::new(record),
            queue: Mutex::new(VecDeque::new()),
            wake: Condvar::new(),
            root: Mutex::new(None),
            streak: Mutex::new(0),
            notify_each: AtomicBool::new(running.rule.notify_each),
            watching: Mutex::new(CancelToken::new()),
            current: Mutex::new(None),
            #[cfg(test)]
            live_watchers: Default::default(),
            #[cfg(test)]
            peak_watchers: Default::default(),
            running,
        });
        let mut status = RuleStatus::new(&id, WatchState::Watching);
        status.note = damaged.then(|| DAMAGED_NOTE.to_string());
        self.set_status(status);
        let watcher = self.spawn_watcher(&rs);
        let worker = {
            let (shared, rs) = (Arc::clone(self), Arc::clone(&rs));
            std::thread::spawn(move || shared.work(&rs))
        };
        RuleRun {
            shared: rs,
            watcher,
            worker,
        }
    }

    /// A watcher thread for `rs`, with its current token.
    fn spawn_watcher(self: &Arc<Self>, rs: &Arc<RuleShared>) -> JoinHandle<()> {
        let (shared, rs) = (Arc::clone(self), Arc::clone(rs));
        let cancel = lock(&rs.watching).clone();
        std::thread::spawn(move || shared.watch(&rs, &cancel))
    }

    /// Stop a rule; its open burst comes back as a batch, for the caller
    /// to deliver once it holds no lock.
    fn stop_run(&self, run: RuleRun) -> Option<Batch> {
        run.shared.cancel.cancel();
        lock(&run.shared.watching).cancel();
        run.shared.wake.notify_all();
        let _ = run.watcher.join();
        let _ = run.worker.join();
        let _ = lock(&run.shared.record).save();
        lock(&run.shared.bursts).close()
    }

    /// A finished burst: into History, and its summary notification.
    fn deliver(&self, batch: Batch) {
        if self.deps.notifier.allowed()
            && let Some(notice) = summary(&batch)
        {
            self.deps.notifier.post(&batch.id, &notice);
        }
        (self.deps.on_batch)(batch);
    }

    /// The clock: quiet bursts become batches.
    fn clock(&self) {
        let tick = (self.deps.quiet / 2).min(Duration::from_secs(1));
        while nap(&self.stop, tick) {
            let rules: Vec<Arc<RuleShared>> = lock(&self.runs)
                .values()
                .map(|r| Arc::clone(&r.shared))
                .collect();
            for rs in rules {
                let due = lock(&rs.bursts).due(Instant::now());
                if let Some(batch) = due {
                    self.update(&rs, |s| s.burst_done = 0);
                    self.deliver(batch);
                }
            }
        }
    }

    /// A rule's watcher thread: start watching (waiting for a missing or
    /// unreadable folder), then queue each ready file the record doesn't
    /// already hold as it is.
    fn watch(&self, rs: &RuleShared, cancel: &CancelToken) {
        #[cfg(test)]
        let _alive = Alive::new(rs);
        let spec = &rs.running.spec;
        loop {
            if cancel.is_cancelled() {
                return;
            }
            let mut watcher = match Watcher::start(spec) {
                Ok(w) => w,
                Err(e) => {
                    let state = start_state(&e, &spec.folder);
                    self.update(rs, |s| s.state = state);
                    if !nap(cancel, self.deps.timing.rescan) {
                        return;
                    }
                    continue;
                }
            };
            *lock(&rs.root) = Some(watcher.root().to_path_buf());
            {
                // The folder is there and readable: now the record can be
                // tidied, and a damaged one leave the files here alone,
                // before anything is handed out.
                let mut record = lock(&rs.record);
                if record.take_damaged() {
                    record.baseline(&files_in(spec).unwrap_or_default());
                }
                record.prune(watcher.root());
                let _ = record.save();
            }
            // A failed file that has gone takes its failure with it.
            self.update(rs, |s| {
                if s.last_failed.as_ref().is_some_and(|f| !f.path.exists()) {
                    s.last_failed = None;
                }
            });
            self.update(rs, |s| {
                if !matches!(s.state, WatchState::Converting { .. }) {
                    s.state = WatchState::Watching;
                }
            });
            while let Some(change) = watcher.next(cancel) {
                match change {
                    Change::Missing => self.update(rs, |s| s.state = WatchState::Missing),
                    Change::Back => self.update(rs, |s| s.state = WatchState::Watching),
                    Change::Ready(path) => {
                        let stamp = std::fs::metadata(&path)
                            .ok()
                            .and_then(|m| FileStamp::of(&m));
                        let handled = stamp.is_none_or(|st| lock(&rs.record).handled(&path, st));
                        // The file being converted is neither new nor waiting.
                        let converting = lock(&rs.current).as_deref() == Some(path.as_path());
                        let mut queue = lock(&rs.queue);
                        if !handled && !converting && !queue.contains(&path) {
                            queue.push_back(path);
                            rs.wake.notify_all();
                        }
                    }
                }
            }
            return;
        }
    }

    /// A rule's worker thread: one file at a time.
    fn work(&self, rs: &RuleShared) {
        loop {
            let path = {
                let mut queue = lock(&rs.queue);
                loop {
                    if rs.cancel.is_cancelled() {
                        return;
                    }
                    if let Some(p) = queue.pop_front() {
                        // Converting from here, with no moment in neither.
                        *lock(&rs.current) = Some(p.clone());
                        break p;
                    }
                    queue = rs
                        .wake
                        .wait_timeout(queue, Duration::from_millis(100))
                        .unwrap_or_else(|p| p.into_inner())
                        .0;
                }
            };
            self.convert(rs, &path);
            *lock(&rs.current) = None;
            if rs.cancel.is_cancelled() {
                return;
            }
            if lock(&rs.queue).is_empty() {
                *lock(&rs.streak) = 0;
                self.update(rs, |s| {
                    if matches!(s.state, WatchState::Converting { .. }) {
                        s.state = WatchState::Watching;
                    }
                });
            }
        }
    }

    fn convert(&self, rs: &RuleShared, path: &Path) {
        let spec = &rs.running.spec;
        let rule = &rs.running.rule;
        let Some(stamp) = std::fs::metadata(path)
            .ok()
            .filter(|m| m.is_file())
            .and_then(|m| FileStamp::of(&m))
        else {
            return;
        };
        if lock(&rs.record).handled(path, stamp) {
            return;
        }
        let done = *lock(&rs.streak);
        let total = done + lock(&rs.queue).len() + 1;
        self.update(rs, |s| s.state = WatchState::Converting { done, total });
        let batch_id = lock(&rs.bursts).open_id(Instant::now());
        let root = lock(&rs.root)
            .clone()
            .unwrap_or_else(|| spec.folder.clone());
        let job = spec.job_for(&root, path);
        let lane = job
            .plan(&self.deps.reg)
            .tasks
            .first()
            .map_or(Lane::Cpu, |t| Lane::of(t.backend));
        let Some(permit) = self
            .deps
            .pool
            .acquire(lane, Priority::Background, &rs.cancel)
        else {
            lock(&rs.bursts).idle();
            return;
        };
        let (plan, claim) = job.plan_claimed(&self.deps.reg, &self.deps.claims);
        let mut note = None;
        let ended = match plan.errors.first() {
            Some(e) => Some((ItemOutcome::Failed { error: shown(e) }, None)),
            None => {
                let results = execute(&job, &plan, &*self.deps.engine, &rs.cancel, &mut |_| {});
                match results.into_iter().next() {
                    Some(Ok(Outcome::Written(out))) => Some((ItemOutcome::Done, Some(out))),
                    Some(Ok(Outcome::WrittenNoted(out, n))) => {
                        note = Some(crate::wording::note_sentence(&n));
                        Some((ItemOutcome::Done, Some(out)))
                    }
                    Some(Ok(Outcome::NotSmaller)) => Some((ItemOutcome::NotSmaller, None)),
                    Some(Err(e)) if e.code == ErrorCode::Cancelled => None,
                    Some(Err(e)) => Some((ItemOutcome::Failed { error: shown(&e) }, None)),
                    None if rs.cancel.is_cancelled() => None,
                    None => Some((
                        ItemOutcome::Failed {
                            error: shown(
                                &Error::new(ErrorCode::Internal, "the converter gave no result")
                                    .with_file(path),
                            ),
                        },
                        None,
                    )),
                }
            }
        };
        drop(claim);
        drop(permit);
        // Cancelled: nothing recorded, so it converts next time.
        let Some((outcome, output)) = ended else {
            lock(&rs.bursts).idle();
            return;
        };
        {
            // Recorded before the original moves, so a stop between the two
            // never converts it twice.
            let mut record = lock(&rs.record);
            record.mark(path, stamp);
            let _ = record.save();
        }
        let mut failure = match &outcome {
            ItemOutcome::Failed { error } => Some(Failure::now(path, error.reason.clone())),
            _ => None,
        };
        let moved = match (&outcome, &spec.done) {
            (ItemOutcome::Done, Some(done)) => match move_original(path, &root, done) {
                Ok(m) => Some(MovedOriginal::from_core(&m)),
                Err(e) => {
                    failure = Some(Failure::now(path, shown(&e).reason));
                    None
                }
            },
            _ => None,
        };
        let output_size = output
            .as_deref()
            .and_then(|o| std::fs::metadata(o).ok())
            .filter(|m| m.is_file())
            .map(|m| m.len());
        let item = Item {
            inputs: vec![path.to_path_buf()],
            output_mtime: output.as_deref().and_then(history::stamp),
            output,
            output_size,
            size: stamp.size,
            outcome,
            undone: false,
            to: Some(rule.target),
            mode: Some(QueueMode::Convert),
            moved,
            restored: false,
            note,
        };
        if rs.notify_each.load(Ordering::Relaxed) && self.deps.notifier.allowed() {
            let n = lock(&rs.bursts).len();
            let folder = crate::queue::tilde(&rule.folder);
            self.deps
                .notifier
                .post(&format!("{batch_id}/{n}"), &file_note(&item, &folder));
        }
        let burst_done = {
            let mut bursts = lock(&rs.bursts);
            bursts.push(item, Instant::now());
            bursts.done()
        };
        let done = {
            let mut streak = lock(&rs.streak);
            *streak += 1;
            *streak
        };
        let total = done + lock(&rs.queue).len();
        self.update(rs, |s| {
            s.burst_done = burst_done;
            // A folder that went (or can't be read) stays so: only the
            // watcher says when it's back.
            if matches!(
                s.state,
                WatchState::Watching | WatchState::Converting { .. }
            ) {
                s.state = WatchState::Converting { done, total };
            }
            if failure.is_some() {
                s.last_failed = failure;
            } else if s.last_failed.as_ref().is_some_and(|f| f.path == path) {
                // The file that failed has converted since.
                s.last_failed = None;
            }
        });
    }
}

/// Counts a watcher thread while it lives (tests only).
#[cfg(test)]
struct Alive<'a>(&'a RuleShared);

#[cfg(test)]
impl<'a> Alive<'a> {
    fn new(rs: &'a RuleShared) -> Alive<'a> {
        let now = rs.live_watchers.fetch_add(1, Ordering::SeqCst) + 1;
        rs.peak_watchers.fetch_max(now, Ordering::SeqCst);
        Alive(rs)
    }
}

#[cfg(test)]
impl Drop for Alive<'_> {
    fn drop(&mut self) {
        self.0.live_watchers.fetch_sub(1, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::{History, Trasher};
    use crate::presets::Presets;
    use crate::watch::rule::{self, Rule};
    use persimmon_core::backend::{Done, Run};
    use persimmon_core::error::{Error, ErrorCode};
    use persimmon_core::exec::CancelToken;
    use persimmon_core::format::FormatId;
    use persimmon_core::job::{JobOptions, PlannedTask};
    use persimmon_core::pool::{Limits, Pool};
    use persimmon_core::registry::Registry;
    use persimmon_core::watch::Timing;
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    /// Copies the input; fails `bad*`; holds `slow*` on its first try
    /// until cancelled, and `lag*` for 800 ms unless cancelled. Counts
    /// tries per file name.
    #[derive(Default)]
    struct Fake {
        tries: Mutex<HashMap<String, usize>>,
    }

    impl Fake {
        fn tries(&self, name: &str) -> usize {
            self.tries.lock().unwrap().get(name).copied().unwrap_or(0)
        }
    }

    impl Run for Fake {
        fn run(
            &self,
            task: &PlannedTask,
            _: &JobOptions,
            temp: &Path,
            cancel: &CancelToken,
            _: &mut dyn FnMut(f32),
        ) -> Result<Done, Error> {
            let input = &task.inputs[0];
            let name = input.file_name().unwrap().to_string_lossy().into_owned();
            let n = {
                let mut t = self.tries.lock().unwrap();
                let n = t.entry(name.clone()).or_insert(0);
                *n += 1;
                *n
            };
            if name.starts_with("bad") || (name.starts_with("flaky") && n == 1) {
                return Err(Error::new(ErrorCode::CorruptInput, "it's damaged").with_file(input));
            }
            if name.starts_with("lag") && n == 1 {
                // Finishes after a moment, unless cancelled first.
                let end = Instant::now() + Duration::from_millis(800);
                while Instant::now() < end {
                    if cancel.is_cancelled() {
                        return Err(Error::new(ErrorCode::Cancelled, "cancelled"));
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
            if name.starts_with("slow") && n == 1 {
                std::fs::write(temp, b"partial").unwrap();
                let end = Instant::now() + Duration::from_secs(10);
                while !cancel.is_cancelled() {
                    assert!(Instant::now() < end, "never cancelled");
                    std::thread::sleep(Duration::from_millis(10));
                }
                return Err(Error::new(ErrorCode::Cancelled, "cancelled"));
            }
            // An input gone meanwhile (its folder unplugged) fails as the
            // engine would.
            if std::fs::copy(input, temp).is_err() {
                return Err(Error::new(ErrorCode::InputNotFound, "it's gone").with_file(input));
            }
            if name.starts_with("noted") {
                return Ok(Done::Noted(persimmon_core::error::Note {
                    kind: persimmon_core::error::NoteKind::UsedSoftware,
                    text: "hardware encoder unavailable — used software".into(),
                }));
            }
            Ok(Done::Written)
        }
    }

    #[derive(Default)]
    struct Notes {
        off: bool,
        posts: Mutex<Vec<(String, String, bool)>>,
    }

    impl Notifier for Notes {
        fn allowed(&self) -> bool {
            !self.off
        }
        fn post(&self, id: &str, notice: &Notice) {
            self.posts.lock().unwrap().push((
                id.into(),
                notice.body.clone(),
                notice.kind == crate::notice::NoticeKind::Batch,
            ));
        }
    }

    struct Rig {
        dir: PathBuf,
        engine: Arc<Fake>,
        notes: Arc<Notes>,
        batches: Arc<Mutex<Vec<crate::history::Batch>>>,
        statuses: Arc<Mutex<Vec<RuleStatus>>>,
    }

    impl Drop for Rig {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn rig(name: &str) -> Rig {
        rig_with(name, Notes::default())
    }

    fn rig_with(name: &str, notes: Notes) -> Rig {
        let dir =
            std::env::temp_dir().join(format!("prsm-app-watch-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("in")).unwrap();
        Rig {
            dir,
            engine: Arc::new(Fake::default()),
            notes: Arc::new(notes),
            batches: Arc::default(),
            statuses: Arc::default(),
        }
    }

    impl Rig {
        fn input(&self) -> PathBuf {
            self.dir.join("in")
        }

        fn put(&self, name: &str, bytes: &[u8]) -> PathBuf {
            let p = self.input().join(name);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, bytes).unwrap();
            p
        }

        fn png(&self, name: &str) -> PathBuf {
            self.put(name, &persimmon_corpus::PNG_1X1)
        }

        fn runner(&self) -> WatchRunner {
            let batches = Arc::clone(&self.batches);
            self.runner_with(Box::new(move |b| batches.lock().unwrap().push(b)))
        }

        fn runner_with(
            &self,
            on_batch: Box<dyn Fn(crate::history::Batch) + Send + Sync>,
        ) -> WatchRunner {
            let statuses = Arc::clone(&self.statuses);
            WatchRunner::new(Deps {
                reg: Registry::builtin(),
                engine: self.engine.clone(),
                pool: Pool::new(Limits { total: 2, media: 1 }),
                claims: Default::default(),
                data: self.dir.join("data"),
                timing: fast(),
                quiet: Duration::from_millis(400),
                on_batch,
                on_status: Box::new(move |s| statuses.lock().unwrap().push(s)),
                notifier: self.notes.clone(),
            })
        }

        fn rule(&self) -> Rule {
            let mut r = rule::draft(&Registry::builtin(), self.input(), FormatId::Webp);
            r.id = "r1".into();
            r
        }

        fn running(&self, r: &Rule) -> Running {
            let presets = Presets::load(&self.dir.join("presets"));
            let (mut spec, preset_name) = rule::spec(r, &presets, &Registry::builtin());
            spec.timing = fast();
            Running {
                rule: r.clone(),
                spec,
                preset_name,
            }
        }

        fn results(&self) -> Vec<String> {
            let mut v: Vec<String> = std::fs::read_dir(self.input().join("converted"))
                .map(|d| {
                    d.filter_map(|e| e.ok())
                        .map(|e| e.file_name().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default();
            v.sort();
            v
        }

        fn batches(&self) -> Vec<crate::history::Batch> {
            self.batches.lock().unwrap().clone()
        }

        fn last_state(&self) -> Option<WatchState> {
            self.statuses
                .lock()
                .unwrap()
                .last()
                .map(|s| s.state.clone())
        }
    }

    fn fast() -> Timing {
        Timing {
            settle: Duration::from_millis(150),
            tick: Duration::from_millis(30),
            rescan: Duration::from_millis(300),
        }
    }

    fn wait(what: &str, cond: impl Fn() -> bool) {
        let end = Instant::now() + Duration::from_secs(15);
        while !cond() {
            assert!(Instant::now() < end, "timed out waiting for {what}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Long enough for several rescans to have handed out anything left.
    fn settle_down() {
        std::thread::sleep(Duration::from_millis(1_200));
    }

    #[test]
    fn each_file_converts_once() {
        let r = rig("once");
        let w = r.runner();
        let rule = r.rule();
        w.apply(vec![r.running(&rule)]);
        for i in 0..20 {
            r.png(&format!("p{i:02}.png"));
        }
        wait("20 outputs", || r.results().len() == 20);
        wait("one batch", || r.batches().len() == 1);
        assert_eq!(r.batches()[0].items.len(), 20);
        w.scan("r1");
        settle_down();
        assert_eq!(r.results().len(), 20);
        assert!((0..20).all(|i| r.engine.tries(&format!("p{i:02}.png")) == 1));
        assert_eq!(w.active(), 1);
    }

    #[test]
    fn a_restart_converts_what_arrived_meanwhile_and_nothing_twice() {
        let r = rig("restart");
        let rule = r.rule();
        {
            let w = r.runner();
            w.apply(vec![r.running(&rule)]);
            r.png("a.png");
            wait("a converted", || r.results() == ["a.webp"]);
            w.shutdown();
        }
        r.png("b.png");
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        wait("b converted", || r.results().len() == 2);
        settle_down();
        assert_eq!(r.results(), ["a.webp", "b.webp"]);
        assert_eq!(r.engine.tries("a.png"), 1);
    }

    #[test]
    fn files_already_there_are_left_alone_after_baseline() {
        let r = rig("baseline");
        r.png("old.png");
        let rule = r.rule();
        let w = r.runner();
        let running = r.running(&rule);
        assert_eq!(w.baseline("r1", &running.spec), 1);
        w.apply(vec![running]);
        settle_down();
        assert!(r.results().is_empty());
        r.png("new.png");
        wait("new converted", || r.results() == ["new.webp"]);
    }

    #[test]
    fn without_a_baseline_they_convert() {
        let r = rig("no-baseline");
        r.png("old.png");
        let rule = r.rule();
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        wait("old converted", || r.results() == ["old.webp"]);
    }

    #[test]
    fn a_failed_file_is_not_retried_until_it_changes() {
        let r = rig("failed");
        let rule = r.rule();
        {
            let w = r.runner();
            w.apply(vec![r.running(&rule)]);
            r.png("bad.png");
            wait("bad tried", || r.engine.tries("bad.png") == 1);
            wait("a batch", || r.batches().len() == 1);
            let item = &r.batches()[0].items[0];
            assert!(matches!(
                item.outcome,
                crate::history::ItemOutcome::Failed { .. }
            ));
            let s = w.statuses();
            assert_eq!(
                s[0].last_failed.as_ref().map(|f| f.name.as_str()),
                Some("bad.png")
            );
            w.shutdown();
        }
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        settle_down();
        assert_eq!(r.engine.tries("bad.png"), 1);
        let mut bytes = persimmon_corpus::PNG_1X1.to_vec();
        bytes.extend_from_slice(b"changed");
        r.put("bad.png", &bytes);
        wait("bad tried again", || r.engine.tries("bad.png") == 2);
    }

    /// Moves into a folder of its own instead of the real Trash.
    struct FakeTrash(PathBuf);
    impl Trasher for FakeTrash {
        fn trash(&self, path: &Path) -> std::io::Result<()> {
            std::fs::create_dir_all(&self.0)?;
            std::fs::rename(path, self.0.join(path.file_name().unwrap()))
        }
    }

    #[test]
    fn moved_originals_come_back_on_undo_and_are_not_converted_again() {
        let r = rig("restore");
        let mut rule = r.rule();
        rule.done = Some(r.input().join("done"));
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        let original = r.png("a.png");
        wait("a converted", || r.results() == ["a.webp"]);
        wait("a batch", || r.batches().len() == 1);
        assert!(!original.exists());
        let batch = r.batches()[0].clone();
        assert!(batch.items[0].moved.is_some());
        let mut h = History::open(&r.dir.join("history.jsonl"));
        h.append(batch.clone()).unwrap();
        let report = h.undo_restoring(
            &batch.id,
            &FakeTrash(r.dir.join("trash")),
            &mut |rule, from, stamp| w.mark_restored(rule, from, stamp),
        );
        assert_eq!(
            (report.trashed, report.restored),
            (1, 1),
            "{:?}",
            report.skipped
        );
        assert!(original.exists());
        settle_down();
        assert_eq!(
            r.engine.tries("a.png"),
            1,
            "the restored original converted again"
        );
        assert!(r.results().is_empty());
    }

    #[test]
    fn quitting_mid_file_leaves_no_part_and_converts_it_next_time() {
        let r = rig("quit");
        let rule = r.rule();
        {
            let w = r.runner();
            w.apply(vec![r.running(&rule)]);
            r.png("slow.png");
            wait("slow started", || r.engine.tries("slow.png") == 1);
            w.shutdown();
        }
        let leftovers: Vec<_> = std::fs::read_dir(r.input().join("converted"))
            .map(|d| d.filter_map(|e| e.ok()).map(|e| e.file_name()).collect())
            .unwrap_or_default();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        wait("slow converted", || r.results() == ["slow.webp"]);
    }

    #[test]
    fn a_software_fallback_reaches_history_and_the_file_note() {
        let r = rig("noted");
        let w = r.runner();
        let mut rule = r.rule();
        rule.notify_each = true;
        w.apply(vec![r.running(&rule)]);
        r.png("noted.png");
        wait("a batch", || r.batches().len() == 1);
        assert_eq!(
            r.batches()[0].items[0].note.as_deref(),
            Some("Encoded in software — this Mac’s hardware encoder isn’t available.")
        );
        let posts = r.notes.posts.lock().unwrap().clone();
        assert!(
            posts
                .iter()
                .any(|p| p.1 == "noted.png → noted.webp, encoded in software"),
            "{posts:?}"
        );
    }

    #[test]
    fn scan_now_leaves_the_file_in_progress_alone() {
        let r = rig("scan-busy");
        let w = r.runner();
        w.apply(vec![r.running(&r.rule())]);
        r.png("lag.png");
        wait("lag started", || r.engine.tries("lag.png") == 1);
        w.scan("r1");
        wait("lag converted", || r.results() == ["lag.webp"]);
        settle_down();
        assert_eq!(r.engine.tries("lag.png"), 1, "Scan now restarted it");
        assert_eq!(r.results(), ["lag.webp"]);
    }

    #[test]
    fn a_notify_only_edit_leaves_the_file_in_progress_alone() {
        let r = rig("notify-edit");
        let w = r.runner();
        let mut rule = r.rule();
        w.apply(vec![r.running(&rule)]);
        r.png("lag.png");
        wait("lag started", || r.engine.tries("lag.png") == 1);
        rule.notify_each = true;
        w.apply(vec![r.running(&rule)]);
        wait("lag converted", || r.results() == ["lag.webp"]);
        assert_eq!(r.engine.tries("lag.png"), 1, "the edit restarted it");
        // The edit took effect: the next file is notified on its own.
        r.png("d.png");
        wait("d's note", || {
            r.notes
                .posts
                .lock()
                .unwrap()
                .iter()
                .any(|p| p.1 == "d.png → d.webp")
        });
    }

    #[test]
    fn scan_now_counts_what_it_finds() {
        let r = rig("scan-count");
        let w = r.runner();
        w.apply(vec![r.running(&r.rule())]);
        settle_down();
        r.png("a.png");
        r.png("b.png");
        assert_eq!(w.scan("r1"), Some(2));
        wait("both converted", || r.results().len() == 2);
        assert_eq!(w.scan("r1"), Some(0));
    }

    #[test]
    fn scan_now_counts_a_converting_file_once() {
        let r = rig("scan-converting");
        let w = r.runner();
        w.apply(vec![r.running(&r.rule())]);
        r.png("lag.png");
        wait("lag converting", || {
            matches!(r.last_state(), Some(WatchState::Converting { .. }))
        });
        assert_eq!(w.scan("r1"), Some(0));
        wait("lag converted", || r.results() == ["lag.webp"]);
        settle_down();
        let totals: Vec<usize> = r
            .statuses
            .lock()
            .unwrap()
            .iter()
            .filter_map(|s| match s.state {
                WatchState::Converting { total, .. } => Some(total),
                _ => None,
            })
            .collect();
        assert!(totals.iter().all(|&t| t == 1), "totals {totals:?}");
        assert_eq!(r.engine.tries("lag.png"), 1);
    }

    /// A folder unplugged while a file converts stays missing: the end of
    /// that file doesn't make the rule look like it works again.
    #[test]
    fn a_folder_gone_during_a_conversion_stays_missing() {
        let r = rig("gone-converting");
        let w = r.runner();
        w.apply(vec![r.running(&r.rule())]);
        r.png("lag.png");
        wait("lag converting", || {
            matches!(r.last_state(), Some(WatchState::Converting { .. }))
        });
        std::fs::remove_dir_all(r.input()).unwrap();
        wait("missing", || r.last_state() == Some(WatchState::Missing));
        settle_down();
        assert_eq!(r.engine.tries("lag.png"), 1);
        assert_eq!(r.last_state(), Some(WatchState::Missing));
    }

    #[test]
    fn scan_now_stops_the_old_watcher_first() {
        let r = rig("scan-order");
        let w = r.runner();
        w.apply(vec![r.running(&r.rule())]);
        wait("watching", || r.last_state() == Some(WatchState::Watching));
        for _ in 0..20 {
            w.scan("r1");
        }
        let runs = lock(&w.shared.runs);
        let peak = runs["r1"].shared.peak_watchers.load(Ordering::SeqCst);
        assert_eq!(peak, 1, "two watchers ran at once");
    }

    #[test]
    fn scan_now_on_a_paused_rule_does_nothing() {
        let r = rig("scan-paused");
        let w = r.runner();
        let mut rule = r.rule();
        rule.enabled = false;
        w.apply(vec![r.running(&rule)]);
        assert_eq!(w.scan("r1"), None);
        assert_eq!(w.scan("nope"), None);
    }

    #[test]
    fn scan_now_keeps_last_failed() {
        let r = rig("scan-failed");
        let w = r.runner();
        w.apply(vec![r.running(&r.rule())]);
        r.png("bad.png");
        wait("bad tried", || {
            w.statuses()
                .first()
                .is_some_and(|s| s.last_failed.is_some())
        });
        w.scan("r1");
        settle_down();
        assert_eq!(
            w.statuses()[0]
                .last_failed
                .as_ref()
                .map(|f| f.name.as_str()),
            Some("bad.png")
        );
        assert_eq!(r.engine.tries("bad.png"), 1);
    }

    #[test]
    fn a_raw_start_error_is_wrapped() {
        let WatchState::Unreadable { error } = start_state(
            &Error::new(ErrorCode::Internal, "too many open files"),
            Path::new("/x/in"),
        ) else {
            panic!("not unreadable")
        };
        assert_eq!(
            error.reason,
            "Couldn\u{2019}t watch this folder: too many open files"
        );
    }

    fn unix_now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    #[test]
    fn last_failed_has_a_time_and_clears_when_the_file_converts() {
        let r = rig("failed-clears");
        let w = r.runner();
        w.apply(vec![r.running(&r.rule())]);
        r.png("flaky.png");
        wait("flaky failed", || {
            w.statuses()
                .first()
                .is_some_and(|s| s.last_failed.is_some())
        });
        let at = w.statuses()[0].last_failed.as_ref().unwrap().at;
        assert!(at.abs_diff(unix_now()) <= 5, "at {at}");
        let mut bytes = persimmon_corpus::PNG_1X1.to_vec();
        bytes.extend_from_slice(b"fixed");
        r.put("flaky.png", &bytes);
        wait("flaky converted", || r.results() == ["flaky.webp"]);
        wait("the failure cleared", || {
            w.statuses()[0].last_failed.is_none()
        });
    }

    #[test]
    fn last_failed_clears_when_its_file_is_gone() {
        let r = rig("failed-gone");
        let w = r.runner();
        w.apply(vec![r.running(&r.rule())]);
        let bad = r.png("bad.png");
        wait("bad failed", || {
            w.statuses()
                .first()
                .is_some_and(|s| s.last_failed.is_some())
        });
        std::fs::remove_file(bad).unwrap();
        w.scan("r1");
        wait("the failure cleared", || {
            w.statuses()[0].last_failed.is_none()
        });
    }

    #[test]
    fn an_unexpected_start_error_offers_a_rule_fix() {
        let folder = Path::new("/x/in");
        let WatchState::Unreadable { error } = start_state(
            &Error::new(ErrorCode::Internal, "too many open files"),
            folder,
        ) else {
            panic!("not unreadable")
        };
        assert!(
            error.reason.contains("too many open files"),
            "{}",
            error.reason
        );
        assert_eq!(error.fix.as_deref(), Some(RULE_FIX));
        assert_eq!(
            start_state(&Error::new(ErrorCode::InputNotFound, "gone"), folder),
            WatchState::Missing
        );
        let WatchState::Unreadable { error } =
            start_state(&Error::new(ErrorCode::UnsupportedInput, "no"), folder)
        else {
            panic!("not unreadable")
        };
        assert_eq!(error.reason, CANT_READ);
        assert_eq!(error.fix.as_deref(), Some(ALLOW));
    }

    #[test]
    fn a_burst_ends_with_one_summary() {
        let r = rig("summary");
        let mut rule = r.rule();
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        for n in ["a", "b", "c"] {
            r.png(&format!("{n}.png"));
        }
        wait("a batch", || r.batches().len() == 1);
        let posts = r.notes.posts.lock().unwrap().clone();
        assert_eq!(posts.len(), 1, "{posts:?}");
        assert!(posts[0].2);
        assert_eq!(posts[0].0, r.batches()[0].id);
        assert_eq!(posts[0].1, "All 3 converted");
        rule.notify_each = true;
        w.apply(vec![r.running(&rule)]);
        r.png("d.png");
        wait("a second batch", || r.batches().len() == 2);
        let posts = r.notes.posts.lock().unwrap().clone();
        assert_eq!(posts.len(), 3, "{posts:?}");
        assert_eq!(posts[1].1, "d.png → d.webp");
        assert!(!posts[1].2 && posts[2].2);
    }

    #[test]
    fn notifications_off_loses_nothing() {
        let r = rig_with(
            "notes-off",
            Notes {
                off: true,
                ..Notes::default()
            },
        );
        let mut rule = r.rule();
        rule.notify_each = true;
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        r.png("a.png");
        wait("a batch", || r.batches().len() == 1);
        assert!(r.notes.posts.lock().unwrap().is_empty());
    }

    #[test]
    fn a_damaged_record_leaves_files_alone() {
        let r = rig("damaged");
        r.png("old.png");
        let path = crate::watch::record::record_path(&r.dir.join("data"), "r1");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"{ damaged").unwrap();
        let rule = r.rule();
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        wait("the note", || {
            w.statuses().first().is_some_and(|s| s.note.is_some())
        });
        settle_down();
        assert!(r.results().is_empty());
        r.png("new.png");
        wait("new converted", || r.results() == ["new.webp"]);
    }

    #[test]
    fn a_folder_missing_at_launch_is_waited_for() {
        let r = rig("missing");
        std::fs::remove_dir_all(r.input()).unwrap();
        let rule = r.rule();
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        wait("missing", || r.last_state() == Some(WatchState::Missing));
        assert_eq!(w.active(), 1);
        std::fs::create_dir_all(r.input()).unwrap();
        r.png("a.png");
        wait("a converted", || r.results() == ["a.webp"]);
        // The output appears before the worker reports the queue empty.
        wait("watching", || r.last_state() == Some(WatchState::Watching));
    }

    #[test]
    fn an_unreadable_folder_says_so_and_recovers() {
        use std::os::unix::fs::PermissionsExt;
        let r = rig("unreadable");
        let set = |mode| {
            std::fs::set_permissions(r.input(), std::fs::Permissions::from_mode(mode)).unwrap()
        };
        set(0o000);
        if std::fs::read_dir(r.input()).is_ok() {
            set(0o755);
            return; // root reads anything
        }
        let rule = r.rule();
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        wait("unreadable", || {
            matches!(r.last_state(), Some(WatchState::Unreadable { .. }))
        });
        let Some(WatchState::Unreadable { error }) = r.last_state() else {
            unreachable!()
        };
        set(0o755);
        assert_eq!(error.reason, "Persimmon can’t read this folder");
        assert_eq!(
            error.fix.as_deref(),
            Some("Allow Persimmon in System Settings → Privacy & Security → Files and Folders")
        );
        r.png("a.png");
        wait("a converted", || r.results() == ["a.webp"]);
    }

    #[test]
    fn changing_a_rule_closes_its_burst_and_converts_nothing_twice() {
        let r = rig("change");
        let mut rule = r.rule();
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        r.png("a.png");
        wait("a converted", || r.results() == ["a.webp"]);
        rule.target = FormatId::Jpeg;
        rule.patterns = "*.png".into();
        w.apply(vec![r.running(&rule)]);
        assert_eq!(r.batches().len(), 1, "the open burst closed at once");
        r.png("b.png");
        wait("b converted", || r.results() == ["a.webp", "b.jpg"]);
        settle_down();
        assert_eq!(r.engine.tries("a.png"), 1);
    }

    #[test]
    fn a_deleted_results_folder_is_made_again() {
        let r = rig("results-gone");
        let rule = r.rule();
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        r.png("a.png");
        wait("a converted", || r.results() == ["a.webp"]);
        std::fs::remove_dir_all(r.input().join("converted")).unwrap();
        r.png("b.png");
        wait("b converted", || r.results() == ["b.webp"]);
    }

    #[test]
    fn a_paused_rule_says_so_and_converts_nothing() {
        let r = rig("paused");
        let mut rule = r.rule();
        rule.enabled = false;
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        assert_eq!(w.statuses()[0].state, WatchState::Paused);
        assert_eq!(w.active(), 0);
        r.png("a.png");
        settle_down();
        assert!(r.results().is_empty());
        w.apply(vec![]);
        assert!(w.statuses().is_empty());
    }

    /// A run's last word after its rule was removed (a file finishing as
    /// it stops) must not bring the rule's status back (spec D9).
    #[test]
    fn a_removed_rules_status_never_comes_back() {
        let r = rig("removed-status");
        let w = r.runner();
        w.apply(vec![r.running(&r.rule())]);
        let rs = Arc::clone(&lock(&w.shared.runs)["r1"].shared);
        w.apply(vec![]);
        let told = r.statuses.lock().unwrap().len();
        w.shared.update(&rs, |_| {});
        assert!(w.statuses().is_empty());
        assert_eq!(r.statuses.lock().unwrap().len(), told);
    }

    /// Undoing a removed rule's batch puts its originals back, but must
    /// not re-create the record that removing the rule deleted (spec D9).
    #[test]
    fn restoring_into_a_removed_rule_leaves_no_record() {
        let r = rig("removed-record");
        let w = r.runner();
        w.apply(vec![r.running(&r.rule())]);
        let a = r.png("a.png");
        wait("a converted", || r.results() == ["a.webp"]);
        w.apply(vec![]);
        let path = crate::watch::record::record_path(&r.dir.join("data"), "r1");
        crate::watch::record::Record::forget(&path);
        let stamp = crate::watch::record::FileStamp::of(&std::fs::metadata(&a).unwrap()).unwrap();
        w.mark_restored("r1", &a, stamp);
        assert!(!path.exists(), "a removed rule's record came back");
    }

    /// History takes its own lock in `on_batch`, and an undo holds it while
    /// telling the runner about a restored original: stopping a rule must
    /// hand its batch on with no runner lock held, or the two deadlock.
    #[test]
    fn a_stopped_rules_batch_is_handed_on_with_no_lock_held() {
        let r = rig("no-deadlock");
        let history = Arc::new(Mutex::new(()));
        let w = {
            let history = Arc::clone(&history);
            Arc::new(r.runner_with(Box::new(move |_| drop(history.lock().unwrap()))))
        };
        let rule = r.rule();
        w.apply(vec![r.running(&rule)]);
        let a = r.png("a.png");
        wait("a converted", || r.results() == ["a.webp"]);
        let held = history.lock().unwrap();
        let stopper = {
            let w = Arc::clone(&w);
            std::thread::spawn(move || w.apply(vec![]))
        };
        std::thread::sleep(Duration::from_millis(300));
        let (tx, rx) = std::sync::mpsc::channel();
        {
            let w = Arc::clone(&w);
            let stamp =
                crate::watch::record::FileStamp::of(&std::fs::metadata(&a).unwrap()).unwrap();
            std::thread::spawn(move || {
                w.mark_restored("r1", &a, stamp);
                let _ = tx.send(());
            });
        }
        let done = rx.recv_timeout(Duration::from_secs(5));
        drop(held);
        stopper.join().unwrap();
        assert!(
            done.is_ok(),
            "mark_restored waited on a runner lock held while delivering"
        );
    }

    /// A rule started while its folder is away (a drive unplugged) keeps
    /// what it had converted: nothing converts again when it's back.
    #[test]
    fn a_restart_while_the_folder_is_away_converts_nothing_twice() {
        let r = rig("away");
        let rule = r.rule();
        {
            let w = r.runner();
            w.apply(vec![r.running(&rule)]);
            r.png("a.png");
            wait("a converted", || r.results() == ["a.webp"]);
            w.shutdown();
        }
        let away = r.dir.join("away");
        std::fs::rename(r.input(), &away).unwrap();
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        wait("missing", || r.last_state() == Some(WatchState::Missing));
        std::thread::sleep(Duration::from_millis(400));
        std::fs::rename(&away, r.input()).unwrap();
        wait("watching", || r.last_state() == Some(WatchState::Watching));
        settle_down();
        assert_eq!(r.engine.tries("a.png"), 1, "a.png converted again");
        assert_eq!(r.results(), ["a.webp"]);
    }

    /// The same when the folder can't be read at start (D10: access reset
    /// after an update), until it's allowed again.
    #[test]
    fn a_restart_while_the_folder_is_unreadable_converts_nothing_twice() {
        use std::os::unix::fs::PermissionsExt;
        let r = rig("unreadable-restart");
        let set = |mode| {
            std::fs::set_permissions(r.input(), std::fs::Permissions::from_mode(mode)).unwrap()
        };
        let rule = r.rule();
        {
            let w = r.runner();
            w.apply(vec![r.running(&rule)]);
            r.png("a.png");
            wait("a converted", || r.results() == ["a.webp"]);
            w.shutdown();
        }
        set(0o000);
        if std::fs::read_dir(r.input()).is_ok() {
            set(0o755);
            return; // root reads anything
        }
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        wait("unreadable", || {
            matches!(r.last_state(), Some(WatchState::Unreadable { .. }))
        });
        std::thread::sleep(Duration::from_millis(400));
        set(0o755);
        wait("watching", || r.last_state() == Some(WatchState::Watching));
        settle_down();
        assert_eq!(r.engine.tries("a.png"), 1, "a.png converted again");
    }

    /// A damaged record found while the folder is away still leaves the
    /// files there alone once it's back.
    #[test]
    fn a_damaged_record_while_the_folder_is_away_leaves_files_alone() {
        let r = rig("damaged-away");
        r.png("old.png");
        let away = r.dir.join("away");
        std::fs::rename(r.input(), &away).unwrap();
        let path = crate::watch::record::record_path(&r.dir.join("data"), "r1");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"{ damaged").unwrap();
        let rule = r.rule();
        let w = r.runner();
        w.apply(vec![r.running(&rule)]);
        wait("missing", || r.last_state() == Some(WatchState::Missing));
        std::fs::rename(&away, r.input()).unwrap();
        wait("watching", || r.last_state() == Some(WatchState::Watching));
        settle_down();
        assert_eq!(r.engine.tries("old.png"), 0, "old.png converted");
    }

    /// Editing a rule (here: matching JPEGs too) leaves the files it now
    /// matches alone, as a new rule does; files that arrive after convert.
    #[test]
    fn an_edited_rule_leaves_the_files_it_newly_matches_alone() {
        let r = rig("edit-scope");
        let mut rule = r.rule();
        rule.patterns = "*.png".into();
        r.put("x.jpg", &persimmon_corpus::PNG_1X1);
        let w = r.runner();
        let old = r.running(&rule);
        w.apply(vec![old.clone()]);
        rule.patterns = "*.png,*.jpg".into();
        let new = r.running(&rule);
        w.baseline_files(
            "r1",
            &crate::watch::rule::newly_matched(&old.spec, &new.spec),
        );
        w.apply(vec![new]);
        settle_down();
        assert_eq!(r.engine.tries("x.jpg"), 0, "x.jpg converted after the edit");
        r.put("y.jpg", &persimmon_corpus::PNG_1X1);
        wait("y converted", || r.results() == ["y.webp"]);
    }
}
