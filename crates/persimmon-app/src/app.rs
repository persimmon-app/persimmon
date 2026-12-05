// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Persimmon contributors

//! The windows' side of the app: commands, the `row` and `settings`
//! events, the menu bar, the ways in (window, drop window, Dock and Open
//! With), and quitting with a conversion running.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use persimmon_core::backend::Backends;
use persimmon_core::format::FormatId;
use persimmon_core::registry::Registry;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;

mod native;
mod watching;
mod wheel;

use crate::history::{Batch, Filter, History, Item, Source, SystemTrash, UndoReport, undoable};
use crate::notice::Notice;
use crate::presets::{Preset, Presets, command, kinds, presets_dir};
use crate::queue::{AddNote, Queue, QueueMode, Recipe, RowId, RowView, SetTarget, kinds_phrase};
use crate::runner::Runner;
use crate::settings::{
    OutputMode, Settings, SettingsView, load, output_policy, save, settings_path, view,
};
use crate::watch::rule::{Rules, rules_path};
use crate::watch::runner::WatchRunner;

/// The app's state, shared by every command.
pub struct AppState {
    queue: Arc<Mutex<Queue>>,
    runner: Runner,
    settings: Mutex<Settings>,
    settings_file: PathBuf,
    presets: Mutex<Presets>,
    history: Mutex<History>,
    rules: Mutex<Rules>,
    watch: WatchRunner,
    /// Promised files on their way, by item, to their rows.
    receiving: Mutex<std::collections::HashMap<u64, RowId>>,
    /// `~/Library/Application Support/Persimmon`.
    data: PathBuf,
    /// The wheel between showing and a drop or a click.
    wheel: Mutex<wheel::WheelState>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

impl AppState {
    fn queue(&self) -> MutexGuard<'_, Queue> {
        lock(&self.queue)
    }

    /// How new files become rows: the active preset, else the mode. Locks
    /// are taken settings, then presets, and released before the queue's.
    fn recipe(&self) -> Recipe {
        let (mode, preset) = {
            let s = lock(&self.settings);
            (s.mode, s.preset.clone())
        };
        preset
            .and_then(|id| lock(&self.presets).get(&id).cloned())
            .map(Recipe::Preset)
            .unwrap_or(Recipe::Mode(mode))
    }
}

/// The settings as the windows see them, with start at login read from
/// macOS.
/// No settings file before this launch (set once, at startup).
static NEW_INSTALL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn settings_view(settings: &Settings) -> SettingsView {
    let mut v = view(settings);
    v.start_at_login = persimmon_mac::login::enabled();
    v.new_install = NEW_INSTALL.load(std::sync::atomic::Ordering::Relaxed);
    v
}

/// The Dock's badge for `running` rows: none at zero (UI-40).
pub fn badge(running: usize) -> Option<i64> {
    (running > 0).then_some(running as i64)
}

/// Show how many rows are converting on the Dock icon, when that changed.
/// Only the queue's rows: watch rules have their own summaries.
fn update_badge(app: &AppHandle) {
    static SHOWN: Mutex<usize> = Mutex::new(0);
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    update_badge_with(
        &SHOWN,
        || state.queue().running(),
        |count| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_badge_count(count);
            }
        },
    );
}

/// Read the running count and show it, both under `gate` (the count last
/// shown), so a slower reader never shows an older count last.
fn update_badge_with(
    gate: &Mutex<usize>,
    read: impl FnOnce() -> usize,
    set: impl FnOnce(Option<i64>),
) {
    let mut shown = lock(gate);
    let running = read();
    if *shown == running {
        return;
    }
    *shown = running;
    set(badge(running));
}

fn emit_rows(app: &AppHandle, rows: &[RowView]) {
    for row in rows {
        let _ = app.emit("row", row);
    }
}

/// Change the settings, save them, apply output changes to the queue, and
/// tell every window.
/// Apply `f` to `settings` and save them to `file`: whether anything
/// changed.
fn update_settings(settings: &mut Settings, file: &Path, f: impl FnOnce(&mut Settings)) -> bool {
    let before = settings.clone();
    f(settings);
    let changed = *settings != before;
    if changed {
        let _ = save(file, settings);
    }
    changed
}

fn change_settings(
    app: &AppHandle,
    state: &AppState,
    f: impl FnOnce(&mut Settings),
) -> SettingsView {
    let (new, output_changed) = {
        let mut settings = lock(&state.settings);
        let before = (settings.output.clone(), settings.fallback.clone());
        update_settings(&mut settings, &state.settings_file, f);
        let changed = before != (settings.output.clone(), settings.fallback.clone());
        (settings.clone(), changed)
    };
    if output_changed {
        let rows = state.queue().set_policy(output_policy(&new));
        emit_rows(app, &rows);
    }
    crate::menu::follow_settings(app, new.wheel);
    let shown = settings_view(&new);
    let _ = app.emit("settings", &shown);
    shown
}

/// Files opened before the app finished starting (a cold launch from the
/// Dock or Open With delivers them first): queued once startup is done.
#[derive(Default)]
struct Pending(Mutex<Vec<PathBuf>>);

/// File URLs from the Dock or Open With, as paths; anything else is
/// dropped.
pub fn paths_from_urls(urls: &[tauri::Url]) -> Vec<PathBuf> {
    urls.iter()
        .filter(|u| u.scheme() == "file")
        .filter_map(|u| u.to_file_path().ok())
        .collect()
}

/// Add files and start them at once: what a drop on the drop window does.
pub fn add_and_start(
    queue: &Mutex<Queue>,
    runner: &Runner,
    paths: &[PathBuf],
    recipe: &Recipe,
) -> Vec<RowView> {
    let rows = lock(queue).add_with(paths, recipe);
    runner.start_from(Source::Drop);
    rows
}

/// Reveal opens only an output history recorded, or an original a watch
/// rule moved to its done folder and didn't put back — never a path the
/// window makes up.
pub fn reveal_allowed(history: &History, path: &Path) -> bool {
    history.batches().iter().any(|b| {
        b.items.iter().any(|i| {
            i.output.as_deref() == Some(path)
                || (!i.restored && i.moved.as_ref().is_some_and(|m| m.to == path))
        })
    })
}

#[tauri::command]
fn engine_version() -> String {
    persimmon_core::VERSION.to_string()
}

/// Async, so it runs off the main thread: a dropped folder can hold
/// thousands of files, and the window must not stall while they're added.
#[tauri::command]
async fn add_paths(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<PathBuf>,
) -> Result<Vec<RowView>, String> {
    let recipe = state.recipe();
    let (rows, note) = {
        let mut queue = state.queue();
        (queue.add_with(&paths, &recipe), queue.take_note())
    };
    emit_rows(&app, &rows);
    emit_note(&app, note);
    Ok(rows)
}

/// Async for the same reason as [`add_paths`].
#[tauri::command]
async fn drop_paths(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<PathBuf>,
) -> Result<Vec<RowView>, String> {
    let recipe = state.recipe();
    let rows = add_and_start(&state.queue, &state.runner, &paths, &recipe);
    let note = state.queue().take_note();
    emit_rows(&app, &rows);
    emit_note(&app, note);
    Ok(rows)
}

/// The macOS open panel, from Rust; runs off the main thread.
#[tauri::command]
async fn pick_files(app: AppHandle, state: State<'_, AppState>) -> Result<Vec<RowView>, String> {
    let picked = app
        .dialog()
        .file()
        .blocking_pick_files()
        .unwrap_or_default();
    let paths: Vec<PathBuf> = picked
        .into_iter()
        .filter_map(|f| f.into_path().ok())
        .collect();
    let recipe = state.recipe();
    let (rows, note) = {
        let mut queue = state.queue();
        (queue.add_with(&paths, &recipe), queue.take_note())
    };
    emit_rows(&app, &rows);
    emit_note(&app, note);
    Ok(rows)
}

#[tauri::command]
fn set_target(
    app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<RowId>,
    to: FormatId,
) -> SetTarget {
    let result = state.queue().set_target(&ids, to);
    emit_rows(&app, &result.changed);
    result
}

/// Set the quality of the Compress rows among `ids` (spec D3).
#[tauri::command]
fn set_quality(
    app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<RowId>,
    quality: persimmon_core::job::Quality,
) -> Vec<RowView> {
    let changed = state.queue().set_quality(&ids, quality);
    emit_rows(&app, &changed);
    changed
}

#[tauri::command]
fn targets(state: State<'_, AppState>, ids: Vec<RowId>) -> Vec<FormatId> {
    state.queue().targets(&ids)
}

#[tauri::command]
fn remove_rows(state: State<'_, AppState>, ids: Vec<RowId>) -> Vec<RowId> {
    let (removed, staged) = {
        let mut queue = state.queue();
        (queue.remove(&ids), queue.take_staged_removed())
    };
    // Files that came from Photos go with their rows.
    for folder in staged {
        let _ = std::fs::remove_dir_all(folder);
    }
    removed
}

#[tauri::command]
fn reorder_input(
    app: AppHandle,
    state: State<'_, AppState>,
    id: RowId,
    from: usize,
    to: usize,
) -> Option<RowView> {
    let row = state.queue().reorder(id, from, to);
    emit_rows(&app, row.as_slice());
    row
}

/// `None` when the Combine row is gone with its last input.
#[tauri::command]
fn remove_input(
    app: AppHandle,
    state: State<'_, AppState>,
    id: RowId,
    index: usize,
) -> Option<RowView> {
    let row = state.queue().remove_input(id, index);
    emit_rows(&app, row.as_slice());
    row
}

