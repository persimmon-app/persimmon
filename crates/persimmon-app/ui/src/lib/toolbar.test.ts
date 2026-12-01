// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { controlFor, primary } from "./toolbar";
import type { RowView } from "./types";

let next = 1;
const row = (over: Record<string, unknown> = {}): RowView =>
  ({ id: next++, rev: 1, path: "/x/a.png", inputs: ["/x/a.png"], name: "a.png", from: "png", to: "webp", op: "convert",
    size: 1, output: null, note: null, quality: null, held: false, state: "queued", ...over }) as RowView;
const ids = (rows: RowView[]) => rows.map((r) => r.id);

describe("toolbar", () => {
  it("each job shows its control", () => {
    const convert = [row({ to: "webp" }), row({ to: "webp" })];
    expect(controlFor(convert, ids(convert), "convert")).toEqual({ kind: "output", current: "webp", held: false });
    const compress = [row({ op: "compress", quality: "high" }), row({ op: "compress", quality: "high" })];
    expect(controlFor(compress, ids(compress), "convert")).toEqual({ kind: "quality", current: "high" });
    const mixedQuality = [row({ op: "compress", quality: "high" }), row({ op: "compress", quality: "low" })];
    expect(controlFor(mixedQuality, ids(mixedQuality), "compress")).toEqual({ kind: "quality", current: null });
    const merge = [row({ op: "merge", to: "pdf", inputs: ["/a", "/b"] })];
    expect(controlFor(merge, ids(merge), "combine")).toEqual({ kind: "into", current: "pdf", held: false });
    const extract = [row({ op: "extract", to: null })];
    expect(controlFor(extract, ids(extract), "extract")).toEqual({ kind: "extract" });
  });

  it("an empty queue shows the mode's control", () => {
    expect(controlFor([], [], "convert")).toEqual({ kind: "output", current: null, held: false });
    expect(controlFor([], [], "compress")).toEqual({ kind: "quality", current: null });
    expect(controlFor([], [], "extract")).toEqual({ kind: "extract" });
    expect(controlFor([], [], "combine")).toEqual({ kind: "into", current: null, held: false });
  });

  it("a mixed selection shows no control and Start counts every runnable row", () => {
    const rows = [row({ op: "convert" }), row({ op: "compress", quality: "high" })];
    expect(controlFor(rows, ids(rows), "convert")).toEqual({ kind: "none" });
    expect(primary(rows, "convert")).toEqual({ label: "Start 2 files", enabled: true, title: "Start (⌘↩)" });
  });

  it("the button names the job and counts what Start runs", () => {
    expect(primary([row(), row(), row(), row()], "compress").label).toBe("Convert 4 files");
    expect(primary([row()], "convert").label).toBe("Convert 1 file");
    expect(primary([row({ op: "extract" }), row({ op: "extract" }), row({ op: "extract" })], "convert").label).toBe("Extract 3 archives");
    expect(primary([row({ op: "merge", inputs: ["/1", "/2", "/3", "/4", "/5"] })], "combine").label).toBe("Combine 5 files");
    const others = [
      row({ held: true }),
      row({ state: "receiving", slow: false, photos: true, inputs: [] }),
      row({ state: "failed", error: { code: "X", file: null, reason: "r", fix: null } }),
    ];
    expect(primary([row(), ...others], "convert").label).toBe("Convert 1 file");
  });

  it("no runnable rows: the verb alone, disabled", () => {
    expect(primary([], "compress")).toEqual({ label: "Compress", enabled: false, title: "Start (⌘↩)" });
  });

  it("rows still coming enable Start", () => {
    const coming = [row({ state: "receiving", slow: false, photos: true, inputs: [] })];
    expect(primary(coming, "convert")).toEqual({
      label: "Convert", enabled: true, title: "Start (⌘↩) — files still coming run as they arrive",
    });
  });
  it("a held row in scope asks for a format, whatever it shows", () => {
    const rows = [row({ held: true, to: "jpeg" })];
    expect(controlFor(rows, ids(rows), "convert")).toEqual({ kind: "output", current: null, held: true });
  });
});
