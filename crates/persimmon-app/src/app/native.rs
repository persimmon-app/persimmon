// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Persimmon contributors

//! The native drag layer in the app (spec D3, D4, D5): the floating drop
//! panel and wheel, Photos originals arriving as rows, and Finder's
//! Services.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use persimmon_mac::panel::PanelLevel;
use persimmon_mac::promises::{PromiseEvent, ReceiveCause};
use persimmon_mac::services::{Service, ServiceRequest};
use tauri::{AppHandle, Emitter, Manager};

use super::{AppState, attention, change_settings, emit_note, emit_rows, lock, show_main, wheel};
use crate::history::{Batch, Source};
use crate::notice::{Notice, NoticeKind};
use crate::queue::{Queue, ReceiveFailure, Received, Recipe, RowId, RowState, RowView};
use crate::watch::burst::{counts, failed_line};

/// After this long, a file still coming from Photos is downloading from
/// iCloud.
const SLOW: Duration = Duration::from_secs(2);

/// Where promised files are written: `cache` is `~/Library/Caches`.
pub(super) fn staging_dir(cache: &Path) -> PathBuf {
    cache.join("Persimmon").join("promised")
}

/// What a Services request adds: the paths as a drop adds them.
pub(super) fn add_service_paths(
    queue: &mut Queue,
    paths: &[PathBuf],
    recipe: &Recipe,
) -> Vec<RowView> {
    queue.add_with(paths, recipe)
}

/// What a Finder or wheel batch with failures says when the window isn't
/// in front (spec D9, UI-37); `None` for any other batch.
pub(super) fn failure_note(batch: &Batch) -> Option<Notice> {
    let subtitle = match batch.source {
        Source::Finder => "Finder",
        Source::Wheel => "Wheel",
        _ => return None,
    };
    let c = counts(&batch.items);
    if c.failed == 0 {
        return None;
    }
    let body = if c.n == 1 {
        failed_line(&batch.items[0])?
    } else {
        let mut body = format!("{} of {} converted · {} failed", c.done, c.n, c.failed);
        if c.stopped > 0 {
            body += &format!(" · {} stopped", c.stopped);
        }
        body + " — see History"
    };
    Some(Notice {
        subtitle: subtitle.into(),
        body,
        kind: NoticeKind::Failed,
        reveal: None,
    })
}

/// Where a file that needs the person came from, as its notification's
/// subtitle; "" for the window, which the person is looking at.
pub(super) fn origin_label(origin: Origin) -> &'static str {
    match origin {
        Origin::Panel => "Drop window",
        Origin::Wheel => "Wheel",
        Origin::Window => "",
    }
}

/// A file from the wheel or the drop window that waits for a format
/// (UI-34).
pub(super) fn held_notice(name: &str, origin: Origin) -> Notice {
    Notice {
        subtitle: origin_label(origin).into(),
        body: format!("{name} is waiting for a format"),
        kind: NoticeKind::Open,
        reveal: None,
    }
}

/// The one notice for files from `origin` that wait for a format, and the
/// row it points at: one file by its name, more by their count, pointing
/// at the first. `None` when none wait.
pub(super) fn held_attention(held: &[(RowId, String)], origin: Origin) -> Option<(RowId, Notice)> {
    let (first, name) = held.first()?;
    let notice = if held.len() == 1 {
        held_notice(name, origin)
    } else {
        Notice {
            body: format!("{} files are waiting for a format", held.len()),
            ..held_notice(name, origin)
        }
    };
    Some((*first, notice))
}

/// A promised file that never came (UI-34, UI-46).
pub(super) fn unarrived_notice(
    name: &str,
    cause: ReceiveFailure,
    photos: bool,
    origin: Origin,
) -> Notice {
    let clause = match cause {
        ReceiveFailure::NoSpace => "the disk is full",
        ReceiveFailure::Network if photos => "Photos couldn’t download it from iCloud",
        _ => "it couldn’t be received",
    };
    Notice {
        subtitle: origin_label(origin).into(),
        body: format!("{name} didn’t arrive — {clause}"),
        kind: NoticeKind::Open,
        reveal: None,
    }
}

/// Which overlay a promised file was dropped on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Origin {
    /// The main window: the file waits for Start.
    Window,
    /// The drop panel: the file starts as it arrives.
    Panel,
    /// The wheel: the segment it landed on decides.
    Wheel,
}

