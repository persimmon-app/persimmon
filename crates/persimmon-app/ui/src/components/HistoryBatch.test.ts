// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import HistoryBatch from "./HistoryBatch.svelte";
import { batch } from "../test/fixtures";

describe("HistoryBatch", () => {
  it("summarises the batch and expands to its files", async () => {
    const onReveal = vi.fn();
    const onUndo = vi.fn();
    render(HistoryBatch, { batch: batch({ id: "a", source: "drop" }), onReveal, onUndo });
    expect(screen.getByText("2 files → WEBP")).toBeTruthy();
    expect(screen.getByText("DROP")).toBeTruthy();
    expect(screen.getByText(/1 done, 1 failed · 3 min 12 s/)).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: /Show the 2 files/ }));
    expect(screen.getByText("hero.png → hero.webp")).toBeTruthy();
    expect(screen.getByText(/it's damaged/)).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Reveal hero.webp in Finder" }));
    expect(onReveal).toHaveBeenCalledWith("/x/hero.webp");
    await fireEvent.click(screen.getByRole("button", { name: /^Undo batch/ }));
    expect(onUndo).toHaveBeenCalledWith("a");
  });

  it("offers Retry on failed and cancelled files only", async () => {
    const onRetry = vi.fn();
    const b = batch({ id: "a" });
    b.items.push({ inputs: ["/x/late.mov"], output: null, outputSize: null, outputMtime: null, size: 9, undone: false, outcome: "cancelled" });
    render(HistoryBatch, { batch: b, onReveal: vi.fn(), onUndo: vi.fn(), onRetry });
    await fireEvent.click(screen.getByRole("button", { name: /Show the 3 files/ }));
    expect(screen.queryByRole("button", { name: "Retry hero.png" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Retry scan.png" }));
    expect(onRetry).toHaveBeenCalledWith("a", 1);
    await fireEvent.click(screen.getByRole("button", { name: "Retry late.mov" }));
    expect(onRetry).toHaveBeenCalledWith("a", 2);
  });

  it("shows a watch batch with its folder", () => {
    const b = batch({ id: "w", source: "watch", rule: "r1", folder: "/Users/me/Inbox", folderLabel: "~/Inbox" });
    render(HistoryBatch, { batch: b, onReveal: vi.fn(), onUndo: vi.fn() });
    expect(screen.getByText("WATCH")).toBeTruthy();
    expect(screen.getByText("2 files → WEBP · ~/Inbox")).toBeTruthy();
  });

  it("says where a moved original is", async () => {
    const b = batch({ id: "w", source: "watch", folderLabel: "~/Inbox" });
    const moved = { from: "/x/hero.png", to: "/x/done/hero.png", stamp: { size: 1, secs: 1, nanos: 0 } };
    b.items[0] = { ...b.items[0], moved, restored: false };
    b.items.push({ ...b.items[0], inputs: ["/x/back.png"], moved: { ...moved, from: "/x/back.png" }, restored: true });
    render(HistoryBatch, { batch: b, onReveal: vi.fn(), onUndo: vi.fn() });
    await fireEvent.click(screen.getByRole("button", { name: /Show the 3 files/ }));
    expect(screen.getByText("Original moved to done")).toBeTruthy();
    expect(screen.getByText("Original put back")).toBeTruthy();
  });

  it("shows an item's note", async () => {
    const b = batch({ id: "n" });
    b.items[0] = { ...b.items[0], note: "hardware encoder unavailable — used software" };
    render(HistoryBatch, { batch: b, onReveal: vi.fn(), onUndo: vi.fn(), open: true });
    expect(screen.getByText("hardware encoder unavailable — used software")).toBeTruthy();
    expect(document.querySelectorAll(".note").length).toBe(1);
  });

  it("an item's notes are one per line", async () => {
    const b = batch({ id: "lines" });
    b.items[0] = { ...b.items[0], note: "Encoded in software — this Mac’s hardware encoder isn’t available.\nSaved to ~/Downloads/Persimmon — the original is in Photos" };
    render(HistoryBatch, { batch: b, onReveal: vi.fn(), onUndo: vi.fn(), open: true });
    expect([...document.querySelectorAll(".note")].map((n) => n.textContent)).toEqual([
      "Encoded in software — this Mac’s hardware encoder isn’t available.", "Saved to ~/Downloads/Persimmon — the original is in Photos",
    ]);
  });

  it("opens by itself when asked to", () => {
    render(HistoryBatch, { batch: batch({ id: "a" }), onReveal: vi.fn(), onUndo: vi.fn(), open: true });
    expect(screen.getByText("hero.png → hero.webp")).toBeTruthy();
  });

  it("tags a Finder batch and offers its undo", () => {
    render(HistoryBatch, { batch: batch({ id: "f", source: "finder" }), onReveal: vi.fn(), onUndo: vi.fn() });
    expect(screen.getByText("FINDER")).toBeTruthy();
    expect(screen.getByRole("button", { name: /^Undo batch/ })).toBeTruthy();
  });

  it("tags a wheel batch WHEEL", () => {
    render(HistoryBatch, { batch: batch({ id: "w", source: "wheel" }), onReveal: vi.fn(), onUndo: vi.fn() });
    expect(screen.getByText("WHEEL")).toBeTruthy();
  });

  it("a long batch shows five and the rest", async () => {
    const b = batch({ id: "long" });
    b.items = Array.from({ length: 9 }, (_, n) => ({ ...b.items[0], inputs: [`/x/p${n}.png`], output: `/x/p${n}.webp` }));
    render(HistoryBatch, { batch: b, onReveal: vi.fn(), onUndo: vi.fn(), open: true });
    expect(document.querySelectorAll(".files > li")).toHaveLength(5);
    expect(screen.queryByText("p5.png → p5.webp")).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "and 4 more" }));
    expect(document.querySelectorAll(".files > li")).toHaveLength(9);
    expect(screen.getByText("p8.png → p8.webp")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "and 4 more" })).toBeNull();
  });

  it("notes and the moved original go under the name", async () => {
    const onReveal = vi.fn();
    const b = batch({ id: "sub", source: "watch" });
    b.items[0] = { ...b.items[0], note: "Encoded in software",
      moved: { from: "/Users/me/Inbox/hero.png", to: "/Users/me/Inbox/done/hero.png", stamp: { size: 1, secs: 0, nanos: 0 } },
      movedLabel: "~/Inbox/done" };
    render(HistoryBatch, { batch: b, onReveal, onUndo: vi.fn(), open: true });
    const sub = document.querySelector(".files > li .sub")!;
    expect(sub).toBeTruthy();
    expect(sub.textContent).toContain("Encoded in software");
    expect(sub.textContent).toContain("Original moved to ~/Inbox/done");
    await fireEvent.click(screen.getByRole("button", { name: "Reveal original of hero.png" }));
    expect(onReveal).toHaveBeenCalledWith("/Users/me/Inbox/done/hero.png");
  });

  it("an item from Photos can't be retried here", async () => {
    const b = batch({ id: "photos", source: "drop" });
    b.items[1] = { ...b.items[1], inputs: ["/cache/Persimmon/promised/7/IMG_1.HEIC"], received: true };
    render(HistoryBatch, { batch: b, onReveal: vi.fn(), onUndo: vi.fn(), open: true });
    expect(screen.queryByRole("button", { name: /^Retry/ })).toBeNull();
    expect(screen.getByText("The original came from Photos or another app — drag it in again.")).toBeTruthy();
  });
});
