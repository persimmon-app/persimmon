// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";

vi.mock("./lib/ipc", () => {
  const off = () => Promise.resolve(() => {});
  return {
    getSettings: () => Promise.resolve(null), engines: () => Promise.resolve(null),
    presets: () => import("./test/fixtures").then((f) => f.presets),
    onSettings: off, onPresets: off,
  };
});

import Settings from "./Settings.svelte";

describe("Settings", () => {
  it("lists Finder & menus between Engines and Privacy", () => {
    render(Settings);
    const names = screen.getAllByRole("button").map((b) => b.textContent?.trim());
    const at = (n: string) => names.indexOf(n);
    expect(at("Finder & menus")).toBeGreaterThan(at("Engines"));
    expect(at("Finder & menus")).toBeLessThan(at("Privacy"));
  });

  it("an edited preset survives a visit to another pane", async () => {
    render(Settings);
    await fireEvent.click(screen.getByRole("button", { name: "Presets" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Thumbs" }));
    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Tiny" } });
    await fireEvent.click(screen.getByRole("button", { name: "General" }));
    await fireEvent.click(screen.getByRole("button", { name: "Presets" }));
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Tiny");
    expect(screen.getByText("EDITED")).toBeTruthy();
  });
});
