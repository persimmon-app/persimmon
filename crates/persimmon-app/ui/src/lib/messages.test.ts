// SPDX-License-Identifier: GPL-3.0-or-later
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { LIFETIME_MS, MessageSlot, type Message } from "./messages.svelte";

const confirmation: Message = { kind: "confirmation", text: "Web image applied to 4 files" };
const note: Message = { kind: "note", text: "3 files are already in the queue" };
const warning: Message = { kind: "warning", text: "Persimmon can’t read ~/x", cause: "read:/x" };

describe("MessageSlot", () => {
  beforeEach(() => { vi.useFakeTimers(); });
  afterEach(() => { vi.useRealTimers(); });

  it("a confirmation clears after six seconds", () => {
    const slot = new MessageSlot();
    slot.show(confirmation);
    expect(LIFETIME_MS).toBe(6000);
    vi.advanceTimersByTime(5999);
    expect(slot.current).toEqual(confirmation);
    vi.advanceTimersByTime(1);
    expect(slot.current).toBeNull();
  });

  it("a note clears at the next action", () => {
    const slot = new MessageSlot();
    slot.show(note);
    slot.action();
    expect(slot.current).toBeNull();
  });

  it("a warning stays until dismissed or its cause is gone", () => {
    const slot = new MessageSlot();
    slot.show(warning);
    vi.advanceTimersByTime(60_000);
    slot.action();
    expect(slot.current).toEqual(warning);
    slot.gone("read:/y");
    expect(slot.current).toEqual(warning);
    slot.gone("read:/x");
    expect(slot.current).toBeNull();
    slot.show(warning);
    slot.dismiss();
    expect(slot.current).toBeNull();
  });

  it("the newest message wins", () => {
    const slot = new MessageSlot();
    slot.show(warning);
    slot.show(note);
    expect(slot.current).toEqual(note);
    vi.advanceTimersByTime(LIFETIME_MS);
    expect(slot.current).toBeNull();
  });

  it("the action that shows a message doesn't clear it", () => {
    const slot = new MessageSlot();
    const capture = () => slot.action();
    const bubble = () => slot.show(note);
    window.addEventListener("keydown", capture, true);
    window.addEventListener("keydown", bubble);
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "a" }));
    window.removeEventListener("keydown", capture, true);
    window.removeEventListener("keydown", bubble);
    expect(slot.current).toEqual(note);
  });
});
