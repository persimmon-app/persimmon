// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Persimmon contributors

//! The wheel in the app (spec D4, D3): what it offers for the dragged
//! files, and what a drop or a click on it means.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use persimmon_core::format::FormatId;
use persimmon_core::inputs::{expand_folder, is_package};
use persimmon_core::registry::{Operation, Registry};
use persimmon_mac::gesture::{Gesture, READ_BEFORE_DROP};
use tauri::{AppHandle, Emitter, Manager};

use super::{AppState, attention, change_settings, emit_note, emit_rows, lock, native, show_main};
use crate::history::Source;
use crate::queue::{AddNote, Queue, QueueMode, Recipe, RowView};
use crate::settings::Settings;
use crate::wheel::{self as geometry, Hit, HubText, count};

/// Whether the wheel's formats are the files' own (UI-35).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OfferState {
    Ready,
    /// The files are being read: the recent formats stand in.
    Reading,
    /// Nothing fits every file: the ring is dimmed, and a drop queues.
    Dimmed,
}

/// What the wheel offers for a drag: its files, the formats they can all
/// become, the hub's text, and whether those formats are the files' own.
#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    pub files: Vec<PathBuf>,
    pub formats: Vec<FormatId>,
    pub hub: HubText,
    pub state: OfferState,
}

/// What a drop or a click on the wheel means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// Convert to this format, and start.
    Convert(FormatId),
    /// Add to the queue and show the window, without starting.
    Queue,
    Cancel,
}

/// The offer for `paths`: each file detected, a folder counted by the
/// files a drop would add from it, subfolders too. A file nothing can read leaves the
/// files nothing in common.
pub fn offer(reg: &Registry, paths: &[PathBuf], recent: &[FormatId]) -> Offer {
    let detect = |p: &Path| {
        persimmon_core::detect::detect(p, reg.formats())
            .ok()
            .map(|d| d.format)
    };
    let mut found: Vec<Option<FormatId>> = Vec::new();
    for p in paths {
        if p.is_dir() && !is_package(p) {
            if let Ok(folder) = expand_folder(reg, Operation::Convert, None, p, true) {
                found.extend(folder.files.iter().map(|f| detect(f)));
            }
        } else {
            found.push(detect(p));
        }
    }
    let read = found
        .iter()
        .copied()
        .collect::<Option<Vec<_>>>()
        .filter(|ids| !ids.is_empty());
    let formats = read
        .as_ref()
        .map(|ids| geometry::formats(reg, ids, recent))
        .unwrap_or_default();
    match read {
        Some(ids) if !formats.is_empty() => Offer {
            files: paths.to_vec(),
            formats,
            hub: geometry::hub(reg, &ids),
            state: OfferState::Ready,
        },
        // Nothing in common, nothing read, or some read and some not.
        _ => Offer {
            files: paths.to_vec(),
            formats: Vec::new(),
            hub: HubText::new("NOTHING FITS", &count(found.len())),
            state: OfferState::Dimmed,
        },
    }
}

/// The format a promised file's declared type (its UTI) names, for the
/// kinds Persimmon converts; `None` for any other.
pub fn format_for_type(uti: &str) -> Option<FormatId> {
    use FormatId::*;
    Some(match uti {
        "public.heic" | "public.heif" => Heic,
        "public.jpeg" => Jpeg,
        "public.png" => Png,
        "public.tiff" => Tiff,
        "com.compuserve.gif" => Gif,
        "org.webmproject.webp" => Webp,
        "public.avif" => Avif,
        "com.apple.quicktime-movie" => Mov,
        "public.mpeg-4" => Mp4,
        "public.mp3" => Mp3,
        "com.apple.m4a-audio" | "public.mpeg-4-audio" => M4a,
        "com.microsoft.bmp" => Bmp,
        "org.webmproject.webm" => Webm,
        "public.avi" => Avi,
        "org.xiph.flac" => Flac,
        // A `.tgz`; plain gzip (`org.gnu.gnu-zip-archive`) may hold
        // anything, so it stays unguessed.
        "org.gnu.gnu-zip-tar-archive" => TarGz,
        "com.microsoft.waveform-audio" => Wav,
        "com.adobe.pdf" => Pdf,
        "public.zip-archive" => Zip,
        _ => return None,
    })
}

/// The offer for promised files alone, which can't be read before they
/// arrive, by the types they declare (UI-42): what those can become,
/// recent formats first. A type it can't tell queues them all, unguessed.
pub fn promised(reg: &Registry, types: &[String], recent: &[FormatId]) -> Offer {
    let known = types
        .iter()
        .map(|t| format_for_type(t))
        .collect::<Option<Vec<_>>>()
        .filter(|ids| !ids.is_empty());
    let Some(ids) = known else {
        return Offer {
            files: Vec::new(),
            formats: Vec::new(),
            hub: HubText::new("ADD TO QUEUE", &count(types.len())),
            state: OfferState::Dimmed,
        };
    };
    let formats = geometry::formats(reg, &ids, recent);
    if formats.is_empty() {
        // Told apart, but with nothing in common: as a drop of files.
        return Offer {
            files: Vec::new(),
            formats,
            hub: HubText::new("NOTHING FITS", &count(ids.len())),
            state: OfferState::Dimmed,
        };
    }
    Offer {
        files: Vec::new(),
        formats,
        hub: geometry::hub(reg, &ids),
        state: OfferState::Ready,
    }
}

/// What shows while the files are still being read (UI-35): the recent
/// formats, at most six, and READING over their count. Opens nothing, so it
/// can run inside the event monitor.
pub fn placeholder(paths: &[PathBuf], recent: &[FormatId]) -> Offer {
    Offer {
        files: paths.to_vec(),
        formats: recent.iter().copied().take(geometry::SEGMENTS).collect(),
        hub: HubText::new("READING", &count(paths.len())),
        state: OfferState::Reading,
    }
}

