// SPDX-License-Identifier: GPL-3.0-or-later
// Mirrors of the Rust types the app sends (crates/persimmon-app/src/queue.rs
// and wording.rs). Keep in step with the serde shapes there.

export type FormatId = string;
export type RowId = number;
export type Operation = "convert" | "compress" | "extract" | "merge" | "split";
export type Quality = "low" | "medium" | "high" | "max";

/** What a failure's fix can do with one click (UI-12, wording.rs). */
export type FixAction = "remove" | "pickFormat" | "chooseOutputFolder" | "install";

export interface Shown {
  code: string;
  file: string | null;
  reason: string;
  fix: string | null;
  action?: FixAction | null;
}

export type RowState =
  | { state: "queued" }
  | { state: "running"; fraction: number | null }
  | { state: "done"; outputSize: number | null }
  | { state: "notSmaller" }
  | { state: "failed"; error: Shown }
  | { state: "cancelled" }
  /** A file still being handed over; `photos` when Photos is handing it
   * over, `slow` once it has taken a while (for Photos, iCloud), `armed`
   * when it runs as it arrives. */
  | { state: "receiving"; slow: boolean; photos: boolean; armed: boolean };

export type RowView = {
  id: RowId;
  path: string;
  inputs: string[];
  name: string;
  from: FormatId | null;
  to: FormatId | null;
  op: Operation;
  size: number;
  output: string | null;
  note: string | null;
  /** A Compress row's quality; null for any other job. */
  quality: Quality | null;
  /** Waiting for a format to be picked (a promised file that can't become
   * the wheel's pick); Start leaves it until then. */
  held: boolean;
  rev: number;
} & RowState;

export type QueueMode = "convert" | "compress" | "extract" | "combine";

/** The window's state, for the menu's enabled items and checks (src/menu.rs). */
export interface MenuState {
  start: boolean;
  cancel: boolean;
  cancelAll: boolean;
  retry: boolean;
  reveal: boolean;
  clearFinished: boolean;
  undoLast: boolean;
  /** The watch rule with focus in Watch folders. */
  rule: { paused: boolean } | null;
  view: "queue" | "history" | "watch";
  mode: QueueMode;
  preset: string | null;
}

export type OutputMode = { mode: "beside" } | { mode: "folder"; folder: string };

/** The settings as the app sends them (settings.rs, SettingsView). */
export interface SettingsView {
  output: OutputMode;
  fallback: string;
  mode: QueueMode;
  dropWindow: boolean;
  preset: string | null;
  outputLabel: string;
  fallbackLabel: string;
  /** Read from macOS's Login Items each time (not stored). */
  startAtLogin: boolean;
  /** The format wheel (spec D4), and its formats, most recent first. */
  wheel: boolean;
  wheelRecent: FormatId[];
  firstRunSeen: boolean;
  wheelTipSeen: boolean;
  /** No settings before this launch: the first-run card, not the tip. */
  newInstall: boolean;
}

export interface SetTarget {
  changed: RowView[];
  skipped: number;
}

export interface JobOptions {
  quality: Quality | null;
  preset: "compatible" | "small" | null;
  pages: string | null;
  maxSize: number | null;
  stripMetadata: boolean;
  hardware: boolean;
}

/** A preset as the app sends it (app.rs, PresetView). */
export interface PresetView {
  id: string;
  name: string;
  builtin: boolean;
  mode: QueueMode;
  target: FormatId | null;
  options: JobOptions;
  command: string;
  kinds: string;
  shortcut: number | null;
}

export type ItemOutcome =
  | { outcome: "done" }
  | { outcome: "notSmaller" }
  | { outcome: "failed"; error: Shown }
  | { outcome: "cancelled" };

