// SPDX-License-Identifier: GPL-3.0-or-later
// Development only: the data the dev mock serves, chosen by the page's URL
// (`?scenario=receiving`, `settings.html?scenario=finder-off`,
// `wheel.html?offer=mixed`, `drop.html?state=running`), so each screen can
// be looked at in each state (UI-31). Production builds leave this out.
import type { BatchView, EnginesView, FixAction, NotificationsState, PresetView, RowView, RuleView, SettingsView, WheelShow } from "./types";
import { NOW, batch, presets, view } from "../test/fixtures";

export type ScenarioName =
  | "default" | "long-queue" | "archives" | "receiving" | "receiving-states" | "receiving-only" | "first-run" | "upgrade-tip" | "many-errors" | "watch" | "history-phase3"
  | "finder-on" | "finder-off" | "engines-none" | "engines-hw" | "ffmpeg-missing";

export interface Scenario {
  name: ScenarioName;
  rows: RowView[];
  settings: SettingsView;
  rules: RuleView[];
  notifications: NotificationsState;
  history: BatchView[];
  engines: EnginesView;
  presets: PresetView[];
  /** The wheel page's offer (`wheel.html?offer=…`), sent as `wheel-show`. */
  wheel: WheelShow | null;
}

const SETTINGS: SettingsView = {
  output: { mode: "beside" }, fallback: "/Users/me/Downloads/Persimmon", mode: "convert", dropWindow: false, preset: null,
  outputLabel: "beside original", fallbackLabel: "~/Downloads/Persimmon", startAtLogin: false, wheel: false, wheelRecent: [],
  firstRunSeen: true, wheelTipSeen: true, newInstall: false,
};

const ENGINES: EnginesView = {
  ffmpeg: { path: "/Applications/Persimmon.app/Contents/MacOS/ffmpeg", version: "9.0.2" }, ffmpegError: null, images: true, rar: true, version: "0.5.0", hardware: ["H.264", "HEVC"],
};

let nextId = 1;
const base = (name: string, over: Partial<RowView>): RowView => ({
  id: nextId++, rev: 1, note: null, quality: null, held: false, inputs: [`/Users/me/Pictures/${name}`], path: `/Users/me/Pictures/${name}`, name,
  from: null, to: null, op: "convert", size: 1_000_000, output: null, state: "queued", ...over,
} as RowView);

const DEFAULT_ROWS = (): RowView[] => [
  base("interview-raw.mov", { inputs: ["/Users/me/Movies/interview-raw.mov"], path: "/Users/me/Movies/interview-raw.mov", from: "mov", to: "mp4", size: 1_400_000_000, output: "/Users/me/Movies/interview-raw.mp4", state: "running", fraction: 0.62 } as Partial<RowView>),
  base("hero.png", { from: "png", to: "webp", size: 4_200_000, output: "/Users/me/Pictures/hero.webp", state: "done", outputSize: 480_000 } as Partial<RowView>),
  base("memo.wav", { inputs: ["/Users/me/Music/memo.wav"], path: "/Users/me/Music/memo.wav", from: "wav", to: "mp3", size: 86_000_000, output: "/Users/me/Music/memo.mp3" }),
  base("scan.tif", { inputs: ["/Users/me/Downloads/scan.tif"], path: "/Users/me/Downloads/scan.tif", from: "tiff", to: "jpeg", size: 12_000_000, state: "failed", error: { code: "INPUT_NOT_FOUND", file: "/Users/me/Downloads/scan.tif", reason: "no such file", fix: null } } as Partial<RowView>),
  base("photos.zip", { inputs: ["/Users/me/Downloads/photos.zip"], path: "/Users/me/Downloads/photos.zip", from: "zip", op: "extract", size: 31_000_000, output: "/Users/me/Downloads/photos", state: "cancelled" }),
  base("huge.png", { from: "png", to: "webp", size: 9_800_000, state: "failed", error: { code: "UNSUPPORTED_INPUT", file: "/Users/me/Pictures/huge.png", reason: "WebP can't be wider or taller than 16383 pixels (this image is 20000×12000)", fix: "Set a size limit of 16383 px or less, or pick PNG or JPEG." } } as Partial<RowView>),
  base("merged.pdf", { inputs: ["/Users/me/Desktop/scan-1.png", "/Users/me/Desktop/scan-2.png", "/Users/me/Desktop/notes.pdf"], path: "/Users/me/Desktop/scan-1.png", to: "pdf", op: "merge", size: 5_200_000, output: "/Users/me/Desktop/merged.pdf" }),
  base("Invoice.png", { note: "Saved to ~/Downloads/Persimmon — the original's folder isn't writable", inputs: ["/Users/me/Library/Mail/x/Invoice.png"], path: "/Users/me/Library/Mail/x/Invoice.png", from: "png", to: "jpeg", size: 900_000, output: "/Users/me/Downloads/Persimmon/Invoice.jpg", state: "done", outputSize: 210_000 } as Partial<RowView>),
  base("small.jpg", { from: "jpeg", to: "jpeg", op: "compress", quality: "high", size: 120_000, state: "notSmaller" }),
];