/// What landing at `hit` means for `offer` (UI-35): the hub queues; a
/// segment converts, unless nothing fits; the ring of a wheel that's
/// reading or dimmed queues. Outside cancels.
pub fn decide(offer: &Offer, hit: Hit) -> Choice {
    let ready = offer.state == OfferState::Ready;
    match hit {
        Hit::Hub => Choice::Queue,
        _ if offer.state == OfferState::Dimmed && hit != Hit::Outside => Choice::Queue,
        Hit::Format(i) => offer
            .formats
            .get(i)
            .map_or(Choice::Cancel, |&t| Choice::Convert(t)),
        Hit::Ring if !ready => Choice::Queue,
        Hit::Ring | Hit::Outside => Choice::Cancel,
    }
}

/// How long the wheel shows the choice it took before it goes (UI-40).
pub const CONFIRM: Duration = Duration::from_millis(600);

/// The choice the wheel took, shown before it goes: the segment picked
/// (none for the hub), and ADDED over the files' count.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Confirm {
    pub index: Option<usize>,
    pub hub: HubText,
}

/// What the wheel shows for `choice` on `offer`, for `files` files; `None`
/// for a cancel, which hides at once.
pub fn confirmation(offer: &Offer, choice: Choice, files: usize) -> Option<Confirm> {
    let index = match choice {
        Choice::Convert(t) => offer.formats.iter().position(|&f| f == t),
        Choice::Queue => None,
        Choice::Cancel => return None,
    };
    // Nothing new was added (all already queued): nothing to confirm.
    if files == 0 {
        return None;
    }
    Some(Confirm {
        index,
        hub: HubText::new("ADDED", &count(files)),
    })
}

/// Show `choice`'s confirmation, then hide after [`CONFIRM`] unless the
/// wheel showed again meanwhile; a cancel hides at once.
fn confirm_then_hide(app: &AppHandle, offer: &Offer, choice: Choice, files: usize) {
    let Some(confirm) = confirmation(offer, choice, files) else {
        hide_now(app);
        return;
    };
    let shown = SHOWN.load(Ordering::SeqCst);
    CONFIRMING.store(shown, Ordering::SeqCst);
    let _ = app.emit_to("wheel", "wheel-confirm", &confirm);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(CONFIRM);
        hide(&app, shown);
    });
}

/// Whether a close from the wheel's window (a blur, Esc) hides it: not
/// while the showing `shown` is being confirmed.
pub fn blur_hides(confirming: u64, shown: u64) -> bool {
    confirming != shown
}

/// A click from the wheel's window: a segment, the hub (`None`), or `-1`.
pub fn pick_hit(index: Option<i64>) -> Hit {
    match index {
        None => Hit::Hub,
        Some(i) if i >= 0 => Hit::Format(i as usize),
        Some(_) => Hit::Outside,
    }
}

/// What a drop on the hub adds to (UI-41): the mode's verb, or the
/// preset's name, in capitals.
pub fn queue_label(recipe: &Recipe) -> String {
    match recipe {
        Recipe::Mode(QueueMode::Convert) => "CONVERT".into(),
        Recipe::Mode(QueueMode::Compress) => "COMPRESS".into(),
        Recipe::Mode(QueueMode::Extract) => "EXTRACT".into(),
        Recipe::Mode(QueueMode::Combine) => "COMBINE".into(),
        Recipe::Preset(p) => p.name.to_uppercase(),
    }
}

/// `t` was picked on the wheel: it leads the wheel next time.
pub fn chosen(settings: &mut Settings, t: FormatId) {
    geometry::remember(&mut settings.wheel_recent, t);
}

/// The wheel's switch: `true` when turning it on should ask for
/// notifications now (spec D9: once, at the first watch rule or the
/// wheel, whichever comes first).
pub fn switch(settings: &mut Settings, on: bool) -> bool {
    settings.wheel = on;
    let ask = on && !settings.notifications_asked;
    if ask {
        settings.notifications_asked = true;
    }
    ask
}

/// The wheel between showing and a drop or a click.
#[derive(Debug, Default)]
pub(super) struct WheelState {
    offer: Option<Offer>,
    /// Shown by Convert with Persimmon: it waits for a click.
    click: bool,
    /// What last lit under a drag's pointer.
    hover: Option<Hit>,
    /// Promised files this showing has taken so far.
    added: usize,
    /// Whether a drop lands where it falls: false when an edge moved the
    /// wheel off the pointer, until the pointer moves (UI-42).
    armed: bool,
    /// The pointer when it showed, in AppKit's screen points.
    shown_at: (f64, f64),
    /// The showing (see [`SHOWN`]) whose offer this is.
    showing: u64,
}

/// Whether the files read for showing `shown` may still be drawn, with
/// `current` the latest showing: only while that showing still waits.
fn may_draw(wheel: &WheelState, shown: u64, current: u64) -> bool {
    current == shown && wheel.showing == shown && wheel.offer.is_some()
}

/// Showing `shown` was hidden: it waits for nothing more. A newer showing
/// keeps its offer.
fn hidden(wheel: &mut WheelState, shown: u64) {
    if wheel.showing == shown {
        wheel.offer = None;
        wheel.click = false;
    }
}

/// The panel's centre that puts the circle's centre on `at`, for a panel
/// `height` points tall: the circle sits at its top, the hint below. In
/// AppKit's points, y up.
pub fn wheel_centre(at: (f64, f64), height: f64) -> (f64, f64) {
    (at.0, at.1 - (height - geometry::SIZE) / 2.0)
}

/// How far the pointer moves before a wheel an edge moved lights again.
const ARMING: f64 = 4.0;

/// Whether the pointer, shown at `shown_at` and now at `now`, has moved
/// more than [`ARMING`] points.
pub fn arms(shown_at: (f64, f64), now: (f64, f64)) -> bool {
    (now.0 - shown_at.0).hypot(now.1 - shown_at.1) > ARMING
}

/// Where a drop lands: on the hub (the queue) while the wheel isn't armed,
/// since the pointer hasn't moved to what it lies over (ruling 8).
pub fn landing(hit: Hit, armed: bool) -> Hit {
    if armed { hit } else { Hit::Hub }
}

/// `at`, in AppKit's screen points (y up), as a point in a window whose
/// frame is `(x, y, width, height)`, from its top left (y down).
pub fn local_point(at: (f64, f64), frame: (f64, f64, f64, f64)) -> (f64, f64) {
    let (x, y, _, height) = frame;
    (at.0 - x, y + height - at.1)
}

