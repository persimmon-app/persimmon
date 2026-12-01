// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import IntroCard from "./IntroCard.svelte";

const NOTICE = "Turning it on asks once to send notifications.";

describe("IntroCard", () => {
  it("the first-run card asks once, with a title", () => {
    render(IntroCard, { variant: "first-run", onTurnOn: vi.fn(), onNotNow: vi.fn() });
    expect(screen.getByRole("heading", { name: "You don’t have to open this window" })).toBeTruthy();
    expect(screen.getByText("Hold ⇧ while dragging files and pick a format at the pointer.")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Turn on the wheel" }).classList.contains("primary")).toBe(true);
    expect(screen.getByRole("button", { name: "Not now" }).classList.contains("text")).toBe(true);
    expect(screen.getByText(NOTICE)).toBeTruthy();
    expect(document.body.textContent).not.toContain("cursor");
  });

  it("the upgrade tip is the same card", () => {
    render(IntroCard, { variant: "upgrade", onTurnOn: vi.fn(), onNotNow: vi.fn() });
    expect(screen.getByRole("heading", { name: "New: the format wheel" })).toBeTruthy();
    expect(screen.getByText("Hold ⇧ while dragging files and pick a format at the pointer.")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Turn on the wheel" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Not now" })).toBeTruthy();
    expect(screen.getByText(NOTICE)).toBeTruthy();
  });

  it("turning it on confirms, and focus follows", async () => {
    const onTurnOn = vi.fn();
    render(IntroCard, { variant: "first-run", onTurnOn, onNotNow: vi.fn() });
    await fireEvent.click(screen.getByRole("button", { name: "Turn on the wheel" }));
    expect(onTurnOn).toHaveBeenCalled();
    const line = screen.getByRole("status");
    expect(line.textContent).toBe("The wheel is on. Try it: hold ⇧ while dragging a file from Finder.");
    expect(document.activeElement).toBe(line);
    expect(screen.queryByRole("button", { name: "Turn on the wheel" })).toBeNull();
  });

  it("not now says where to find it", async () => {
    const onNotNow = vi.fn();
    render(IntroCard, { variant: "upgrade", onTurnOn: vi.fn(), onNotNow });
    await fireEvent.click(screen.getByRole("button", { name: "Not now" }));
    expect(onNotNow).toHaveBeenCalled();
    const line = screen.getByRole("status");
    expect(line.textContent).toBe("You can turn it on later in Settings → Finder & menus.");
    expect(document.activeElement).toBe(line);
  });
});
