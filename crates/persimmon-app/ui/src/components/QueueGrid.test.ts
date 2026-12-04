// SPDX-License-Identifier: GPL-3.0-or-later
// The queue as VoiceOver and the keyboard meet it: a grid that holds focus
// and points at the active row.
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";
import type { RowView } from "../lib/types";

const h = vi.hoisted(() => {
  const r = (id: number, name: string, state: Record<string, unknown>): unknown => ({
    id, rev: 1, path: `/x/${name}`, inputs: [`/x/${name}`], name, from: "png", to: "jpeg", op: "convert",
    size: 1000, output: null, note: null, preset: null, ...state,
  });
  return {
    rows: [
      r(1, "a.png", { state: "queued" }),
      r(2, "b.png", { state: "running", fraction: 0.2 }),
      r(3, "c.png", { state: "failed", error: { code: "CORRUPT_INPUT", file: "/x/c.png", reason: "it's damaged", fix: "Remove this file from the queue." } }),
    ],
    handlers: {} as Record<string, (x: unknown) => void>,
    calls: [] as unknown[][],
    settings: null as unknown,
    rules: [] as unknown[],
    found: 0 as number | null,
  };
});

vi.mock("../lib/ipc", () => {
  const listen = (name: string) => (f: (x: unknown) => void) => { h.handlers[name] = f; return Promise.resolve(() => {}); };
  const empty = () => Promise.resolve([]);
  return {
    queueRows: () => Promise.resolve(h.rows), getSettings: () => Promise.resolve(h.settings), presets: empty,
    removeRows: (ids: number[]) => Promise.resolve(ids),
    dismissCard: () => Promise.resolve(h.settings), setWheel: () => Promise.resolve(h.settings),
    history: empty, onHistory: listen("history"), onHistoryCleared: listen("cleared"),
    onPresets: listen("presets"), onUndoReport: listen("undo"), onRow: listen("row"),
    onConfirmQuit: listen("quit"), onSettings: listen("settings"), onQueueNote: listen("note"),
    watchRules: () => Promise.resolve(h.rules),
    scanRule: (id: string) => { h.calls.push(["scanRule", id]); return Promise.resolve(h.found); }, notifications: () => Promise.resolve("allowed"), onWatch: listen("watch"),
    onShowBatch: listen("show-batch"), onShowRow: listen("show-row"),
    setMenuState: (state: unknown) => { h.calls.push(["setMenuState", state]); return Promise.resolve(); },
    onMenu: listen("menu"),
    start: () => { h.calls.push(["start"]); return Promise.resolve(); },
    setMode: (m: string) => { h.calls.push(["setMode", m]); return Promise.resolve(h.settings); },
    usePreset: (id: string) => { h.calls.push(["usePreset", id]); return Promise.resolve(h.settings); },
    applyPreset: () => Promise.resolve([]),
    pickWatchFolder: () => { h.calls.push(["pickWatchFolder"]); return Promise.resolve(null); },
    pickFiles: () => { h.calls.push(["pickFiles"]); return Promise.resolve([]); },
    retryRow: () => Promise.resolve(null), revealRow: () => Promise.resolve(null),
    cancelRow: (id: number) => { h.calls.push(["cancelRow", id]); return Promise.resolve(true); },
    clearFinished: (ids: number[]) => { h.calls.push(["clearFinished", ids]); return Promise.resolve(ids.filter((id) => id === 4)); },
    cancelAll: () => { h.calls.push(["cancelAll"]); return Promise.resolve(1); },
    targets: (ids: number[]) => { h.calls.push(["targets", ids]); return Promise.resolve([]); },
  };
});
vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({ onDragDropEvent: () => Promise.resolve(() => {}) }),
}));

// jsdom has no modal dialogs: the quit question opens one.
HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) { this.open = true; };
HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) { this.open = false; };

import App from "../App.svelte";

async function grid() {
  render(App);
  await screen.findAllByRole("row");
  return screen.getByRole("grid", { name: "Queue" });
}

