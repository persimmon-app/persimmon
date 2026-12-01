// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/svelte";
import { tick } from "svelte";
import Drop from "./Drop.svelte";
import source from "./Drop.svelte?raw";

type Handler = (e: { payload: { type: string; paths?: string[] } }) => void;

describe("Drop window", () => {
  it("lights up while a drag hovers and drops into the queue", async () => {
    let handler: Handler = () => {};
    const listenDrag = (h: Handler) => { handler = h; return Promise.resolve(() => {}); };
    const onDrop = vi.fn();
    render(Drop, { listenDrag, onDrop, running: 0 });
    const zone = screen.getByText("Drop here").closest(".zone")!;
    expect(zone.classList.contains("hover")).toBe(false);
    handler({ payload: { type: "enter", paths: ["/x/a.png"] } });
    await tick();
    expect(zone.classList.contains("hover")).toBe(true);
    handler({ payload: { type: "leave" } });
    await tick();
    expect(zone.classList.contains("hover")).toBe(false);
    handler({ payload: { type: "drop", paths: ["/x/a.png"] } });
    expect(onDrop).toHaveBeenCalledWith(["/x/a.png"]);
  });

  it("says how many are running", () => {
    render(Drop, { listenDrag: () => Promise.resolve(() => {}), onDrop: vi.fn(), running: 2 });
    expect(screen.getByText("2 running")).toBeTruthy();
  });
  it("the panel shows its line in full", () => {
    render(Drop, { listenDrag: () => Promise.resolve(() => {}), onDrop: vi.fn(), running: 0, mode: "compress" });
    const line = screen.getByText("Compress");
    expect(line.classList.contains("line")).toBe(true);
    const rule = source.slice(source.indexOf("  .line {"), source.indexOf("}", source.indexOf("  .line {")));
    expect(rule).not.toContain("ellipsis");
    expect(rule).toContain("white-space: normal");
  });

  it("a drop flashes how many were added", () => {
    render(Drop, { listenDrag: () => Promise.resolve(() => {}), onDrop: vi.fn(), running: 0, added: 3 });
    expect(screen.getByRole("status").textContent).toBe("3 added");
    expect(screen.getByText("Convert")).toBeTruthy();
  });

  it("a hover says what the drop will do", async () => {
    let handler: Handler = () => {};
    render(Drop, { listenDrag: (h: Handler) => { handler = h; return Promise.resolve(() => {}); }, onDrop: vi.fn(), running: 0, mode: "extract" });
    handler({ payload: { type: "enter", paths: ["/x/a.zip"] } });
    await tick();
    expect(screen.getByText("Drop to extract")).toBeTruthy();
  });
});
