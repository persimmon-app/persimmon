// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import QueueBar from "./QueueBar.svelte";
import { FILTER_FROM } from "../lib/filter";

const show = (over: Record<string, unknown> = {}) => {
  const props = { filter: "", showFilter: false, canClear: false, canCancel: false, onFilter: vi.fn(), onClear: vi.fn(), onCancelAll: vi.fn(), ...over };
  render(QueueBar, props as never);
  return props;
};

describe("QueueBar", () => {
  it("the filter appears past twenty rows", async () => {
    expect(FILTER_FROM).toBe(20);
    const { unmount } = render(QueueBar, { filter: "", showFilter: false, canClear: false, canCancel: false, onFilter: vi.fn(), onClear: vi.fn(), onCancelAll: vi.fn() });
    expect(screen.queryByRole("searchbox", { name: "Filter queue" })).toBeNull();
    unmount();
    const p = show({ showFilter: true });
    const field = screen.getByRole("searchbox", { name: "Filter queue" });
    await fireEvent.input(field, { target: { value: "png" } });
    expect(p.onFilter).toHaveBeenCalledWith("png");
  });

  it("actions show only when they apply", async () => {
    const { unmount } = render(QueueBar, { filter: "", showFilter: false, canClear: false, canCancel: false, onFilter: vi.fn(), onClear: vi.fn(), onCancelAll: vi.fn() });
    expect(screen.queryByRole("button", { name: /Clear finished/ })).toBeNull();
    expect(screen.queryByRole("button", { name: /Cancel all/ })).toBeNull();
    unmount();
    const p = show({ canClear: true, canCancel: true });
    const clear = screen.getByRole("button", { name: "Clear finished" });
    const cancel = screen.getByRole("button", { name: "Cancel all" });
    expect(clear.classList.contains("text")).toBe(true);
    expect(cancel.classList.contains("destructive")).toBe(true);
    expect(clear.getAttribute("title")).toBe("Clear finished (⇧⌘K)");
    expect(cancel.getAttribute("title")).toBe("Cancel all (⌥⌘.)");
    await fireEvent.click(clear);
    await fireEvent.click(cancel);
    expect(p.onClear).toHaveBeenCalled();
    expect(p.onCancelAll).toHaveBeenCalled();
  });

  it("Esc in the filter clears it", async () => {
    const p = show({ showFilter: true, filter: "png" });
    await fireEvent.keyDown(screen.getByRole("searchbox", { name: "Filter queue" }), { key: "Escape" });
    expect(p.onFilter).toHaveBeenCalledWith("");
  });

  it("the bar hides when it has nothing to offer", () => {
    const { container } = render(QueueBar, { filter: "", showFilter: false, canClear: false, canCancel: false, onFilter: vi.fn(), onClear: vi.fn(), onCancelAll: vi.fn() });
    expect(container.querySelector(".bar")).toBeNull();
  });
});