/// The tag a batch started from `origin` gets in History (UI-30).
pub(super) fn source_for(origin: Origin) -> Source {
    match origin {
        Origin::Window => Source::Window,
        Origin::Panel => Source::Drop,
        Origin::Wheel => Source::Wheel,
    }
}

/// The folder promised files arrive in, once the overlays are installed.
static STAGING: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Where promised files (Photos, Mail) arrive. It is emptied at each
/// launch, so History can't retry what came from there.
pub(super) fn staging() -> Option<&'static Path> {
    STAGING.get().map(PathBuf::as_path)
}

/// A promised file's progress, from the overlay of `origin`.
pub(super) fn on_promise(app: &AppHandle, event: PromiseEvent, origin: Origin) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    match event {
        PromiseEvent::Started {
            item,
            name,
            photos,
            at,
        } => {
            let id = if origin == Origin::Wheel {
                wheel::on_promise_started(app, item, name, photos, at);
                lock(&state.receiving).get(&item).copied()
            } else {
                let recipe = state.recipe();
                let view = state.queue().add_receiving(
                    name.as_deref().unwrap_or(""),
                    &recipe,
                    origin == Origin::Panel,
                    photos,
                    None,
                );
                let id = view.id;
                lock(&state.receiving).insert(item, id);
                emit_rows(app, &[view]);
                // The panel confirms "N added" for promised files too (UI-15).
                if origin == Origin::Panel {
                    let _ = app.emit_to("drop", "panel-added", 1usize);
                }
                Some(id)
            };
            let Some(id) = id else {
                return;
            };
            let app = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(SLOW);
                if let Some(state) = app.try_state::<AppState>() {
                    let slow = state.queue().slow(id);
                    if let Some(view) = slow {
                        emit_rows(&app, &[view]);
                    }
                }
            });
        }
        PromiseEvent::Hover { inside, photos } => {
            // Only the drop panel lights: the main window shows its own
            // drop target, and the wheel lights its segments.
            if origin == Origin::Panel {
                let _ = app.emit_to("drop", "drop-hover", DropHover { inside, photos });
            }
        }
        PromiseEvent::Arrived { item, path } => {
            let id = lock(&state.receiving).remove(&item);
            let received = id.map(|id| state.queue().received(id, &path));
            match received {
                Some(Received::Queued { view, start }) => {
                    if view.held && origin != Origin::Window {
                        attention(app, view.id, &held_notice(&view.name, origin));
                    }
                    emit_rows(app, &[*view]);
                    if start {
                        state.runner.start_from(source_for(origin));
                    }
                }
                // Cancelled meanwhile, or an extra file from one promise:
                // not wanted.
                _ => discard(&path),
            }
        }
        PromiseEvent::Failed {
            item,
            reason,
            cause,
        } => {
            let id = lock(&state.receiving).remove(&item);
            let cause = match cause {
                ReceiveCause::NoSpace => ReceiveFailure::NoSpace,
                ReceiveCause::Network => ReceiveFailure::Network,
                ReceiveCause::Other => ReceiveFailure::Other,
            };
            let (photos, failed) = match id {
                Some(id) => {
                    let mut queue = state.queue();
                    let photos = queue.get(id).is_some_and(|v| {
                        matches!(v.state, RowState::Receiving { photos: true, .. })
                    });
                    (photos, queue.receive_failed(id, cause, &reason))
                }
                None => (false, None),
            };
            if let Some(view) = failed {
                if origin != Origin::Window {
                    let notice = unarrived_notice(&view.name, cause, photos, origin);
                    attention(app, view.id, &notice);
                }
                emit_rows(app, &[view]);
            }
        }
    }
}

/// Remove an unwanted promised file, and its staging folder once that's
/// empty: one promise can bring several files, and the others may be rows.
pub(super) fn discard(path: &Path) {
    let _ = std::fs::remove_file(path);
    if let Some(folder) = path.parent() {
        // Fails, and so does nothing, while the folder still holds a file.
        let _ = std::fs::remove_dir(folder);
    }
}

