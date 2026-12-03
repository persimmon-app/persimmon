// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Persimmon contributors

//! The menu bar (spec D5, DD-69, DD-76, the Menus artboard; UI-07).

use tauri::menu::{
    CheckMenuItem, HELP_SUBMENU_ID, IsMenuItem, Menu, MenuItem, MenuItemKind, PredefinedMenuItem,
    Submenu, WINDOW_SUBMENU_ID,
};
use tauri::{AppHandle, Emitter, Wry};

use crate::app::{HelpPage, help_url};
use crate::presets::Preset;
use crate::queue::QueueMode;

/// Who carries an item out: the app itself, or the main window (which
/// holds the selection, the focus and the view).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    App,
    Window,
}

/// One of the menu's own items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub label: String,
    /// Tauri's accelerator string, such as `Shift+CmdOrCtrl+N`.
    pub accel: Option<String>,
    pub route: Route,
    /// A checkmark item.
    pub check: bool,
}

fn item(id: &str, label: &str, accel: Option<&str>, check: bool) -> Item {
    Item {
        id: id.into(),
        label: label.into(),
        accel: accel.map(Into::into),
        route: route(id),
        check,
    }
}

const WINDOW_ITEMS: [&str; 17] = [
    "add-files",
    "new-rule",
    "mode-convert",
    "mode-compress",
    "mode-extract",
    "mode-combine",
    "start",
    "cancel",
    "cancel-all",
    "retry",
    "reveal",
    "clear-finished",
    "scan-now",
    "pause-rule",
    "view-queue",
    "view-history",
    "view-watch",
];

/// Whether the app or the window carries out item `id`.
pub fn route(id: &str) -> Route {
    if WINDOW_ITEMS.contains(&id) || id.starts_with("preset:") {
        Route::Window
    } else {
        Route::App
    }
}

/// Every fixed item of the app's own, by submenu, in menu order (the
/// system items are added around them in `build`).
pub fn items() -> Vec<(&'static str, Item)> {
    vec![
        (
            "Persimmon",
            item("settings", "Settings…", Some("CmdOrCtrl+Comma"), false),
        ),
        (
            "Persimmon",
            item("quit", "Quit Persimmon", Some("CmdOrCtrl+Q"), false),
        ),
        (
            "File",
            item("add-files", "Add Files…", Some("CmdOrCtrl+O"), false),
        ),
        (
            "File",
            item(
                "new-rule",
                "New Watch Rule…",
                Some("Shift+CmdOrCtrl+N"),
                false,
            ),
        ),
        (
            "File",
            item("drop-window", "Drop Window", Some("Alt+CmdOrCtrl+D"), true),
        ),
        (
            "Convert",
            item("mode-convert", "Convert", Some("Ctrl+CmdOrCtrl+1"), true),
        ),
        (
            "Convert",
            item("mode-compress", "Compress", Some("Ctrl+CmdOrCtrl+2"), true),
        ),
        (
            "Convert",
            item("mode-extract", "Extract", Some("Ctrl+CmdOrCtrl+3"), true),
        ),
        (
            "Convert",
            item("mode-combine", "Combine", Some("Ctrl+CmdOrCtrl+4"), true),
        ),
        (
            "Convert",
            item("start", "Start", Some("CmdOrCtrl+Enter"), false),
        ),
        (
            "Convert",
            item("cancel", "Cancel", Some("CmdOrCtrl+Period"), false),
        ),
        (
            "Convert",
            item(
                "cancel-all",
                "Cancel All",
                Some("Alt+CmdOrCtrl+Period"),
                false,
            ),
        ),
        (
            "Convert",
            item("retry", "Retry", Some("CmdOrCtrl+R"), false),
        ),
        (
            "Convert",
            item(
                "reveal",
                "Reveal in Finder",
                Some("Shift+CmdOrCtrl+R"),
                false,
            ),
        ),
        (
            "Convert",
            item(
                "clear-finished",
                "Clear Finished",
                Some("Shift+CmdOrCtrl+K"),
                false,
            ),
        ),
        (
            "Convert",
            item(
                "undo-last",
                "Undo Last Batch",
                Some("Alt+CmdOrCtrl+Z"),
                false,
            ),
        ),
        (
            "Convert",
            item("scan-now", "Scan Now", Some("Shift+CmdOrCtrl+S"), false),
        ),
        (
            "Convert",
            item("pause-rule", "Pause Rule", Some("Shift+CmdOrCtrl+P"), false),
        ),
        (
            "Convert",
            item("format-wheel", "Format Wheel (⇧-drag)", None, true),
        ),
        (
            "View",
            item("view-queue", "Queue", Some("CmdOrCtrl+0"), true),
        ),
        (
            "View",
            item("view-history", "History", Some("CmdOrCtrl+Y"), true),
        ),
        (
            "View",
            item(
                "view-watch",
                "Watch Folders",
                Some("Shift+CmdOrCtrl+Y"),
                true,
            ),
        ),
        ("Help", item("help-readme", "Persimmon Help", None, false)),
        ("Help", item("help-issues", "Report a Problem", None, false)),
        (
            "Help",
            item("help-shortcuts", "Keyboard Shortcuts", None, false),
        ),
        (
            "Help",
            item("help-wheel", "Using the Format Wheel", None, false),
        ),
        (
            "Help",
            item("help-services", "Finder’s Services", None, false),
        ),
    ]
}

