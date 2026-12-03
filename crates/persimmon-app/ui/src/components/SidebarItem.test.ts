// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import SidebarItem from "./SidebarItem.svelte";

describe("SidebarItem", () => {
  it("current marks the item", async () => {
    const onclick = vi.fn();
    const { unmount } = render(SidebarItem, { icon: "compress", label: "Compress", current: true, role: "radio", ariaChecked: true, tabindex: 0, onclick });
    const radio = screen.getByRole("radio", { name: /Compress/ });
    expect(radio.classList.contains("current")).toBe(true);
    expect(radio.getAttribute("aria-checked")).toBe("true");
    expect(radio.getAttribute("tabindex")).toBe("0");
    await fireEvent.click(radio);
    expect(onclick).toHaveBeenCalledOnce();
    unmount();
    render(SidebarItem, { icon: "history", label: "History", current: false, ariaPressed: false, onclick: vi.fn() });
    const button = screen.getByRole("button", { name: /History/ });
    expect(button.classList.contains("current")).toBe(false);
    expect(button.getAttribute("aria-pressed")).toBe("false");
  });

  it("a badge is labelled", () => {
    render(SidebarItem, { icon: "watch", label: "Watch folders", current: false, badge: { value: 2, label: "2 active" }, onclick: vi.fn() });
    expect(screen.getByLabelText("2 active").textContent).toBe("2");
  });

  it("the shortcut shows beside the label and in its title", () => {
    render(SidebarItem, { icon: "compress", label: "Compress", current: false, shortcut: "⌃⌘2", onclick: vi.fn() });
    const b = screen.getByRole("button", { name: /Compress/ });
    expect(b.getAttribute("title")).toBe("Compress (⌃⌘2)");
    expect(b.querySelector(".key")?.textContent).toBe("⌃⌘2");
  });

  it("a shortcut can live in the title alone (UI-25)", () => {
    render(SidebarItem, { icon: "compress", label: "Compress", current: false, shortcut: "⌃⌘2", showShortcut: false, onclick: vi.fn() });
    const b = screen.getByRole("button", { name: /Compress/ });
    expect(b.getAttribute("title")).toBe("Compress (⌃⌘2)");
    expect(b.querySelector(".key")).toBeNull();
  });

  it("an item may have no icon, and its own title", () => {
    render(SidebarItem, { label: "Web image", title: "Web image (prsm convert --to webp)", current: false, shortcut: "⌘1", onclick: vi.fn() });
    const b = screen.getByRole("button", { name: /Web image/ });
    expect(b.querySelector("svg")).toBeNull();
    expect(b.getAttribute("title")).toBe("Web image (prsm convert --to webp)");
    expect(b.querySelector(".label")?.textContent).toBe("Web image");
  });

  it("quiet marks the item without the accent, and a label can name more", () => {
    render(SidebarItem, { icon: "convert", label: "Convert", current: false, quiet: true, ariaLabel: "Convert · Web image", onclick: vi.fn() });
    const b = screen.getByRole("button", { name: "Convert · Web image" });
    expect(b.classList.contains("quiet")).toBe(true);
    expect(b.classList.contains("current")).toBe(false);
  });
});