/// A Services request from Finder: Open adds the files and shows the
/// window; Convert shows the wheel at the pointer (spec D3), or, with no
/// wheel to show, adds them and starts at once.
pub(super) fn on_service(app: &AppHandle, request: ServiceRequest) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    if request.service == Service::Convert && wheel::show_for(app, &request.paths) {
        return;
    }
    let recipe = state.recipe();
    let (rows, note) = {
        let mut queue = state.queue();
        (
            add_service_paths(&mut queue, &request.paths, &recipe),
            queue.take_note(),
        )
    };
    emit_rows(app, &rows);
    emit_note(app, note);
    match request.service {
        Service::Open => show_main(app),
        Service::Convert => state.runner.start_from(Source::Finder),
    }
}

/// `drop-hover`'s payload: a drag of promised files over the drop panel.
#[derive(Debug, Clone, serde::Serialize)]
struct DropHover {
    inside: bool,
    photos: bool,
}

/// The grip across the drop panel's top, in points.
const GRIP: f64 = 14.0;
/// How long the drop panel rests before where it was moved is saved.
const SETTLE: Duration = Duration::from_millis(500);
/// The drop panel's latest move (where to, and when) while one thread
/// waits for it to rest; `None` when no thread waits.
static MOVED: Mutex<Option<((f64, f64), Instant)>> = Mutex::new(None);

/// The drop panel's grip and its place: where it was last moved to, if
/// that's still on a screen, and saved again as it's moved (UI-51). Main
/// thread only.
fn place_drop_panel(app: &AppHandle) -> Result<(), String> {
    use persimmon_mac::panel;
    if !panel::add_grip("drop", GRIP)? {
        return Ok(());
    }
    let saved = app
        .try_state::<AppState>()
        .and_then(|s| lock(&s.settings).drop_origin);
    if let Some(origin) = saved {
        panel::move_panel("drop", origin)?;
    }
    let app = app.clone();
    panel::on_moved("drop", move |origin| remember_drop_origin(&app, origin))?;
    Ok(())
}

/// Save where the drop panel was moved to, once it has rested. One
/// thread waits however many moves a drag makes.
fn remember_drop_origin(app: &AppHandle, origin: (f64, f64)) {
    if lock(&MOVED).replace((origin, Instant::now())).is_some() {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let origin = loop {
            let wait = {
                let mut moved = lock(&MOVED);
                let Some((origin, at)) = *moved else {
                    return;
                };
                match SETTLE.checked_sub(at.elapsed()) {
                    Some(wait) if !wait.is_zero() => wait,
                    _ => {
                        *moved = None;
                        break origin;
                    }
                }
            };
            std::thread::sleep(wait);
        };
        if let Some(state) = app.try_state::<AppState>() {
            change_settings(&app, &state, |s| s.drop_origin = Some(origin));
        }
    });
}