const receivingRow = (name: string, slow: boolean, photos: boolean): RowView =>
  base(name, { inputs: [], path: "", to: "jpeg", size: 0, state: "receiving", slow, photos, armed: false } as Partial<RowView>);

const RECEIVING_ROWS = (): RowView[] => [
  receivingRow("IMG_4821.HEIC", false, true),
  receivingRow("IMG_0233.HEIC", true, true),
  receivingRow("Invoice.pdf", false, false),
  base("IMG_0901.HEIC", { inputs: [], path: "", to: "jpeg", state: "failed", error: { code: "OUTPUT_NOT_WRITABLE", file: null, reason: "The disk is full", fix: "Free some space, then drag it in again." } } as Partial<RowView>),
  base("IMG_0902.HEIC", { inputs: [], path: "", to: "jpeg", state: "cancelled" }),
  base("song.mp3", { inputs: ["/Users/me/Library/Caches/Persimmon/promised/1-1/song.mp3"], path: "/Users/me/Library/Caches/Persimmon/promised/1-1/song.mp3", from: "mp3", to: "wav", held: true, note: "song.mp3 can’t become JPEG — pick a format, then Start." }),
  base("IMG_4790.HEIC", { from: "heic", to: "jpeg", output: "/Users/me/Downloads/Persimmon/IMG_4790.jpg", note: "Saved to ~/Downloads/Persimmon — the original is in Photos", state: "done", outputSize: 1_100_000 } as Partial<RowView>),
];

/** The Receiving rows artboard, row for row (UI-32, 33, 45, 46). */
const RECEIVING_STATES = (): RowView[] => [
  receivingRow("IMG_4821.HEIC", false, true),
  { ...receivingRow("IMG_0233.HEIC", true, true), armed: true } as RowView,
  receivingRow("Invoice.pdf", false, false),
  base("IMG_4821.HEIC", { inputs: ["/Users/me/Library/Caches/Persimmon/promised/1-1/IMG_4821.HEIC"], from: "heic", to: "jpeg", size: 2_400_000, note: "Arrived — it converts with the rest." }),
  base("song.mp3", { inputs: ["/Users/me/Library/Caches/Persimmon/promised/1-2/song.mp3"], from: "mp3", to: "wav", size: 4_100_000, held: true, note: "song.mp3 can’t become JPEG — pick a format, then Start." }),
  base("IMG_0901.HEIC", { inputs: [], path: "", to: "jpeg", size: 0, state: "failed", error: { code: "OUTPUT_NOT_WRITABLE", file: null, reason: "The disk is full", fix: "Free some space, then drag it in again." } } as Partial<RowView>),
  base("IMG_0902.HEIC", { inputs: [], path: "", to: "jpeg", size: 0, state: "cancelled" }),
];