/// What lights under the pointer at `at`, for a wheel whose window has
/// `frame`: a segment of `n` or the hub; `None` outside the ring.
pub fn hover(at: (f64, f64), frame: (f64, f64, f64, f64), n: usize) -> Option<Hit> {
    let (x, y) = local_point(at, frame);
    match geometry::hit(x, y, n) {
        Hit::Outside => None,
        hit => Some(hit),
    }
}

/// `wheel-hover`'s payload: a segment's index, "hub", or null.
pub fn hover_payload(hit: Option<Hit>) -> serde_json::Value {
    match hit {
        Some(Hit::Format(i)) => serde_json::json!(i),
        Some(Hit::Hub) => serde_json::json!("hub"),
        _ => serde_json::Value::Null,
    }
}

/// Each showing's number, so a late hide never hides a newer showing.
static SHOWN: AtomicU64 = AtomicU64::new(0);
/// The showing whose choice is being confirmed: the drag's end leaves it
/// for [`CONFIRM`] to hide.
static CONFIRMING: AtomicU64 = AtomicU64::new(u64::MAX);

/// What the wheel's window draws: the formats and their hover labels, the
/// hub, what a hub drop adds to, and whether it waits for a click.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct WheelShow<'a> {
    formats: &'a [FormatId],
    labels: Vec<String>,
    hub: &'a HubText,
    queue: String,
    click: bool,
    state: OfferState,
    armed: bool,
}

fn recent(app: &AppHandle) -> Vec<FormatId> {
    app.try_state::<AppState>()
        .map(|s| lock(&s.settings).wheel_recent.clone())
        .unwrap_or_default()
}

/// Hide showing `shown` of the wheel, from any thread, and clear its page
/// and its offer: it never shows the last formats as it comes back. On
/// the main thread, where showings start, a newer showing is left alone.
fn hide(app: &AppHandle, shown: u64) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if SHOWN.load(Ordering::SeqCst) != shown {
            return;
        }
        if let Some(state) = handle.try_state::<AppState>() {
            hidden(&mut lock(&state.wheel), shown);
        }
        let _ = persimmon_mac::panel::set_panel_visible("wheel", false);
        let cleared = WheelShow {
            formats: &[],
            labels: Vec::new(),
            hub: &HubText::new("", ""),
            queue: String::new(),
            click: false,
            state: OfferState::Ready,
            armed: true,
        };
        let _ = handle.emit_to("wheel", "wheel-show", &cleared);
    });
}

/// Hide whatever showing is on screen now.
fn hide_now(app: &AppHandle) {
    hide(app, SHOWN.load(Ordering::SeqCst));
}

/// Show the wheel at `at` (AppKit's screen points) with `offer`; `false`
/// when there's no wheel panel. Main thread only.
fn show(app: &AppHandle, at: (f64, f64), offer: Offer, click: bool) -> bool {
    SHOWN.fetch_add(1, Ordering::SeqCst);
    let Ok(Some((_, _, _, height))) = persimmon_mac::panel::panel_frame("wheel") else {
        return false;
    };
    let centre = wheel_centre(at, height);
    let Ok(Some(landed)) = persimmon_mac::panel::place_panel("wheel", centre) else {
        return false;
    };
    // A click picks what it's on: only a drag's wheel waits to be armed.
    let moved = (landed.0 - centre.0).hypot(landed.1 - centre.1) > 0.5;
    if let Some(state) = app.try_state::<AppState>() {
        let mut wheel = lock(&state.wheel);
        wheel.armed = click || !moved;
        wheel.shown_at = at;
    }
    let shown = SHOWN.load(Ordering::SeqCst);
    let pending = !offer.files.is_empty();
    let files = offer.files.clone();
    // The page hears what to draw before the panel orders front.
    put(
        app,
        if pending {
            placeholder(&files, &recent(app))
        } else {
            offer
        },
        click,
        shown,
        false,
    );
    let _ = persimmon_mac::panel::set_panel_visible("wheel", true);
    if click {
        let _ = persimmon_mac::panel::focus_panel("wheel");
    }
    if pending {
        // Reading the files (and listing folders) can take a while, or
        // start an iCloud download: never in the event monitor.
        let app = app.clone();
        let recent = recent(&app);
        std::thread::spawn(move || {
            let real = self::offer(&Registry::builtin(), &files, &recent);
            // Only while this showing still waits: a drop, a click or a
            // hide before the files were read decided on what was drawn.
            put(&app, real, click, shown, true);
        });
    }
    true
}

/// Draw `offer` for showing `shown` and keep it for the drop or the
/// click. `read`: the files read after it showed, drawn only if that
/// showing still waits ([`may_draw`], checked under the wheel's lock).
fn put(app: &AppHandle, offer: Offer, click: bool, shown: u64, read: bool) {
    let queue = app
        .try_state::<AppState>()
        .map(|s| queue_label(&s.recipe()))
        .unwrap_or_else(|| "CONVERT".into());
    let view = WheelShow {
        formats: &offer.formats,
        labels: offer.formats.iter().map(|&f| geometry::label(f)).collect(),
        hub: &offer.hub,
        queue,
        click,
        state: offer.state,
        armed: true,
    };
    let Some(state) = app.try_state::<AppState>() else {
        let _ = app.emit_to("wheel", "wheel-show", &view);
        return;
    };
    let mut wheel = lock(&state.wheel);
    if read && !may_draw(&wheel, shown, SHOWN.load(Ordering::SeqCst)) {
        return;
    }
    // Armed as `show` placed it, or since: the files read later keep it.
    let view = WheelShow {
        armed: wheel.armed,
        ..view
    };
    let _ = app.emit_to("wheel", "wheel-show", &view);
    *wheel = WheelState {
        offer: Some(offer),
        click,
        hover: None,
        added: 0,
        armed: wheel.armed,
        shown_at: wheel.shown_at,
        showing: shown,
    };
}

