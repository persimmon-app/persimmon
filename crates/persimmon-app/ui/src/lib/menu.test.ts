// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { menuState } from "./menu";
import type { RowView } from "./types";

let next = 1;
const row = (over: Record<string, unknown> = {}): RowView =>
  ({ id: next++, rev: 1, path: "/x/a.png", inputs: ["/x/a.png"], name: "a.png", from: "png", to: "webp", op: "convert",
    size: 1, output: null, note: null, quality: null, held: false, state: "queued", ...over }) as RowView;

const input = (over: Record<string, unknown> = {}) => ({
  rows: [] as RowView[], selected: [] as number[], anchor: null, view: "queue" as const, mode: "convert" as const,
  preset: null, undoable: false, rule: null, ...over,
});

describe("menuState", () => {
  it("start follows the primary button", () => {
    expect(menuState(input({ rows: [row()] })).start).toBe(true);
    expect(menuState(input({ rows: [row({ state: "receiving", slow: false, photos: true, armed: false, inputs: [] })] })).start).toBe(true);
    expect(menuState(input({ rows: [row({ state: "done", outputSize: 1 })] })).start).toBe(false);
  });

  it("cancel and cancel all need a running or receiving row", () => {
    const off = menuState(input({ rows: [row()] }));
    expect([off.cancel, off.cancelAll]).toEqual([false, false]);
    const on = menuState(input({ rows: [row({ state: "running", fraction: 0.2 })] }));
    expect([on.cancel, on.cancelAll]).toEqual([true, true]);
    expect(menuState(input({ rows: [row({ state: "receiving", slow: false, photos: true, armed: false, inputs: [] })] })).cancelAll).toBe(true);
  });

  it("retry needs a failed or cancelled row with inputs selected", () => {
    const failed = row({ state: "failed", error: { code: "X", file: null, reason: "r", fix: null } });
    const dead = row({ state: "cancelled", inputs: [] });
    expect(menuState(input({ rows: [failed] })).retry).toBe(false);
    expect(menuState(input({ rows: [failed], selected: [failed.id] })).retry).toBe(true);
    expect(menuState(input({ rows: [dead], selected: [dead.id] })).retry).toBe(false);
  });

  it("reveal needs a done row selected", () => {
    const done = row({ state: "done", outputSize: 1 });
    expect(menuState(input({ rows: [done] })).reveal).toBe(false);
    expect(menuState(input({ rows: [done], selected: [done.id] })).reveal).toBe(true);
  });

  it("clear finished needs a done, already-small or cancelled row", () => {
    expect(menuState(input({ rows: [row()] })).clearFinished).toBe(false);
    for (const state of [{ state: "done", outputSize: 1 }, { state: "notSmaller" }, { state: "cancelled" }]) {
      expect(menuState(input({ rows: [row(state)] })).clearFinished).toBe(true);
    }
    expect(menuState(input({ rows: [row({ state: "failed", error: { code: "X", file: null, reason: "r", fix: null } })] })).clearFinished).toBe(false);
  });

  it("passes undo, the focused rule, the view, mode and preset through", () => {
    const s = menuState(input({ undoable: true, rule: { paused: true }, view: "history", mode: "compress", preset: "web-image" }));
    expect(s).toMatchObject({ undoLast: true, rule: { paused: true }, view: "history", mode: "compress", preset: "web-image" });
    expect(menuState(input()).rule).toBeNull();
  });
});