/** Past the filter's threshold: 25 rows, some finished, one running. */
const LONG_ROWS = (): RowView[] =>
  Array.from({ length: 25 }, (_, i) => {
    const name = i % 3 === 0 ? `IMG_${4800 + i}.HEIC` : i % 3 === 1 ? `scan-${i}.png` : `clip-${i}.mov`;
    const [from, to] = i % 3 === 0 ? ["heic", "jpeg"] : i % 3 === 1 ? ["png", "webp"] : ["mov", "mp4"];
    const state = i < 6 ? { state: "done", outputSize: 400_000 } : i === 6 ? { state: "running", fraction: 0.3 } : { state: "queued" };
    return base(name, { from, to, size: 2_000_000 + i * 10_000, ...state } as Partial<RowView>);
  });

const CODES = ["INTERNAL", "USAGE", "UNSUPPORTED_INPUT", "BACKEND_MISSING", "CORRUPT_INPUT", "OUTPUT_NOT_WRITABLE", "INPUT_NOT_FOUND", "UNSUPPORTED_CONVERSION", "OUTPUT_EXISTS", "CANCELLED"] as const;
const FIXES: Record<(typeof CODES)[number], string | null> = {
  INTERNAL: "Report this, with the file if you can.", USAGE: null, UNSUPPORTED_INPUT: "Pick another format.",
  BACKEND_MISSING: "Install FFmpeg: brew install ffmpeg", CORRUPT_INPUT: "Remove this file from the queue.",
  OUTPUT_NOT_WRITABLE: "Choose another output folder in Settings → Output.", INPUT_NOT_FOUND: "Remove this file from the queue.",
  UNSUPPORTED_CONVERSION: "Pick another format.", OUTPUT_EXISTS: "Remove or rename the existing file.", CANCELLED: null,
};
const ACTIONS: Partial<Record<(typeof CODES)[number], FixAction>> = {
  UNSUPPORTED_INPUT: "pickFormat", UNSUPPORTED_CONVERSION: "pickFormat", BACKEND_MISSING: "install",
  CORRUPT_INPUT: "remove", INPUT_NOT_FOUND: "remove", OUTPUT_NOT_WRITABLE: "chooseOutputFolder",
};
const ERROR_ROWS = (): RowView[] =>
  CODES.map((code, i) => base(`file-${i + 1}.png`, { from: "png", to: "webp", state: "failed", error: { code, file: `/Users/me/Pictures/file-${i + 1}.png`, reason: `a ${code.toLowerCase().replace(/_/g, " ")} failure`, fix: FIXES[code], action: ACTIONS[code] ?? null } } as Partial<RowView>));

const RULE_FIX = "Press Scan now to try again, or choose another folder for this rule.";
const WATCH_RULES = (): RuleView[] => [
  view({ id: "a", folder: "/Users/me/Inbox", folderLabel: "~/Inbox", today: 24 }, { id: "a", state: "watching" }),
  view({ id: "b", folder: "/Users/me/Footage", folderLabel: "~/Footage", target: "mp4" }, { id: "b", state: "converting", done: 3, total: 7, burstDone: 3 } as never),
  view({ id: "c", folder: "/Volumes/Card/DCIM", folderLabel: "/Volumes/Card/DCIM" }, { id: "c", state: "missing" }),
  view({ id: "d", folder: "/Users/me/Downloads/in", folderLabel: "~/Downloads/in" }, { id: "d", state: "unreadable", error: { code: "UNSUPPORTED_INPUT", file: "/Users/me/Downloads/in", reason: "Persimmon can’t read this folder", fix: "Allow it in System Settings → Privacy & Security → Files and Folders." } } as never),
  view({ id: "e", folder: "/Users/me/Shared", folderLabel: "~/Shared" }, { id: "e", state: "unreadable", error: { code: "INTERNAL", file: "/Users/me/Shared", reason: "Couldn’t watch this folder: too many open files", fix: RULE_FIX } } as never),
  view({ id: "f", folder: "/Users/me/Old", folderLabel: "~/Old", enabled: false }, { id: "f", state: "paused" }),
  view({ id: "g", folder: "/Users/me/Scans", folderLabel: "~/Scans", today: 5 }, { id: "g", state: "watching", lastFailed: { name: "scan.tif", reason: "it’s damaged", at: NOW - 3_600 } }),
  view({ id: "h", folder: "/Users/me/Exports", folderLabel: "~/Exports" }, { id: "h", state: "watching", note: "Couldn't read what this rule had converted, so files already here were left alone" }),
];