#[tauri::command]
fn queue_rows(state: State<'_, AppState>) -> Vec<RowView> {
    state.queue().rows()
}

#[tauri::command]
fn start(app: AppHandle, state: State<'_, AppState>) {
    // Files still coming from Photos run when they arrive; their rows say so.
    let armed = state.queue().start_requested();
    emit_rows(&app, &armed);
    state.runner.start();
}

#[tauri::command]
fn cancel_row(app: AppHandle, state: State<'_, AppState>, id: RowId) -> bool {
    let waiting = state.queue().cancel_receiving(id);
    if let Some(view) = waiting {
        emit_rows(&app, &[view]);
        return true;
    }
    state.runner.cancel(id)
}

/// The window's state, for the menu's enabled items and checks (UI-07).
#[tauri::command]
fn set_menu_state(app: AppHandle, state: crate::menu::MenuState) {
    crate::menu::apply(&app, &state);
}

/// Remove the finished rows among `ids` (UI-21); the ids that went.
#[tauri::command]
fn clear_finished(state: State<'_, AppState>, ids: Vec<RowId>) -> Vec<RowId> {
    let (removed, staged) = {
        let mut queue = state.queue();
        (queue.clear_finished(&ids), queue.take_staged_removed())
    };
    for folder in staged {
        let _ = std::fs::remove_dir_all(folder);
    }
    removed
}

/// Cancel everything running or still coming (UI-21); how many.
#[tauri::command]
fn cancel_all(state: State<'_, AppState>) -> usize {
    state.runner.cancel_all()
}

#[tauri::command]
fn retry_row(state: State<'_, AppState>, id: RowId) -> Option<RowView> {
    state.runner.retry(id)
}

