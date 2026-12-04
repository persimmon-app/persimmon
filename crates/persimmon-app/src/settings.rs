// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Persimmon contributors

//! The app's settings, in `~/Library/Application Support/Persimmon/
//! settings.json` (DD-48). A missing file means defaults; a damaged one is
//! kept aside as `settings.json.bad`, never silently lost.

use std::path::{Path, PathBuf};

use persimmon_core::output::OutputPolicy;

use crate::queue::QueueMode;

/// Where converted files go (spec D3).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub enum OutputMode {
    /// Beside the original, falling back when its folder can't be written.
    Beside,
    /// Always in this folder.
    Folder { folder: PathBuf },
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub output: OutputMode,
    /// Where output goes when the original's folder can't be written.
    pub fallback: PathBuf,
    pub mode: QueueMode,
    pub drop_window: bool,
    /// The active preset's id: new files use it instead of the plain mode.
    pub preset: Option<String>,
    /// Whether notifications were asked for: once, when the first watch
    /// rule is saved (spec D9).
    pub notifications_asked: bool,
    /// The format wheel: ⇧ while dragging files anywhere (spec D4). Off
    /// until turned on.
    pub wheel: bool,
    /// The wheel's formats, most recently used first.
    pub wheel_recent: Vec<persimmon_core::format::FormatId>,
    /// The first-run card was answered.
    pub first_run_seen: bool,
    /// The upgrade's wheel tip was answered.
    pub wheel_tip_seen: bool,
    /// Where the drop window was moved to: its origin, in AppKit's screen
    /// points. `None` until it's moved (UI-51).
    pub drop_origin: Option<(f64, f64)>,
}

impl Default for Settings {
    fn default() -> Settings {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        Settings {
            output: OutputMode::Beside,
            fallback: home.join("Downloads").join("Persimmon"),
            mode: QueueMode::Convert,
            drop_window: false,
            preset: None,
            notifications_asked: false,
            wheel: false,
            wheel_recent: Vec::new(),
            first_run_seen: false,
            wheel_tip_seen: false,
            drop_origin: None,
        }
    }
}

/// A card the empty queue shows once (spec D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Card {
    /// A new install's first window: the wheel and the ways in.
    FirstRun,
    /// An upgrade's tip about the wheel.
    WheelTip,
}

/// `card` was answered: it doesn't come back.
pub fn dismiss(settings: &mut Settings, card: Card) {
    match card {
        // The tip is for people who had Persimmon before the wheel; whoever
        // saw the first-run card already met the wheel there.
        Card::FirstRun => {
            settings.first_run_seen = true;
            settings.wheel_tip_seen = true;
        }
        Card::WheelTip => settings.wheel_tip_seen = true,
    }
}

/// `data_dir` is `~/Library/Application Support`.
pub fn settings_path(data_dir: &Path) -> PathBuf {
    data_dir.join("Persimmon").join("settings.json")
}

/// The settings at `path`: defaults when there are none, and when the file
/// is damaged, which is then kept beside it as `settings.json.bad`.
pub fn load(path: &Path) -> Settings {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Settings::default(),
        // Unreadable: keep it aside rather than overwrite it on the next save.
        Err(_) => return keep_aside(path),
    };
    match serde_json::from_slice(&bytes) {
        Ok(settings) => settings,
        Err(_) => keep_aside(path),
    }
}

fn keep_aside(path: &Path) -> Settings {
    let _ = std::fs::rename(path, path.with_extension("json.bad"));
    Settings::default()
}

/// Write the settings through a temporary file renamed into place.
pub fn save(path: &Path, settings: &Settings) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let temp = path.with_extension("json.part");
    let text = serde_json::to_string_pretty(settings).map_err(std::io::Error::other)?;
    std::fs::write(&temp, text)?;
    std::fs::rename(&temp, path)
}

/// The engine's output policy for these settings. The app never
/// overwrites (DD-42).
pub fn output_policy(settings: &Settings) -> OutputPolicy {
    match &settings.output {
        OutputMode::Beside => OutputPolicy {
            dir: None,
            overwrite: false,
            fallback: Some(settings.fallback.clone()),
        },
        OutputMode::Folder { folder } => OutputPolicy {
            dir: Some(folder.clone()),
            overwrite: false,
            fallback: None,
        },
    }
}

