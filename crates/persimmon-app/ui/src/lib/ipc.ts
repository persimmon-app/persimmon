// SPDX-License-Identifier: GPL-3.0-or-later
// Typed calls to the app's commands (crates/persimmon-app/src/app.rs).
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { FormatId, MenuState, Quality, RowId, RowView, SetTarget } from "./types";

export const addPaths = (paths: string[]) => invoke<RowView[]>("add_paths", { paths });
export const pickFiles = () => invoke<RowView[]>("pick_files");
export const setTarget = (ids: RowId[], to: FormatId) => invoke<SetTarget>("set_target", { ids, to });
export const targets = (ids: RowId[]) => invoke<FormatId[]>("targets", { ids });
export const setQuality = (ids: RowId[], quality: Quality) => invoke<RowView[]>("set_quality", { ids, quality });
export const removeRows = (ids: RowId[]) => invoke<RowId[]>("remove_rows", { ids });
/** Remove the done, already-small and cancelled rows among `ids`; the ids that went. */
export const clearFinished = (ids: RowId[]) => invoke<RowId[]>("clear_finished", { ids });
/** Cancel every running row and every file still coming; how many. */
export const cancelAll = () => invoke<number>("cancel_all");
/** Keep the menu bar in step with the window (UI-07). */
export const setMenuState = (state: MenuState) => invoke<void>("set_menu_state", { state });
/** A menu item the window carries out was chosen: its id. */
export const onMenu = (f: (id: string) => void): Promise<UnlistenFn> => listen<string>("menu", (e) => f(e.payload));
export const queueRows = () => invoke<RowView[]>("queue_rows");
export const start = () => invoke<void>("start");
export const cancelRow = (id: RowId) => invoke<boolean>("cancel_row", { id });
export const retryRow = (id: RowId) => invoke<RowView | null>("retry_row", { id });
/** Null when revealed; otherwise why not ("… was moved or deleted"). */
export const revealRow = (id: RowId) => invoke<string | null>("reveal_row", { id });
export const quitNow = () => invoke<void>("quit_now");

export const onRow = (f: (row: RowView) => void): Promise<UnlistenFn> =>
  listen<RowView>("row", (e) => f(e.payload));
/** Quitting asks first: how many rows are running and rules are active. */
export const onConfirmQuit = (f: (p: { running: number; rules: number } | null) => void): Promise<UnlistenFn> =>
  listen<{ running: number; rules: number } | null>("confirm-quit", (e) => f(e.payload));

import type { QueueMode, SettingsView, WheelConfirm, WheelShow } from "./types";

export const dropPaths = (paths: string[]) => invoke<RowView[]>("drop_paths", { paths });
/** A promised file dropped on the panel started arriving (one per file). */
/** The drop panel: a drag of promised files (Photos, Mail) came over it or left. */
export const onDropHover = (f: (h: { inside: boolean; photos: boolean }) => void): Promise<UnlistenFn> =>
  listen<{ inside: boolean; photos: boolean }>("drop-hover", (e) => f(e.payload));
export const onPanelAdded = (f: (n: number) => void): Promise<UnlistenFn> => listen<number>("panel-added", (e) => f(e.payload));
/** The wheel: a drop with its point, in the wheel window's points. */
export const wheelDrop = (paths: string[], x: number, y: number) => invoke<void>("wheel_drop", { paths, x, y });
/** The wheel: a click on a segment's index, the hub (null), or -1 to cancel. */
export const wheelPick = (index: number | null) => invoke<void>("wheel_pick", { index });
export const onWheelShow = (f: (w: WheelShow) => void): Promise<UnlistenFn> =>
  listen<WheelShow>("wheel-show", (e) => f(e.payload));
/** The wheel: the choice it took, before it goes. */
export const onWheelConfirm = (f: (c: WheelConfirm) => void): Promise<UnlistenFn> =>
  listen<WheelConfirm>("wheel-confirm", (e) => f(e.payload));
/** The wheel: the pointer moved, so a wheel an edge moved lights again. */
export const onWheelArmed = (f: () => void): Promise<UnlistenFn> => listen("wheel-armed", () => f());
/** The wheel: the segment under a drag's pointer, the hub, or null. */
export const onWheelHover = (f: (hover: number | "hub" | null) => void): Promise<UnlistenFn> =>
  listen<number | "hub" | null>("wheel-hover", (e) => f(e.payload));
export const reorderInput = (id: RowId, from: number, to: number) => invoke<RowView | null>("reorder_input", { id, from, to });
export const removeInput = (id: RowId, index: number) => invoke<RowView | null>("remove_input", { id, index });
export const getSettings = () => invoke<SettingsView>("get_settings");
export const setMode = (mode: QueueMode) => invoke<SettingsView>("set_mode", { mode });
export const setOutputBeside = () => invoke<SettingsView>("set_output_beside");
export const chooseOutputFolder = () => invoke<SettingsView>("choose_output_folder");
export const chooseFallbackFolder = () => invoke<SettingsView>("choose_fallback_folder");
export const toggleDropWindow = () => invoke<boolean>("toggle_drop_window");
export const openSettings = () => invoke<void>("open_settings");
export const onSettings = (f: (s: SettingsView) => void): Promise<UnlistenFn> =>
  listen<SettingsView>("settings", (e) => f(e.payload));

