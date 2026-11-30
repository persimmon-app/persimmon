// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import Switch from "./Switch.svelte";

describe("Switch", () => {
  it("space and click toggle it", async () => {
    const onchange = vi.fn();
    const { unmount } = render(Switch, { checked: false, label: "The format wheel", onchange });
    const sw = screen.getByRole("switch", { name: "The format wheel" });
    expect(sw.getAttribute("aria-checked")).toBe("false");
    await fireEvent.click(sw);
    expect(onchange).toHaveBeenLastCalledWith(true);
    unmount();
    const onchange2 = vi.fn();
    render(Switch, { checked: true, label: "Watch ~/Inbox", onchange: onchange2 });
    const on = screen.getByRole("switch", { name: "Watch ~/Inbox" });
    expect(on.getAttribute("aria-checked")).toBe("true");
    await fireEvent.keyDown(on, { key: " " });
    expect(onchange2).toHaveBeenLastCalledWith(false);
  });

  it("disabled never toggles", async () => {
    const onchange = vi.fn();
    render(Switch, { checked: false, label: "Watch ~/Inbox", disabled: true, onchange });
    const sw = screen.getByRole("switch", { name: "Watch ~/Inbox" });
    expect(sw.hasAttribute("disabled")).toBe(true);
    await fireEvent.click(sw);
    await fireEvent.keyDown(sw, { key: " " });
    expect(onchange).not.toHaveBeenCalled();
  });

  it("its name is its label", () => {
    render(Switch, { checked: true, label: "Watch ~/Inbox", text: "ACTIVE", onchange: vi.fn() });
    const sw = screen.getByRole("switch", { name: "Watch ~/Inbox" });
    expect(sw.getAttribute("aria-label")).toBe("Watch ~/Inbox");
    expect(sw.textContent).toContain("ACTIVE");
  });
});