#[tauri::command]
/// Reveal a done row's output; a message when it was moved or deleted.
fn reveal_row(state: State<'_, AppState>, id: RowId) -> Option<String> {
    let output = state.queue().get(id).and_then(|v| match v.state {
        crate::queue::RowState::Done { output, .. } => Some(output),
        _ => None,
    })?;
    reveal_message(&output).or_else(|| {
        crate::reveal::reveal(&output);
        None
    })
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> SettingsView {
    settings_view(&lock(&state.settings))
}

#[tauri::command]
fn set_mode(app: AppHandle, state: State<'_, AppState>, mode: QueueMode) -> SettingsView {
    // Picking a mode leaves the active preset.
    change_settings(&app, &state, |s| {
        s.mode = mode;
        s.preset = None;
    })
}

#[tauri::command]
fn set_output_beside(app: AppHandle, state: State<'_, AppState>) -> SettingsView {
    change_settings(&app, &state, |s| s.output = OutputMode::Beside)
}

fn pick_folder(app: &AppHandle) -> Option<PathBuf> {
    app.dialog()
        .file()
        .blocking_pick_folder()
        .and_then(|f| f.into_path().ok())
}

/// Always save into a folder the user picks; cancelled leaves it as is.
#[tauri::command]
async fn choose_output_folder(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SettingsView, String> {
    Ok(match pick_folder(&app) {
        Some(folder) => change_settings(&app, &state, |s| s.output = OutputMode::Folder { folder }),
        None => settings_view(&lock(&state.settings)),
    })
}

#[tauri::command]
async fn choose_fallback_folder(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SettingsView, String> {
    Ok(match pick_folder(&app) {
        Some(folder) => change_settings(&app, &state, |s| s.fallback = folder),
        None => settings_view(&lock(&state.settings)),
    })
}

/// Show or hide the drop window, remember it, and tick its menu item.
fn set_drop_window(app: &AppHandle, show: bool) {
    // The drop window's contents live in a floating panel (spec D5); the
    // window itself is shown only if the panel couldn't be made.
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if persimmon_mac::panel::set_panel_visible("drop", show) != Ok(true)
            && let Some(window) = handle.get_webview_window("drop")
        {
            let _ = if show { window.show() } else { window.hide() };
        }
    });
    if let Some(menu) = app.menu()
        && let Some(item) = crate::menu::find(&menu, "drop-window")
        && let Some(check) = item.as_check_menuitem()
    {
        let _ = check.set_checked(show);
    }
}

#[tauri::command]
fn toggle_drop_window(app: AppHandle, state: State<'_, AppState>) -> bool {
    let show = !lock(&state.settings).drop_window;
    change_settings(&app, &state, |s| s.drop_window = show);
    set_drop_window(&app, show);
    show
}

#[tauri::command]
fn open_settings(app: AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Quit after the window confirmed it: cancel the running row first, off
/// the main thread so the window doesn't freeze while it stops.
#[tauri::command]
async fn quit_now(app: AppHandle) -> Result<(), String> {
    let handle = app.clone();
    std::thread::spawn(move || {
        let state = handle.state::<AppState>();
        state.watch.shutdown();
        state.runner.shutdown();
        handle.exit(0);
    });
    Ok(())
}

/// A preset as the windows show it: with its command line, the kinds it
/// takes, and its ⌘ number.
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct PresetView {
    #[serde(flatten)]
    preset: Preset,
    command: String,
    kinds: String,
    shortcut: Option<u8>,
}

fn preset_views(presets: &Presets) -> Vec<PresetView> {
    let reg = Registry::builtin();
    presets
        .all()
        .iter()
        .enumerate()
        .map(|(i, p)| PresetView {
            preset: p.clone(),
            command: command(p),
            kinds: kinds_phrase(&kinds(p, &reg)),
            shortcut: (i < 9).then(|| u8::try_from(i + 1).unwrap_or(0)),
        })
        .collect()
}

#[tauri::command]
fn presets(state: State<'_, AppState>) -> Vec<PresetView> {
    preset_views(&lock(&state.presets))
}

/// Make a preset (or none) active for new files.
#[tauri::command]
fn use_preset(app: AppHandle, state: State<'_, AppState>, id: Option<String>) -> SettingsView {
    let mode = id
        .as_deref()
        .and_then(|id| lock(&state.presets).get(id).map(|p| p.mode));
    change_settings(&app, &state, |s| {
        if let Some(mode) = mode {
            s.mode = mode;
        }
        s.preset = id.filter(|_| mode.is_some());
    })
}

#[tauri::command]
fn apply_preset(
    app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<RowId>,
    id: String,
) -> Vec<RowView> {
    let Some(preset) = lock(&state.presets).get(&id).cloned() else {
        return Vec::new();
    };
    let rows = state.queue().apply_preset(&ids, &preset);
    emit_rows(&app, &rows);
    rows
}

#[tauri::command]
fn save_preset(
    app: AppHandle,
    state: State<'_, AppState>,
    preset: Preset,
) -> Result<Vec<PresetView>, String> {
    let (views, id) = {
        let mut presets = lock(&state.presets);
        let saved = presets.save(preset)?;
        (preset_views(&presets), saved.id)
    };
    // Rules using it take its new options.
    if watching::used_by(&state, &id).is_some() {
        watching::apply(&state);
    }
    crate::menu::set_presets(&app, lock(&state.presets).all());
    let _ = app.emit("presets", &views);
    Ok(views)
}

#[tauri::command]
fn delete_preset(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<PresetView>, String> {
    let used = watching::used_by(&state, &id);
    let views = {
        let mut presets = lock(&state.presets);
        presets.delete_unused(&id, &|_| used.clone())?;
        preset_views(&presets)
    };
    if lock(&state.settings).preset.as_deref() == Some(id.as_str()) {
        change_settings(&app, &state, |s| s.preset = None);
    }
    crate::menu::set_presets(&app, lock(&state.presets).all());
    let _ = app.emit("presets", &views);
    Ok(views)
}

/// One item as History shows it (UI-47, UI-48).
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemView {
    #[serde(flatten)]
    item: Item,
    /// The folder a watch rule moved the original to, as shown:
    /// `~/Inbox/done`.
    moved_label: Option<String>,
    /// The input came from Photos or another app through the staging
    /// folder, which is emptied at each launch: it can't be retried here.
    received: bool,
}

/// A batch as the windows show it: with whether it can still be undone.
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchView {
    id: String,
    started: u64,
    finished: u64,
    source: Source,
    preset: Option<String>,
    mode: QueueMode,
    items: Vec<ItemView>,
    undone: bool,
    rule: Option<String>,
    folder: Option<PathBuf>,
    undoable: bool,
    /// A watch batch's folder as shown: `~/Inbox`.
    folder_label: Option<String>,
}

fn batch_view(b: &Batch) -> BatchView {
    batch_view_in(b, native::staging())
}

/// `b` as shown, with `staging` the folder promised files arrive in.
fn batch_view_in(b: &Batch, staging: Option<&Path>) -> BatchView {
    let undoable = undoable(b);
    // Every field, so a new one in `Batch` can't be left out of the view.
    let Batch {
        id,
        started,
        finished,
        source,
        preset,
        mode,
        items,
        undone,
        rule,
        folder,
    } = b.clone();
    let items = items
        .into_iter()
        .map(|item| ItemView {
            moved_label: item
                .moved
                .as_ref()
                .and_then(|m| m.to.parent())
                .map(crate::queue::tilde),
            received: staging
                .is_some_and(|s| item.inputs.first().is_some_and(|p| p.starts_with(s))),
            item,
        })
        .collect();
    BatchView {
        folder_label: folder.as_deref().map(crate::queue::tilde),
        id,
        started,
        finished,
        source,
        preset,
        mode,
        items,
        undone,
        rule,
        folder,
        undoable,
    }
}

#[tauri::command]
fn history(state: State<'_, AppState>, text: String, filter: Filter) -> Vec<BatchView> {
    lock(&state.history)
        .search(&text, filter)
        .into_iter()
        .map(batch_view)
        .collect()
}

#[tauri::command]
fn undo_batch(app: AppHandle, state: State<'_, AppState>, id: String) -> UndoReport {
    let (report, batch) = {
        let mut h = lock(&state.history);
        // A moved original goes into its rule's record before it comes
        // back, so the rule doesn't take it for a new file.
        let report = h.undo_restoring(&id, &SystemTrash, &mut |rule, from, stamp| {
            state.watch.mark_restored(rule, from, stamp)
        });
        (report, h.get(&id).cloned())
    };
    if let Some(b) = batch {
        let _ = app.emit("history", batch_view(&b));
    }
    report
}

/// Undo the newest batch, if it can still be undone.
#[tauri::command]
fn undo_last(app: AppHandle, state: State<'_, AppState>) -> Option<UndoReport> {
    let id = lock(&state.history).newest_undoable()?.id.clone();
    Some(undo_batch(app, state, id))
}

/// Retry from History (spec D1): a failed or cancelled item goes back in
/// the queue with its batch's preset (or mode) and its own target. Nothing
/// for an item that isn't failed or cancelled, or isn't there.
pub fn retry_rows(
    queue: &mut crate::queue::Queue,
    batch: &crate::history::Batch,
    index: usize,
    presets: &crate::presets::Presets,
) -> Vec<RowView> {
    use crate::history::ItemOutcome;
    let Some(item) = batch.items.get(index) else {
        return Vec::new();
    };
    if !matches!(
        item.outcome,
        ItemOutcome::Failed { .. } | ItemOutcome::Cancelled
    ) {
        return Vec::new();
    }
    let recipe = crate::history::retry_recipe(batch, item, presets);
    let rows = if recipe.mode() == QueueMode::Combine {
        queue.add_combine_row(&item.inputs, &recipe)
    } else {
        queue.add_with(&item.inputs, &recipe)
    };
    match (rows.first(), item.to) {
        (Some(row), Some(to)) if row.to != Some(to) => {
            let changed = queue.set_target(&[row.id], to).changed;
            if changed.is_empty() { rows } else { changed }
        }
        _ => rows,
    }
}

#[tauri::command]
fn retry_item(
    app: AppHandle,
    state: State<'_, AppState>,
    batch: String,
    index: usize,
) -> Vec<RowView> {
    // One lock at a time: history, then presets, then the queue.
    let Some(batch) = lock(&state.history).get(&batch).cloned() else {
        return Vec::new();
    };
    let presets = lock(&state.presets).clone();
    let (rows, already) = {
        let mut queue = state.queue();
        let inputs = batch
            .items
            .get(index)
            .map(|i| i.inputs.clone())
            .unwrap_or_default();
        let already = queue.already_queued(&inputs);
        (retry_rows(&mut queue, &batch, index, &presets), already)
    };
    if !rows.is_empty() {
        state.runner.start_from(Source::Window);
    }
    emit_rows(&app, &rows);
    note_already(&app, already);
    rows
}

/// Forget every batch; the files stay.
#[tauri::command]
fn clear_history(app: AppHandle, state: State<'_, AppState>) -> bool {
    let ok = lock(&state.history).clear().is_ok();
    let _ = app.emit("history-cleared", ());
    ok
}

#[tauri::command]
fn reveal_path(state: State<'_, AppState>, path: PathBuf) -> Option<String> {
    if !reveal_allowed(&lock(&state.history), &path) {
        return None;
    }
    reveal_message(&path).or_else(|| {
        crate::reveal::reveal(&path);
        None
    })
}

/// What the Engines pane shows.
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct EnginesView {
    ffmpeg: Option<persimmon_core::backend::FfmpegInfo>,
    ffmpeg_error: Option<crate::wording::Shown>,
    images: bool,
    rar: bool,
    version: String,
    /// The codecs the FFmpeg's hardware encoders make: "H.264", "HEVC".
    hardware: Vec<String>,
}

/// The FFmpeg the packaged app carries: `ffmpeg`, with `ffprobe` beside
/// it, in the folder of the running binary (`Contents/MacOS`). Found the
/// same way when the app runs from the mounted DMG or a translocated copy.
pub fn bundled_ffmpeg(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    let ffmpeg = dir.join("ffmpeg");
    (ffmpeg.is_file() && dir.join("ffprobe").is_file()).then_some(ffmpeg)
}

/// The engine's backends: the app's own FFmpeg when it carries one (a
/// user's FFmpeg is never needed), else the lookup on PATH, as development
/// builds have no bundled copy.
pub fn app_backends(exe: Option<&Path>) -> Backends {
    // Through a symlink, the bundle is where the link points.
    let exe = exe.map(|e| std::fs::canonicalize(e).unwrap_or_else(|_| e.to_path_buf()));
    match exe.as_deref().and_then(bundled_ffmpeg) {
        Some(ffmpeg) => Backends::new().with_ffmpeg(ffmpeg),
        None => Backends::new(),
    }
}

/// What the window says when an output to reveal isn't there any more;
/// None when it is.
pub fn reveal_message(path: &Path) -> Option<String> {
    (!path.exists()).then(|| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        format!("{name} was moved or deleted")
    })
}

/// Tell the main window how many files were already in the queue (none:
/// nothing is said).
fn note_already(app: &AppHandle, n: usize) {
    if n > 0 {
        emit_note(
            app,
            Some(AddNote {
                already: n,
                skipped: None,
            }),
        );
    }
}

/// A note about an add (files already queued, files a dropped folder left
/// out), for the main window's status bar. While the window
/// is hidden the work was started elsewhere (the panel, Services), which
/// says so itself: the note is dropped, not kept for later (DD-77).
fn emit_note(app: &AppHandle, note: Option<AddNote>) {
    let visible = app
        .get_webview_window("main")
        .is_some_and(|w| w.is_visible().unwrap_or(true));
    if let Some(note) = note.filter(|_| visible) {
        let _ = app.emit_to("main", "queue-note", note);
    }
}

/// Where a version's release keeps the sources of everything bundled and
/// FFmpeg's configure line.
pub fn sources_url(version: &str) -> String {
    format!("https://github.com/persimmon-app/persimmon/releases/tag/v{version}")
}

#[tauri::command]
async fn engines() -> Result<EnginesView, String> {
    let backends = app_backends(std::env::current_exe().ok().as_deref());
    Ok(engines_view(backends.ffmpeg_info()))
}

/// Settings → Engines, from the FFmpeg lookup.
fn engines_view(
    info: Result<persimmon_core::backend::FfmpegInfo, persimmon_core::error::Error>,
) -> EnginesView {
    let (ffmpeg, ffmpeg_error) = match info {
        Ok(info) => (Some(info), None),
        Err(e) => (None, Some(crate::wording::shown(&e))),
    };
    EnginesView {
        hardware: ffmpeg
            .as_ref()
            .map(|i| i.hardware.clone())
            .unwrap_or_default(),
        ffmpeg,
        ffmpeg_error,
        images: cfg!(feature = "vips"),
        rar: cfg!(feature = "rar"),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

/// The wheel's switch (Settings → Finder & menus, the first-run card's
/// Show me, the tip's Turn on).
#[tauri::command]
fn set_wheel(app: AppHandle, state: State<'_, AppState>, on: bool) -> SettingsView {
    let mut ask = false;
    let view = change_settings(&app, &state, |s| ask = wheel::switch(s, on));
    if ask {
        persimmon_mac::notes::ask();
    }
    wheel::apply(&app, on);
    view
}

/// A card was answered, so it doesn't come back.
#[tauri::command]
fn dismiss_card(
    app: AppHandle,
    state: State<'_, AppState>,
    card: crate::settings::Card,
) -> SettingsView {
    change_settings(&app, &state, |s| crate::settings::dismiss(s, card))
}

#[tauri::command]
fn set_drop_window_at_launch(app: AppHandle, state: State<'_, AppState>, on: bool) -> SettingsView {
    let view = change_settings(&app, &state, |s| s.drop_window = on);
    set_drop_window(&app, on);
    view
}

/// Open the bundled licence list, a local file. False until the packaged
/// app carries it.
#[tauri::command]
fn open_licences(app: AppHandle) -> bool {
    app.path()
        .resource_dir()
        .map(|d| d.join("THIRD-PARTY-LICENSES.html"))
        .ok()
        .filter(|p| p.is_file())
        .is_some_and(|p| {
            std::process::Command::new("/usr/bin/open")
                .arg(&p)
                .status()
                .is_ok_and(|s| s.success())
        })
}

/// Open this version's release page, which carries the sources, in the
/// browser. The browser fetches it; the app holds no network code (DD-11).
/// System Settings → Keyboard → Keyboard Shortcuts, where Finder's
/// Services are shown or hidden (spec D3).
#[tauri::command]
fn open_keyboard_shortcuts() -> bool {
    std::process::Command::new("/usr/bin/open")
        .arg("x-apple.systempreferences:com.apple.Keyboard-Settings.extension")
        .status()
        .is_ok_and(|s| s.success())
}

#[tauri::command]
fn open_sources() -> bool {
    std::process::Command::new("/usr/bin/open")
        .arg(sources_url(env!("CARGO_PKG_VERSION")))
        .status()
        .is_ok_and(|s| s.success())
}

/// A page of the README, opened in the browser: the app itself has no
/// network code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HelpPage {
    Readme,
    Install,
    Issues,
    Shortcuts,
    Wheel,
    Services,
}

pub fn help_url(page: HelpPage) -> &'static str {
    match page {
        HelpPage::Readme => "https://github.com/persimmon-app/persimmon#readme",
        HelpPage::Install => "https://github.com/persimmon-app/persimmon#installing",
        HelpPage::Issues => "https://github.com/persimmon-app/persimmon/issues",
        HelpPage::Shortcuts => "https://github.com/persimmon-app/persimmon#keyboard-shortcuts",
        HelpPage::Wheel => "https://github.com/persimmon-app/persimmon#the-format-wheel",
        HelpPage::Services => "https://github.com/persimmon-app/persimmon#finders-services",
    }
}

#[tauri::command]
fn open_help(page: HelpPage) -> bool {
    std::process::Command::new("/usr/bin/open")
        .arg(help_url(page))
        .status()
        .is_ok_and(|s| s.success())
}

/// Every window hides when closed. Closing the main window must not leave
/// the app running with nothing on screen (the hidden drop and Settings
/// windows keep it alive), so it hides too and the Dock icon brings it
/// back; a running conversion carries on.
pub fn hides_on_close(label: &str) -> bool {
    matches!(label, "main" | "drop" | "settings")
}

/// A row the main window should show: selected, scrolled to, with `note`
/// in the status bar (UI-34).
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ShowRow {
    id: RowId,
    note: Option<String>,
}

/// A file from the wheel or the drop window needs the person (UI-34).
/// With the window in front, the row is selected and the note said in its
/// status bar; otherwise a notification with Open Persimmon. A hidden
/// window would drop the note (DD-77), so it doesn't count as in front.
pub(crate) fn attention(app: &AppHandle, id: RowId, notice: &Notice) {
    let visible = app
        .get_webview_window("main")
        .is_some_and(|w| w.is_visible().unwrap_or(false));
    if visible && persimmon_mac::app_is_active() {
        let note = Some(notice.body.clone());
        let _ = app.emit_to("main", "show-row", ShowRow { id, note });
        return;
    }
    let notice = notice.clone();
    // Reading the setting waits on the notification centre: off the
    // main thread.
    std::thread::spawn(move || {
        use persimmon_mac::notes;
        if notes::permission() == notes::Permission::Allowed {
            let id = format!("row-{}-{id}", launch());
            notes::post(&id, &notice.subtitle, &notice.body, notes::Kind::Open);
        }
    });
}

/// This launch's token, in a row notification's id: row ids restart each
/// launch, so an earlier launch's notification names no row now.
fn launch() -> u64 {
    static LAUNCH: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *LAUNCH.get_or_init(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    })
}

/// The row a notification's Open Persimmon is about, if this launch
/// posted it: "row-{launch}-12" → 12.
fn row_of(id: &str, launch: u64) -> Option<RowId> {
    let (from, row) = id.strip_prefix("row-")?.split_once('-')?;
    (from.parse::<u64>().ok()? == launch).then_some(())?;
    row.parse().ok()
}

/// Open the window at a row (Open Persimmon): selected, with no note.
pub(crate) fn open_row(app: &AppHandle, id: &str) {
    show_main(app);
    if let Some(id) = row_of(id, launch()) {
        let _ = app.emit_to("main", "show-row", ShowRow { id, note: None });
    }
}

pub(crate) fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// What quitting does now.
#[derive(Debug, PartialEq, Eq)]
enum QuitAction {
    /// A row is running: ask in the window first.
    Confirm,
    Exit,
}

fn quit_action(running: usize, rules: usize) -> QuitAction {
    if running > 0 || rules > 0 {
        QuitAction::Confirm
    } else {
        QuitAction::Exit
    }
}

/// The app's own Quit (⌘Q). macOS's standard Quit item calls
/// `terminate:`, which never reaches Tauri's ExitRequested, so it could
/// neither ask nor cancel the running row.
fn quit_requested(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (running, rules) = (state.runner.running(), state.watch.active());
    match quit_action(running, rules) {
        QuitAction::Confirm => {
            // The question is asked in the main window, so show it.
            show_main(app);
            let _ = app.emit("confirm-quit", quit_question(running, rules));
        }
        QuitAction::Exit => app.exit(0),
    }
}

/// What the window's quit question counts.
fn quit_question(running: usize, rules: usize) -> serde_json::Value {
    serde_json::json!({ "running": running, "rules": rules })
}

/// Where the settings live: `~/Library/Application Support/Persimmon`
/// (DD-48), not Tauri's folder named after the bundle identifier.
fn settings_file(app: &AppHandle) -> PathBuf {
    let data = app
        .path()
        .data_dir()
        .unwrap_or_else(|_| Path::new("/tmp").to_path_buf());
    settings_path(&data)
}

/// Start the app.
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Pending::default())
        .setup(|app| {
            let file = settings_file(app.handle());
            NEW_INSTALL.store(!file.exists(), std::sync::atomic::Ordering::Relaxed);
            let settings = load(&file);
            let queue = Arc::new(Mutex::new(Queue::new(
                Registry::builtin(),
                output_policy(&settings),
            )));
            let handle = app.handle().clone();
            // FFmpeg from PATH or Homebrew until the app bundles its own.
            let backends = app_backends(std::env::current_exe().ok().as_deref());
            let runner = Runner::new(Arc::clone(&queue), backends, move |row| {
                let _ = handle.emit("row", &row);
                update_badge(&handle);
            });
            let drop_window = settings.drop_window;
            let data = file.parent().map(Path::to_path_buf).unwrap_or_default();
            let history = History::open(&data.join("history.jsonl"));
            let presets = Presets::load(&presets_dir(data.parent().unwrap_or(&data)));
            let handle = app.handle().clone();
            let notifier = watching::notifier(app.handle());
            let finder_notes = std::sync::Arc::clone(&notifier);
            runner.set_on_batch(move |batch| {
                let state = handle.state::<AppState>();
                let _ = lock(&state.history).append(batch.clone());
                let _ = handle.emit("history", batch_view(&batch));
                // A Finder conversion that failed, with the window not in
                // front: the one way anyone hears of it (spec D9).
                use crate::watch::runner::Notifier;
                if let Some(notice) = native::failure_note(&batch)
                    && !persimmon_mac::app_is_active()
                    && finder_notes.allowed()
                {
                    finder_notes.post(&batch.id, &notice);
                }
            });
            let watch = watching::runner(app.handle(), &runner, &data, notifier);
            let rules = Rules::open(&rules_path(&data));
            app.manage(AppState {
                queue,
                runner,
                settings: Mutex::new(settings),
                settings_file: file,
                presets: Mutex::new(presets),
                history: Mutex::new(history),
                rules: Mutex::new(rules),
                watch,
                receiving: Mutex::new(std::collections::HashMap::new()),
                data,
                wheel: Mutex::new(wheel::WheelState::default()),
            });
            // Rules run whether or not a window is open (D2).
            watching::apply(&app.state::<AppState>());
            // The drop panel, Photos drops and Finder's Services (D3, D5).
            let cache = app
                .path()
                .cache_dir()
                .unwrap_or_else(|_| Path::new("/tmp").to_path_buf());
            native::install(app.handle(), &native::staging_dir(&cache));
            // Opened at login: no window, rules running (D2). Otherwise
            // the main window, which starts hidden so this can choose.
            if !persimmon_mac::login::launched_at_login() {
                show_main(app.handle());
            }
            let pending = std::mem::take(&mut *lock(&app.state::<Pending>().0));
            if !pending.is_empty() {
                let state = app.state::<AppState>();
                let recipe = state.recipe();
                state.queue().add_with(&pending, &recipe);
            }
            {
                let state = app.state::<AppState>();
                let wheel = lock(&state.settings).wheel;
                let presets = lock(&state.presets).all().to_vec();
                app.set_menu(crate::menu::build(
                    app.handle(),
                    drop_window,
                    wheel,
                    &presets,
                )?)?;
            }
            if drop_window {
                set_drop_window(app.handle(), true);
            }
            Ok(())
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            id if crate::menu::on_event(app, id) => {}
            "format-wheel" => {
                // The same setting as Settings → Finder & menus (DD-76).
                let state = app.state::<AppState>();
                let on = !lock(&state.settings).wheel;
                set_wheel(app.clone(), state, on);
            }
            "quit" => quit_requested(app),
            "settings" => open_settings(app.clone()),
            "drop-window" => {
                let state = app.state::<AppState>();
                toggle_drop_window(app.clone(), state);
            }
            "undo-last" => {
                // The main window says what was trashed and what was left
                // alone, whichever window had the menu (spec D3).
                let state = app.state::<AppState>();
                if let Some(report) = undo_last(app.clone(), state) {
                    let _ = app.emit_to("main", "undo-report", report);
                }
            }
            _ => {}
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event
                && hides_on_close(window.label())
            {
                api.prevent_close();
                let _ = window.hide();
                if window.label() == "drop" {
                    let app = window.app_handle();
                    let state = app.state::<AppState>();
                    change_settings(app, &state, |s| s.drop_window = false);
                    set_drop_window(app, false);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            engine_version,
            add_paths,
            drop_paths,
            wheel::wheel_drop,
            wheel::wheel_pick,
            set_wheel,
            dismiss_card,
            pick_files,
            set_target,
            set_quality,
            open_help,
            set_menu_state,
            targets,
            remove_rows,
            clear_finished,
            cancel_all,
            reorder_input,
            remove_input,
            queue_rows,
            start,
            cancel_row,
            retry_row,
            reveal_row,
            get_settings,
            set_mode,
            set_output_beside,
            choose_output_folder,
            choose_fallback_folder,
            toggle_drop_window,
            open_settings,
            quit_now,
            presets,
            use_preset,
            apply_preset,
            save_preset,
            delete_preset,
            history,
            undo_batch,
            undo_last,
            clear_history,
            reveal_path,
            engines,
            set_drop_window_at_launch,
            open_licences,
            open_sources,
            open_keyboard_shortcuts,
            retry_item,
            watching::watch_rules,
            watching::watch_targets,
            watching::watch_patterns,
            watching::pick_watch_folder,
            watching::new_rule,
            watching::rule_draft,
            watching::save_rule,
            watching::toggle_rule,
            watching::remove_rule,
            watching::scan_rule,
            watching::copy_command,
            watching::copy_text,
            watching::set_start_at_login,
            watching::notifications,
            watching::open_notification_settings,
            watching::open_privacy_settings
        ])
        .build(tauri::generate_context!())
        .expect("Persimmon couldn't start");
    app.run(|app, event| match event {
        // Files dropped on the Dock icon or opened with Persimmon: queued
        // with the current mode, shown when the window loads its rows.
        // A click on the Dock icon brings the main window back.
        RunEvent::Reopen { .. } => show_main(app),
        RunEvent::Opened { urls } => {
            let paths = paths_from_urls(&urls);
            match app.try_state::<AppState>() {
                Some(state) => {
                    let recipe = state.recipe();
                    let (rows, note) = {
                        let mut queue = state.queue();
                        (queue.add_with(&paths, &recipe), queue.take_note())
                    };
                    emit_rows(app, &rows);
                    emit_note(app, note);
                    // The window may be hidden (closed, or opened at login
                    // with none): show the files that just arrived.
                    show_main(app);
                }
                // Not started yet: setup queues these.
                None => lock(&app.state::<Pending>().0).extend(paths),
            }
        }
        // Closing the last window with a conversion running: ask first.
        // app.exit() from the Quit item or quit_now has a code, so it goes
        // through.
        RunEvent::ExitRequested {
            api, code: None, ..
        } if app.try_state::<AppState>().is_some_and(|s| {
            quit_action(s.runner.running(), s.watch.active()) == QuitAction::Confirm
        }) =>
        {
            api.prevent_exit();
            if let Some(s) = app.try_state::<AppState>() {
                let _ = app.emit(
                    "confirm-quit",
                    quit_question(s.runner.running(), s.watch.active()),
                );
            }
        }
        // Every way out, Dock Quit and logout included (they can't ask):
        // cancel the running row, so no .part and no FFmpeg is left.
        RunEvent::Exit => {
            if let Some(state) = app.try_state::<AppState>() {
                state.watch.shutdown();
                state.runner.shutdown();
            }
        }
        _ => {}
    });
}

#[cfg(test)]
mod tests {

    /// A change that changes nothing writes nothing: each promised file
    /// on the wheel used to save `settings.json` again (spec D9).
    #[test]
    fn an_unchanged_setting_is_not_saved_again() {
        let dir = std::env::temp_dir().join(format!("prsm-app-settings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.json");
        let mut s = crate::settings::Settings::default();
        assert!(super::update_settings(&mut s, &file, |s| s.wheel = true));
        assert!(file.exists());
        std::fs::remove_file(&file).unwrap();
        assert!(!super::update_settings(&mut s, &file, |s| s.wheel = true));
        let saved_again = file.exists();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(!saved_again, "an unchanged setting was saved again");
    }

    #[test]
    fn the_dock_shows_the_running_count() {
        assert_eq!(super::badge(0), None);
        assert_eq!(super::badge(3), Some(3));
    }

    #[test]
    fn a_notifications_id_names_its_row() {
        assert_eq!(super::row_of("row-7-12", 7), Some(12));
        assert_eq!(super::row_of("w123-4", 7), None);
        assert_eq!(super::row_of("row-7-x", 7), None);
    }

    /// Row ids restart each launch: an earlier launch's notification
    /// must not select whatever row has its number now.
    #[test]
    fn a_notification_from_another_launch_selects_nothing() {
        assert_eq!(super::row_of("row-7-12", 7), Some(12));
        assert_eq!(super::row_of("row-6-12", 7), None);
        assert_eq!(super::row_of("row-12", 7), None);
    }

    /// The count is read and shown under one gate, so two sinks racing
    /// can't leave an older count on the Dock.
    #[test]
    fn the_badge_reads_the_queue_under_its_gate() {
        let gate = std::sync::Mutex::new(0);
        let mut set = None;
        super::update_badge_with(
            &gate,
            || {
                assert!(gate.try_lock().is_err(), "read outside the gate");
                2
            },
            |b| set = Some(b),
        );
        assert_eq!(set, Some(Some(2)));
        super::update_badge_with(&gate, || 2, |_| panic!("an unchanged count set again"));
        let mut cleared = None;
        super::update_badge_with(&gate, || 0, |b| cleared = Some(b));
        assert_eq!(cleared, Some(None));
    }

    /// A line stored before items had views still loads, and reads as
    /// neither moved nor received.
    #[test]
    fn an_old_batch_still_reads() {
        let line = r#"{"id":"a","started":1,"finished":2,"source":"drop","preset":null,"mode":"convert","items":[{"inputs":["/Users/me/a.png"],"output":"/Users/me/a.webp","outputSize":1,"outputMtime":null,"size":1,"outcome":"done"}]}"#;
        let batch: crate::history::Batch = serde_json::from_str(line).unwrap();
        let view = super::batch_view_in(
            &batch,
            Some(std::path::Path::new("/cache/Persimmon/promised")),
        );
        assert_eq!(view.items[0].moved_label, None);
        assert!(!view.items[0].received);
        let json = serde_json::to_value(&view).unwrap();
        assert_eq!(json["items"][0]["movedLabel"], serde_json::Value::Null);
        assert_eq!(json["items"][0]["received"], false);
        assert_eq!(json["items"][0]["outcome"], "done");
        assert_eq!(json["source"], "drop");
    }

    /// An item whose input came through the staging folder is received;
    /// a moved original's folder is shown with `~`.
    #[test]
    fn an_item_says_where_its_original_is() {
        let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap());
        let mut batch: crate::history::Batch = serde_json::from_str(r#"{"id":"a","started":1,"finished":2,"source":"drop","preset":null,"mode":"convert","items":[{"inputs":["/cache/Persimmon/promised/7/IMG_1.HEIC"],"output":null,"outputSize":null,"outputMtime":null,"size":1,"outcome":"cancelled"},{"inputs":["/Users/me/a.png"],"output":null,"outputSize":null,"outputMtime":null,"size":1,"outcome":"cancelled"}]}"#).unwrap();
        batch.items[1].moved = Some(crate::history::MovedOriginal {
            from: home.join("Inbox/a.png"),
            to: home.join("Inbox/done/a.png"),
            stamp: crate::watch::record::FileStamp {
                size: 1,
                secs: 0,
                nanos: 0,
            },
        });
        let view = super::batch_view_in(
            &batch,
            Some(std::path::Path::new("/cache/Persimmon/promised")),
        );
        assert!(view.items[0].received);
        assert!(!view.items[1].received);
        assert_eq!(view.items[1].moved_label.as_deref(), Some("~/Inbox/done"));
        assert!(!super::batch_view_in(&batch, None).items[0].received);
    }

    #[test]
    fn engines_list_the_hardware_codecs() {
        let info = persimmon_core::backend::FfmpegInfo {
            path: "/opt/homebrew/bin/ffmpeg".into(),
            version: "8.1".into(),
            hardware: vec!["H.264".into(), "HEVC".into()],
        };
        assert_eq!(super::engines_view(Ok(info)).hardware, ["H.264", "HEVC"]);
        let missing = persimmon_core::error::Error::new(
            persimmon_core::error::ErrorCode::BackendMissing,
            "ffmpeg isn't installed",
        );
        let view = super::engines_view(Err(missing));
        assert!(view.hardware.is_empty());
        assert!(view.ffmpeg.is_none());
    }
    use super::{QuitAction, quit_action};

    /// ⌘Q (the app's own Quit item) asks first while a row runs, and
    /// quits at once otherwise.
    /// Finder's two Services (spec D3), for any file or folder.
    #[test]
    fn info_plist_declares_both_services() {
        let plist = include_str!("../Info.plist");
        for one in [
            "<string>Convert with Persimmon</string>",
            "<string>Open in Persimmon</string>",
            "<string>convertFiles</string>",
            "<string>openFiles</string>",
        ] {
            assert_eq!(plist.matches(one).count(), 1, "{one}");
        }
        assert_eq!(plist.matches("<string>public.item</string>").count(), 2);
        assert!(plist.contains("<key>NSServices</key>"));
    }

    /// Closing any window hides it: the main window comes back from the
    /// Dock, and conversions keep running.
    #[test]
    fn closing_a_window_hides_it() {
        for label in ["main", "drop", "settings"] {
            assert!(super::hides_on_close(label), "{label}");
        }
    }

    /// Reveal opens only outputs history recorded, never a path the
    /// window makes up.
    #[test]
    fn reveal_path_only_reveals_history_paths() {
        use crate::history::{Batch, History, Item, ItemOutcome, Source};
        let dir = std::env::temp_dir().join(format!("prsm-app-reveal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut h = History::open(&dir.join("history.jsonl"));
        h.append(Batch {
            id: "a".into(),
            started: 1,
            finished: crate::history::now(),
            source: Source::Window,
            preset: None,
            mode: crate::queue::QueueMode::Convert,
            items: vec![Item {
                inputs: vec!["/x/a.png".into()],
                output: Some("/x/a.jpg".into()),
                output_size: Some(1),
                output_mtime: None,
                size: 1,
                outcome: ItemOutcome::Done,
                undone: false,
                to: None,
                mode: None,
                moved: None,
                restored: false,
                note: None,
            }],
            undone: false,
            rule: None,
            folder: None,
        })
        .unwrap();
        assert!(super::reveal_allowed(&h, std::path::Path::new("/x/a.jpg")));
        assert!(!super::reveal_allowed(&h, std::path::Path::new("/x/a.png")));
        assert!(!super::reveal_allowed(
            &h,
            std::path::Path::new("/etc/passwd")
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn quit_asks_with_rules_active_or_rows_running() {
        assert_eq!(quit_action(0, 0), QuitAction::Exit);
        assert_eq!(quit_action(1, 0), QuitAction::Confirm);
        assert_eq!(quit_action(0, 1), QuitAction::Confirm);
        assert_eq!(quit_action(2, 3), QuitAction::Confirm);
    }

    /// History's "Reveal original" may open an original a watch rule moved
    /// to its done folder, while it's still there (not put back).
    #[test]
    fn reveal_path_opens_a_moved_original() {
        use crate::history::{Batch, History, Item, ItemOutcome, MovedOriginal, Source};
        let dir =
            std::env::temp_dir().join(format!("prsm-app-reveal-moved-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let item = |input: &str, restored: bool| Item {
            inputs: vec![format!("/in/{input}").into()],
            output: Some(format!("/out/{input}.webp").into()),
            output_size: Some(1),
            output_mtime: None,
            size: 1,
            outcome: ItemOutcome::Done,
            undone: false,
            to: None,
            mode: None,
            moved: Some(MovedOriginal {
                from: format!("/in/{input}").into(),
                to: format!("/in/done/{input}").into(),
                stamp: crate::watch::record::FileStamp {
                    size: 1,
                    secs: 0,
                    nanos: 0,
                },
            }),
            restored,
            note: None,
        };
        let mut h = History::open(&dir.join("history.jsonl"));
        h.append(Batch {
            id: "w".into(),
            started: 1,
            finished: crate::history::now(),
            source: Source::Watch,
            preset: None,
            mode: crate::queue::QueueMode::Convert,
            items: vec![item("a.png", false), item("b.png", true)],
            undone: false,
            rule: Some("r1".into()),
            folder: Some("/in".into()),
        })
        .unwrap();
        assert!(super::reveal_allowed(
            &h,
            std::path::Path::new("/in/done/a.png")
        ));
        assert!(
            !super::reveal_allowed(&h, std::path::Path::new("/in/done/b.png")),
            "put back"
        );
        assert!(!super::reveal_allowed(
            &h,
            std::path::Path::new("/in/a.png")
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn permissions(file: &str) -> serde_json::Value {
        let cap: serde_json::Value = serde_json::from_str(file).unwrap();
        cap["permissions"].clone()
    }

    /// Each window may call exactly its own commands: no core defaults
    /// (tray, menus, paths, devtools), no plugins.
    #[test]
    fn capability_allows_only_the_apps_commands() {
        let cap: serde_json::Value =
            serde_json::from_str(include_str!("../capabilities/main.json")).unwrap();
        assert_eq!(cap["windows"], serde_json::json!(["main"]));
        assert_eq!(
            cap["permissions"],
            serde_json::json!([
                "allow-add-paths",
                "allow-apply-preset",
                "allow-cancel-all",
                "allow-cancel-row",
                "allow-clear-finished",
                "allow-clear-history",
                "allow-copy-command",
                "allow-copy-text",
                "allow-dismiss-card",
                "allow-engine-version",
                "allow-get-settings",
                "allow-history",
                "allow-new-rule",
                "allow-notifications",
                "allow-open-help",
                "allow-open-notification-settings",
                "allow-open-privacy-settings",
                "allow-open-settings",
                "allow-pick-files",
                "allow-pick-watch-folder",
                "allow-presets",
                "allow-queue-rows",
                "allow-quit-now",
                "allow-remove-input",
                "allow-remove-rows",
                "allow-remove-rule",
                "allow-reorder-input",
                "allow-retry-item",
                "allow-retry-row",
                "allow-reveal-path",
                "allow-reveal-row",
                "allow-rule-draft",
                "allow-save-rule",
                "allow-scan-rule",
                "allow-set-menu-state",
                "allow-set-mode",
                "allow-set-quality",
                "allow-set-start-at-login",
                "allow-set-target",
                "allow-set-wheel",
                "allow-start",
                "allow-targets",
                "allow-toggle-drop-window",
                "allow-toggle-rule",
                "allow-undo-batch",
                "allow-undo-last",
                "allow-use-preset",
                "allow-watch-patterns",
                "allow-watch-rules",
                "allow-watch-targets",
                "core:event:allow-listen",
                "core:event:allow-unlisten",
                "core:window:allow-start-dragging",
                "core:window:allow-internal-toggle-maximize",
            ])
        );
    }

    /// The wheel Convert with Persimmon shows waits for a click: the first
    /// one must reach the page, not just bring the panel forward.
    #[test]
    fn the_wheel_takes_the_first_click() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let wheel = conf["app"]["windows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|w| w["label"] == "wheel")
            .unwrap();
        assert_eq!(wheel["acceptFirstMouse"], true);
    }

    #[test]
    fn the_wheel_may_only_drop_and_pick() {
        let file = include_str!("../capabilities/wheel.json");
        let cap: serde_json::Value = serde_json::from_str(file).unwrap();
        assert_eq!(cap["windows"], serde_json::json!(["wheel"]));
        assert_eq!(
            permissions(file),
            serde_json::json!([
                "allow-wheel-drop",
                "allow-wheel-pick",
                "core:event:allow-listen",
                "core:event:allow-unlisten"
            ])
        );
    }

    #[test]
    fn the_drop_window_may_only_drop_and_watch() {
        let file = include_str!("../capabilities/drop.json");
        let cap: serde_json::Value = serde_json::from_str(file).unwrap();
        assert_eq!(cap["windows"], serde_json::json!(["drop"]));
        assert_eq!(
            permissions(file),
            serde_json::json!([
                "allow-drop-paths",
                "allow-get-settings",
                "allow-presets",
                "allow-queue-rows",
                "allow-toggle-drop-window",
                "core:event:allow-listen",
                "core:event:allow-unlisten"
            ])
        );
    }

    #[test]
    fn the_settings_window_may_only_read_and_set_output() {
        let file = include_str!("../capabilities/settings.json");
        let cap: serde_json::Value = serde_json::from_str(file).unwrap();
        assert_eq!(cap["windows"], serde_json::json!(["settings"]));
        assert_eq!(
            permissions(file),
            serde_json::json!([
                "allow-choose-fallback-folder",
                "allow-choose-output-folder",
                "allow-delete-preset",
                "allow-engines",
                "allow-get-settings",
                "allow-open-keyboard-shortcuts",
                "allow-open-licences",
                "allow-open-sources",
                "allow-presets",
                "allow-save-preset",
                "allow-set-drop-window-at-launch",
                "allow-set-output-beside",
                "allow-set-start-at-login",
                "allow-set-wheel",
                "core:event:allow-listen",
                "core:event:allow-unlisten"
            ])
        );
    }

    /// Open With lists Persimmon for every format it reads, and it never
    /// takes over as any type's default app.
    #[test]
    fn file_associations_list_every_readable_extension_as_alternate() {
        use persimmon_core::registry::{Operation, Registry};
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let assoc = conf["bundle"]["fileAssociations"].as_array().unwrap();
        assert!(!assoc.is_empty());
        let mut listed = std::collections::BTreeSet::new();
        for a in assoc {
            assert_eq!(a["rank"], "Alternate", "{a}");
            assert_eq!(a["role"], "Viewer", "{a}");
            for e in a["ext"].as_array().unwrap() {
                listed.insert(e.as_str().unwrap().to_string());
            }
        }
        let reg = Registry::builtin();
        let mut readable = std::collections::BTreeSet::new();
        for f in reg.formats() {
            let read = [
                Operation::Convert,
                Operation::Compress,
                Operation::Extract,
                Operation::Merge,
            ]
            .iter()
            .any(|&op| {
                reg.capabilities()
                    .iter()
                    .any(|c| c.op == op && c.from == f.id)
            });
            if read {
                readable.extend(f.extensions.iter().map(|e| e.to_string()));
            }
        }
        assert_eq!(listed, readable);
    }

    #[test]
    fn opened_files_are_queued_without_a_window() {
        let dir = std::env::temp_dir().join(format!("prsm-app-opened-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("a.png");
        std::fs::write(&png, persimmon_corpus::PNG_1X1).unwrap();
        let urls = [
            tauri::Url::from_file_path(&png).unwrap(),
            tauri::Url::parse("https://example.com/b.png").unwrap(),
        ];
        let paths = super::paths_from_urls(&urls);
        assert_eq!(paths, vec![png.clone()]);
        let mut q = crate::queue::Queue::new(
            persimmon_core::registry::Registry::builtin(),
            persimmon_core::output::OutputPolicy::default(),
        );
        assert_eq!(q.add(&paths, crate::queue::QueueMode::Convert).len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(feature = "vips")]
    #[test]
    fn drop_paths_starts_the_queue() {
        use std::sync::{Arc, Mutex};
        let dir = std::env::temp_dir().join(format!("prsm-app-drop-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("a.png");
        std::fs::write(&png, persimmon_corpus::PNG_1X1).unwrap();
        let queue = Arc::new(Mutex::new(crate::queue::Queue::new(
            persimmon_core::registry::Registry::builtin(),
            persimmon_core::output::OutputPolicy::default(),
        )));
        let runner = crate::runner::Runner::new(
            Arc::clone(&queue),
            persimmon_core::backend::Backends::new(),
            |_| {},
        );
        let rows = super::add_and_start(
            &queue,
            &runner,
            &[png],
            &crate::queue::Recipe::Mode(crate::queue::QueueMode::Convert),
        );
        let id = rows[0].id;
        let end = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !matches!(
            queue.lock().unwrap().get(id).unwrap().state,
            crate::queue::RowState::Done { .. }
        ) {
            assert!(std::time::Instant::now() < end, "the dropped row never ran");
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        drop(runner);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The colour tokens of one theme, `name → #rrggbb`.
    fn theme(light: bool) -> Vec<(String, String)> {
        let css = include_str!("../ui/src/tokens.css");
        let (dark, light_block) = css
            .split_once("@media (prefers-color-scheme: light)")
            .unwrap();
        (if light { light_block } else { dark })
            .lines()
            .filter_map(|l| l.trim().strip_prefix("--"))
            .filter_map(|l| l.split_once(':'))
            .map(|(k, v)| (k.to_string(), v.trim().trim_end_matches(';').to_string()))
            .filter(|(_, v)| v.starts_with('#'))
            .collect()
    }

    /// WCAG 2.x contrast of two `#rrggbb` colours.
    fn contrast(a: &str, b: &str) -> f64 {
        let lum = |hex: &str| {
            let c = |i: usize| {
                let v = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()) / 255.0;
                if v <= 0.040_45 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * c(1) + 0.7152 * c(3) + 0.0722 * c(5)
        };
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    /// Every text token is AA (4.5:1) on every background, in both themes.
    #[test]
    fn text_tokens_meet_aa_in_both_themes() {
        let mut low = Vec::new();
        for light in [false, true] {
            let t = theme(light);
            let v = |n: &str| {
                t.iter()
                    .find(|(k, _)| k == n)
                    .unwrap_or_else(|| panic!("no --{n}"))
                    .1
                    .clone()
            };
            let mut pairs: Vec<(&str, &str)> = Vec::new();
            for fg in ["text", "muted", "faint", "accent-text", "error-text"] {
                for bg in ["ground", "surface", "raised"] {
                    pairs.push((fg, bg));
                }
            }
            pairs.push(("on-accent", "accent"));
            for (fg, bg) in pairs {
                let r = contrast(&v(fg), &v(bg));
                if r < 4.5 {
                    low.push(format!(
                        "{} --{fg} on --{bg}: {r:.2}",
                        if light { "light" } else { "dark" }
                    ));
                }
            }
        }
        assert!(low.is_empty(), "under 4.5:1:\n{}", low.join("\n"));
    }

    /// No component writes a colour of its own: every colour is a token,
    /// so both themes stay at parity.
    #[test]
    fn no_colour_outside_the_tokens() {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    walk(&p, out);
                } else if matches!(
                    p.extension().and_then(|e| e.to_str()),
                    Some("svelte" | "css")
                ) && !p.ends_with("tokens.css")
                {
                    out.push(p);
                }
            }
        }
        let mut files = Vec::new();
        walk(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/src"),
            &mut files,
        );
        assert!(files.len() > 10);
        let mut found = Vec::new();
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            for (n, line) in text.lines().enumerate() {
                let b = line.as_bytes();
                let hex = (0..b.len()).any(|i| {
                    if b[i] != b'#' || (i > 0 && b[i - 1] == b'&') {
                        return false;
                    }
                    let run = b[i + 1..]
                        .iter()
                        .take_while(|c| c.is_ascii_hexdigit())
                        .count();
                    let next = b.get(i + 1 + run).copied().unwrap_or(b' ');
                    matches!(run, 3 | 4 | 6 | 8)
                        && !(next.is_ascii_alphanumeric() || next == b'-' || next == b'_')
                });
                if hex || ["rgb(", "rgba(", "hsl("].iter().any(|c| line.contains(c)) {
                    found.push(format!("{}:{}: {}", f.display(), n + 1, line.trim()));
                }
            }
        }
        assert!(
            found.is_empty(),
            "colours outside tokens.css:\n{}",
            found.join("\n")
        );
    }

    /// Every colour token has a light value too (DD-19: both themes at
    /// parity), and the light error colour is the owner's AA value.
    #[test]
    fn light_theme_defines_every_colour_token() {
        let css = include_str!("../ui/src/tokens.css");
        let (dark, light) = css
            .split_once("@media (prefers-color-scheme: light)")
            .unwrap();
        let colours = |block: &str| -> Vec<(String, String)> {
            block
                .lines()
                .filter_map(|l| l.trim().strip_prefix("--"))
                .filter_map(|l| l.split_once(':'))
                .filter(|(_, v)| v.trim().starts_with('#') || v.trim().starts_with("rgba"))
                .map(|(k, v)| (k.to_string(), v.trim().trim_end_matches(';').to_string()))
                .collect()
        };
        let light = colours(light);
        for (name, _) in colours(dark) {
            assert!(
                light.iter().any(|(k, _)| *k == name),
                "light theme has no --{name}"
            );
        }
        let value = |n: &str| light.iter().find(|(k, _)| k == n).unwrap().1.clone();
        assert_eq!(value("error"), "#c4291c");
        assert_eq!(value("error-text"), "#c4291c");
    }

    /// A fake program that prints `ffmpeg version {version}`.
    fn fake(dir: &std::path::Path, name: &str, version: &str) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join(name);
        std::fs::write(
            &p,
            format!("#!/bin/sh\necho 'ffmpeg version {version} Copyright'\n"),
        )
        .unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    /// A temp folder shaped like a mounted DMG's `Contents/MacOS`, with a
    /// space in its path as `/Volumes/Persimmon 0.2.0` has.
    fn macos_dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir()
            .join(format!("prsm-app-bundled-{name}-{}", std::process::id()))
            .join("Persimmon 0.2.0/MacOS");
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("persimmon-app"), b"").unwrap();
        d
    }

    #[test]
    fn bundled_ffmpeg_is_found_beside_the_binary() {
        let d = macos_dir("found");
        let exe = d.join("persimmon-app");
        let ff = fake(&d, "ffmpeg", "7.1");
        fake(&d, "ffprobe", "7.1");
        assert_eq!(super::bundled_ffmpeg(&exe), Some(ff));
        std::fs::remove_file(d.join("ffprobe")).unwrap();
        assert_eq!(super::bundled_ffmpeg(&exe), None);
        let _ = std::fs::remove_dir_all(d.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn bundled_ffmpeg_wins_over_path() {
        let d = macos_dir("wins");
        let exe = d.join("persimmon-app");
        let ff = fake(&d, "ffmpeg", "7.1");
        fake(&d, "ffprobe", "7.1");
        let info = super::app_backends(Some(&exe)).ffmpeg_info().unwrap();
        // The binary's path is canonical (/var is /private/var on macOS).
        assert_eq!(
            (info.path.canonicalize().unwrap(), info.version.as_str()),
            (ff.canonicalize().unwrap(), "7.1")
        );
        let _ = std::fs::remove_dir_all(d.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn reveal_of_a_missing_output_says_so() {
        let d = macos_dir("reveal");
        let here = d.join("persimmon-app");
        assert_eq!(super::reveal_message(&here), None);
        assert_eq!(
            super::reveal_message(&d.join("gone.jpg")).as_deref(),
            Some("gone.jpg was moved or deleted")
        );
        let _ = std::fs::remove_dir_all(d.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn bundled_ffmpeg_follows_a_symlinked_binary() {
        let d = macos_dir("symlink");
        let ff = fake(&d, "ffmpeg", "7.1");
        fake(&d, "ffprobe", "7.1");
        let elsewhere = d.parent().unwrap().join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let link = elsewhere.join("persimmon-app");
        std::os::unix::fs::symlink(d.join("persimmon-app"), &link).unwrap();
        let info = super::app_backends(Some(&link)).ffmpeg_info().unwrap();
        assert_eq!(
            info.path.canonicalize().unwrap(),
            ff.canonicalize().unwrap()
        );
        let _ = std::fs::remove_dir_all(d.parent().unwrap().parent().unwrap());
    }

    /// A history batch with one failed item, from a preset called `preset`.
    fn failed_batch(input: &std::path::Path, preset: Option<&str>) -> crate::history::Batch {
        use crate::history::{Batch, Item, ItemOutcome, Source};
        Batch {
            id: "b".into(),
            started: 1,
            finished: 2,
            source: Source::Window,
            preset: preset.map(Into::into),
            mode: crate::queue::QueueMode::Convert,
            items: vec![Item {
                inputs: vec![input.to_path_buf()],
                output: None,
                output_size: None,
                output_mtime: None,
                size: 67,
                outcome: ItemOutcome::Failed {
                    error: crate::wording::app_error(
                        persimmon_core::error::ErrorCode::CorruptInput,
                        input,
                        "it's damaged",
                        None,
                    ),
                },
                undone: false,
                to: Some(persimmon_core::format::FormatId::Webp),
                mode: Some(crate::queue::QueueMode::Convert),
                moved: None,
                restored: false,
                note: None,
            }],
            undone: false,
            rule: None,
            folder: None,
        }
    }

    fn retry_queue() -> crate::queue::Queue {
        crate::queue::Queue::new(
            persimmon_core::registry::Registry::builtin(),
            persimmon_core::output::OutputPolicy::default(),
        )
    }

    #[test]
    fn retry_item_requeues_with_the_batch_recipe() {
        let d = macos_dir("retry-recipe");
        let png = d.join("a.png");
        std::fs::write(&png, persimmon_corpus::PNG_1X1).unwrap();
        let presets = crate::presets::Presets::load(&d.join("presets"));
        let mut q = retry_queue();
        let rows = super::retry_rows(&mut q, &failed_batch(&png, Some("Web image")), 0, &presets);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].preset.as_deref(), Some("Web image"));
        assert_eq!(rows[0].to, Some(persimmon_core::format::FormatId::Webp));
        let _ = std::fs::remove_dir_all(d.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn a_watch_item_retries_with_its_rules_preset() {
        let d = macos_dir("retry-watch");
        let png = d.join("a.png");
        std::fs::write(&png, persimmon_corpus::PNG_1X1).unwrap();
        let presets = crate::presets::Presets::load(&d.join("presets"));
        let watch = |preset| crate::history::Batch {
            source: crate::history::Source::Watch,
            rule: Some("r1".into()),
            folder: Some(d.clone()),
            ..failed_batch(&png, preset)
        };
        let mut q = retry_queue();
        let rows = super::retry_rows(&mut q, &watch(Some("Web image")), 0, &presets);
        assert_eq!(rows[0].preset.as_deref(), Some("Web image"));
        assert_eq!(rows[0].to, Some(persimmon_core::format::FormatId::Webp));
        let mut q = retry_queue();
        let rows = super::retry_rows(&mut q, &watch(Some("Deleted since")), 0, &presets);
        assert_eq!(rows[0].preset, None);
        assert_eq!(rows[0].to, Some(persimmon_core::format::FormatId::Webp));
        let _ = std::fs::remove_dir_all(d.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn retry_item_falls_back_when_the_preset_is_gone() {
        let d = macos_dir("retry-gone");
        let png = d.join("a.png");
        std::fs::write(&png, persimmon_corpus::PNG_1X1).unwrap();
        let presets = crate::presets::Presets::load(&d.join("presets"));
        let mut q = retry_queue();
        let rows = super::retry_rows(
            &mut q,
            &failed_batch(&png, Some("Deleted since")),
            0,
            &presets,
        );
        assert_eq!(rows[0].preset, None);
        assert_eq!(rows[0].to, Some(persimmon_core::format::FormatId::Webp));
        let _ = std::fs::remove_dir_all(d.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn retry_item_of_a_moved_file_fails_in_its_row() {
        let d = macos_dir("retry-moved");
        let presets = crate::presets::Presets::load(&d.join("presets"));
        let mut q = retry_queue();
        let rows = super::retry_rows(
            &mut q,
            &failed_batch(&d.join("gone.png"), None),
            0,
            &presets,
        );
        match &rows[0].state {
            crate::queue::RowState::Failed { error } => {
                assert_eq!(error.code, persimmon_core::error::ErrorCode::InputNotFound);
                assert_eq!(crate::wording::cli_word(&error.reason), None);
            }
            other => panic!("{other:?}"),
        }
        let _ = std::fs::remove_dir_all(d.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn retrying_a_combine_makes_its_own_row() {
        let d = macos_dir("retry-combine");
        let put = |n: &str| {
            let p = d.join(n);
            std::fs::write(&p, persimmon_corpus::PNG_1X1).unwrap();
            p
        };
        let (a, b, c, e) = (put("a.png"), put("b.png"), put("c.png"), put("e.png"));
        let presets = crate::presets::Presets::load(&d.join("presets"));
        let mut q = retry_queue();
        // C and E staged in an open Combine row.
        let open = q.add(&[c, e], crate::queue::QueueMode::Combine)[0].id;
        let mut batch = failed_batch(&a, None);
        batch.mode = crate::queue::QueueMode::Combine;
        batch.items[0].inputs = vec![a.clone(), b.clone()];
        batch.items[0].mode = Some(crate::queue::QueueMode::Combine);
        batch.items[0].to = Some(persimmon_core::format::FormatId::Pdf);
        let rows = super::retry_rows(&mut q, &batch, 0, &presets);
        assert_eq!(rows.len(), 1);
        assert_ne!(rows[0].id, open, "joined the staged Combine row");
        assert_eq!(rows[0].inputs, vec![a, b]);
        assert_eq!(q.get(open).unwrap().inputs.len(), 2);
        let _ = std::fs::remove_dir_all(d.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn only_failed_and_cancelled_items_retry() {
        let d = macos_dir("retry-done");
        let png = d.join("a.png");
        std::fs::write(&png, persimmon_corpus::PNG_1X1).unwrap();
        let presets = crate::presets::Presets::load(&d.join("presets"));
        let mut batch = failed_batch(&png, None);
        batch.items[0].outcome = crate::history::ItemOutcome::Done;
        let mut q = retry_queue();
        assert!(super::retry_rows(&mut q, &batch, 0, &presets).is_empty());
        assert!(super::retry_rows(&mut q, &batch, 9, &presets).is_empty());
        let _ = std::fs::remove_dir_all(d.parent().unwrap().parent().unwrap());
    }

    /// Every command a window's page calls is declared to Tauri and allowed
    /// by that window's capability: with an app manifest, Tauri refuses any
    /// other, and the dev mock never would.
    #[test]
    fn each_window_may_call_every_command_its_page_calls() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let read = |p: &str| std::fs::read_to_string(dir.join(p)).unwrap();
        // ipc.ts: `export const name = (...) => invoke<...>("command"`.
        let ipc = read("ui/src/lib/ipc.ts");
        let mut commands = std::collections::HashMap::new();
        for line in ipc.lines() {
            let Some(rest) = line.strip_prefix("export const ") else {
                continue;
            };
            let name = rest.split([' ', '=']).next().unwrap();
            if let Some(i) = line.find("invoke") {
                let after = &line[i..];
                if let Some(q) = after.find("(\"") {
                    let cmd = after[q + 2..].split('"').next().unwrap();
                    commands.insert(name.to_string(), cmd.to_string());
                }
            }
        }
        let manifest = read("build.rs");
        for cmd in commands.values() {
            assert!(
                manifest.contains(&format!("\"{cmd}\"")),
                "{cmd} isn't declared in build.rs"
            );
        }
        for (page, capability) in [
            ("ui/src/App.svelte", "capabilities/main.json"),
            ("ui/src/Settings.svelte", "capabilities/settings.json"),
            ("ui/src/drop.svelte.ts", "capabilities/drop.json"),
            ("ui/src/wheel.svelte.ts", "capabilities/wheel.json"),
        ] {
            let source = read(page);
            let allowed = permissions(&read(capability));
            let allowed: Vec<&str> = allowed
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|p| p.as_str())
                .collect();
            let mut missing = Vec::new();
            for (name, cmd) in &commands {
                let called = source.match_indices(&format!("ipc.{name}")).any(|(i, m)| {
                    !source[i + m.len()..].starts_with(|c: char| c.is_alphanumeric())
                });
                let permission = format!("allow-{}", cmd.replace('_', "-"));
                if called && !allowed.contains(&permission.as_str()) {
                    missing.push(permission);
                }
            }
            missing.sort();
            assert!(missing.is_empty(), "{capability} lacks {missing:?}");
        }
    }

    #[test]
    fn the_main_window_has_the_unified_title_bar() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let conf: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("tauri.conf.json")).unwrap())
                .unwrap();
        let main = conf["app"]["windows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|w| w["label"] == "main")
            .unwrap();
        assert_eq!(main["titleBarStyle"], "Overlay");
        assert_eq!(main["hiddenTitle"], true);
        assert_eq!(
            main["trafficLightPosition"],
            serde_json::json!({ "x": 16, "y": 24 })
        );
        let caps: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(dir.join("capabilities/main.json")).unwrap(),
        )
        .unwrap();
        let perms: Vec<&str> = caps["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p.as_str())
            .collect();
        for p in [
            "core:window:allow-start-dragging",
            "core:window:allow-internal-toggle-maximize",
        ] {
            assert!(perms.contains(&p), "{p}");
        }
    }

    #[test]
    fn help_urls() {
        assert_eq!(
            super::help_url(super::HelpPage::Readme),
            "https://github.com/persimmon-app/persimmon#readme"
        );
        assert_eq!(
            super::help_url(super::HelpPage::Install),
            "https://github.com/persimmon-app/persimmon#installing"
        );
    }

    #[test]
    fn sources_url_names_this_version() {
        assert_eq!(
            super::sources_url("0.2.0"),
            "https://github.com/persimmon-app/persimmon/releases/tag/v0.2.0"
        );
    }
}
