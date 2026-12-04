// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
// jsdom has no modal dialogs.
HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) { this.open = true; };
HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) { this.open = false; };
import HistoryView from "./HistoryView.svelte";
import { NOW, batch } from "../test/fixtures";

function show(over = {}) {
  const h = { onUndo: vi.fn(), onReveal: vi.fn(), onClear: vi.fn(), onDismissReport: vi.fn() };
  const batches = [
    batch({ id: "today" }),
    batch({ id: "yesterday", finished: NOW - 86_400, started: NOW - 86_500, undoable: false, undone: true }),
    batch({ id: "older", finished: NOW - 3 * 86_400, started: NOW - 3 * 86_400 - 60, source: "drop" }),
  ];
  render(HistoryView, { batches, text: "", filter: "all", report: null, now: NOW, ...h, ...over });
  return h;
}

describe("HistoryView", () => {
  it("groups batches by day", () => {
    show();
    expect(screen.getByText("TODAY")).toBeTruthy();
    expect(screen.getByText("YESTERDAY")).toBeTruthy();
    expect(screen.getByText("9 NOVEMBER")).toBeTruthy();
  });

  it("its search and filters moved to the toolbar", () => {
    show();
    expect(screen.queryByRole("searchbox")).toBeNull();
    expect(screen.queryByRole("button", { name: "Failed" })).toBeNull();
    expect(screen.getByRole("region", { name: "History" })).toBeTruthy();
  });

  it("offers Undo only where it can still undo", () => {
    show();
    expect(screen.getAllByRole("button", { name: /^Undo batch/ })).toHaveLength(2);
    expect(screen.getByText("Undone")).toBeTruthy();
  });

  it("asks before clearing, and says what undo does", async () => {
    const h = show();
    expect(screen.getByText("Undo moves the files a batch made to the Trash")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Clear history…" }));
    expect(h.onClear).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Clear History" }));
    expect(h.onClear).toHaveBeenCalled();
  });

  it("clearing History asks in a dialog", async () => {
    show();
    await fireEvent.click(screen.getByRole("button", { name: "Clear history…" }));
    const dialog = screen.getByRole("dialog", { name: "Clear History?" });
    expect(dialog.querySelector("h2")?.textContent).toBe("Clear History?");
    expect(screen.getByText("Batches are forgotten; the files they made stay where they are.")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Clear History" }).classList.contains("destructive")).toBe(true);
  });

  it("lists what undo left alone", () => {
    show({ report: { trashed: 1, restored: 0, skipped: ["hero.webp was changed or moved since it was converted, so it was left alone"] } });
    expect(screen.getByText(/hero\.webp was changed or moved/)).toBeTruthy();
  });

  it("opens the batch a notification asked for", () => {
    const scrolled = vi.fn();
    Element.prototype.scrollIntoView = scrolled;
    show({ focus: "older" });
    expect(screen.getAllByText("hero.png → hero.webp")).toHaveLength(1);
    expect(scrolled).toHaveBeenCalled();
  });

  it("brings the asked-for batch into view once, not on every update", async () => {
    const scrolled = vi.fn();
    Element.prototype.scrollIntoView = scrolled;
    const h = { onUndo: vi.fn(), onReveal: vi.fn(), onClear: vi.fn(), onDismissReport: vi.fn() };
    const first = [batch({ id: "today" }), batch({ id: "older", finished: NOW - 3 * 86_400 })];
    const { rerender } = render(HistoryView, { batches: first, text: "", filter: "all", report: null, now: NOW, focus: "older", ...h });
    expect(scrolled).toHaveBeenCalledTimes(1);
    await rerender({ batches: [batch({ id: "newer" }), ...first], text: "", filter: "all", report: null, now: NOW, focus: "older", ...h });
    expect(scrolled).toHaveBeenCalledTimes(1);
  });
});
