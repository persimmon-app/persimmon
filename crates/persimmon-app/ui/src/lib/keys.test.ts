// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { queueOwnsKey } from "./keys";

const key = (target: Element, metaKey = false) => ({ target, metaKey }) as unknown as KeyboardEvent;

describe("queueOwnsKey", () => {
  it("handles keys when nothing else should", () => {
    expect(queueOwnsKey(key(document.body), false)).toBe(true);
  });
  it("leaves every key to the quit dialog while it's open", () => {
    expect(queueOwnsKey(key(document.body), true)).toBe(false);
    expect(queueOwnsKey(key(document.body, true), true)).toBe(false);
  });
  it("leaves plain keys to a focused form control, but not ⌘ shortcuts", () => {
    const select = document.createElement("select");
    expect(queueOwnsKey(key(select), false)).toBe(false);
    expect(queueOwnsKey(key(select, true), false)).toBe(true);
  });
  it("a text field keeps ⌘A, ⌘⌫ and ⌘ arrows; the app's own chords still work", () => {
    const field = document.createElement("input");
    field.type = "search";
    const press = (k: Record<string, unknown>) => queueOwnsKey({ target: field, metaKey: true, ...k } as unknown as KeyboardEvent, false);
    for (const key of ["a", "Backspace", "Delete", "ArrowUp", "ArrowDown", "c", "v", "x", "z"]) expect(press({ key }), key).toBe(false);
    expect(press({ key: "o" })).toBe(true);
    expect(press({ key: "Enter" })).toBe(true);
    expect(press({ key: "." })).toBe(true);
    expect(press({ key: "≥", code: "Period", altKey: true })).toBe(true);
    expect(press({ key: "K", code: "KeyK", shiftKey: true })).toBe(true);
    expect(press({ key: "2", ctrlKey: true })).toBe(true);
    expect(press({ key: "3" })).toBe(true);
  });
});