/// The presets' items: `preset:{id}`, ⌘1–⌘9 for the first nine, in the
/// presets' order (as the sidebar numbers them).
pub fn preset_items(presets: &[Preset]) -> Vec<Item> {
    presets
        .iter()
        .enumerate()
        .map(|(i, p)| Item {
            id: format!("preset:{}", p.id),
            label: p.name.clone(),
            accel: (i < 9).then(|| format!("CmdOrCtrl+{}", i + 1)),
            route: Route::Window,
            check: true,
        })
        .collect()
}

/// A submenu's id, by its title. `build` uses these, and `find` goes
/// through them: Tauri's `Menu::get` and `Submenu::get` look only at their
/// own items, never inside submenus.
pub fn submenu_id(title: &str) -> &'static str {
    match title {
        "Persimmon" => "app",
        "File" => "file",
        "Edit" => "edit",
        "Convert" => "convert",
        "View" => "view",
        "Window" => WINDOW_SUBMENU_ID,
        _ => HELP_SUBMENU_ID,
    }
}

/// The submenu item `id` lives in, if it's one of the app's own.
pub fn submenu_of(id: &str) -> Option<&'static str> {
    if id.starts_with("preset:") {
        return Some("convert");
    }
    items()
        .into_iter()
        .find(|(_, i)| i.id == id)
        .map(|(title, _)| submenu_id(title))
}

/// Item `id` in the app's menu bar, found through its submenu.
pub fn find(menu: &Menu<Wry>, id: &str) -> Option<MenuItemKind<Wry>> {
    let sub = submenu_of(id)?;
    match menu.get(sub)? {
        MenuItemKind::Submenu(s) => s.get(id),
        _ => None,
    }
}

/// Whether choosing `id` should put the last state back: muda flips a
/// check on every click, and a mode, view or preset chosen again changes
/// nothing in the window, which then sends nothing new.
pub fn reapply_after(id: &str) -> bool {
    route(id) == Route::Window
        && (id.starts_with("mode-") || id.starts_with("view-") || id.starts_with("preset:"))
}

/// The window's last state, applied again after a check is clicked.
static LAST: std::sync::Mutex<Option<MenuState>> = std::sync::Mutex::new(None);

/// The README page a Help item opens.
pub fn help_page(id: &str) -> Option<HelpPage> {
    Some(match id {
        "help-readme" => HelpPage::Readme,
        "help-issues" => HelpPage::Issues,
        "help-shortcuts" => HelpPage::Shortcuts,
        "help-wheel" => HelpPage::Wheel,
        "help-services" => HelpPage::Services,
        _ => return None,
    })
}

