// SPDX-License-Identifier: GPL-3.0-or-later
// Development only: when the UI runs in a plain browser (`npm run dev`,
// outside Tauri), fake every command the app invokes, from the scenario the
// page's URL names (scenarios.ts), and deliver events to the handlers pages
// register, so every screen can be looked at in every state (UI-31).
// Production builds leave this file out.
import type { Rule, RowView } from "./types";
import { scenario, type Scenario } from "./scenarios";

type Handler = (e: { event: string; id: number; payload: unknown }) => void;
const callbacks = new Map<number, Handler>();
/** The app's ~ labels, as the mock's home is /Users/<name>. */
const tilde = (p: unknown) => String(p).replace(/^\/Users\/[^/]+/, "~");
const listeners: { event: string; handler: number }[] = [];

function commandsFor(s: Scenario): Record<string, (a: Record<string, unknown>) => unknown> {
  const settings = s.settings;
  const rows = () => s.rows;
  const rules = () => s.rules;
  return {
    // The queue.
    queue_rows: rows,
    add_paths: () => [],
    pick_files: () => [],
    drop_paths: () => [],
    set_target: () => ({ changed: [], skipped: 2 }),
    targets: () => ["avif", "jpeg", "mp3", "mp4", "png", "tiff", "webp"],
    set_quality: (a) => rows().filter((r) => (a.ids as number[]).includes(r.id) && r.op === "compress").map((r) => ({ ...r, quality: a.quality })),
    remove_rows: (a) => a.ids,
    clear_finished: (a) => rows().filter((r) => (a.ids as number[]).includes(r.id) && ["done", "notSmaller", "cancelled"].includes(r.state)).map((r) => r.id),
    set_menu_state: () => null,
    cancel_all: () => rows().filter((r) => r.state === "running" || r.state === "receiving").length,
    start: () => null,
    cancel_row: () => true,
    retry_row: () => null,
    reveal_row: () => null,
    reorder_input: () => null,
    remove_input: () => null,
    quit_now: () => null,
    // The wheel.
    wheel_drop: () => null,
    wheel_pick: () => null,
    // Settings.
    get_settings: () => settings,
    set_mode: (a) => ({ ...settings, mode: a.mode }),
    set_output_beside: () => settings,
    choose_output_folder: () => settings,
    choose_fallback_folder: () => settings,
    toggle_drop_window: () => true,
    open_settings: () => null,
    set_drop_window_at_launch: (a) => ({ ...settings, dropWindow: a.on }),
    set_wheel: (a) => ({ ...settings, wheel: a.on }),
    dismiss_card: (a) => (a.card === "firstRun" ? { ...settings, firstRunSeen: true, wheelTipSeen: true } : { ...settings, wheelTipSeen: true }),
    set_start_at_login: (a) => ({ ...settings, startAtLogin: a.on }),
    open_sources: () => true,
    open_licences: () => false,
    open_keyboard_shortcuts: () => true,
    open_help: () => true,
    engines: () => s.engines,
    // Presets.
    presets: () => s.presets,
    use_preset: (a) => ({ ...settings, preset: a.id }),
    apply_preset: (a) => rows().filter((r) => (a.ids as number[]).includes(r.id) && (r.state === "queued" || r.state === "failed")),
    save_preset: () => s.presets,
    delete_preset: () => s.presets,
    // History.
    history: (a) => (a.filter === "undoable" ? s.history.filter((b) => b.undoable) : s.history),
    undo_batch: () => ({ trashed: 1, restored: 0, skipped: ["hero.webp was changed or moved since it was converted, so it was left alone"] }),
    undo_last: () => ({ trashed: 1, restored: 0, skipped: [] }),
    clear_history: () => true,
    retry_item: () => [],
    reveal_path: () => null,
    // Watch folders.
    watch_rules: rules,
    watch_targets: () => ["jpeg", "mp4", "pdf", "png", "webp"],
    watch_patterns: () => "*.jpg,*.png",
    pick_watch_folder: () => "/Users/me/Inbox",
    new_rule: (a) => ({ rule: { ...rules()[0] ?? {}, id: "new", folder: a.folder, target: a.target }, command: `prsm watch ${a.folder} --to ${a.target}`, existing: 0,
      labels: { folder: tilde(a.folder), results: `${tilde(a.folder)}/converted`, done: null } }),
    rule_draft: (a) => ({ rule: a.rule, command: "prsm watch …", existing: 0,
      labels: { folder: tilde((a.rule as Rule).folder), results: tilde((a.rule as Rule).results), done: (a.rule as Rule).done ? tilde((a.rule as Rule).done) : null } }),
    save_rule: rules,
    toggle_rule: rules,
    remove_rule: (a) => rules().filter((r) => r.id !== a.id),
    scan_rule: () => 3,
    copy_command: () => true,
    copy_text: () => true,
    notifications: () => s.notifications,
    open_notification_settings: () => true,
    open_privacy_settings: () => true,
  };
}

let commands: Record<string, (a: Record<string, unknown>) => unknown> = commandsFor(scenario(""));

/** Every command the mock answers. */
export function mockedCommands(): string[] {
  return Object.keys(commands).sort();
}

/** Deliver `payload` as `event` to every handler a page registered. */
export function emitMock(event: string, payload: unknown): void {
  for (const l of listeners.filter((x) => x.event === event)) {
    callbacks.get(l.handler)?.({ event, id: l.handler, payload });
  }
}

export function installDevMock(search: string = location.search): void {
  const w = window as unknown as Record<string, unknown>;
  if (w.__TAURI_INTERNALS__) return;
  const s = scenario(search);
  commands = commandsFor(s);
  let next = 1;
  w.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: "main" }, currentWebview: { label: "main", windowLabel: "main" } },
    transformCallback: (f: Handler) => { const id = next++; callbacks.set(id, f); return id; },
    unregisterCallback: (id: number) => { callbacks.delete(id); },
    invoke: async (cmd: string, args: Record<string, unknown>) => {
      if (cmd === "plugin:event|listen") {
        listeners.push({ event: String(args.event), handler: Number(args.handler) });
        return next++;
      }
      if (cmd.startsWith("plugin:event|")) return null;
      return commands[cmd]?.(args ?? {}) ?? null;
    },
  };
  // A page that starts from an event gets it once its listeners are in.
  if (s.wheel) setTimeout(() => emitMock("wheel-show", s.wheel), 50);
}

export type { RowView };