export type Item = {
  inputs: string[];
  output: string | null;
  outputSize: number | null;
  outputMtime: number | null;
  size: number;
  /** The row's target and mode, for Retry; older history has neither. */
  to?: FormatId | null;
  mode?: QueueMode | null;
  undone: boolean;
  /** The original a watch rule moved after converting it (history.rs, MovedOriginal). */
  moved?: { from: string; to: string; stamp: { size: number; secs: number; nanos: number } } | null;
  /** Whether undo put that original back. */
  restored?: boolean;
  /** The engine's note beside the result, such as a fallback to software encoding. */
  note?: string | null;
  /** The folder the original was moved to, as shown: "~/Inbox/done" (app.rs, ItemView). */
  movedLabel?: string | null;
  /** The input came from Photos or another app: it can't be retried from History. */
  received?: boolean;
} & ItemOutcome;

export type HistoryFilter = "all" | "undoable" | "failed";

/** A batch as the app sends it (history.rs, app.rs BatchView). */
export interface BatchView {
  id: string;
  started: number;
  finished: number;
  source: "window" | "drop" | "opened" | "watch" | "finder" | "wheel";
  /** A watch batch's rule and folder, and the folder as shown (~/Inbox). */
  rule?: string | null;
  folder?: string | null;
  folderLabel?: string | null;
  preset: string | null;
  mode: QueueMode;
  items: Item[];
  undone: boolean;
  undoable: boolean;
}

export interface UndoReport {
  trashed: number;
  /** Originals a watch rule had moved, put back where they were. */
  restored: number;
  skipped: string[];
}

export interface EnginesView {
  ffmpeg: { path: string; version: string } | null;
  ffmpegError: Shown | null;
  images: boolean;
  rar: boolean;
  /** The codecs VideoToolbox makes in this FFmpeg: "H.264", "HEVC". */
  hardware: string[];
  version: string;
}

/** A watch rule (watch/rule.rs, Rule). */
export interface Rule {
  id: string;
  folder: string;
  target: FormatId;
  preset: string | null;
  patterns: string;
  results: string;
  done: string | null;
  recursive: boolean;
  settle: boolean;
  notifyEach: boolean;
  enabled: boolean;
}

export type WatchState =
  | { state: "watching" }
  | { state: "converting"; done: number; total: number }
  | { state: "missing" }
  | { state: "unreadable"; error: Shown }
  | { state: "paused" };

/** What a rule is doing (watch/runner.rs, RuleStatus). */
export type RuleStatus = {
  id: string;
  burstDone: number;
  /** `at` is when, in Unix seconds. */
  lastFailed: { name: string; reason: string; at: number } | null;
  note: string | null;
} & WatchState;

/** A rule as the Watch folders view shows it (app.rs, RuleView). */
export type RuleView = Rule & {
  command: string;
  status: RuleStatus;
  today: number;
  folderLabel: string;
  resultsLabel: string;
  doneLabel: string | null;
};

/** A rule being made or edited (app.rs, RuleDraftView). */
export interface RuleDraftView {
  rule: Rule;
  command: string;
  existing: number;
  /** Its folders with ~ for home (UI-18). */
  labels: { folder: string; results: string; done: string | null };
}

export type NotificationsState = "allowed" | "off" | "notAsked";

/** The wheel's hub (UI-41): a large top line over a small one. */
export interface HubText {
  top: string;
  bottom: string;
}

/** What the wheel shows (app/wheel.rs): its formats, their hover labels,
 * the hub, what a drop on the hub adds to, and whether it waits for a click. */
export interface WheelShow {
  formats: FormatId[];
  labels: string[];
  hub: HubText;
  /** The queue's mode or preset, in capitals: "QUEUE · CONVERT". */
  queue: string;
  /** Shown by Convert with Persimmon: it waits for a click or a key. */
  click: boolean;
  /** Ready; reading the files, with the recent formats standing in; or
   * dimmed, when nothing fits (UI-35). */
  state: OfferState;
  /** False when an edge moved it off the pointer: it lights nothing
   * until the pointer moves (UI-42). */
  armed: boolean;
}

export type OfferState = "ready" | "reading" | "dimmed";

/** The choice the wheel took, shown for a moment before it goes (UI-40):
 * the segment picked (null for the hub), and ADDED over the count. */
export interface WheelConfirm {
  index: number | null;
  hub: HubText;
}