/// Set up the native layer: an empty staging folder, the floating drop
/// panel, Photos' promises in both windows, and Finder's Services. Runs on
/// the main thread; a piece that can't be set up is reported and skipped.
pub(super) fn install(app: &AppHandle, staging: &Path) {
    persimmon_mac::promises::clear_staging(staging);
    let _ = STAGING.set(staging.to_path_buf());
    let report = |what: &str, r: Result<(), String>| {
        if let Err(e) = r {
            eprintln!("persimmon: couldn't set up {what}: {e}");
        }
    };
    for (label, origin) in [
        ("main", Origin::Window),
        ("drop", Origin::Panel),
        ("wheel", Origin::Wheel),
    ] {
        if let Some(window) = app.get_webview_window(label) {
            let app = app.clone();
            report(
                "Photos drops",
                persimmon_mac::promises::install_overlay(
                    &window,
                    staging.to_path_buf(),
                    move |event| on_promise(&app, event, origin),
                ),
            );
        }
    }
    // After the overlays: each window's overlay moves into its panel with
    // its webview.
    for (label, what, level) in [
        ("drop", "the drop panel", PanelLevel::Floating),
        ("wheel", "the wheel", PanelLevel::Status),
    ] {
        if let Some(window) = app.get_webview_window(label) {
            report(
                what,
                persimmon_mac::panel::adopt_as_panel(&window, label, label == "wheel", level),
            );
        }
    }
    report("the drop panel's grip", place_drop_panel(app));
    let on = app
        .try_state::<AppState>()
        .is_some_and(|s| lock(&s.settings).wheel);
    if on {
        wheel::apply(app, true);
    }
    let app = app.clone();
    report(
        "Finder's Services",
        persimmon_mac::services::install(move |request| on_service(&app, request)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::{Batch, Item, ItemOutcome, Source};
    use persimmon_core::error::ErrorCode;

    /// Held files ask for attention once: one file by its name, more by
    /// their count, pointing at the first (UI-34).
    #[test]
    fn held_files_ask_once() {
        assert!(held_attention(&[], Origin::Wheel).is_none());
        let (id, one) = held_attention(&[(4, "song.mp3".into())], Origin::Wheel).unwrap();
        assert_eq!(id, 4);
        assert_eq!(one.body, "song.mp3 is waiting for a format");
        assert_eq!(one.subtitle, "Wheel");
        let many: Vec<(RowId, String)> = (7..27).map(|i| (i, format!("{i}.mp3"))).collect();
        let (id, note) = held_attention(&many, Origin::Wheel).unwrap();
        assert_eq!(id, 7);
        assert_eq!(note.body, "20 files are waiting for a format");
        assert_eq!(note.kind, NoticeKind::Open);
    }

    /// A batch is tagged with where its files were dropped: the main
    /// window, the drop panel or the wheel (UI-30).
    #[test]
    fn a_start_is_tagged_where_it_came_from() {
        assert_eq!(source_for(Origin::Window), Source::Window);
        assert_eq!(source_for(Origin::Panel), Source::Drop);
        assert_eq!(source_for(Origin::Wheel), Source::Wheel);
    }
    use crate::queue::{Queue, QueueMode, Recipe, RowState};
    use persimmon_core::output::OutputPolicy;
    use persimmon_core::registry::Registry;
    use std::path::PathBuf;

    /// One promise can bring several files into its folder (a Live Photo,
    /// RAW and JPEG): an unwanted one goes alone, never the folder with a
    /// file another row still needs.
    #[test]
    fn an_unwanted_file_goes_alone() {
        let d =
            std::env::temp_dir().join(format!("prsm-app-native-discard-{}", std::process::id()));
        let folder = d.join("1-1");
        std::fs::create_dir_all(&folder).unwrap();
        let (kept, unwanted) = (folder.join("IMG.HEIC"), folder.join("IMG.MOV"));
        std::fs::write(&kept, b"photo").unwrap();
        std::fs::write(&unwanted, b"video").unwrap();
        discard(&unwanted);
        assert!(!unwanted.exists());
        assert!(kept.exists(), "another file in the folder was removed");
        discard(&kept);
        assert!(!folder.exists(), "an emptied folder stays behind");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn staging_lives_in_caches() {
        assert_eq!(
            staging_dir(std::path::Path::new("/c")),
            PathBuf::from("/c/Persimmon/promised")
        );
    }

    #[test]
    fn a_service_request_adds_like_a_drop() {
        let d =
            std::env::temp_dir().join(format!("prsm-app-native-service-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("folder")).unwrap();
        for p in ["a.png", "folder/b.png", "folder/c.png"] {
            std::fs::write(d.join(p), persimmon_corpus::PNG_1X1).unwrap();
        }
        let preview = d.join("Photos Library.photoslibrary/resources/x.png");
        std::fs::create_dir_all(preview.parent().unwrap()).unwrap();
        std::fs::write(&preview, persimmon_corpus::PNG_1X1).unwrap();
        let mut q = Queue::new(Registry::builtin(), OutputPolicy::default());
        let rows = add_service_paths(
            &mut q,
            &[d.join("a.png"), d.join("folder"), preview.clone()],
            &Recipe::Mode(QueueMode::Convert),
        );
        assert_eq!(rows.len(), 4);
        assert_eq!(
            rows.iter().filter(|r| r.state == RowState::Queued).count(),
            3
        );
        let refused = rows.iter().find(|r| r.path == preview).unwrap();
        let RowState::Failed { error } = &refused.state else {
            panic!("{refused:?}")
        };
        assert_eq!(error.reason, "This is Photos' preview, not your original");
        let _ = std::fs::remove_dir_all(&d);
    }

    fn batch(source: Source, outcomes: &[bool]) -> Batch {
        let items = outcomes
            .iter()
            .map(|ok| Item {
                inputs: vec![PathBuf::from("/x/a.png")],
                output: None,
                output_size: None,
                output_mtime: None,
                size: 1,
                outcome: if *ok {
                    ItemOutcome::Done
                } else {
                    ItemOutcome::Failed {
                        error: crate::wording::app_error(
                            persimmon_core::error::ErrorCode::CorruptInput,
                            std::path::Path::new("/x/a.png"),
                            "it's damaged",
                            None,
                        ),
                    }
                },
                undone: false,
                to: None,
                mode: None,
                moved: None,
                restored: false,
                note: None,
            })
            .collect();
        Batch {
            id: "b".into(),
            started: 1,
            finished: 2,
            source,
            preset: None,
            mode: QueueMode::Convert,
            items,
            undone: false,
            rule: None,
            folder: None,
        }
    }

    #[test]
    fn a_finder_or_wheel_batch_with_failures_has_a_note() {
        for (source, word) in [(Source::Finder, "Finder"), (Source::Wheel, "Wheel")] {
            let n = failure_note(&batch(source, &[true, true, false])).unwrap();
            assert_eq!(n.subtitle, word);
            assert_eq!(n.body, "2 of 3 converted · 1 failed — see History");
            assert_eq!(n.kind, NoticeKind::Failed);
            assert_eq!(failure_note(&batch(source, &[true, true])), None);
        }
        assert_eq!(failure_note(&batch(Source::Window, &[true, false])), None);
    }

    #[test]
    fn a_held_file_asks_for_a_format() {
        let n = held_notice("song.mp3", Origin::Wheel);
        assert_eq!(n.subtitle, "Wheel");
        assert_eq!(n.body, "song.mp3 is waiting for a format");
        assert_eq!(n.kind, NoticeKind::Open);
        assert_eq!(n.reveal, None);
    }

    #[test]
    fn an_unarrived_photo_says_why() {
        let n = unarrived_notice(
            "IMG_0901.HEIC",
            ReceiveFailure::NoSpace,
            true,
            Origin::Panel,
        );
        assert_eq!(n.subtitle, "Drop window");
        assert_eq!(n.body, "IMG_0901.HEIC didn’t arrive — the disk is full");
        assert_eq!(n.kind, NoticeKind::Open);
        assert_eq!(
            unarrived_notice("a.pdf", ReceiveFailure::Other, false, Origin::Wheel).body,
            "a.pdf didn’t arrive — it couldn’t be received"
        );
    }

    #[test]
    fn an_icloud_failure_names_photos() {
        assert_eq!(
            unarrived_notice(
                "IMG_0901.HEIC",
                ReceiveFailure::Network,
                true,
                Origin::Wheel
            )
            .body,
            "IMG_0901.HEIC didn’t arrive — Photos couldn’t download it from iCloud"
        );
        assert_eq!(
            unarrived_notice("a.pdf", ReceiveFailure::Network, false, Origin::Wheel).body,
            "a.pdf didn’t arrive — it couldn’t be received"
        );
    }

    #[test]
    fn only_the_overlays_ask_for_attention() {
        assert_eq!(origin_label(Origin::Panel), "Drop window");
        assert_eq!(origin_label(Origin::Wheel), "Wheel");
        assert_eq!(origin_label(Origin::Window), "");
    }

    #[test]
    fn one_failure_from_the_wheel_is_named() {
        let mut b = batch(Source::Wheel, &[false]);
        b.items[0].inputs = vec![PathBuf::from("/in/interview.mov")];
        if let ItemOutcome::Failed { error } = &mut b.items[0].outcome {
            error.code = ErrorCode::UnsupportedConversion;
        }
        let n = failure_note(&b).unwrap();
        assert_eq!(n.subtitle, "Wheel");
        assert_eq!(
            n.body,
            "interview.mov couldn’t be converted — it can’t become that format"
        );
        assert_eq!(n.kind, NoticeKind::Failed);
    }

    #[test]
    fn several_failures_point_to_history() {
        let n = failure_note(&batch(Source::Finder, &[true, true, true, false, false])).unwrap();
        assert_eq!(n.subtitle, "Finder");
        assert_eq!(n.body, "3 of 5 converted · 2 failed — see History");
    }

    #[test]
    fn a_finder_batch_counts_stopped_apart() {
        let mut b = batch(Source::Finder, &[true, true, true, false, false]);
        b.items[4].outcome = ItemOutcome::Cancelled;
        assert_eq!(
            failure_note(&b).unwrap().body,
            "3 of 5 converted · 1 failed · 1 stopped — see History"
        );
    }
}
