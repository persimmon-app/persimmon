// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import EmptyState from "./EmptyState.svelte";

const show = (over: Record<string, unknown> = {}) => {
  const props = { mode: "convert", onAdd: vi.fn(), onInstallHelp: vi.fn(), ...over };
  render(EmptyState, props as never);
  return props;
};

describe("EmptyState", () => {
  it("the headline follows the mode", () => {
    const lines = {
      convert: ["Drop files to convert", "Each file can become a different format. A folder adds the files inside it."],
      compress: ["Drop files to compress", "Each result is kept only if it’s smaller."],
      extract: ["Drop archives to extract", "ZIP, TAR, 7z and RAR. Nothing is written outside its folder."],
      combine: ["Drop files to combine", "Images and PDFs become one PDF; anything goes into an archive."],
    };
    for (const [mode, [title, sub]] of Object.entries(lines)) {
      const { unmount } = render(EmptyState, { mode, onAdd: vi.fn(), onInstallHelp: vi.fn() } as never);
      expect(screen.getByText(title), mode).toBeTruthy();
      expect(screen.getByText(sub), mode).toBeTruthy();
      unmount();
    }
  });

  it("offers Choose files", async () => {
    const p = show();
    await fireEvent.click(screen.getByRole("button", { name: /Choose files/ }));
    expect(p.onAdd).toHaveBeenCalled();
  });

  it("three ways in", async () => {
    const p = show();
    expect(screen.getByText("THREE WAYS IN — ALL THE SAME ENGINE")).toBeTruthy();
    for (const text of ["⇧ Drag & hold", "Pick a format at the pointer without leaving Finder.", "Right-click",
      "Services → Convert with Persimmon.", "Terminal", "prsm convert a.mov --to mp4"]) {
      expect(screen.getByText(text), text).toBeTruthy();
    }
    await fireEvent.click(screen.getByRole("button", { name: "How to install prsm" }));
    expect(p.onInstallHelp).toHaveBeenCalled();
    expect(screen.queryByText("Drop window")).toBeNull();
  });

  it("the drop window's shortcut is on the zone's line", () => {
    show();
    expect(screen.getByText("Or use the drop window, ⌥⌘D.")).toBeTruthy();
  });

  it("shows the Persimmon mark, not a plus", () => {
    const { container } = render(EmptyState, { mode: "convert", onAdd: vi.fn(), onInstallHelp: vi.fn() } as never);
    const mark = container.querySelector(".zone svg[data-mark]")!;
    expect(mark.getAttribute("width")).toBe("46");
    expect(container.querySelector(".zone svg:not([data-mark])")).toBeNull();
  });
});