/// The window the menu follows, as the window sends it (`set_menu_state`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuState {
    pub start: bool,
    pub cancel: bool,
    pub cancel_all: bool,
    pub retry: bool,
    pub reveal: bool,
    pub clear_finished: bool,
    pub undo_last: bool,
    /// The watch rule with focus in Watch folders, if any.
    pub rule: Option<RuleFocus>,
    pub view: View,
    pub mode: QueueMode,
    pub preset: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
pub struct RuleFocus {
    pub paused: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    Queue,
    History,
    Watch,
}

/// Whether item `id` is enabled in state `s`; `None` for items always on.
pub fn enabled(s: &MenuState, id: &str) -> Option<bool> {
    Some(match id {
        "start" => s.start,
        "cancel" => s.cancel,
        "cancel-all" => s.cancel_all,
        "retry" => s.retry,
        "reveal" => s.reveal,
        "clear-finished" => s.clear_finished,
        "undo-last" => s.undo_last,
        "scan-now" | "pause-rule" => s.rule.is_some(),
        _ => return None,
    })
}

/// Whether checkmark item `id` is checked in state `s`; `None` for the
/// items the app keeps itself (Drop Window, Format Wheel) and plain ones.
pub fn checked(s: &MenuState, id: &str) -> Option<bool> {
    let mode = |m: QueueMode| Some(s.mode == m);
    match id {
        "view-queue" => Some(s.view == View::Queue),
        "view-history" => Some(s.view == View::History),
        "view-watch" => Some(s.view == View::Watch),
        "mode-convert" => mode(QueueMode::Convert),
        "mode-compress" => mode(QueueMode::Compress),
        "mode-extract" => mode(QueueMode::Extract),
        "mode-combine" => mode(QueueMode::Combine),
        _ => id
            .strip_prefix("preset:")
            .map(|p| s.preset.as_deref() == Some(p)),
    }
}

/// Pause/Resume's words for the focused rule.
pub fn pause_label(s: &MenuState) -> &'static str {
    match s.rule {
        Some(RuleFocus { paused: true }) => "Resume Rule",
        _ => "Pause Rule",
    }
}

fn kind(app: &AppHandle, i: &Item, checked: bool) -> tauri::Result<MenuItemKind<Wry>> {
    Ok(if i.check {
        MenuItemKind::Check(CheckMenuItem::with_id(
            app,
            &i.id,
            &i.label,
            true,
            checked,
            i.accel.as_deref(),
        )?)
    } else {
        MenuItemKind::MenuItem(MenuItem::with_id(
            app,
            &i.id,
            &i.label,
            true,
            i.accel.as_deref(),
        )?)
    })
}

