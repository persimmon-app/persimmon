// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import WatchView from "./WatchView.svelte";
import { view } from "../test/fixtures";
import type { ComponentProps } from "svelte";

HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) { this.open = true; };
HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) { this.open = false; };

function props(over: Partial<ComponentProps<typeof WatchView>> = {}) {
  return {
    views: [view({ today: 20 }), view({ id: "r2", folderLabel: "~/Scans", today: 4 })],
    startAtLogin: false,
    onEdit: vi.fn(), onToggle: vi.fn(), onCopy: vi.fn(), onScan: vi.fn(), onRemove: vi.fn(),
    onStartAtLogin: vi.fn(), onFocusRule: vi.fn(), loginError: null,
    ...over,
  };
}

describe("WatchView", () => {
  it("says its rules keep working; the summary is the toolbar's", () => {
    render(WatchView, props());
    expect(screen.queryByText("2 active · 24 files today")).toBeNull();
    expect(screen.getByRole("heading", { name: "Watch folders" }).classList.contains("vh")).toBe(true);
    expect(screen.getByText("Rules keep working when this window is closed")).toBeTruthy();
    expect(screen.getAllByRole("switch")).toHaveLength(2);
  });

  it("starts at login from the footer", async () => {
    const p = props();
    render(WatchView, p);
    await fireEvent.click(screen.getByLabelText("Start at login"));
    expect(p.onStartAtLogin).toHaveBeenCalledWith(true);
  });

  it("the banner and New rule moved to the toolbar", () => {
    render(WatchView, { ...props(), notifications: "off" } as never);
    expect(screen.queryByText(/Notifications are off/)).toBeNull();
    expect(screen.queryByRole("button", { name: /New rule/ })).toBeNull();
  });

  it("a focused rule is reported", async () => {
    const p = props();
    render(WatchView, p);
    const first = screen.getAllByRole("switch")[0];
    await fireEvent.focusIn(first);
    expect(p.onFocusRule).toHaveBeenLastCalledWith(p.views[0].id);
    await fireEvent.focusOut(first, { relatedTarget: document.body });
    expect(p.onFocusRule).toHaveBeenLastCalledWith(null);
  });

  it("a card opens and closes", async () => {
    render(WatchView, props());
    const chevron = screen.getByRole("button", { name: "Show details for ~/Inbox" });
    expect(chevron.getAttribute("aria-expanded")).toBe("false");
    await fireEvent.click(chevron);
    const open = screen.getByRole("button", { name: "Hide details for ~/Inbox" });
    expect(open.getAttribute("aria-expanded")).toBe("true");
    await fireEvent.click(open);
    expect(screen.getByRole("button", { name: "Show details for ~/Inbox" }).getAttribute("aria-expanded")).toBe("false");
  });

  it("a card in trouble opens itself", () => {
    render(WatchView, props({ views: [view(), view({ id: "r2", folderLabel: "~/Scans" }, { state: "missing" })] }));
    expect(screen.getByRole("button", { name: "Show details for ~/Inbox" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Hide details for ~/Scans" })).toBeTruthy();
  });

  it("a mouse click gives a rule focus", async () => {
    const p = props();
    render(WatchView, p);
    const card = screen.getByRole("article", { name: "Watch rule for ~/Scans" }).parentElement!;
    expect(card.getAttribute("tabindex")).toBe("-1");
    await fireEvent.pointerDown(card);
    expect(document.activeElement).toBe(card);
    expect(p.onFocusRule).toHaveBeenLastCalledWith("r2");
  });

  it("names each rule's preset", () => {
    render(WatchView, props({
      views: [view({ preset: "web-image", today: 2 })],
      presets: [{ id: "web-image", name: "Web image" }] as never,
    }));
    expect(screen.getByText("*.jpg, *.png → WEBP · Web image · 2 files today")).toBeTruthy();
  });
});
