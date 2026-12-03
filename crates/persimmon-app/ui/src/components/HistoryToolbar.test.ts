// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import HistoryToolbar from "./HistoryToolbar.svelte";
import { queueOwnsKey } from "../lib/keys";

const show = (over: Record<string, unknown> = {}) => {
  const p = { text: "", filter: "undoable", files: 243, onSearch: vi.fn(), onFilter: vi.fn(), ...over };
  render(HistoryToolbar, p as never);
  return p;
};

describe("HistoryToolbar", () => {
  it("search, filters and the count", async () => {
    const p = show();
    const search = screen.getByRole("searchbox", { name: "Search history" });
    await fireEvent.input(search, { target: { value: "hero" } });
    expect(p.onSearch).toHaveBeenCalledWith("hero");
    for (const name of ["All", "Undoable", "Failed"]) expect(screen.getByRole("button", { name })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Undoable" }).getAttribute("aria-pressed")).toBe("true");
    await fireEvent.click(screen.getByRole("button", { name: "Failed" }));
    expect(p.onFilter).toHaveBeenCalledWith("failed");
    expect(screen.getByText("243 files · 30 days")).toBeTruthy();
  });

  it("History's search keeps its editing keys", () => {
    show();
    const search = screen.getByRole("searchbox", { name: "Search history" });
    for (const key of ["a", "Backspace", "ArrowDown"]) {
      expect(queueOwnsKey({ target: search, metaKey: true, key } as unknown as KeyboardEvent, false), key).toBe(false);
    }
  });
});