/// The menu bar: the app's items around macOS's own.
pub fn build(
    app: &AppHandle,
    drop_window: bool,
    wheel: bool,
    presets: &[Preset],
) -> tauri::Result<Menu<Wry>> {
    let mut own = std::collections::HashMap::new();
    for (_, i) in items() {
        let on = match i.id.as_str() {
            "drop-window" => drop_window,
            "format-wheel" => wheel,
            _ => false,
        };
        own.insert(i.id.clone(), kind(app, &i, on)?);
    }
    let get = |id: &str| own[id].clone();
    let sep = || PredefinedMenuItem::separator(app);
    let p = |k: MenuItemKind<Wry>| -> Box<dyn IsMenuItem<Wry>> {
        match k {
            MenuItemKind::MenuItem(i) => Box::new(i),
            MenuItemKind::Check(i) => Box::new(i),
            MenuItemKind::Predefined(i) => Box::new(i),
            MenuItemKind::Submenu(i) => Box::new(i),
            MenuItemKind::Icon(i) => Box::new(i),
        }
    };
    let pre =
        |r: tauri::Result<PredefinedMenuItem<Wry>>| -> tauri::Result<Box<dyn IsMenuItem<Wry>>> {
            Ok(Box::new(r?))
        };
    // Each submenu's id is `submenu_id(title)`, which `find` relies on.
    let sub = |_: &str, title: &str, list: Vec<Box<dyn IsMenuItem<Wry>>>| {
        let refs: Vec<&dyn IsMenuItem<Wry>> = list.iter().map(|b| b.as_ref()).collect();
        Submenu::with_id_and_items(app, submenu_id(title), title, true, &refs)
    };
    let app_menu = sub(
        "app",
        "Persimmon",
        vec![
            pre(PredefinedMenuItem::about(app, None, None))?,
            pre(sep())?,
            p(get("settings")),
            pre(sep())?,
            pre(PredefinedMenuItem::services(app, None))?,
            pre(sep())?,
            pre(PredefinedMenuItem::hide(app, None))?,
            pre(PredefinedMenuItem::hide_others(app, None))?,
            pre(PredefinedMenuItem::show_all(app, None))?,
            pre(sep())?,
            p(get("quit")),
        ],
    )?;
    let file = sub(
        "file",
        "File",
        vec![
            p(get("add-files")),
            p(get("new-rule")),
            pre(sep())?,
            p(get("drop-window")),
            pre(sep())?,
            pre(PredefinedMenuItem::close_window(app, None))?,
        ],
    )?;
    let edit = sub(
        "edit",
        "Edit",
        vec![
            pre(PredefinedMenuItem::undo(app, None))?,
            pre(PredefinedMenuItem::redo(app, None))?,
            pre(sep())?,
            pre(PredefinedMenuItem::cut(app, None))?,
            pre(PredefinedMenuItem::copy(app, None))?,
            pre(PredefinedMenuItem::paste(app, None))?,
            pre(PredefinedMenuItem::select_all(app, None))?,
        ],
    )?;
    let mut convert = vec![
        p(get("mode-convert")),
        p(get("mode-compress")),
        p(get("mode-extract")),
        p(get("mode-combine")),
        pre(sep())?,
    ];
    for i in preset_items(presets) {
        convert.push(p(kind(app, &i, false)?));
    }
    convert.push(pre(sep())?);
    for id in [
        "start",
        "cancel",
        "cancel-all",
        "retry",
        "reveal",
        "clear-finished",
    ] {
        convert.push(p(get(id)));
    }
    convert.push(pre(sep())?);
    convert.push(p(get("undo-last")));
    convert.push(pre(sep())?);
    convert.push(p(get("scan-now")));
    convert.push(p(get("pause-rule")));
    convert.push(pre(sep())?);
    convert.push(p(get("format-wheel")));
    let convert = sub("convert", "Convert", convert)?;
    let view = sub(
        "view",
        "View",
        vec![
            p(get("view-queue")),
            p(get("view-history")),
            p(get("view-watch")),
        ],
    )?;
    let window = sub(
        WINDOW_SUBMENU_ID,
        "Window",
        vec![
            pre(PredefinedMenuItem::minimize(app, None))?,
            pre(PredefinedMenuItem::maximize(app, None))?,
            pre(sep())?,
            pre(PredefinedMenuItem::bring_all_to_front(app, None))?,
        ],
    )?;
    let help = sub(
        HELP_SUBMENU_ID,
        "Help",
        [
            "help-readme",
            "help-issues",
            "help-shortcuts",
            "help-wheel",
            "help-services",
        ]
        .into_iter()
        .map(|id| p(get(id)))
        .collect(),
    )?;
    Menu::with_items(
        app,
        &[&app_menu, &file, &edit, &convert, &view, &window, &help],
    )
}

