// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import Sidebar from "./Sidebar.svelte";
import { presets } from "../test/fixtures";

describe("Sidebar", () => {
  it("marks the current mode and switches on click", async () => {
    const onMode = vi.fn();
    render(Sidebar, { mode: "compress", onMode });
    expect(screen.getByRole("radio", { name: /Compress/ }).getAttribute("aria-checked")).toBe("true");
    expect(screen.getByRole("radio", { name: /Convert/ }).getAttribute("aria-checked")).toBe("false");
    await fireEvent.click(screen.getByRole("radio", { name: /Combine/ }));
    expect(onMode).toHaveBeenCalledWith("combine");
  });

  it("moves between modes with the arrow keys", async () => {
    const onMode = vi.fn();
    render(Sidebar, { mode: "convert", onMode });
    const convert = screen.getByRole("radio", { name: /Convert/ });
    expect(convert.getAttribute("tabindex")).toBe("0");
    expect(screen.getByRole("radio", { name: /Compress/ }).getAttribute("tabindex")).toBe("-1");
    await fireEvent.keyDown(convert, { key: "ArrowDown" });
    expect(onMode).toHaveBeenCalledWith("compress");
    expect(document.activeElement).toBe(screen.getByRole("radio", { name: /Compress/ }));
  });

  it("offers Watch folders, with the number of active rules", async () => {
    const onWatch = vi.fn();
    render(Sidebar, { mode: "convert", onMode: vi.fn(), view: "watch", onWatch, watchBadge: 2 });
    const button = screen.getByRole("button", { name: /Watch folders/ });
    expect(button.getAttribute("aria-pressed")).toBe("true");
    expect(button.textContent).toContain("2");
    expect(screen.getByRole("button", { name: /History/ }).getAttribute("aria-pressed")).toBe("false");
    await fireEvent.click(button);
    expect(onWatch).toHaveBeenCalled();
  });

  it("shows no badge without active rules", () => {
    render(Sidebar, { mode: "convert", onMode: vi.fn(), watchBadge: 0 });
    expect(screen.getByRole("button", { name: /Watch folders/ }).querySelector(".badge")).toBeNull();
  });
  it("the current mode is checked even with a preset", () => {
    render(Sidebar, { mode: "convert", onMode: vi.fn(), preset: "web-image", presets });
    const convert = screen.getByRole("radio", { name: "Convert · Web image" });
    expect(convert.getAttribute("aria-checked")).toBe("true");
  });

  it("in other views the mode stays, quietly", () => {
    render(Sidebar, { mode: "convert", onMode: vi.fn(), view: "history" });
    const convert = screen.getByRole("radio", { name: /Convert/ });
    expect(convert.getAttribute("aria-checked")).toBe("true");
    expect(convert.classList.contains("quiet")).toBe(true);
    expect(convert.classList.contains("current")).toBe(false);
  });

  it("a preset makes the mode quiet and the preset current", () => {
    render(Sidebar, { mode: "convert", onMode: vi.fn(), preset: "web-image", presets });
    expect(screen.getByRole("radio", { name: /Convert/ }).classList.contains("quiet")).toBe(true);
    expect(screen.getByRole("radio", { name: /^Web image/ }).classList.contains("current")).toBe(true);
  });

  it("a preset is quiet in other views", () => {
    render(Sidebar, { mode: "convert", onMode: vi.fn(), preset: "web-image", presets, view: "watch" });
    const web = screen.getByRole("radio", { name: /^Web image/ });
    expect(web.classList.contains("quiet")).toBe(true);
    expect(web.classList.contains("current")).toBe(false);
  });

  it("the modes' shortcuts are in their tooltips, not beside them", () => {
    render(Sidebar, { mode: "convert", onMode: vi.fn(), presets });
    for (const [label, key] of [["Convert", "⌃⌘1"], ["Compress", "⌃⌘2"], ["Extract", "⌃⌘3"], ["Combine", "⌃⌘4"]]) {
      const b = screen.getByRole("radio", { name: new RegExp(`^${label}`) });
      expect(b.querySelector(".key"), label).toBeNull();
      expect(b.getAttribute("title")).toBe(`${label} (${key})`);
    }
    expect(screen.getByRole("radio", { name: /^Web image/ }).querySelector(".key")?.textContent).toBe("⌘1");
  });
});
