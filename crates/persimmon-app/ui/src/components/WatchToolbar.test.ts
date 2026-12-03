// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import WatchToolbar from "./WatchToolbar.svelte";

const show = (over: Record<string, unknown> = {}) => {
  const p = { summary: "2 active · 24 files today", notificationsOff: false, onNew: vi.fn(), onOpenNotifications: vi.fn(), ...over };
  const r = render(WatchToolbar, p as never);
  return { ...p, unmount: r.unmount };
};

describe("WatchToolbar", () => {
  it("New rule and the summary", async () => {
    const p = show();
    const button = screen.getByRole("button", { name: "New rule…" });
    expect(button.getAttribute("title")).toBe("New watch rule (⇧⌘N)");
    await fireEvent.click(button);
    expect(p.onNew).toHaveBeenCalled();
    expect(screen.getByText("2 active · 24 files today")).toBeTruthy();
  });

  it("notifications off is a button in the toolbar", async () => {
    const off = show({ notificationsOff: true });
    const button = screen.getByRole("button", { name: "Notifications are off" });
    expect(button.querySelector("svg")?.getAttribute("data-icon")).toBe("warning");
    await fireEvent.click(button);
    expect(off.onOpenNotifications).toHaveBeenCalled();
    off.unmount();
    show();
    expect(screen.queryByRole("button", { name: "Notifications are off" })).toBeNull();
  });
});