/// An item of the app's own was chosen. The window's go to the main
/// window, brought forward first, as a `menu` event; the rest are the
/// app's. Returns false for the ones this module leaves to its caller.
pub fn on_event(app: &AppHandle, id: &str) -> bool {
    if route(id) == Route::Window {
        crate::app::show_main(app);
        let _ = app.emit_to("main", "menu", id);
        if reapply_after(id) {
            let last = LAST.lock().unwrap_or_else(|p| p.into_inner()).clone();
            if let Some(s) = last {
                apply(app, &s);
            }
        }
        return true;
    }
    if let Some(page) = help_page(id) {
        let _ = std::process::Command::new("/usr/bin/open")
            .arg(help_url(page))
            .status();
        return true;
    }
    false
}

/// Keep the menu in step with the window (UI-07): enabled flags, checks,
/// and Pause/Resume's words.
pub fn apply(app: &AppHandle, s: &MenuState) {
    *LAST.lock().unwrap_or_else(|p| p.into_inner()) = Some(s.clone());
    let Some(menu) = app.menu() else { return };
    let mut ids: Vec<String> = items().into_iter().map(|(_, i)| i.id).collect();
    if let Some(MenuItemKind::Submenu(convert)) = menu.get("convert") {
        for k in convert.items().unwrap_or_default() {
            if k.id().as_ref().starts_with("preset:") {
                ids.push(k.id().as_ref().to_string());
            }
        }
    }
    for id in ids {
        let Some(k) = find(&menu, &id) else {
            continue;
        };
        match k {
            MenuItemKind::MenuItem(i) => {
                if let Some(on) = enabled(s, &id) {
                    let _ = i.set_enabled(on);
                }
                if id == "pause-rule" {
                    let _ = i.set_text(pause_label(s));
                }
            }
            MenuItemKind::Check(c) => {
                if let Some(on) = checked(s, &id) {
                    let _ = c.set_checked(on);
                }
            }
            _ => {}
        }
    }
}

/// Follow the presets: the Convert menu's preset items are rebuilt.
pub fn set_presets(app: &AppHandle, presets: &[Preset]) {
    let Some(menu) = app.menu() else { return };
    let Some(MenuItemKind::Submenu(convert)) = menu.get("convert") else {
        return;
    };
    for k in convert.items().unwrap_or_default() {
        if k.id().as_ref().starts_with("preset:") {
            let _ = convert.remove(&k);
        }
    }
    // After the four modes and their separator.
    for (n, i) in preset_items(presets).iter().enumerate() {
        if let Ok(MenuItemKind::Check(c)) = kind(app, i, false) {
            let _ = convert.insert(&c, 5 + n);
        }
    }
}

