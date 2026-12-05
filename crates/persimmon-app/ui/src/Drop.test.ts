// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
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

  it("Photos hovering lights the panel", async () => {
    let tell: (e: { inside: boolean; photos: boolean }) => void = () => {};
    const { container } = render(Drop, {
      listenDrag: () => Promise.resolve(() => {}), onDrop: vi.fn(), running: 0,
      listenHover: (h: typeof tell) => { tell = h; return Promise.resolve(() => {}); },
    });
    tell({ inside: true, photos: true });
    await tick();
    expect(container.querySelector(".zone")?.classList.contains("hover")).toBe(true);
    expect(screen.getByText("Drop to convert")).toBeTruthy();
    expect(screen.getByText("From Photos")).toBeTruthy();
    tell({ inside: false, photos: false });
    await tick();
    expect(container.querySelector(".zone")?.classList.contains("hover")).toBe(false);
    expect(screen.getByText("Drop here")).toBeTruthy();
    expect(screen.getByText("Convert")).toBeTruthy();
  });

  it("the × hides the panel", async () => {
    const onHide = vi.fn();
    render(Drop, { listenDrag: () => Promise.resolve(() => {}), onDrop: vi.fn(), running: 0, onHide });
    const close = screen.getByRole("button", { name: "Hide Drop Window" });
    expect(close.getAttribute("title")).toBe("Hide Drop Window ⌥⌘D");
    await fireEvent.click(close);
    expect(onHide).toHaveBeenCalledOnce();
  });

  it("the grip is there to move it", () => {
    const { container } = render(Drop, { listenDrag: () => Promise.resolve(() => {}), onDrop: vi.fn(), running: 0 });
    const grip = container.querySelector(".grip");
    expect(grip).toBeTruthy();
    expect(grip?.getAttribute("aria-hidden")).toBe("true");
  });

  it("shows the mark above what a drop will do", () => {
    const { container } = render(Drop, { listenDrag: () => Promise.resolve(() => {}), onDrop: vi.fn(), running: 0 });
    const mark = container.querySelector(".zone svg[data-mark]")!;
    expect(mark.getAttribute("aria-hidden")).toBe("true");
    expect(mark.compareDocumentPosition(screen.getByText("Drop here")) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("its content starts below the grip, so a wrapped line never pushes the mark under it", () => {
    const zone = source.match(/\.zone \{[^}]*height: 100vh[^}]*\}/)![0];
    expect(zone).toMatch(/padding: 14px var\(--space-2\) 0/);
    expect(zone).toMatch(/line-height: 1\.3/);
  });
});
