// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import QueueRow from "./QueueRow.svelte";
import source from "./QueueRow.svelte?raw";
import type { RowView } from "../lib/types";

const base = {
  id: 1, path: "/x/a.png", inputs: ["/x/a.png"], name: "a.png", from: "png", to: "jpeg",
  op: "convert", size: 1_400_000_000, output: "/x/a.jpg", note: null, rev: 1, held: false, quality: null,
};

function row(state: object): RowView {
  return { ...base, ...state } as unknown as RowView;
}

function show(r: RowView) {
  const handlers = { onCancel: vi.fn(), onRetry: vi.fn(), onReveal: vi.fn(), onSelect: vi.fn(), onFix: vi.fn(), onRemove: vi.fn() };
  const { container, unmount } = render(QueueRow, { row: r, selected: false, ...handlers });
  return { container, unmount, ...handlers };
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

  it("a selected row has its edge and tint", () => {
    const rule = source.slice(source.indexOf("  .row.selected {"), source.indexOf("}", source.indexOf("  .row.selected {")));
    expect(rule).toContain("var(--selected-edge)");
    expect(rule).toContain("var(--selected-bg)");
    const { container } = render(QueueRow, { row: row({ state: "queued" }), selected: true, onCancel: vi.fn(), onRetry: vi.fn(), onReveal: vi.fn(), onSelect: vi.fn() });
    expect(container.querySelector(".row")!.classList.contains("selected")).toBe(true);
  });

  it("format badges are fixed-width chips", () => {
    const { container } = show(row({ state: "running", fraction: 0.5 }));
    const chips = container.querySelectorAll(".chip.format");
    expect([...chips].map((c) => c.textContent)).toEqual(["PNG", "JPEG"]);
    expect(chips[1].classList.contains("running")).toBe(true);
    expect(chips[0].classList.contains("running")).toBe(false);
  });

  it("extract's target is a folder", () => {
    const { container } = show(row({ state: "queued", op: "extract", from: "zip", to: null }));
    const to = container.querySelectorAll(".chip.format")[1];
    expect(to.querySelector("svg")?.getAttribute("data-icon")).toBe("folder");
    expect(to.querySelector(".vh")?.textContent).toBe("into a folder");
  });

  it("every row keeps the disclosure column", () => {
    const { container } = show(row({ state: "queued" }));
    expect(container.querySelector(".cell > .lead-space")).toBeTruthy();
  });

  it("the active row shows the focus ring when asked", () => {
    const { container } = render(QueueRow, { row: row({ state: "queued" }), selected: false, active: true, focused: true, onCancel: vi.fn(), onRetry: vi.fn(), onReveal: vi.fn(), onSelect: vi.fn() });
    expect(container.querySelector(".row")!.classList.contains("focused")).toBe(true);
    const rule = source.slice(source.indexOf("  .row.focused {"), source.indexOf("}", source.indexOf("  .row.focused {")));
    expect(rule).toContain("var(--focus-ring)");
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
    expect(screen.getByText(/no such file — pick an output format\./)).toBeTruthy();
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

  it("a finished row's action is quiet until wanted", async () => {
    const h = { onCancel: vi.fn(), onRetry: vi.fn(), onReveal: vi.fn(), onSelect: vi.fn() };
    for (const [state, name] of [[{ state: "done", outputSize: 3 }, "Reveal a.jpg in Finder"], [{ state: "cancelled" }, "Retry a.png"]] as const) {
      const { rerender, unmount } = render(QueueRow, { row: row(state), selected: false, ...h });
      expect(screen.getByLabelText(name).classList.contains("quiet"), name).toBe(true);
      await rerender({ selected: true });
      expect(screen.getByLabelText(name).classList.contains("quiet"), name).toBe(false);
      await rerender({ selected: false, active: true });
      expect(screen.getByLabelText(name).classList.contains("quiet"), name).toBe(false);
      unmount();
    }
  });

  it("a failed row's Retry is always shown", () => {
    show(row({ state: "failed", error: { code: "X", file: null, reason: "r", fix: null } }));
    expect(screen.getByLabelText("Retry a.png").classList.contains("quiet")).toBe(false);
  });

  it("a failed row's reason is muted on its second line, with the fix as a link", async () => {
    const { container, onFix } = show(row({
      state: "failed",
      error: { code: "UNSUPPORTED_CONVERSION", file: "/x/a.png", reason: "This file can't become MP4", fix: "Pick one of the formats this file can become.", action: "pickFormat" },
    }));
    expect(container.querySelector(".why")!.textContent).toContain("This file can't become MP4 — pick one of the formats this file can become.");
    const why = source.slice(source.indexOf("  .why {"), source.indexOf("}", source.indexOf("  .why {")));
    expect(why).toContain("var(--muted)");
    expect(why).not.toContain("error");
    expect(container.querySelector(".status")!.textContent).toContain("Failed");
    await fireEvent.click(screen.getByRole("button", { name: "Pick a format" }));
    expect(onFix).toHaveBeenCalledWith(1, "pickFormat");
  });

  it("each fix action has its words", () => {
    const words = { remove: "Remove this file", pickFormat: "Pick a format", chooseOutputFolder: "Choose a folder", install: "How to install" };
    for (const [action, text] of Object.entries(words)) {
      const { unmount } = show(row({ state: "failed", error: { code: "X", file: null, reason: "r", fix: "f.", action } }));
      expect(screen.getByRole("button", { name: text }), action).toBeTruthy();
      unmount();
    }
  });

  it("shows a cancelled row with Retry", () => {
    show(row({ state: "cancelled" }));
    expect(screen.getByText("Cancelled")).toBeTruthy();
    expect(screen.getByLabelText("Retry a.png")).toBeTruthy();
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
  it("a receiving row never runs under its button", () => {
    const { container } = show(row({ state: "receiving", slow: false, photos: true, armed: false, name: "IMG_4821.HEIC", inputs: [], path: "", size: 0, from: null, to: "jpeg" }));
    const status = source.slice(source.indexOf("  .status {"), source.indexOf("}", source.indexOf("  .status {")));
    expect(status).toContain("min-width: 0");
    expect(status).toContain("text-overflow: ellipsis");
    const chips = container.querySelectorAll(".chip.format");
    expect(chips[0].textContent).toBe("HEIC");
    expect(container.querySelector(".row")!.classList.contains("receiving")).toBe(true);
    expect(container.querySelector(".sizes")!.textContent).toBe("");
  });

  it("an iCloud row that will run says so", () => {
    const r = { state: "receiving", slow: true, photos: true, name: "IMG_0233.HEIC", inputs: [], path: "", size: 0, from: null, to: "jpeg" };
    const { unmount } = show(row({ ...r, armed: true }));
    expect(screen.getByText("This one is only in iCloud; it converts when it arrives.")).toBeTruthy();
    unmount();
    show(row({ ...r, armed: false }));
    expect(screen.queryByText("This one is only in iCloud; it converts when it arrives.")).toBeNull();
  });

  it("glyphs carry each state", () => {
    const glyph = (c: Element) => c.querySelector(".status svg")?.getAttribute("data-icon");
    const cases: [object, string, string][] = [
      [{ state: "receiving", slow: false, photos: true, armed: false, inputs: [] }, "receiving", "Receiving"],
      [{ state: "receiving", slow: true, photos: true, armed: false, inputs: [] }, "cloud", "Downloading"],
      [{ state: "queued", held: true }, "flag", "Needs a format"],
      [{ state: "failed", inputs: [], error: { code: "X", file: null, reason: "The disk is full", fix: "Free some space, then drag it in again." } }, "error", "Failed"],
      [{ state: "cancelled", inputs: [] }, "stop", "Cancelled"],
    ];
    for (const [state, icon, word] of cases) {
      const { container, unmount } = show(row(state));
      expect(glyph(container), icon).toBe(icon);
      expect(container.querySelector(".status")!.textContent, icon).toContain(word);
      unmount();
    }
    const held = source.slice(source.indexOf("  .status.held {"), source.indexOf("}", source.indexOf("  .status.held {")));
    expect(held).toContain("var(--accent-text)");
  });

  it("a dead receive offers Remove", async () => {
    for (const state of [{ state: "cancelled" }, { state: "failed", error: { code: "X", file: null, reason: "The disk is full", fix: "Free some space, then drag it in again." } }]) {
      const onRemove = vi.fn();
      const { unmount } = render(QueueRow, { row: row({ ...state, name: "IMG.HEIC", inputs: [], path: "" }), selected: false, onCancel: vi.fn(), onRetry: vi.fn(), onReveal: vi.fn(), onSelect: vi.fn(), onRemove });
      expect(screen.queryByText("Retry")).toBeNull();
      await fireEvent.click(screen.getByRole("button", { name: "Remove IMG.HEIC" }));
      expect(onRemove).toHaveBeenCalledWith(1);
      unmount();
    }
  });

  it("the row's label carries its note", () => {
    const { unmount } = show(row({ state: "queued", held: true, name: "song.mp3", note: "song.mp3 can’t become JPEG — pick a format, then Start." }));
    expect(screen.getByRole("row", { name: "song.mp3, needs a format: song.mp3 can’t become JPEG — pick a format, then Start." })).toBeTruthy();
    unmount();
    show(row({ state: "done", outputSize: 3, note: "Saved to ~/x — the original is in Photos" }));
    expect(screen.getByRole("row", { name: "a.png, done: Saved to ~/x — the original is in Photos" })).toBeTruthy();
  });

  it("at the window's narrowest a row keeps its name", () => {
    const narrow = source.slice(source.indexOf("@container queue (max-width: 600px)"));
    expect(narrow).toContain(".sizes { display: none; }");
    expect(narrow.slice(0, narrow.indexOf(".sizes"))).toContain("1fr minmax(104px, max-content) 64px");
  });

  it("the bar's width follows the fraction smoothly", () => {
    const fill = source.slice(source.indexOf("  .fill {"), source.indexOf("}", source.indexOf("  .fill {")));
    expect(fill).toContain("transition: width var(--duration-base) linear");
  });

  it("a new row fades in, an old one doesn't", () => {
    const { container, unmount } = render(QueueRow, { row: row({ state: "queued" }), selected: false, appear: true, onCancel: vi.fn(), onRetry: vi.fn(), onReveal: vi.fn(), onSelect: vi.fn() });
    expect(container.querySelector(".row")!.classList.contains("appear")).toBe(true);
    unmount();
    const old = show(row({ state: "queued" }));
    expect(old.container.querySelector(".row")!.classList.contains("appear")).toBe(false);
    const appear = source.slice(source.indexOf("  .row.appear {"), source.indexOf("}", source.indexOf("  .row.appear {")));
    expect(appear).toContain("animation: appear var(--duration-change) var(--ease-standard)");
    expect(source).toContain("@keyframes appear { from { opacity: 0; } }");
  });

  it("a state change crossfades", () => {
    const r = source.slice(source.indexOf("  .row {"), source.indexOf("}", source.indexOf("  .row {")));
    expect(r).toContain("transition: color var(--duration-change) var(--ease-standard), background-color var(--duration-change) var(--ease-standard)");
  });
  it("Pick a format is a link only where a format can be picked", () => {
    const err = { code: "UNSUPPORTED_INPUT", file: null, reason: "r", fix: "Pick one of the formats this file can become.", action: "pickFormat" };
    for (const [over, link] of [[{ op: "convert", from: "png" }, true], [{ op: "merge", from: null }, true], [{ op: "extract", from: "png" }, false],
      [{ op: "compress", from: "png" }, false], [{ op: "convert", from: null }, false]] as const) {
      const { unmount } = show(row({ ...over, state: "failed", error: err }));
      expect(screen.queryByRole("button", { name: "Pick a format" }) !== null, JSON.stringify(over)).toBe(link);
      unmount();
    }
  });

  it("a Combine-mode receive looks like any other, and a failed one offers Remove", async () => {
    const { container, unmount } = show(row({ op: "merge", state: "receiving", slow: false, photos: true, armed: false, name: "IMG.HEIC", inputs: [], path: "", size: 0, from: null, to: "pdf" }));
    expect(container.querySelector(".chip.format")!.textContent).toBe("HEIC");
    unmount();
    const onRemove = vi.fn();
    render(QueueRow, { row: row({ op: "merge", state: "failed", name: "IMG.HEIC", inputs: [], path: "", error: { code: "X", file: null, reason: "The disk is full", fix: "Free some space, then drag it in again." } }), selected: false, onCancel: vi.fn(), onRetry: vi.fn(), onReveal: vi.fn(), onSelect: vi.fn(), onRemove });
    await fireEvent.click(screen.getByRole("button", { name: "Remove IMG.HEIC" }));
    expect(onRemove).toHaveBeenCalledWith(1);
  });

  it("visually hidden text stays inside the queue, so the window never scrolls", () => {
    const vh = source.slice(source.indexOf("  .vh {"), source.indexOf("}", source.indexOf("  .vh {")));
    expect(vh).not.toContain("position: absolute");
    expect(vh).toContain("clip-path: inset(50%)");
  });
});