const DEFAULT_HISTORY = (): BatchView[] => [
  batch({ id: "today" }),
  batch({ id: "yesterday", finished: NOW - 86_400, started: NOW - 86_470, undoable: false, undone: true, source: "drop" }),
  batch({ id: "older", finished: NOW - 3 * 86_400, started: NOW - 3 * 86_400 - 40, preset: null, source: "opened" }),
];

const PHASE3_HISTORY = (): BatchView[] => {
  const finder = batch({ id: "finder", source: "finder" });
  const wheel = batch({ id: "wheel", source: "wheel" });
  wheel.items[0] = { ...wheel.items[0], note: "Encoded in software — this Mac’s hardware encoder isn’t available." };
  const watch = batch({ id: "watch", source: "watch", rule: "a", folder: "/Users/me/Inbox", folderLabel: "~/Inbox" });
  const moved = { from: "/Users/me/Inbox/hero.png", to: "/Users/me/Inbox/done/hero.png", stamp: { size: 1, secs: 1, nanos: 0 } };
  watch.items[0] = { ...watch.items[0], moved, restored: false, movedLabel: "~/Inbox/done" };
  watch.items.push({ ...watch.items[0], inputs: ["/Users/me/Inbox/back.png"], moved: { ...moved, from: "/Users/me/Inbox/back.png" }, restored: true });
  const photos = batch({ id: "photos", source: "drop" });
  photos.items[1] = { ...photos.items[1], inputs: ["/Users/me/Library/Caches/Persimmon/promised/2-1/IMG_0901.HEIC"], received: true };
  const long = batch({ id: "long", source: "window", finished: NOW - 7_200, started: NOW - 7_300 });
  long.items = Array.from({ length: 12 }, (_, n) => ({ ...long.items[0], inputs: [`/Users/me/Pictures/trip-${n + 1}.png`], output: `/Users/me/Pictures/trip-${n + 1}.webp` }));
  return [finder, wheel, watch, photos, long];
};

const WHEELS: Record<string, Omit<WheelShow, "armed">> = {
  mov: { formats: ["mp4", "gif", "mp3", "webm", "m4a", "wav"], labels: ["MPEG-4 · H.264", "GIF · animated", "MP3 · audio", "WebM · VP9", "MPEG-4 audio · AAC", "WAV · PCM"], hub: { top: "MOV", bottom: "1 FILE" }, queue: "CONVERT", click: false, state: "ready" },
  images: { formats: ["jpeg", "webp", "png", "heic", "avif", "tiff"], labels: ["JPEG", "WebP", "PNG", "HEIC", "AVIF", "TIFF"], hub: { top: "IMAGES", bottom: "3 FILES" }, queue: "CONVERT", click: false, state: "ready" },
  mixed: { formats: [], labels: [], hub: { top: "NOTHING FITS", bottom: "2 FILES" }, queue: "CONVERT", click: false, state: "dimmed" },
  "nothing-fits": { formats: [], labels: [], hub: { top: "NOTHING FITS", bottom: "2 FILES" }, queue: "CONVERT", click: false, state: "dimmed" },
  none: { formats: [], labels: [], hub: { top: "PDF", bottom: "1 FILE" }, queue: "CONVERT", click: false, state: "ready" },
  reading: { formats: ["webp", "mp4", "gif"], labels: ["WebP", "MPEG-4 · H.264", "GIF · animated"], hub: { top: "READING", bottom: "2 FILES" }, queue: "CONVERT", click: false, state: "reading" },
  promised: { formats: ["jpeg", "png", "webp", "heic", "tiff", "avif"], labels: ["JPEG", "PNG", "WebP", "HEIC", "TIFF", "AVIF"], hub: { top: "", bottom: "3 FILES" }, queue: "CONVERT", click: false, state: "ready" },
  drop: { formats: ["webp", "mp4", "gif"], labels: ["WebP", "MPEG-4 · H.264", "GIF · animated"], hub: { top: "⇧ DROP", bottom: "" }, queue: "CONVERT", click: false, state: "ready" },
  mail: { formats: ["jpeg", "png", "webp", "heic", "tiff", "avif"], labels: ["JPEG", "PNG", "WebP", "HEIC", "TIFF", "AVIF"], hub: { top: "", bottom: "1 FILE" }, queue: "CONVERT", click: false, state: "ready" },
};