/// Follow the settings the app keeps checks for: the Format Wheel.
pub fn follow_settings(app: &AppHandle, wheel: bool) {
    if let Some(menu) = app.menu()
        && let Some(item) = find(&menu, "format-wheel")
        && let Some(check) = item.as_check_menuitem()
    {
        let _ = check.set_checked(wheel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// The names muda 0.20 accepts (its `parse_modifier` and
    /// `parse_named_code`), for the keys and modifiers this menu uses.
    fn parses(accel: &str) -> bool {
        let mut parts: Vec<&str> = accel.split('+').collect();
        let Some(key) = parts.pop() else { return false };
        let key_ok = matches!(key, "Enter" | "Period" | "Comma" | "Backspace")
            || (key.len() == 1
                && key
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()));
        key_ok
            && !parts.is_empty()
            && parts
                .iter()
                .all(|m| matches!(*m, "Alt" | "Shift" | "Ctrl" | "CmdOrCtrl"))
    }

    fn preset(id: &str) -> Preset {
        Preset {
            id: id.into(),
            name: id.to_uppercase(),
            builtin: false,
            mode: crate::queue::QueueMode::Convert,
            target: None,
            options: Default::default(),
        }
    }

    fn all() -> Vec<Item> {
        let mut v: Vec<Item> = items().into_iter().map(|(_, i)| i).collect();
        v.extend(preset_items(&crate::presets::builtins()));
        v
    }

    #[test]
    fn every_id_is_unique() {
        let mut seen = HashSet::new();
        for i in all() {
            assert!(seen.insert(i.id.clone()), "{} twice", i.id);
        }
    }

    #[test]
    fn each_shortcut_appears_once() {
        let mut seen = HashSet::new();
        for i in all() {
            if let Some(a) = &i.accel {
                let mut parts: Vec<&str> = a.split('+').collect();
                parts.sort_unstable();
                assert!(seen.insert(parts.join("+")), "{a} twice ({})", i.id);
            }
        }
        // The system items' own: ⌘, ⌘Q ⌘H ⌥⌘H ⌘W ⌘M ⌘Z ⇧⌘Z ⌘X ⌘C ⌘V ⌘A.
        for a in [
            "CmdOrCtrl+H",
            "Alt+CmdOrCtrl+H",
            "CmdOrCtrl+W",
            "CmdOrCtrl+M",
            "CmdOrCtrl+Z",
            "Shift+CmdOrCtrl+Z",
            "CmdOrCtrl+X",
            "CmdOrCtrl+C",
            "CmdOrCtrl+V",
            "CmdOrCtrl+A",
        ] {
            let mut parts: Vec<&str> = a.split('+').collect();
            parts.sort_unstable();
            assert!(!seen.contains(&parts.join("+")), "{a} is a system item's");
        }
    }

    #[test]
    fn every_accelerator_parses() {
        for i in all() {
            if let Some(a) = &i.accel {
                assert!(parses(a), "{a} ({})", i.id);
            }
        }
    }

    #[test]
    fn window_items_show_the_main_window() {
        let window = [
            "add-files",
            "new-rule",
            "mode-convert",
            "mode-compress",
            "mode-extract",
            "mode-combine",
            "start",
            "cancel",
            "cancel-all",
            "retry",
            "reveal",
            "clear-finished",
            "scan-now",
            "pause-rule",
            "view-queue",
            "view-history",
            "view-watch",
        ];
        for (_, i) in items() {
            let expect = if window.contains(&i.id.as_str()) {
                Route::Window
            } else {
                Route::App
            };
            assert_eq!(route(&i.id), expect, "{}", i.id);
        }
        assert_eq!(route("preset:web-image"), Route::Window);
        for id in [
            "settings",
            "quit",
            "drop-window",
            "undo-last",
            "format-wheel",
            "help-readme",
        ] {
            assert_eq!(route(id), Route::App, "{id}");
        }
    }

    #[test]
    fn the_window_handles_every_window_item() {
        let ts = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/src/lib/menu.ts"),
        )
        .unwrap();
        let start = ts.find("WINDOW_ITEMS").unwrap();
        let list = &ts[start..ts[start..].find(']').unwrap() + start];
        let listed: HashSet<&str> = list.split('"').skip(1).step_by(2).collect();
        let all = items();
        let window: HashSet<&str> = all
            .iter()
            .filter(|(_, i)| route(&i.id) == Route::Window)
            .map(|(_, i)| i.id.as_str())
            .collect();
        assert_eq!(listed, window);
    }

    #[test]
    fn preset_items_follow_the_presets() {
        let mut list: Vec<Preset> = (0..10).map(|n| preset(&format!("p{n}"))).collect();
        list.truncate(10);
        let items = preset_items(&list);
        assert_eq!(items[0].id, "preset:p0");
        assert_eq!(items[0].label, "P0");
        assert_eq!(items[0].accel.as_deref(), Some("CmdOrCtrl+1"));
        assert_eq!(items[2].accel.as_deref(), Some("CmdOrCtrl+3"));
        assert_eq!(items[8].accel.as_deref(), Some("CmdOrCtrl+9"));
        assert_eq!(items[9].accel, None, "only nine have shortcuts");
        assert!(items.iter().all(|i| i.route == Route::Window && i.check));
    }

    #[test]
    fn help_urls() {
        use crate::app::{HelpPage, help_url};
        let base = "https://github.com/persimmon-app/persimmon";
        assert_eq!(help_url(HelpPage::Readme), format!("{base}#readme"));
        assert_eq!(help_url(HelpPage::Install), format!("{base}#installing"));
        assert_eq!(help_url(HelpPage::Issues), format!("{base}/issues"));
        assert_eq!(
            help_url(HelpPage::Shortcuts),
            format!("{base}#keyboard-shortcuts")
        );
        assert_eq!(
            help_url(HelpPage::Wheel),
            format!("{base}#the-format-wheel")
        );
        assert_eq!(
            help_url(HelpPage::Services),
            format!("{base}#finders-services")
        );
        assert_eq!(help_page("help-wheel"), Some(HelpPage::Wheel));
        assert_eq!(help_page("start"), None);
    }

    /// GitHub's heading slug: lower-case, punctuation other than `-` and
    /// `_` dropped, spaces to `-`.
    fn slug(heading: &str) -> String {
        heading
            .trim()
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
            .map(|c| if c == ' ' { '-' } else { c })
            .collect()
    }

    #[test]
    fn help_anchors_are_readme_headings() {
        let readme = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md"),
        )
        .unwrap();
        let slugs: HashSet<String> = readme
            .lines()
            .filter_map(|l| l.strip_prefix('#'))
            .map(|l| slug(l.trim_start_matches('#')))
            .collect();
        assert_eq!(slug("Finder's Services"), "finders-services");
        for anchor in [
            "keyboard-shortcuts",
            "the-format-wheel",
            "finders-services",
            "installing",
        ] {
            assert!(
                slugs.contains(anchor),
                "README has no heading for #{anchor}"
            );
        }
    }

    #[test]
    fn every_item_is_found_under_its_submenu() {
        // Menu::get and Submenu::get look only at their own items, so each
        // item is found through the submenu `build` put it in.
        for (title, i) in items() {
            assert_eq!(submenu_of(&i.id), Some(submenu_id(title)), "{}", i.id);
        }
        assert_eq!(submenu_of("preset:web-image"), Some("convert"));
        assert_eq!(submenu_of("drop-window"), Some("file"));
        assert_eq!(submenu_of("nothing"), None);
        for title in [
            "Persimmon",
            "File",
            "Edit",
            "Convert",
            "View",
            "Window",
            "Help",
        ] {
            assert!(!submenu_id(title).is_empty(), "{title}");
        }
    }

    #[test]
    fn a_clicked_check_is_set_back_from_the_last_state() {
        // muda flips a check on every click; the window may not change
        // (the view or mode it already had), so the last state is applied
        // again.
        for id in ["view-queue", "mode-convert", "preset:web-image"] {
            assert!(reapply_after(id), "{id}");
        }
        for id in ["start", "drop-window", "format-wheel", "quit"] {
            assert!(!reapply_after(id), "{id}");
        }
    }

    #[test]
    fn a_menu_state_reads_from_the_window() {
        let s: MenuState = serde_json::from_str(
            r#"{"start":true,"cancel":false,"cancelAll":true,"retry":false,"reveal":true,"clearFinished":false,"undoLast":true,"rule":{"paused":true},"view":"history","mode":"compress","preset":null}"#,
        )
        .unwrap();
        assert!(s.start && s.cancel_all && s.reveal && s.undo_last);
        assert!(!s.cancel && !s.retry && !s.clear_finished);
        assert_eq!(s.rule, Some(RuleFocus { paused: true }));
        assert_eq!(s.view, View::History);
        assert_eq!(s.mode, crate::queue::QueueMode::Compress);
        assert_eq!(s.preset, None);
        assert_eq!(enabled(&s, "start"), Some(true));
        assert_eq!(enabled(&s, "scan-now"), Some(true));
        assert_eq!(enabled(&s, "settings"), None);
        assert_eq!(pause_label(&s), "Resume Rule");
        assert_eq!(checked(&s, "view-history"), Some(true));
        assert_eq!(checked(&s, "mode-compress"), Some(true));
        assert_eq!(checked(&s, "mode-convert"), Some(false));
        assert_eq!(checked(&s, "preset:web-image"), Some(false));
    }
}
