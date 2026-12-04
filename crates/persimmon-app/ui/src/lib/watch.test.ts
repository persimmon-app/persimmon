// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { chipFor, failedLine, midnight, ruleSummary, statusLine, summary, workingRules } from "./watch";
import { view } from "../test/fixtures";

describe("watch lines", () => {
  it("says what a rule is doing", () => {
    expect(statusLine(view({ today: 24 }))).toBe("24 files today");
    expect(statusLine(view({ today: 1 }))).toBe("1 file today");
    expect(statusLine(view())).toBe("No files today");
    expect(statusLine(view({}, { state: "converting", done: 2, total: 7 } as never))).toBe("Converting 3 of 7…");
    expect(statusLine(view({}, { state: "converting", done: 7, total: 7 } as never))).toBe("Converting 7 of 7…");
    expect(statusLine(view({}, { state: "missing" }))).toBe("Folder not found — waiting for it");
    expect(statusLine(view({}, { state: "unreadable", error: { code: "UNSUPPORTED_INPUT", file: null, reason: "Persimmon can’t read this folder", fix: "Allow…" } } as never)))
      .toBe("Persimmon can’t read this folder");
    expect(statusLine(view({ enabled: false }, { state: "paused" }))).toBe("Paused");
  });

  it("the failure line has a time", () => {
    expect(failedLine(view())).toBeNull();
    const at = new Date(2026, 11, 3, 14, 2).getTime() / 1000;
    expect(failedLine(view({}, { lastFailed: { name: "scan.tif", reason: "it’s damaged", at } }))).toBe("Last failed at 14:02: scan.tif — it’s damaged");
  });

  it("sums up every rule", () => {
    expect(summary([])).toBe("No rules yet");
    expect(summary([view({ today: 1 })])).toBe("1 active · 1 file today");
    expect(summary([view({ today: 20 }), view({ id: "r2", today: 4 }), view({ id: "r3", enabled: false, today: 3 })])).toBe("2 active · 27 files today");
    expect(summary([view({ enabled: false })])).toBe("0 active · no files today");
  });

  it("finds local midnight", () => {
    const at = new Date(2026, 10, 24, 15, 30, 12);
    expect(midnight(at)).toBe(new Date(2026, 10, 24, 0, 0, 0).getTime() / 1000);
  });

  it("the chip says what the rule is doing", () => {
    const unreadable = (code: string) => view({}, { state: "unreadable", error: { code, file: null, reason: "r", fix: null } } as never);
    expect(chipFor(view())).toEqual({ word: "WATCHING", tone: "neutral" });
    expect(chipFor(view({}, { state: "converting", done: 2, total: 7 } as never))).toEqual({ word: "CONVERTING 3 OF 7", tone: "accent" });
    expect(chipFor(view({}, { state: "converting", done: 7, total: 7 } as never))).toEqual({ word: "CONVERTING 7 OF 7", tone: "accent" });
    expect(chipFor(view({}, { state: "missing" }))).toEqual({ word: "WAITING FOR FOLDER", tone: "attention" });
    expect(chipFor(unreadable("UNSUPPORTED_INPUT"))).toEqual({ word: "CAN’T READ", tone: "attention" });
    expect(chipFor(unreadable("IO"))).toEqual({ word: "NEEDS ATTENTION", tone: "attention" });
    expect(chipFor(view({ enabled: false }, { state: "paused" }))).toEqual({ word: "PAUSED", tone: "off" });
  });

  it("a rule's summary in one line", () => {
    expect(ruleSummary(view({ today: 24 }), "Web image")).toBe("*.jpg, *.png → WEBP · Web image · 24 files today");
    expect(ruleSummary(view({ today: 1 }), null)).toBe("*.jpg, *.png → WEBP · 1 file today");
    expect(ruleSummary(view(), null)).toBe("*.jpg, *.png → WEBP · No files today");
  });

  it("a rule that stops working isn't counted as active", () => {
    const views = [view({ today: 2 }), view({ id: "r2", today: 1 }), view({ id: "r3" }, { state: "missing" })];
    expect(summary(views)).toBe("2 active · 1 needs attention · 3 files today");
    expect(workingRules(views)).toBe(2);
    const unreadable = view({ id: "r4" }, { state: "unreadable", error: { code: "IO", file: null, reason: "r", fix: null } } as never);
    expect(workingRules([...views, unreadable, view({ id: "r5", enabled: false }, { state: "paused" })])).toBe(2);
  });
});
