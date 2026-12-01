// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { alreadyMessage, appliedMessage, cantBecomeMessage, modeChangeMessage, noteMessage, skippedMessage, target, whyLine } from "./format";
import type { RowView } from "./types";

const row = (over: Partial<RowView>) => ({ op: "convert", from: "png", to: "jpeg", ...over }) as RowView;

describe("format", () => {
  it("a Compress row keeps its format", () => {
    expect(target(row({ op: "compress", from: "png", to: null }))).toBe("PNG");
  });
  it("names the target, or EXTRACT", () => {
    expect(target(row({}))).toBe("JPEG");
    expect(target(row({ op: "extract", to: null }))).toBe("EXTRACT");
  });
  it("says how many files were already queued", () => {
    expect(alreadyMessage(1)).toBe("1 file is already in the queue");
    expect(alreadyMessage(2)).toBe("2 files are already in the queue");
  });
  it("puts an add's notes in one message", () => {
    expect(noteMessage({ already: 2, skipped: null })).toBe("2 files are already in the queue");
    expect(noteMessage({ already: 0, skipped: { count: 1, why: { kind: "convert" } } })).toBe("1 file skipped: can't be converted");
    expect(noteMessage({ already: 2, skipped: { count: 1, why: { kind: "convert" } } })).toBe(
      "2 files are already in the queue · 1 file skipped: can't be converted",
    );
  });
  it("says what a dropped folder left out, and why", () => {
    expect(skippedMessage({ count: 1, why: { kind: "convert" } })).toBe("1 file skipped: can't be converted");
    expect(skippedMessage({ count: 3, why: { kind: "become", name: "WebP" } })).toBe("3 files skipped: can't become WebP");
    expect(skippedMessage({ count: 2, why: { kind: "compress" } })).toBe("2 files skipped: can't be compressed");
  });
  it("says a preset was applied", () => {
    expect(appliedMessage("Web image", 4)).toBe("Web image applied to 4 files");
    expect(appliedMessage("Web image", 1)).toBe("Web image applied to 1 file");
  });
  it("says which files keep their format", () => {
    expect(cantBecomeMessage(2, "jpeg")).toBe("2 files can’t become JPEG — they keep their format");
    expect(cantBecomeMessage(1, "jpeg")).toBe("1 file can’t become JPEG — it keeps its format");
  });
  it("modeChangeMessage says what new files get", () => {
    expect(modeChangeMessage("compress", 6)).toBe("New files will be compressed. The 6 files already here keep their job.");
    expect(modeChangeMessage("extract", 1)).toBe("New files will be extracted. The file already here keeps its job.");
    expect(modeChangeMessage("convert", 2)).toBe("New files will be converted. The 2 files already here keep their job.");
    expect(modeChangeMessage("combine", 2)).toBe("New files will be combined. The 2 files already here keep their job.");
  });
  it("the why line joins reason and fix quietly", () => {
    expect(whyLine({ code: "X", file: null, reason: "The disk is full", fix: "Free some space, then drag it in again." })).toBe(
      "The disk is full — free some space, then drag it in again.");
    expect(whyLine({ code: "X", file: null, reason: "Office formats need LibreOffice", fix: "LibreOffice isn't installed." })).toBe(
      "Office formats need LibreOffice — LibreOffice isn't installed.");
    expect(whyLine({ code: "X", file: null, reason: "It's damaged", fix: null })).toBe("It's damaged");
  });
});