/// A ⇧-drag seen anywhere. On the main thread, inside the event monitor:
/// the panel shows before anything else happens (the 100 ms target).
fn on_gesture(app: &AppHandle, gesture: Gesture) {
    match gesture {
        Gesture::Show {
            at,
            files,
            promised: types,
        } => {
            if READ_BEFORE_DROP && !geometry::should_show(files.len(), types.len()) {
                return;
            }
            let reg = Registry::builtin();
            let recent = recent(app);
            let offer = if !files.is_empty() {
                // Read off the main thread once it shows (see `show`).
                placeholder(&files, &recent)
            } else if !types.is_empty() {
                promised(&reg, &types, &recent)
            } else {
                // Nothing read before the drop: the recent formats.
                Offer {
                    files: Vec::new(),
                    formats: recent.iter().copied().take(geometry::SEGMENTS).collect(),
                    hub: HubText::new("⇧ DROP", ""),
                    state: OfferState::Ready,
                }
            };
            show(app, at, offer, false);
        }
        Gesture::Move { at } => {
            // The drag's pointer, whatever it carries: a Photos drag never
            // reaches the wheel's page, so the page can't tell for itself.
            let Some(state) = app.try_state::<AppState>() else {
                return;
            };
            let Ok(Some(frame)) = persimmon_mac::panel::panel_frame("wheel") else {
                return;
            };
            let lit = {
                let mut wheel = lock(&state.wheel);
                let Some(n) = wheel.offer.as_ref().map(|o| o.formats.len()) else {
                    return;
                };
                if !wheel.armed {
                    // Nothing lights before the pointer moves off where an
                    // edge left the wheel.
                    if !arms(wheel.shown_at, at) {
                        return;
                    }
                    wheel.armed = true;
                    let _ = app.emit_to("wheel", "wheel-armed", ());
                }
                let lit = hover(at, frame, n);
                if lit == wheel.hover {
                    return;
                }
                wheel.hover = lit;
                lit
            };
            let _ = app.emit_to("wheel", "wheel-hover", hover_payload(lit));
        }
        Gesture::Hide => {
            // The drop, if it landed on the wheel, may come just after the
            // drag's end: hide a moment later, unless it showed again.
            let shown = SHOWN.load(Ordering::SeqCst);
            let app = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(300));
                let click = app
                    .try_state::<AppState>()
                    .is_some_and(|s| lock(&s.wheel).click);
                let confirming = CONFIRMING.load(Ordering::SeqCst) == shown;
                if !click && !confirming {
                    hide(&app, shown);
                }
            });
        }
    }
}

/// Watch for the ⇧-drag when `on`, else stop. Any thread.
pub(super) fn apply(app: &AppHandle, on: bool) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if on {
            let app = handle.clone();
            if let Err(e) = persimmon_mac::gesture::start(move |g| on_gesture(&app, g)) {
                eprintln!("persimmon: couldn't watch for the wheel's gesture: {e}");
            }
        } else {
            persimmon_mac::gesture::stop();
            let _ = persimmon_mac::panel::set_panel_visible("wheel", false);
        }
    });
}

/// Rows added for a wheel pick: those that start, those held for a
/// format, and the queue's note about the add.
pub struct Added {
    pub rows: Vec<RowView>,
    pub held: Vec<RowView>,
    pub note: Option<AddNote>,
    /// How many files the add brought in, which the confirmation counts.
    pub files: usize,
}

/// Add `paths` to `queue` the way `recipe` says, as the hub does.
pub fn queue_into(queue: &mut Queue, paths: &[PathBuf], recipe: &Recipe) -> Added {
    let before = queue.files();
    let rows = queue.add_with(paths, recipe);
    Added {
        files: queue.files() - before,
        rows,
        held: Vec::new(),
        note: queue.take_note(),
    }
}

/// Add `paths` to `queue` to become `t` (a folder adds the files in it).
/// What can't become `t` waits for a format rather than start as its
/// default (UI-34).
pub fn convert_into(queue: &mut Queue, paths: &[PathBuf], t: FormatId) -> Added {
    let before = queue.files();
    let rows = queue.add_with(paths, &Recipe::Mode(QueueMode::Convert));
    let ids: Vec<_> = rows.iter().map(|r| r.id).collect();
    let mut changed = queue.set_target(&ids, t).changed;
    let held = queue.hold(&ids, t);
    changed.extend(held.iter().cloned());
    let rows = rows
        .into_iter()
        .map(|r| changed.iter().find(|c| c.id == r.id).cloned().unwrap_or(r))
        .collect();
    Added {
        files: queue.files() - before,
        rows,
        held,
        note: queue.take_note(),
    }
}

/// Carry out `choice` for `paths`: converting and starting (tagged
/// `source`), or queueing and showing the window. How many rows it
/// added, which the confirmation counts.
fn act(app: &AppHandle, paths: &[PathBuf], choice: Choice, source: Source) -> usize {
    let Some(state) = app.try_state::<AppState>() else {
        return 0;
    };
    match choice {
        Choice::Convert(t) => {
            let Added {
                rows,
                held,
                note,
                files,
            } = convert_into(&mut state.queue(), paths, t);
            // The rows first, so the window can select the one it's
            // pointed at; held files ask once, however many (UI-34).
            emit_rows(app, &rows);
            emit_note(app, note);
            let held: Vec<_> = held.iter().map(|r| (r.id, r.name.clone())).collect();
            if let Some((id, notice)) = native::held_attention(&held, native::Origin::Wheel) {
                attention(app, id, &notice);
            }
            change_settings(app, &state, |s| chosen(s, t));
            state.runner.start_from(source);
            files
        }
        Choice::Queue => {
            let recipe = state.recipe();
            let Added {
                rows, note, files, ..
            } = queue_into(&mut state.queue(), paths, &recipe);
            emit_rows(app, &rows);
            emit_note(app, note);
            show_main(app);
            files
        }
        Choice::Cancel => 0,
    }
}

/// Whether the wheel's drop lands where it falls (see [`landing`]).
fn armed(app: &AppHandle) -> bool {
    app.try_state::<AppState>()
        .is_none_or(|s| lock(&s.wheel).armed)
}