/// The settings as the windows show them: with folders named the way
/// Finder does, the home folder as `~`.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    #[serde(flatten)]
    pub settings: Settings,
    /// "beside original", or the output folder.
    pub output_label: String,
    pub fallback_label: String,
    /// Whether Persimmon opens at login: read from macOS, never stored.
    pub start_at_login: bool,
    /// There were no settings before this launch: a new install, which
    /// gets the first-run card rather than the upgrade's tip.
    pub new_install: bool,
}

pub fn view(settings: &Settings) -> SettingsView {
    SettingsView {
        output_label: match &settings.output {
            OutputMode::Beside => "beside original".into(),
            OutputMode::Folder { folder } => crate::queue::tilde(folder),
        },
        fallback_label: crate::queue::tilde(&settings.fallback),
        start_at_login: false,
        new_install: false,
        settings: settings.clone(),
    }
}

#[cfg(test)]
mod tests {

    /// Someone who saw the first-run card never gets the upgrade's tip:
    /// their next launch has settings, so it isn't a new install then.
    #[test]
    fn the_first_run_card_retires_the_tip() {
        let mut s = Settings::default();
        dismiss(&mut s, Card::FirstRun);
        assert!(s.first_run_seen && s.wheel_tip_seen);
    }

    #[test]
    fn dismissing_a_card_remembers_it() {
        let mut s = Settings::default();
        dismiss(&mut s, Card::WheelTip);
        assert!(s.wheel_tip_seen && !s.first_run_seen);
        dismiss(&mut s, Card::FirstRun);
        assert!(s.first_run_seen);
        dismiss(&mut s, Card::WheelTip);
        assert!(s.wheel_tip_seen);
        let card: Card = serde_json::from_str("\"wheelTip\"").unwrap();
        assert_eq!(card, Card::WheelTip);
    }

    #[test]
    fn the_view_carries_the_wheel_and_the_cards() {
        let v = serde_json::to_value(view(&Settings::default())).unwrap();
        for key in [
            "wheel",
            "wheelRecent",
            "firstRunSeen",
            "wheelTipSeen",
            "newInstall",
        ] {
            assert!(v.get(key).is_some(), "{key}: {v}");
        }
        assert_eq!(v["newInstall"], false);
    }

    #[test]
    fn settings_from_before_still_load() {
        let d = Dir::new("before-origin");
        let path = d.0.join("settings.json");
        std::fs::write(
            &path,
            r#"{"output":{"mode":"beside"},"fallback":"/x","mode":"convert","dropWindow":true,"preset":null,"notificationsAsked":true,"wheel":true,"wheelRecent":["mp4"],"firstRunSeen":true,"wheelTipSeen":true}"#,
        )
        .unwrap();
        let s = load(&path);
        assert!(s.drop_window && s.wheel, "the file was read");
        assert_eq!(s.drop_origin, None);
        assert!(!path.with_extension("json.bad").exists());
    }

    #[test]
    fn the_drop_window_remembers_where_it_was() {
        let d = Dir::new("origin");
        let path = d.0.join("Persimmon/settings.json");
        let s = Settings {
            drop_origin: Some((120.0, 640.0)),
            ..Settings::default()
        };
        save(&path, &s).unwrap();
        assert_eq!(load(&path).drop_origin, Some((120.0, 640.0)));
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(json["dropOrigin"], serde_json::json!([120.0, 640.0]));
    }

