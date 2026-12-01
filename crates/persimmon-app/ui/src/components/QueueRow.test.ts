// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import QueueRow from "./QueueRow.svelte";
import type { RowView } from "../lib/types";

const base = {
  id: 1, path: "/x/a.png", inputs: ["/x/a.png"], name: "a.png", from: "png", to: "jpeg",
  op: "convert", size: 1_400_000_000, output: "/x/a.jpg", note: null, rev: 1,
};

function row(state: object): RowView {
  return { ...base, ...state } as unknown as RowView;
}

function show(r: RowView) {
  const handlers = { onCancel: vi.fn(), onRetry: vi.fn(), onReveal: vi.fn(), onSelect: vi.fn() };
  const { container } = render(QueueRow, { row: r, selected: false, ...handlers });
  return { container, ...handlers };
}

describe("QueueRow", () => {
  it("shows a queued row", () => {
    const { container } = show(row({ state: "queued" }));
    expect(screen.getByText("Queued")).toBeTruthy();
    expect(screen.getByText("a.png")).toBeTruthy();
    expect(screen.getByText("PNG")).toBeTruthy();
    expect(screen.getByText("JPEG")).toBeTruthy();
    expect(screen.getByText("1.4 GB")).toBeTruthy();
    expect(container.querySelector(".running")).toBeNull();
  });

  it("shows a running row with its percentage and a cancel button", async () => {
    const { container, onCancel } = show(row({ state: "running", fraction: 0.62 }));
    expect(screen.getByText("62%")).toBeTruthy();
    expect(container.querySelector(".running")).not.toBeNull();
    const bar = screen.getByRole("progressbar");
    expect(bar.getAttribute("aria-valuenow")).toBe("62");
    await fireEvent.click(screen.getByLabelText("Cancel a.png"));
    expect(onCancel).toHaveBeenCalledWith(1);
  });

  it("shows an indeterminate bar when the backend can't tell", () => {
    show(row({ state: "running", fraction: null }));
    expect(screen.getByRole("progressbar").hasAttribute("aria-valuenow")).toBe(false);
    expect(screen.getByText("Working")).toBeTruthy();
  });

  it("shows a done row with both sizes and Reveal", async () => {
    const { container, onReveal } = show(row({ state: "done", outputSize: 340_000_000 }));
    expect(screen.getByText("Done")).toBeTruthy();
    expect(screen.getByText("1.4 GB → 340 MB")).toBeTruthy();
    expect(container.querySelector(".running")).toBeNull();
    await fireEvent.click(screen.getByLabelText("Reveal a.jpg in Finder"));
    expect(onReveal).toHaveBeenCalledWith(1);
  });

  it("shows where a fallen-back output went", () => {
    show(row({ state: "done", outputSize: 3, note: "Saved to ~/Downloads/Persimmon — the original's folder isn't writable" }));
    expect(screen.getByText("Saved to ~/Downloads/Persimmon — the original's folder isn't writable")).toBeTruthy();
  });

  it("several notes show as separate lines", () => {
    const { container } = show(row({ state: "done", outputSize: 3, note: "Encoded in software — this Mac’s hardware encoder isn’t available.\nSaved to ~/Downloads/Persimmon — the original's folder isn't writable" }));
    const lines = [...container.querySelectorAll(".note")].map((n) => n.textContent);
    expect(lines).toEqual(["Encoded in software — this Mac’s hardware encoder isn’t available.", "Saved to ~/Downloads/Persimmon — the original's folder isn't writable"]);
  });

  it("shows a row that was already small", () => {
    show(row({ state: "notSmaller" }));
    expect(screen.getByText("Already small")).toBeTruthy();
  });

  it("shows a failed row with its reason, fix and Retry", async () => {
    const { onRetry } = show(row({
      state: "failed",
      error: { code: "INPUT_NOT_FOUND", file: "/x/a.png", reason: "no such file", fix: "Pick an output format." },
    }));
    expect(screen.getByText("Failed")).toBeTruthy();
    expect(screen.getByText(/no such file/)).toBeTruthy();
    expect(screen.getByText(/Pick an output format\./)).toBeTruthy();
    await fireEvent.click(screen.getByLabelText("Retry a.png"));
    expect(onRetry).toHaveBeenCalledWith(1);
  });

  it("gives VoiceOver the reason and fix of a failure, and a running row's progress", () => {
    show(row({
      state: "failed",
      error: { code: "INPUT_NOT_FOUND", file: "/x/a.png", reason: "no such file", fix: "Pick an output format." },
    }));
    expect(screen.getByRole("row", { name: "a.png, failed: no such file. Pick an output format." })).toBeTruthy();
  });

  it("names a running row's progress for VoiceOver", () => {
    show(row({ state: "running", fraction: 0.62 }));
    expect(screen.getByRole("row", { name: "a.png, running, 62%" })).toBeTruthy();
  });

  it("names the file that failed in a Combine row", () => {
    show(row({
      op: "merge", from: null, to: "pdf", name: "merged.pdf", inputs: ["/x/a.png", "/x/b.jpeg"],
      state: "failed",
      error: { code: "UNSUPPORTED_INPUT", file: "/x/Photos Library.photoslibrary/b.jpeg", reason: "This is Photos' preview, not your original", fix: null },
    }));
    expect(screen.getByText(/b\.jpeg: This is Photos' preview/)).toBeTruthy();
  });

  it("shows a cancelled row with Retry", () => {
    show(row({ state: "cancelled" }));
    expect(screen.getByText("Cancelled")).toBeTruthy();
    expect(screen.getByLabelText("Retry a.png")).toBeTruthy();
  });

  it("names EXTRACT as the target of an archive", () => {
    show({ ...base, from: "zip", to: null, op: "extract", state: "queued" } as unknown as RowView);
    expect(screen.getByText("EXTRACT")).toBeTruthy();
  });

  it("shows a file still coming from Photos, with Cancel", async () => {
    const { container, onCancel } = show(row({ state: "receiving", slow: false, photos: true, name: "IMG_0001.HEIC", inputs: [], path: "", size: 0, from: null, to: null }));
    expect(screen.getByText("Getting the original from Photos…")).toBeTruthy();
    expect(container.querySelector("[role=progressbar]")).toBeNull();
    expect(screen.queryByText("Retry")).toBeNull();
    expect(container.querySelector(".running")).toBeNull();
    await fireEvent.click(screen.getByLabelText("Cancel IMG_0001.HEIC"));
    expect(onCancel).toHaveBeenCalledWith(1);
  });

  it("says when it's downloading from iCloud", () => {
    show(row({ state: "receiving", slow: true, photos: true, name: "IMG_0001.HEIC", inputs: [], path: "", size: 0, from: null, to: null }));
    expect(screen.getByText("Downloading from iCloud…")).toBeTruthy();
    expect(screen.getByLabelText("Cancel IMG_0001.HEIC")).toBeTruthy();
  });

  it("uses plain words for a file another app is handing over", () => {
    show(row({ state: "receiving", slow: false, photos: false, name: "invoice.pdf", inputs: [], path: "", size: 0, from: null, to: null }));
    expect(screen.getByText("Receiving the file…")).toBeTruthy();
    show(row({ state: "receiving", slow: true, photos: false, name: "big.mov", inputs: [], path: "", size: 0, from: null, to: null }));
    expect(screen.getByText("Still receiving the file…")).toBeTruthy();
    expect(screen.queryByText(/Photos|iCloud/)).toBeNull();
  });

  it("offers no Retry for a file that never came", () => {
    for (const state of [
      { state: "cancelled" },
      { state: "failed", error: { code: "INPUT_NOT_FOUND", file: "IMG.HEIC", reason: "The original couldn't be downloaded from iCloud", fix: "Open it in Photos to download it, then try again" } },
    ]) {
      const { unmount } = render(QueueRow, { row: row({ ...state, name: "IMG.HEIC", inputs: [], path: "" }), selected: false, onCancel: vi.fn(), onRetry: vi.fn(), onReveal: vi.fn(), onSelect: vi.fn() });
      expect(screen.queryByText("Retry")).toBeNull();
      unmount();
    }
  });
});
