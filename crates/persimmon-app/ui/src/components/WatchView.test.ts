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
});