    #[test]
    fn old_settings_load_with_the_wheel_off() {
        let dir = std::env::temp_dir().join(format!("prsm-settings-v02-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        std::fs::write(
            &path,
            r#"{"output":{"mode":"beside"},"fallback":"/x","mode":"convert","dropWindow":true,"preset":null}"#,
        )
        .unwrap();
        let s = load(&path);
        assert!(s.drop_window, "the file was read");
        assert!(!s.wheel);
        assert!(s.wheel_recent.is_empty());
        assert!(!s.first_run_seen);
        assert!(!s.wheel_tip_seen);
        let _ = std::fs::remove_dir_all(&dir);
    }
    use super::*;

    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Dir {
            let d = std::env::temp_dir()
                .join(format!("prsm-app-settings-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            Dir(d)
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn home() -> PathBuf {
        PathBuf::from(std::env::var_os("HOME").unwrap())
    }

    #[test]
    fn defaults_when_missing() {
        let d = Dir::new("missing");
        let s = load(&d.0.join("settings.json"));
        assert_eq!(s.output, OutputMode::Beside);
        assert_eq!(s.fallback, home().join("Downloads/Persimmon"));
        assert_eq!(s.mode, QueueMode::Convert);
        assert!(!s.drop_window);
    }

    #[test]
    fn the_path_is_application_support_persimmon() {
        assert_eq!(
            settings_path(Path::new("/Users/x/Library/Application Support")),
            PathBuf::from("/Users/x/Library/Application Support/Persimmon/settings.json")
        );
    }

    #[test]
    fn round_trips() {
        let d = Dir::new("round");
        let path = d.0.join("Persimmon/settings.json");
        let s = Settings {
            output: OutputMode::Folder {
                folder: "/x/out".into(),
            },
            fallback: "/x/fb".into(),
            mode: QueueMode::Combine,
            drop_window: true,
            preset: Some("web-image".into()),
            notifications_asked: true,
            wheel: true,
            wheel_recent: vec![
                persimmon_core::format::FormatId::Mp4,
                persimmon_core::format::FormatId::Webp,
            ],
            first_run_seen: true,
            wheel_tip_seen: true,
            drop_origin: Some((120.0, 640.0)),
        };
        save(&path, &s).unwrap();
        assert_eq!(load(&path), s);
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            json["output"],
            serde_json::json!({"mode": "folder", "folder": "/x/out"})
        );
        assert_eq!(json["mode"], "combine");
        assert_eq!(json["dropWindow"], true);
        assert_eq!(json["preset"], "web-image");
    }

    #[test]
    fn damaged_settings_are_kept_aside() {
        let d = Dir::new("damaged");
        let path = d.0.join("settings.json");
        std::fs::write(&path, "{not json").unwrap();
        assert_eq!(load(&path), Settings::default());
        assert_eq!(
            std::fs::read_to_string(d.0.join("settings.json.bad")).unwrap(),
            "{not json"
        );
        assert!(!path.exists());
    }

    #[test]
    fn unknown_fields_and_missing_fields_are_fine() {
        let d = Dir::new("partial");
        let path = d.0.join("settings.json");
        std::fs::write(&path, r#"{"dropWindow":true,"future":1}"#).unwrap();
        let s = load(&path);
        assert!(s.drop_window);
        assert_eq!(s.output, OutputMode::Beside);
    }

    #[test]
    fn policy_for_each_mode() {
        let mut s = Settings::default();
        let p = output_policy(&s);
        assert_eq!(
            (p.dir, p.fallback, p.overwrite),
            (None, Some(s.fallback.clone()), false)
        );
        s.output = OutputMode::Folder {
            folder: "/x/out".into(),
        };
        let p = output_policy(&s);
        assert_eq!(
            (p.dir, p.fallback, p.overwrite),
            (Some("/x/out".into()), None, false)
        );
    }

    #[test]
    fn save_is_atomic() {
        let d = Dir::new("atomic");
        let path = d.0.join("settings.json");
        save(&path, &Settings::default()).unwrap();
        let names: Vec<String> = std::fs::read_dir(&d.0)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["settings.json"]);
    }

    #[test]
    fn the_view_names_folders_the_way_the_window_shows_them() {
        let home = home();
        let s = Settings {
            output: OutputMode::Folder {
                folder: home.join("Converted"),
            },
            ..Settings::default()
        };
        let v = serde_json::to_value(view(&s)).unwrap();
        assert_eq!(v["outputLabel"], "~/Converted");
        assert_eq!(v["fallbackLabel"], "~/Downloads/Persimmon");
        assert_eq!(v["mode"], "convert");
        assert_eq!(view(&Settings::default()).output_label, "beside original");
    }

    /// A file that isn't text is damaged too: kept aside, never overwritten.
    #[test]
    fn unreadable_settings_are_kept_aside() {
        let d = Dir::new("binary");
        let path = d.0.join("settings.json");
        std::fs::write(&path, b"\xff\xfe\x00garbage").unwrap();
        assert_eq!(load(&path), Settings::default());
        assert_eq!(
            std::fs::read(d.0.join("settings.json.bad")).unwrap(),
            b"\xff\xfe\x00garbage"
        );
    }
}