/** The wheel page's offer: `?offer=…`, waiting for a click with `&click=1`,
 * moved off the pointer by an edge with `&armed=0`. */
function wheelFor(q: URLSearchParams): WheelShow | null {
  const w = WHEELS[q.get("offer") ?? ""];
  return w ? { ...w, click: q.get("click") === "1", armed: q.get("armed") !== "0" } : null;
}

const NAMES: ScenarioName[] = ["default", "long-queue", "archives", "receiving", "receiving-states", "receiving-only", "first-run", "upgrade-tip", "many-errors", "watch", "history-phase3", "finder-on", "finder-off", "engines-none", "engines-hw", "ffmpeg-missing"];

/** The scenario a page's `location.search` names; anything unknown is the default. */
export function scenario(search: string): Scenario {
  const q = new URLSearchParams(search);
  const asked = q.get("scenario") ?? "default";
  const name: ScenarioName = (NAMES as string[]).includes(asked) ? (asked as ScenarioName) : "default";
  const drop = q.get("state");
  nextId = 1;
  const s: Scenario = {
    name, rows: DEFAULT_ROWS(), settings: { ...SETTINGS }, rules: [], notifications: "allowed",
    history: DEFAULT_HISTORY(), engines: { ...ENGINES }, presets, wheel: wheelFor(q),
  };
  switch (name) {
    case "receiving": s.rows = RECEIVING_ROWS(); break;
    case "long-queue": s.rows = LONG_ROWS(); break;
    case "archives": s.rows = Array.from({ length: 12 }, (_, i) => base(`photos-${i + 1}.zip`, { from: "zip", to: null, op: "extract" })); s.settings = { ...SETTINGS, mode: "extract" }; break;
    case "receiving-states": s.rows = RECEIVING_STATES(); break;
    case "receiving-only": s.rows = RECEIVING_ROWS().filter((r) => r.state === "receiving"); break;
    case "first-run": s.rows = []; s.settings = { ...SETTINGS, newInstall: true, firstRunSeen: false, wheelTipSeen: false }; break;
    case "upgrade-tip": s.rows = []; s.settings = { ...SETTINGS, newInstall: false, wheelTipSeen: false, wheel: false }; break;
    case "many-errors": s.rows = ERROR_ROWS(); break;
    case "watch": s.rules = WATCH_RULES(); s.notifications = q.get("notifications") === "off" ? "off" : q.get("notifications") === "notAsked" ? "notAsked" : "allowed"; break;
    case "history-phase3": s.history = PHASE3_HISTORY(); break;
    case "finder-on": s.settings = { ...SETTINGS, wheel: true }; break;
    case "finder-off": s.settings = { ...SETTINGS, wheel: false }; break;
    case "engines-none": s.engines = { ...ENGINES, ffmpeg: { path: "/opt/homebrew/bin/ffmpeg", version: "8.1" }, hardware: [] }; break;
    case "engines-hw": s.engines = { ...ENGINES }; break;
    case "ffmpeg-missing": s.engines = { ...ENGINES, ffmpeg: null, hardware: [], ffmpegError: { code: "BACKEND_MISSING", file: null, reason: "FFmpeg isn't installed", fix: "Persimmon's FFmpeg is missing or damaged. Reinstall Persimmon." } }; break;
    default: break;
  }
  if (drop === "idle") s.rows = [];
  if (drop === "running") s.rows = DEFAULT_ROWS().map((r, i) => (i < 2 ? ({ ...r, state: "running", fraction: 0.4 } as RowView) : r));
  return s;
}