/// The offer the wheel showed, taken (a drop or a click ends it).
fn take(app: &AppHandle) -> Option<(Offer, bool)> {
    let state = app.try_state::<AppState>()?;
    let mut wheel = lock(&state.wheel);
    let click = wheel.click;
    wheel.click = false;
    wheel.offer.take().map(|o| (o, click))
}

/// Files dropped on the wheel's window at `(x, y)`, its points.
#[tauri::command]
pub(super) fn wheel_drop(app: AppHandle, paths: Vec<PathBuf>, x: f64, y: f64) {
    let armed = armed(&app);
    let shown = take(&app).map(|(o, _)| o);
    let offer = shown.unwrap_or_else(|| offer(&Registry::builtin(), &paths, &recent(&app)));
    let hit = landing(geometry::hit(x, y, offer.formats.len()), armed);
    let choice = decide(&offer, hit);
    let added = act(&app, &paths, choice, Source::Wheel);
    confirm_then_hide(&app, &offer, choice, added);
}

/// What a click from the wheel's window does.
#[derive(Debug, Clone, PartialEq)]
pub enum Pick {
    /// The wheel waited for a click: carry it out, then close.
    Act(Offer, Choice),
    /// A drag's wheel, and a stray `-1`: leave it for the drop.
    Keep(Offer),
    /// Close the wheel.
    Close,
}

/// What a click `index` means for the wheel's state `taken` (its offer,
/// and whether it waits for a click). A drag's wheel gets no real click
/// while the drag goes on, so one means the drag ended unseen.
pub fn on_pick(taken: Option<(Offer, bool)>, index: Option<i64>) -> Pick {
    match taken {
        Some((offer, true)) => {
            let choice = decide(&offer, pick_hit(index));
            Pick::Act(offer, choice)
        }
        Some((offer, false)) if index == Some(-1) => Pick::Keep(offer),
        _ => Pick::Close,
    }
}

/// A click on the wheel: a segment's index, `None` for the hub, `-1` to
/// cancel. Carried out for the wheel Convert with Persimmon showed.
#[tauri::command]
pub(super) fn wheel_pick(app: AppHandle, index: Option<i64>) {
    match on_pick(take(&app), index) {
        Pick::Act(offer, choice) => {
            let added = act(&app, &offer.files, choice, Source::Finder);
            confirm_then_hide(&app, &offer, choice, added);
        }
        Pick::Keep(offer) => {
            if let Some(state) = app.try_state::<AppState>() {
                lock(&state.wheel).offer = Some(offer);
            }
        }
        // The window that Queue brought forward blurs the wheel: its
        // `-1` leaves the confirmation showing.
        Pick::Close
            if !blur_hides(
                CONFIRMING.load(Ordering::SeqCst),
                SHOWN.load(Ordering::SeqCst),
            ) => {}
        Pick::Close => hide_now(&app),
    }
}

/// A promised file dropped on the wheel at `at` (the window's points):
/// a row that waits for it, set to the format it landed on.
pub(super) fn on_promise_started(
    app: &AppHandle,
    item: u64,
    name: Option<String>,
    photos: bool,
    at: Option<(f64, f64)>,
) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let offer = lock(&state.wheel)
        .offer
        .clone()
        .unwrap_or_else(|| promised(&Registry::builtin(), &[], &recent(app)));
    let hit = at.map_or(Hit::Hub, |(x, y)| {
        landing(geometry::hit(x, y, offer.formats.len()), armed(app))
    });
    let choice = decide(&offer, hit);
    let name = name.as_deref().unwrap_or("");
    let view = match choice {
        Choice::Convert(t) => {
            change_settings(app, &state, |s| chosen(s, t));
            state.queue().add_receiving(
                name,
                &Recipe::Mode(QueueMode::Convert),
                true,
                photos,
                Some(t),
            )
        }
        Choice::Queue => {
            let recipe = state.recipe();
            let view = state
                .queue()
                .add_receiving(name, &recipe, false, photos, None);
            show_main(app);
            view
        }
        // Not wanted: when it arrives, nothing is waiting for it.
        Choice::Cancel => {
            hide_now(app);
            return;
        }
    };
    lock(&state.receiving).insert(item, view.id);
    emit_rows(app, &[view]);
    // One promise starts per file: the confirmation counts them.
    let added = {
        let mut wheel = lock(&state.wheel);
        wheel.added += 1;
        wheel.added
    };
    confirm_then_hide(app, &offer, choice, added);
}