describe("the queue grid", () => {
  it("is a focusable grid of rows", async () => {
    const g = await grid();
    expect(g.getAttribute("tabindex")).toBe("0");
    expect(screen.getAllByRole("row")).toHaveLength(3);
  });

  it("arrow keys move the active row; progress doesn't", async () => {
    const g = await grid();
    await fireEvent.mouseDown(screen.getAllByRole("row")[0]);
    await fireEvent.click(screen.getAllByRole("row")[0]);
    // A click keeps focus on the grid, so VoiceOver follows the arrows.
    expect(document.activeElement).toBe(g);
    expect(screen.getAllByRole("row")[0].hasAttribute("tabindex")).toBe(false);
    await fireEvent.keyDown(g, { key: "ArrowDown" });
    expect(g.getAttribute("aria-activedescendant")).toBe("row-2");
    h.handlers.row({ ...(h.rows[1] as object), rev: 2, fraction: 0.6 });
    await tick();
    expect(g.getAttribute("aria-activedescendant")).toBe("row-2");
    expect(document.activeElement).toBe(g);
  });

  it("only the active row's buttons are in the tab order", async () => {
    const g = await grid();
    await fireEvent.click(screen.getAllByRole("row")[1]);
    expect(g.getAttribute("aria-activedescendant")).toBe("row-2");
    expect(screen.getByRole("button", { name: "Cancel b.png" }).getAttribute("tabindex")).toBe("0");
    expect(screen.getByRole("button", { name: "Retry c.png" }).getAttribute("tabindex")).toBe("-1");
  });

  it("the active row shows the focus ring when the grid has keyboard focus", async () => {
    const g = await grid();
    g.focus();
    await fireEvent.keyDown(g, { key: "ArrowDown" });
    const first = () => document.getElementById("row-1")!.querySelector(".row")!;
    expect(first().classList.contains("focused")).toBe(true);
    await fireEvent.pointerDown(window);
    expect(first().classList.contains("focused")).toBe(false);
    await fireEvent.keyDown(g, { key: "ArrowDown" });
    g.blur();
    await tick();
    expect(document.getElementById("row-2")!.querySelector(".row")!.classList.contains("focused")).toBe(false);
  });

  it("the queue's new shortcuts", async () => {
    const g = await grid();
    h.calls.length = 0;
    h.handlers.row({ ...(h.rows[0] as object), rev: 2, state: "done", outputSize: 1 });
    await tick();
    await fireEvent.keyDown(g, { key: "K", code: "KeyK", metaKey: true, shiftKey: true });
    expect(h.calls.find((c) => c[0] === "clearFinished")?.[1]).toEqual([1]);
    expect(h.calls.some((c) => c[0] === "clearFinished")).toBe(true);
    await fireEvent.keyDown(g, { key: "≥", code: "Period", metaKey: true, altKey: true });
    expect(h.calls.some((c) => c[0] === "cancelAll")).toBe(true);
  });

  it("a filter narrows what the toolbar acts on", async () => {
    const many = Array.from({ length: 22 }, (_, i) => ({
      id: 100 + i, rev: 1, path: `/x/f${i}.${i % 2 ? "png" : "wav"}`, inputs: [`/x/f${i}`], name: `f${i}.${i % 2 ? "png" : "wav"}`,
      from: "png", to: "jpeg", op: "convert", size: 1, output: null, note: null, preset: null, quality: null, held: false, state: "queued",
    }));
    const saved = h.rows;
    h.rows = many;
    try {
      const g = await grid();
      const field = screen.getByRole("searchbox", { name: "Filter queue" });
      await fireEvent.input(field, { target: { value: "png" } });
      expect(screen.getAllByRole("row")).toHaveLength(11);
      await fireEvent.keyDown(g, { key: "a", metaKey: true });
      await tick();
      expect(screen.getAllByRole("row").every((r) => r.getAttribute("aria-selected") === "true")).toBe(true);
      const last = h.calls.filter((c) => c[0] === "targets").pop()!;
      expect((last[1] as number[]).length).toBe(11);
      // A selected row the filter hides leaves the selection.
      await fireEvent.input(field, { target: { value: "f1" } });
      await fireEvent.input(field, { target: { value: "" } });
      await tick();
      const selected = screen.getAllByRole("row").filter((r) => r.getAttribute("aria-selected") === "true");
      expect(selected.map((r) => r.getAttribute("aria-label")?.split(",")[0])).toEqual(["f1.png", "f11.png", "f13.png", "f15.png", "f17.png", "f19.png"]);
    } finally {
      h.rows = saved;
    }
  });

  it("a row that arrives later fades in; the opening rows don't", async () => {
    await grid();
    expect(document.querySelectorAll(".row.appear")).toHaveLength(0);
    h.handlers.row({ ...(h.rows[0] as object), id: 9, name: "late.png", rev: 1 });
    await tick();
    const late = document.getElementById("row-9")!.querySelector(".row")!;
    expect(late.classList.contains("appear")).toBe(true);
  });

  it("the filter stays while it has text, and goes with the rows", async () => {
    const many = Array.from({ length: 22 }, (_, i) => ({
      id: 200 + i, rev: 1, path: `/x/g${i}`, inputs: [`/x/g${i}`], name: `g${i}.${i % 2 ? "png" : "wav"}`,
      from: "png", to: "jpeg", op: "convert", size: 1, output: null, note: null, preset: null, quality: null, held: false, state: "queued",
    }));
    const saved = h.rows;
    h.rows = many;
    try {
      const g = await grid();
      const field = () => screen.queryByRole("searchbox", { name: "Filter queue" });
      await fireEvent.input(field()!, { target: { value: "png" } });
      await fireEvent.keyDown(g, { key: "a", metaKey: true });
      await fireEvent.keyDown(g, { key: "Backspace" });
      await tick(); await tick();
      // 11 rows left, all hidden by "png": the field must stay to clear it.
      expect(field()).not.toBeNull();
      await fireEvent.input(field()!, { target: { value: "" } });
      await tick();
      expect(screen.getAllByRole("row")).toHaveLength(11);
      expect(field()).toBeNull();
    } finally {
      h.rows = saved;
    }
  });

  it("an answered card doesn't ask again when the queue empties", async () => {
    const saved = h.rows;
    h.rows = [];
    h.settings = { output: { mode: "beside" }, fallback: "/x", mode: "convert", dropWindow: false, preset: null, outputLabel: "beside original",
      fallbackLabel: "~/x", startAtLogin: false, wheel: false, wheelRecent: [], firstRunSeen: false, wheelTipSeen: false, newInstall: true };
    try {
      render(App);
      await fireEvent.click(await screen.findByRole("button", { name: "Not now" }));
      h.handlers.row({ ...(saved[0] as object), id: 300, name: "late.png", rev: 1 });
      await tick();
      await fireEvent.click(screen.getByRole("row"));
      await fireEvent.keyDown(screen.getByRole("grid", { name: "Queue" }), { key: "Backspace" });
      await tick(); await tick();
      expect(screen.queryByRole("button", { name: "Not now" })).toBeNull();
      expect(screen.queryByText("You don’t have to open this window")).toBeNull();
    } finally {
      h.rows = saved;
      h.settings = null;
    }
  });

  it("the window keeps the menu in step", async () => {
    h.calls.length = 0;
    await grid();
    await tick();
    const states = h.calls.filter((c) => c[0] === "setMenuState").map((c) => c[1] as Record<string, unknown>);
    expect(states.at(-1)).toMatchObject({ start: true, view: "queue", mode: "convert" });
  });

  it("the menu state follows a row that finishes", async () => {
    await grid();
    h.calls.length = 0;
    h.handlers.row({ ...(h.rows[0] as object), rev: 9, state: "done", outputSize: 1 });
    await tick();
    const states = h.calls.filter((c) => c[0] === "setMenuState").map((c) => c[1] as Record<string, unknown>);
    expect(states.at(-1)).toMatchObject({ start: false, clearFinished: true });
  });

  it("each window item does what its shortcut does", async () => {
    await grid();
    h.calls.length = 0;
    h.handlers.menu("view-history");
    await tick();
    expect(screen.getByRole("searchbox", { name: "Search history" })).toBeTruthy();
    h.handlers.menu("view-queue");
    await tick();
    expect(screen.getByRole("grid", { name: "Queue" })).toBeTruthy();
    h.handlers.menu("start");
    h.handlers.menu("clear-finished");
    h.handlers.menu("mode-compress");
    h.handlers.menu("preset:web-image");
    h.handlers.menu("add-files");
    await tick();
    const names = h.calls.map((c) => c[0]);
    expect(names).toContain("start");
    expect(h.calls).toContainEqual(["setMode", "compress"]);
    expect(h.calls).toContainEqual(["usePreset", "web-image"]);
    expect(names).toContain("pickFiles");
    h.handlers.menu("new-rule");
    await tick();
    expect(names.concat(h.calls.map((c) => c[0]))).toContain("pickWatchFolder");
  });

  it("every chord the window handles is prevented", async () => {
    const g = await grid();
    const chords: KeyboardEventInit[] = [
      { key: "o", metaKey: true }, { key: "Enter", metaKey: true }, { key: ".", code: "Period", metaKey: true },
      { key: "≥", code: "Period", metaKey: true, altKey: true }, { key: "K", code: "KeyK", metaKey: true, shiftKey: true },
      { key: "r", metaKey: true }, { key: "R", code: "KeyR", metaKey: true, shiftKey: true },
      // ⌘1–⌘9 are prevented when a preset holds the number; the mock has none.
      { key: "1", metaKey: true, ctrlKey: true }, { key: "a", metaKey: true },
    ];
    for (const init of chords) {
      const e = new KeyboardEvent("keydown", { ...init, bubbles: true, cancelable: true });
      g.dispatchEvent(e);
      expect(e.defaultPrevented, JSON.stringify(init)).toBe(true);
    }
  });

  it("menu items wait while a dialog is open", async () => {
    await grid();
    h.handlers.quit({ running: 1, rules: 0 });
    await tick();
    h.calls.length = 0;
    h.handlers.menu("cancel");
    h.handlers.menu("start");
    h.handlers.menu("view-history");
    await tick();
    expect(h.calls.map((c) => c[0]).filter((n) => n === "cancelRow" || n === "start")).toEqual([]);
    expect(screen.queryByRole("searchbox", { name: "Search history" })).toBeNull();
  });

  it("progress alone doesn't resend the menu state", async () => {
    await grid();
    await tick();
    h.calls.length = 0;
    h.handlers.row({ ...(h.rows[1] as object), rev: 5, fraction: 0.5 });
    await tick();
    h.handlers.row({ ...(h.rows[1] as object), rev: 6, fraction: 0.6 });
    await tick();
    expect(h.calls.filter((c) => c[0] === "setMenuState")).toEqual([]);
  });

  it("leaving Watch folders forgets the focused rule", async () => {
    const { view } = await import("../test/fixtures");
    h.rules = [view()];
    await grid();
    h.handlers.menu("view-watch");
    await screen.findByRole("switch", { name: "Watch ~/Inbox" });
    await fireEvent.focusIn(screen.getByRole("switch", { name: "Watch ~/Inbox" }));
    h.handlers.menu("view-queue");
    await tick();
    h.calls.length = 0;
    h.handlers.menu("scan-now");
    await tick();
    expect(h.calls.filter((c) => c[0] === "scanRule")).toEqual([]);
    h.rules = [];
  });

  it("Scan now says what it found", async () => {
    const { view } = await import("../test/fixtures");
    h.rules = [view()];
    await grid();
    h.handlers.menu("view-watch");
    await fireEvent.click(await screen.findByRole("button", { name: "Show details for ~/Inbox" }));
    h.found = 3;
    await fireEvent.click(screen.getByRole("button", { name: "Scan now: ~/Inbox" }));
    expect(await screen.findByText("Found 3 new files in ~/Inbox")).toBeTruthy();
    h.found = 1;
    await fireEvent.click(screen.getByRole("button", { name: "Scan now: ~/Inbox" }));
    expect(await screen.findByText("Found 1 new file in ~/Inbox")).toBeTruthy();
    h.found = 0;
    await fireEvent.click(screen.getByRole("button", { name: "Scan now: ~/Inbox" }));
    const nothing = await screen.findByText("Nothing new in ~/Inbox");
    expect(nothing.closest(".message")?.classList.contains("note")).toBe(true);
    h.rules = [];
    h.found = 0;
  });

  it("a row pointed at before it arrives is selected when it does", async () => {
    await grid();
    h.handlers["show-row"]({ id: 12, note: "late.mp3 is waiting for a format" });
    await tick();
    h.handlers.row({ ...(h.rows[0] as object), id: 12, name: "late.mp3", rev: 1 });
    await tick();
    expect(screen.getByRole("row", { name: /late\.mp3/ }).getAttribute("aria-selected")).toBe("true");
    expect(screen.getAllByRole("row").filter((r) => r.getAttribute("aria-selected") === "true")).toHaveLength(1);
  });

  it("a row the wheel or a notification points at is selected, with its note", async () => {
    await grid();
    h.handlers["show-row"]({ id: 3, note: "c.png is waiting for a format" });
    await tick();
    expect(screen.getByRole("row", { name: /c\.png/ }).getAttribute("aria-selected")).toBe("true");
    expect(screen.getByText("c.png is waiting for a format")).toBeTruthy();
    h.handlers["show-row"]({ id: 9, note: null });
    await tick();
    expect(screen.getAllByRole("row").filter((r) => r.getAttribute("aria-selected") === "true")).toHaveLength(1);
  });
});
