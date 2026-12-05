// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import TitleBar from "./TitleBar.svelte";
import source from "./TitleBar.svelte?raw";

describe("TitleBar", () => {
  it("the title is centred and drags the window", () => {
    const { container } = render(TitleBar, { onSettings: vi.fn() });
    const header = container.querySelector("header")!;
    expect(header.hasAttribute("data-tauri-drag-region")).toBe(true);
    const title = screen.getByText("Persimmon");
    expect(title.hasAttribute("data-tauri-drag-region")).toBe(true);
  });

  it("the gear is a button outside the drag region", async () => {
    const onSettings = vi.fn();
    const { container } = render(TitleBar, { onSettings });
    const gear = screen.getByRole("button", { name: "Settings" });
    expect(gear.getAttribute("title")).toBe("Settings (⌘,)");
    const header = container.querySelector("header")!;
    for (let el: Element | null = gear; el && el !== header; el = el.parentElement) {
      expect(el.hasAttribute("data-tauri-drag-region"), el.tagName).toBe(false);
    }
    await fireEvent.click(gear);
    expect(onSettings).toHaveBeenCalled();
  });

  it("the bar's border sits inside its height, so the window never scrolls", () => {
    const bar = source.slice(source.indexOf("  .titlebar {"), source.indexOf("}", source.indexOf("  .titlebar {")));
    expect(bar).toContain("height: var(--titlebar)");
    expect(bar).toContain("box-sizing: border-box");
  });

  it("the mark sits beside the title and drags with it", () => {
    const { container } = render(TitleBar, { onSettings: vi.fn() });
    const mark = container.querySelector(".title svg[data-mark]")!;
    expect(mark.getAttribute("aria-hidden")).toBe("true");
    expect(mark.closest("[data-tauri-drag-region]")).not.toBeNull();
    // Tauri drags only when the press lands on the region itself: the mark lets it through.
    expect(source).toMatch(/\.title :global\(svg\) \{ pointer-events: none; \}/);
  });
});