/// Show the wheel at the pointer for Finder's selected files (spec D3):
/// it waits for a click. `false` when there's no wheel to show. Main
/// thread only.
pub(super) fn show_for(app: &AppHandle, paths: &[PathBuf]) -> bool {
    show(
        app,
        persimmon_mac::gesture::pointer(),
        placeholder(paths, &recent(app)),
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wheel::Hit;
    use persimmon_core::format::FormatId::*;
    use persimmon_core::registry::Registry;

    fn hub_text(top: &str, bottom: &str) -> HubText {
        HubText {
            top: top.into(),
            bottom: bottom.into(),
        }
    }

    fn mp4_gif() -> Offer {
        Offer {
            files: vec![PathBuf::from("/x/a.mov")],
            formats: vec![Mp4, Gif],
            hub: hub_text("MOV", "1 FILE"),
            state: OfferState::Ready,
        }
    }

    #[test]
    fn a_pick_is_confirmed_in_the_hub() {
        let c = confirmation(&mp4_gif(), Choice::Convert(Gif), 1).unwrap();
        assert_eq!(c.index, Some(1));
        assert_eq!(c.hub, hub_text("ADDED", "1 FILE"));
    }

    #[test]
    fn a_queued_drop_lights_the_hub() {
        let c = confirmation(&mp4_gif(), Choice::Queue, 3).unwrap();
        assert_eq!(c.index, None);
        assert_eq!(c.hub, hub_text("ADDED", "3 FILES"));
    }

    #[test]
    fn format_for_type_knows_what_persimmon_reads() {
        for (uti, f) in [
            ("com.microsoft.bmp", Bmp),
            ("org.webmproject.webm", Webm),
            ("public.avi", Avi),
            ("org.xiph.flac", Flac),
            ("public.mpeg-4-audio", M4a),
            ("org.gnu.gnu-zip-tar-archive", TarGz),
        ] {
            assert_eq!(format_for_type(uti), Some(f), "{uti}");
        }
    }

    /// The click-mode Queue brings the window forward, which blurs the
    /// wheel: that `-1` must not cut its own confirmation short.
    #[test]
    fn a_blur_during_the_confirmation_keeps_the_wheel() {
        assert!(!blur_hides(4, 4));
        assert!(blur_hides(3, 4));
        assert!(blur_hides(u64::MAX, 4));
    }

    /// A dropped folder adds the files in it: the confirmation counts
    /// those rows, not the one path.
    #[test]
    fn a_dropped_folder_confirms_its_files() {
        let dir = std::env::temp_dir().join(format!("prsm-wheel-folder-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for n in ["a.png", "b.png", "c.png"] {
            std::fs::write(dir.join(n), persimmon_corpus::PNG_1X1).unwrap();
        }
        let mut q = crate::queue::Queue::new(
            Registry::builtin(),
            persimmon_core::output::OutputPolicy::default(),
        );
        let added = convert_into(&mut q, std::slice::from_ref(&dir), Jpeg);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(added.files, 3);
        let c = confirmation(&mp4_gif(), Choice::Queue, added.files).unwrap();
        assert_eq!(c.hub, hub_text("ADDED", "3 FILES"));
    }

    /// Combine adds many files to one row: the confirmation counts the
    /// files, and a drop of files already queued confirms nothing.
    #[test]
    fn a_combine_drop_confirms_its_files_and_a_repeat_none() {
        let dir = std::env::temp_dir().join(format!("prsm-wheel-combine-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let paths: Vec<PathBuf> = ["a.png", "b.png", "c.png"]
            .iter()
            .map(|n| dir.join(n))
            .collect();
        for p in &paths {
            std::fs::write(p, persimmon_corpus::PNG_1X1).unwrap();
        }
        let mut q = crate::queue::Queue::new(
            Registry::builtin(),
            persimmon_core::output::OutputPolicy::default(),
        );
        let combine = Recipe::Mode(QueueMode::Combine);
        let first = queue_into(&mut q, &paths, &combine);
        let again = queue_into(&mut q, &paths, &combine);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(first.files, 3);
        assert_eq!(again.files, 0);
        assert_eq!(confirmation(&mp4_gif(), Choice::Queue, 0), None);
    }

    #[test]
    fn a_cancel_is_not_confirmed() {
        assert_eq!(confirmation(&mp4_gif(), Choice::Cancel, 1), None);
        assert_eq!(CONFIRM, Duration::from_millis(600));
    }

    #[test]
    fn the_queue_is_named_by_its_mode_or_preset() {
        assert_eq!(queue_label(&Recipe::Mode(QueueMode::Convert)), "CONVERT");
        assert_eq!(queue_label(&Recipe::Mode(QueueMode::Combine)), "COMBINE");
        let preset = crate::presets::Preset {
            id: "web".into(),
            name: "Web image".into(),
            builtin: false,
            mode: QueueMode::Convert,
            target: Some(Webp),
            options: Default::default(),
        };
        assert_eq!(queue_label(&Recipe::Preset(preset)), "WEB IMAGE");
    }

    #[test]
    fn the_hub_counts_as_hover() {
        let frame = (100.0, 200.0, 320.0, 360.0);
        assert_eq!(hover((260.0, 400.0), frame, 6), Some(Hit::Hub));
        assert_eq!(hover((260.0, 400.0), frame, 0), Some(Hit::Hub));
        assert_eq!(hover((0.0, 0.0), frame, 6), None, "outside");
        assert_eq!(hover_payload(Some(Hit::Format(2))), serde_json::json!(2));
        assert_eq!(hover_payload(Some(Hit::Hub)), serde_json::json!("hub"));
        assert_eq!(hover_payload(None), serde_json::Value::Null);
    }

    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Dir {
            let d =
                std::env::temp_dir().join(format!("prsm-app-wheel-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            Dir(d)
        }
        fn put(&self, name: &str, bytes: &[u8]) -> PathBuf {
            let p = self.0.join(name);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, bytes).unwrap();
            p
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A QuickTime header: enough for detection.
    const MOV: &[u8] = b"\x00\x00\x00\x14ftypqt  \x00\x00\x00\x00qt  ";

    #[test]
    fn an_offer_for_one_video() {
        let d = Dir::new("video");
        let clip = d.put("clip.mov", MOV);
        let offer = offer(&Registry::builtin(), std::slice::from_ref(&clip), &[]);
        assert_eq!(offer.files, [clip]);
        // The spec's six, less MOV itself, which Convert can't make.
        assert_eq!(offer.formats, [Mp4, Gif, Mp3, Webm, M4a, Wav]);
        assert_eq!(offer.hub, hub_text("MOV", "1 FILE"));
    }

    #[test]
    fn a_folder_counts_by_its_files() {
        let d = Dir::new("folder");
        d.put("shots/a.png", &persimmon_corpus::PNG_1X1);
        d.put("shots/b.png", &persimmon_corpus::PNG_1X1);
        d.put("shots/notes.txt", b"plain text");
        let offer = offer(&Registry::builtin(), &[d.0.join("shots")], &[Webp]);
        assert_eq!(offer.hub, hub_text("PNG", "2 FILES"));
        assert_eq!(offer.formats[0], Webp);
    }

    /// The offer counts what a drop would add: subfolders too, so the
    /// formats fit every file that will be converted.
    #[test]
    fn a_folder_offer_counts_its_subfolders_as_a_drop_does() {
        let d = Dir::new("nested");
        d.put("shots/a.png", &persimmon_corpus::PNG_1X1);
        d.put("shots/sub/clip.mov", MOV);
        let offer = offer(&Registry::builtin(), &[d.0.join("shots")], &[]);
        assert_eq!(offer.hub, hub_text("NOTHING FITS", "2 FILES"));
        assert_eq!(offer.state, OfferState::Dimmed);
        assert!(offer.formats.is_empty(), "{:?}", offer.formats);
    }

    #[test]
    fn an_unknown_file_leaves_nothing_in_common() {
        let d = Dir::new("unknown");
        let a = d.put("a.png", &persimmon_corpus::PNG_1X1);
        let b = d.put("b.xyz", b"what is this");
        let offer = offer(&Registry::builtin(), &[a, b], &[]);
        assert!(offer.formats.is_empty());
        assert_eq!(offer.hub, hub_text("NOTHING FITS", "2 FILES"));
        assert_eq!(offer.state, OfferState::Dimmed);
    }

    #[test]
    fn files_with_no_readable_kind_show_their_count() {
        let d = Dir::new("no-kind");
        let a = d.put("a.xyz", b"what is this");
        let o = offer(&Registry::builtin(), &[a], &[]);
        assert_eq!(o.hub, hub_text("NOTHING FITS", "1 FILE"));
        assert_eq!(o.state, OfferState::Dimmed);
        assert_eq!(
            promised(&Registry::builtin(), &["".into()], &[]).hub,
            hub_text("ADD TO QUEUE", "1 FILE")
        );
    }

    #[test]
    fn promises_alone_offer_what_photos_become() {
        let offer = promised(
            &Registry::builtin(),
            &vec!["public.heic".to_string(); 3],
            &[Mp4, Webp],
        );
        assert_eq!(offer.hub, hub_text("HEIC", "3 FILES"));
        assert_eq!(offer.formats[0], Webp, "a photo can't become MP4");
        assert!(offer.formats.contains(&Jpeg));
        assert!(offer.files.is_empty());
    }

    /// What shows at once, inside the event monitor: no file is opened
    /// (a missing one, here, would dim the ring).
    #[test]
    fn a_mail_pdf_offers_what_a_pdf_can_become() {
        let reg = Registry::builtin();
        let o = promised(&reg, &["com.adobe.pdf".into()], &[]);
        assert!(!o.formats.is_empty());
        assert_eq!(o.formats, geometry::formats(&reg, &[Pdf], &[]));
        assert_eq!(o.hub, hub_text("PDF", "1 FILE"));
        assert_eq!(o.state, OfferState::Ready);
    }

    #[test]
    fn a_photo_offers_photo_formats() {
        let reg = Registry::builtin();
        let o = promised(&reg, &["public.heic".into(), "public.jpeg".into()], &[]);
        assert_eq!(o.formats, geometry::formats(&reg, &[Heic, Jpeg], &[]));
        assert_eq!(o.hub, hub_text("IMAGES", "2 FILES"));
        assert_eq!(o.state, OfferState::Ready);
    }

    #[test]
    fn an_unknown_promise_dims_the_ring() {
        for t in ["com.example.thing", ""] {
            let o = promised(&Registry::builtin(), &[t.into()], &[]);
            assert_eq!(o.state, OfferState::Dimmed, "{t:?}");
            assert!(o.formats.is_empty());
            assert_eq!(o.hub, hub_text("ADD TO QUEUE", "1 FILE"));
        }
        // One it can tell and one it can't: still queued, not guessed.
        let o = promised(
            &Registry::builtin(),
            &["public.png".into(), "com.example.thing".into()],
            &[],
        );
        assert_eq!(o.hub, hub_text("ADD TO QUEUE", "2 FILES"));
    }

    #[test]
    fn a_promise_type_names_its_format() {
        let table = [
            ("public.heic", Heic),
            ("public.heif", Heic),
            ("public.jpeg", Jpeg),
            ("public.png", Png),
            ("public.tiff", Tiff),
            ("com.compuserve.gif", Gif),
            ("org.webmproject.webp", Webp),
            ("public.avif", Avif),
            ("com.apple.quicktime-movie", Mov),
            ("public.mpeg-4", Mp4),
            ("public.mp3", Mp3),
            ("com.apple.m4a-audio", M4a),
            ("com.microsoft.waveform-audio", Wav),
            ("com.adobe.pdf", Pdf),
            ("public.zip-archive", Zip),
        ];
        for (uti, f) in table {
            assert_eq!(format_for_type(uti), Some(f), "{uti}");
        }
        assert_eq!(format_for_type("public.data"), None);
        assert_eq!(format_for_type(""), None);
    }

    #[test]
    fn a_placeholder_reads_no_file() {
        let gone = PathBuf::from("/nonexistent/a.mov");
        let p = placeholder(std::slice::from_ref(&gone), &[]);
        assert_eq!(p.hub, hub_text("READING", "1 FILE"));
        assert!(p.formats.is_empty());
        assert_eq!(p.state, OfferState::Reading);
        assert_eq!(p.files, [gone]);
    }

    #[test]
    fn while_reading_the_wheel_offers_the_recent_formats() {
        let p = placeholder(&[PathBuf::new(), PathBuf::new()], &[Gif, Mp4]);
        assert_eq!(p.formats, [Gif, Mp4]);
        assert_eq!(p.state, OfferState::Reading);
        assert_eq!(p.hub, hub_text("READING", "2 FILES"));
        let many = [Gif, Mp4, Webp, Jpeg, Png, Mp3, Wav, Pdf];
        assert_eq!(placeholder(&[PathBuf::new()], &many).formats.len(), 6);
    }

    #[test]
    fn a_drop_while_reading_converts_to_its_segment() {
        let reading = placeholder(&[PathBuf::new()], &[Gif, Mp4]);
        assert_eq!(decide(&reading, Hit::Format(1)), Choice::Convert(Mp4));
        assert_eq!(decide(&reading, Hit::Ring), Choice::Queue);
        assert_eq!(decide(&reading, Hit::Hub), Choice::Queue);
        assert_eq!(decide(&reading, Hit::Outside), Choice::Cancel);
    }

    #[test]
    fn nothing_fits_dims_the_ring_and_queues_a_drop() {
        let d = Dir::new("nothing-fits");
        let a = d.put("a.png", &persimmon_corpus::PNG_1X1);
        let b = d.put("clip.mov", MOV);
        let o = offer(&Registry::builtin(), &[a, b], &[]);
        assert_eq!(o.state, OfferState::Dimmed);
        assert!(o.formats.is_empty());
        assert_eq!(o.hub, hub_text("NOTHING FITS", "2 FILES"));
        for hit in [Hit::Hub, Hit::Ring, Hit::Format(0)] {
            assert_eq!(decide(&o, hit), Choice::Queue, "{hit:?}");
        }
        assert_eq!(decide(&o, Hit::Outside), Choice::Cancel);
    }

    /// A real click on a drag's wheel means the drag is over (Esc ended
    /// it, and the button came up over the wheel, unseen by the monitor):
    /// it closes. A `-1` (a click wheel losing the keyboard late) leaves a
    /// drag's wheel alone.
    #[test]
    fn picks_on_each_kind_of_wheel() {
        let o = Offer {
            files: vec![PathBuf::from("/x/a.mov")],
            formats: vec![Mp4],
            hub: hub_text("MOV", "1 FILE"),
            state: OfferState::Ready,
        };
        assert_eq!(
            on_pick(Some((o.clone(), true)), Some(0)),
            Pick::Act(o.clone(), Choice::Convert(Mp4))
        );
        assert_eq!(
            on_pick(Some((o.clone(), false)), Some(-1)),
            Pick::Keep(o.clone())
        );
        assert_eq!(on_pick(Some((o.clone(), false)), Some(0)), Pick::Close);
        assert_eq!(on_pick(Some((o, false)), None), Pick::Close);
        assert_eq!(on_pick(None, Some(-1)), Pick::Close);
    }

    /// The pointer in AppKit's screen points (y up) as a point in the
    /// wheel's window from its top left: a panel at (100, 200), 320×360.
    #[test]
    fn a_screen_point_becomes_a_wheel_point() {
        let frame = (100.0, 200.0, 320.0, 360.0);
        assert_eq!(local_point((260.0, 400.0), frame), (160.0, 160.0));
        assert_eq!(local_point((100.0, 560.0), frame), (0.0, 0.0));
        assert_eq!(hover((260.0, 520.0), frame, 6), Some(Hit::Format(0)));
        assert_eq!(hover((0.0, 0.0), frame, 6), None, "outside");
    }

    #[test]
    fn the_circle_not_the_panel_is_centred_on_the_pointer() {
        assert_eq!(wheel_centre((500.0, 500.0), 360.0), (500.0, 480.0));
        assert_eq!(wheel_centre((500.0, 500.0), 320.0), (500.0, 500.0));
    }

    #[test]
    fn a_wheel_moved_off_the_edge_waits_for_the_pointer() {
        assert!(!arms((10.0, 10.0), (12.0, 11.0)));
        assert!(
            !arms((10.0, 10.0), (14.0, 10.0)),
            "4 points is not more than 4"
        );
        assert!(arms((10.0, 10.0), (20.0, 10.0)));
    }

    #[test]
    fn an_unarmed_drop_adds_to_the_queue() {
        assert_eq!(landing(Hit::Format(2), false), Hit::Hub);
        assert_eq!(landing(Hit::Format(2), true), Hit::Format(2));
        assert_eq!(landing(Hit::Outside, true), Hit::Outside);
        assert_eq!(
            decide(&mp4_gif(), landing(Hit::Format(0), false)),
            Choice::Queue
        );
    }

    #[test]
    fn a_read_after_the_wheel_hid_draws_nothing() {
        let mut w = WheelState {
            offer: Some(mp4_gif()),
            showing: 5,
            ..WheelState::default()
        };
        assert!(may_draw(&w, 5, 5));
        hidden(&mut w, 5);
        assert!(w.offer.is_none());
        assert!(!may_draw(&w, 5, 5), "the hidden page gets no formats");
    }

    #[test]
    fn a_late_read_or_hide_leaves_a_newer_showing() {
        let mut w = WheelState {
            offer: Some(mp4_gif()),
            showing: 6,
            click: true,
            ..WheelState::default()
        };
        assert!(!may_draw(&w, 5, 6), "the wheel showed again");
        assert!(!may_draw(&w, 5, 5), "a newer offer holds the wheel");
        hidden(&mut w, 5);
        assert!(
            w.offer.is_some() && w.click,
            "the newer showing still waits"
        );
    }

    #[test]
    fn decide_maps_hits() {
        let offer = Offer {
            files: vec![PathBuf::from("/x/a.mov")],
            formats: vec![Mp4, Gif],
            hub: hub_text("MOV", "1 FILE"),
            state: OfferState::Ready,
        };
        assert_eq!(decide(&offer, Hit::Format(1)), Choice::Convert(Gif));
        assert_eq!(decide(&offer, Hit::Format(2)), Choice::Cancel);
        assert_eq!(decide(&offer, Hit::Hub), Choice::Queue);
        assert_eq!(decide(&offer, Hit::Ring), Choice::Cancel);
        assert_eq!(decide(&offer, Hit::Outside), Choice::Cancel);
    }

    #[test]
    fn a_pick_is_a_hit() {
        assert_eq!(pick_hit(None), Hit::Hub);
        assert_eq!(pick_hit(Some(-1)), Hit::Outside);
        assert_eq!(pick_hit(Some(4)), Hit::Format(4));
    }

    /// Spec D9: notifications are asked for when the first watch rule is
    /// saved or the wheel is turned on, once.
    #[test]
    fn turning_the_wheel_on_asks_for_notifications_once() {
        let mut s = crate::settings::Settings::default();
        assert!(!switch(&mut s, false), "turning it off asks nothing");
        assert!(switch(&mut s, true));
        assert!(s.wheel && s.notifications_asked);
        assert!(!switch(&mut s, false));
        assert!(!switch(&mut s, true), "asked already");
    }

    #[test]
    fn a_wheel_conversion_is_remembered() {
        let mut s = crate::settings::Settings {
            wheel_recent: vec![Mp4, Gif],
            ..Default::default()
        };
        chosen(&mut s, Gif);
        assert_eq!(s.wheel_recent, [Gif, Mp4]);
        chosen(&mut s, Webp);
        assert_eq!(s.wheel_recent, [Webp, Gif, Mp4]);
    }
}
