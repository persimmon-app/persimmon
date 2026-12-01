// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/svelte";
import StatusBar from "./StatusBar.svelte";
import type { RowView } from "../lib/types";

const r = (id: number, state: object) =>
  ({ id, path: "", inputs: [], name: "", from: "png", to: "jpeg", op: "convert", size: 1, output: null, note: null, rev: 1, ...state }) as unknown as RowView;

describe("StatusBar", () => {
  it("counts rows by state", () => {
    render(StatusBar, {
      rows: [
        r(1, { state: "done", outputSize: 1 }), r(2, { state: "done", outputSize: 1 }),
        r(3, { state: "running", fraction: 0.1 }), r(4, { state: "queued" }), r(5, { state: "queued" }),
        r(6, { state: "failed", error: { code: "X", file: null, reason: "r", fix: null } }),
      ],
      message: null, output: "beside original", onOutput: () => {}, onDismiss: () => {},
    });
    expect(screen.getByText("2 done")).toBeTruthy();
    expect(screen.getByRole("status").textContent).toContain("2 done · 1 running · 2 queued · 1 failed");
    expect(screen.getByText("1 running")).toBeTruthy();
    expect(screen.getByText("2 queued")).toBeTruthy();
    expect(screen.getByText("1 failed")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Output → beside original" })).toBeTruthy();
  });

  it("shows a message, such as rows a format skipped", () => {
    render(StatusBar, { rows: [], message: { kind: "note", text: "2 files can't become MP4" }, output: "~/Converted", onOutput: () => {}, onDismiss: () => {} });
    expect(screen.getByText("2 files can't become MP4")).toBeTruthy();
    expect(screen.getByText("Queue empty")).toBeTruthy();
    expect(screen.getByText("Offline — no network access")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Output → ~/Converted" })).toBeTruthy();
  });

  it("a message shows its kind", () => {
    for (const [kind, icon] of [["confirmation", "done"], ["note", "info"], ["warning", "warning"]] as const) {
      const { container, unmount } = render(StatusBar, { rows: [], message: { kind, text: `a ${kind}` }, output: "x", onOutput: () => {}, onDismiss: () => {} });
      const slot = container.querySelector(".message")!;
      expect(slot.textContent).toContain(`a ${kind}`);
      expect(slot.querySelector("svg")?.getAttribute("data-icon")).toBe(icon);
      unmount();
    }
  });

  it("a warning has a dismiss button", async () => {
    const onDismiss = vi.fn();
    const { unmount } = render(StatusBar, { rows: [], message: { kind: "warning", text: "w" }, output: "x", onOutput: () => {}, onDismiss });
    screen.getByRole("button", { name: "Dismiss" }).click();
    expect(onDismiss).toHaveBeenCalledOnce();
    unmount();
    for (const kind of ["confirmation", "note"] as const) {
      const r = render(StatusBar, { rows: [], message: { kind, text: "m" }, output: "x", onOutput: () => {}, onDismiss });
      expect(screen.queryByRole("button", { name: "Dismiss" })).toBeNull();
      r.unmount();
    }
  });
  it("receiving and held rows are counted", () => {
    render(StatusBar, {
      rows: [
        r(1, { state: "queued", held: false }), r(2, { state: "queued", held: true }),
        r(3, { state: "receiving", slow: false, photos: true, armed: false }), r(4, { state: "receiving", slow: true, photos: true, armed: false }),
        r(5, { state: "receiving", slow: false, photos: false, armed: false }),
        r(6, { state: "failed", error: { code: "X", file: null, reason: "r", fix: null } }),
      ],
      message: null, output: "x", onOutput: () => {}, onDismiss: () => {},
    });
    expect(document.querySelector(".counts")!.textContent).toBe("1 queued · 3 receiving · 1 needs a format · 1 failed");
  });
});
