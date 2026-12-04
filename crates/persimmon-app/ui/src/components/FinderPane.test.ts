// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, within } from "@testing-library/svelte";
import FinderPane from "./FinderPane.svelte";

const SWITCH = "Show the wheel when I ⇧-drag";

describe("FinderPane", () => {
  it("two groups, each under its heading", () => {
    render(FinderPane, { onShortcuts: vi.fn(), wheel: false, onWheel: vi.fn() });
    expect(screen.getByRole("heading", { name: "Finder & menus" })).toBeTruthy();
    const menu = screen.getByRole("region", { name: "Finder’s right-click menu" });
    expect(within(menu).getByRole("heading", { name: "Finder’s right-click menu" })).toBeTruthy();
    for (const text of [
      "In Finder, select files or folders, then right-click → Services:",
      "Shows the format wheel at the pointer, for the selected files.",
      "Adds the files to the queue and brings the window forward.",
      "To show, hide or give them a shortcut:",
    ]) {
      expect(within(menu).getByText(text), text).toBeTruthy();
    }
    expect(within(menu).getByText("Convert with Persimmon", { selector: "dt" })).toBeTruthy();
    expect(within(menu).getByText("Open in Persimmon", { selector: "dt" })).toBeTruthy();
    expect(within(menu).queryByRole("switch")).toBeNull();

    const wheel = screen.getByRole("region", { name: "The ⇧-drag wheel" });
    expect(within(wheel).getByRole("switch", { name: SWITCH })).toBeTruthy();
    expect(within(wheel).getByText("Hold ⇧ while dragging files anywhere and the formats they can become appear at the pointer. This switch is only for the drag: Finder’s Convert with Persimmon shows the wheel either way.")).toBeTruthy();
    expect(within(wheel).queryByText(/Services/)).toBeNull();
  });

  it("opens Keyboard Shortcuts", async () => {
    const onShortcuts = vi.fn();
    render(FinderPane, { onShortcuts, wheel: false, onWheel: vi.fn() });
    await fireEvent.click(screen.getByRole("button", { name: "Open Keyboard Shortcuts…" }));
    expect(onShortcuts).toHaveBeenCalled();
  });

  it("the switch says what it governs", async () => {
    const onWheel = vi.fn();
    const { rerender } = render(FinderPane, { onShortcuts: vi.fn(), wheel: false, onWheel });
    const sw = screen.getByRole("switch", { name: SWITCH });
    expect(sw.getAttribute("aria-checked")).toBe("false");
    await fireEvent.click(sw);
    expect(onWheel).toHaveBeenCalledWith(true);
    await rerender({ wheel: true });
    expect(screen.getByRole("switch", { name: SWITCH }).getAttribute("aria-checked")).toBe("true");
    await fireEvent.click(screen.getByRole("switch", { name: SWITCH }));
    expect(onWheel).toHaveBeenLastCalledWith(false);
  });

  it("the permission sentence says what macOS asks", () => {
    render(FinderPane, { onShortcuts: vi.fn(), wheel: false, onWheel: vi.fn() });
    expect(screen.getByText("It needs no Accessibility or Input Monitoring access. The first time you turn it on, macOS asks whether Persimmon may send notifications, so a conversion that fails while the window is closed can tell you.")).toBeTruthy();
    expect(document.body.textContent).not.toContain("asks for no permission");
  });
});