import type { BatchView, EnginesView, HistoryFilter, JobOptions, PresetView, UndoReport } from "./types";
import type { AddNote } from "./format";

export type PresetDraft = { id: string; name: string; builtin: boolean; mode: QueueMode; target: FormatId | null; options: JobOptions };
export const presets = () => invoke<PresetView[]>("presets");
export const usePreset = (id: string | null) => invoke<SettingsView>("use_preset", { id });
export const applyPreset = (ids: RowId[], id: string) => invoke<RowView[]>("apply_preset", { ids, id });
export const savePreset = (preset: PresetDraft) => invoke<PresetView[]>("save_preset", { preset });
export const deletePreset = (id: string) => invoke<PresetView[]>("delete_preset", { id });
export const history = (text: string, filter: HistoryFilter) => invoke<BatchView[]>("history", { text, filter });
export const undoBatch = (id: string) => invoke<UndoReport>("undo_batch", { id });
export const undoLast = () => invoke<UndoReport | null>("undo_last");
export const clearHistory = () => invoke<boolean>("clear_history");
export const retryItem = (batch: string, index: number) => invoke<RowView[]>("retry_item", { batch, index });
export const revealPath = (path: string) => invoke<string | null>("reveal_path", { path });
export const engines = () => invoke<EnginesView>("engines");
export const setDropWindowAtLaunch = (on: boolean) => invoke<SettingsView>("set_drop_window_at_launch", { on });
export const setWheel = (on: boolean) => invoke<SettingsView>("set_wheel", { on });
export const dismissCard = (card: "firstRun" | "wheelTip") => invoke<SettingsView>("dismiss_card", { card });
export const openSources = () => invoke<boolean>("open_sources");
export const openLicences = () => invoke<boolean>("open_licences");
export const onHistory = (f: (b: BatchView) => void): Promise<UnlistenFn> => listen<BatchView>("history", (e) => f(e.payload));
export const onHistoryCleared = (f: () => void): Promise<UnlistenFn> => listen("history-cleared", () => f());
export const onUndoReport = (f: (r: UndoReport) => void): Promise<UnlistenFn> => listen<UndoReport>("undo-report", (e) => f(e.payload));
export const onQueueNote = (f: (note: AddNote) => void): Promise<UnlistenFn> => listen<AddNote>("queue-note", (e) => f(e.payload));
export const onPresets = (f: (p: PresetView[]) => void): Promise<UnlistenFn> => listen<PresetView[]>("presets", (e) => f(e.payload));

// Watch folders (spec D2, D9; app.rs's watch commands).
import type { NotificationsState, Rule, RuleDraftView, RuleView } from "./types";
import { midnight } from "./watch";

/** Every rule as the view shows it; `since` is local midnight, for "today". */
export const watchRules = (since: number) => invoke<RuleView[]>("watch_rules", { since });
export const watchTargets = () => invoke<FormatId[]>("watch_targets");
export const watchPatterns = (target: FormatId) => invoke<string>("watch_patterns", { target });
/** The open panel for a folder; null if cancelled. */
export const pickWatchFolder = () => invoke<string | null>("pick_watch_folder");
export const newRule = (folder: string, target: FormatId) => invoke<RuleDraftView>("new_rule", { folder, target });
/** The rule as it stands: its command line and the files already in its folder. */
export const ruleDraft = (rule: Rule) => invoke<RuleDraftView>("rule_draft", { rule });
/** Rejects with a Shown when the rule is refused. */
export const saveRule = (rule: Rule, existing: boolean) => invoke<RuleView[]>("save_rule", { rule, existing, since: midnight(new Date()) });
export const toggleRule = (id: string, on: boolean) => invoke<RuleView[]>("toggle_rule", { id, on, since: midnight(new Date()) });
export const removeRule = (id: string) => invoke<RuleView[]>("remove_rule", { id, since: midnight(new Date()) });
/** How many new files it found; null for a rule that isn't running. */
export const scanRule = (id: string) => invoke<number | null>("scan_rule", { id });
export const copyCommand = (id: string) => invoke<boolean>("copy_command", { id });
export const copyText = (text: string) => invoke<boolean>("copy_text", { text });
/** Rejects with the reason when macOS refuses. */
export const setStartAtLogin = (on: boolean) => invoke<SettingsView>("set_start_at_login", { on });
export const notifications = () => invoke<NotificationsState>("notifications");
export const openNotificationSettings = () => invoke<boolean>("open_notification_settings");
export const openPrivacySettings = () => invoke<boolean>("open_privacy_settings");
export const onWatch = (f: () => void): Promise<UnlistenFn> => listen("watch", () => f());
/** A notification's Undo: show this batch in History. */
/** A row a notification or the wheel points at (UI-34): select it, with its note. */
export const onShowRow = (f: (r: { id: RowId; note: string | null }) => void): Promise<UnlistenFn> =>
  listen<{ id: RowId; note: string | null }>("show-row", (e) => f(e.payload));
export const onShowBatch = (f: (id: string) => void): Promise<UnlistenFn> => listen<string>("show-batch", (e) => f(e.payload));

/** System Settings → Keyboard → Keyboard Shortcuts, where Services are shown or hidden. */
export const openKeyboardShortcuts = () => invoke<boolean>("open_keyboard_shortcuts");
/** A README page in the browser: "readme", or how to install prsm. */
export const openHelp = (page: "readme" | "install") => invoke<boolean>("open_help", { page });
