// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";
import Wheel from "./Wheel.svelte";
import type { FormatId } from "./lib/types";

const formats: FormatId[] = ["mp4", "gif", "mp3", "webm", "mov", "m4a"];
const labels = ["MPEG-4 · H.264", "GIF · animated", "MP3 · audio", "WebM · VP9", "QuickTime · H.264", "MPEG-4 audio · AAC"];
type Handler = (e: { payload: { type: string; paths?: string[]; position?: { x: number; y: number } } }) => void;

/** A point in segment `i`'s middle, in the window's points. */
const segment = (i: number) => {
  const a = (i * 60 * Math.PI) / 180;
  return { clientX: 160 + 112 * Math.sin(a), clientY: 160 - 112 * Math.cos(a) };
};

type Hover = number | "hub" | null;
function setup(over: Partial<{ formats: FormatId[]; labels: string[]; hub: { top: string; bottom: string }; click: boolean; state: "ready" | "reading" | "dimmed"; listenConfirm: (h: (c: { index: number | null; hub: { top: string; bottom: string } }) => void) => Promise<() => void>; listenHover: (h: (i: Hover) => void) => Promise<() => void>; armed: boolean; listenArmed: (h: () => void) => Promise<() => void> }> = {}) {
  let handler: Handler = () => {};
  const onPick = vi.fn();
  const onDrop = vi.fn();
  const listenDrag = (h: Handler) => { handler = h; return Promise.resolve(() => {}); };
  const view = render(Wheel, { formats, labels, hub: { top: "MOV", bottom: "1 FILE" }, queue: "CONVERT", click: false, listenDrag, onPick, onDrop, ...over });
  return { ...view, onPick, onDrop, drag: (e: Parameters<Handler>[0]) => handler(e) };
}

describe("the wheel", () => {
  it("draws six labelled segments and the hub", () => {
    const { container } = setup();
    expect(container.querySelectorAll("path.segment").length).toBe(6);
    for (const badge of ["MP4", "GIF", "MP3", "WEBM", "M4A"]) expect(screen.getByText(badge)).toBeTruthy();
    expect(screen.getByText("1 FILE")).toBeTruthy();
  });

  /** The hub's two lines, top then bottom. */
  const hubLines = (c: HTMLElement) => [c.querySelector(".hub-top")?.textContent, c.querySelector(".hub-bottom")?.textContent];

  it("the hub reads kind over count", () => {
    const { container } = setup({ formats: ["mp4"], labels: ["MPEG-4 · H.264"] });
    expect(hubLines(container)).toEqual(["MOV", "1 FILE"]);
  });

  it("hovering the hub says it adds to the queue", async () => {
    const { container } = setup();
    await fireEvent.mouseMove(window, { clientX: 160, clientY: 160 });
    expect(hubLines(container)).toEqual(["ADD TO", "QUEUE · CONVERT"]);
    expect(container.querySelector("circle.hub")?.classList.contains("hovered")).toBe(true);
  });

  it("a drag over the hub lights it", async () => {
    let tell: (i: Hover) => void = () => {};
    const { container } = setup({ listenHover: (h) => { tell = h; return Promise.resolve(() => {}); } });
    tell("hub");
    await tick();
    expect(hubLines(container)).toEqual(["ADD TO", "QUEUE · CONVERT"]);
  });

  it("a hovered segment fills the hub", async () => {
    const { container } = setup({ formats: ["mp4"], labels: ["MPEG-4 · H.264"] });
    await fireEvent.mouseMove(window, segment(0));
    expect(hubLines(container)).toEqual(["MP4", "MPEG-4 · H.264"]);
  });

  it("names the hovered segment under the hub", async () => {
    setup();
    await fireEvent.mouseMove(window, segment(0));
    expect(screen.getByText("MPEG-4 · H.264")).toBeTruthy();
    await fireEvent.mouseMove(window, segment(3));
    expect(screen.getByText("WebM · VP9")).toBeTruthy();
    expect(screen.queryByText("MPEG-4 · H.264")).toBeNull();
  });

  it("hovers with a drag too, at its point", async () => {
    const { drag } = setup();
    drag({ payload: { type: "over", position: { x: 160, y: 40 } } });
    await tick();
    expect(screen.getByText("MPEG-4 · H.264")).toBeTruthy();
  });

  it("picks the clicked segment, or the hub", async () => {
    const { onPick } = setup();
    await fireEvent.click(window, segment(2));
    expect(onPick).toHaveBeenLastCalledWith(2);
    await fireEvent.click(window, { clientX: 160, clientY: 160 });
    expect(onPick).toHaveBeenLastCalledWith(null);
  });

  it("cancels on Esc and on a click outside the circle", async () => {
    const { onPick } = setup();
    await fireEvent.keyDown(window, { key: "Escape" });
    expect(onPick).toHaveBeenLastCalledWith(-1);
    onPick.mockClear();
    await fireEvent.click(window, { clientX: 5, clientY: 340 });
    expect(onPick).toHaveBeenLastCalledWith(-1);
  });

  it("cancels when it loses the keyboard (a click elsewhere)", async () => {
    const { onPick } = setup();
    await fireEvent.blur(window);
    expect(onPick).toHaveBeenLastCalledWith(-1);
  });

  it("hands a drop to the app with its point, in points", () => {
    const { drag, onDrop } = setup({ });
    drag({ payload: { type: "drop", paths: ["/x/a.mov"], position: { x: 160, y: 40 } } });
    expect(onDrop).toHaveBeenCalledWith(["/x/a.mov"], 160, 40);
  });

  it("reads a drag's position as points, on a Retina display too", async () => {
    // macOS's webview reports a drag's place in points, though Tauri calls
    // it physical: dividing by the display's scale halves it.
    Object.defineProperty(window, "devicePixelRatio", { value: 2, configurable: true });
    const { drag, onDrop } = setup();
    drag({ payload: { type: "over", position: { x: 160, y: 280 } } });
    await tick();
    expect(screen.getByText("WebM · VP9")).toBeTruthy();
    drag({ payload: { type: "drop", paths: ["/x/a.mov"], position: { x: 160, y: 280 } } });
    expect(onDrop).toHaveBeenCalledWith(["/x/a.mov"], 160, 280);
    Object.defineProperty(window, "devicePixelRatio", { value: 1, configurable: true });
  });

  /** A point `deg` clockwise from 12 o'clock, in the ring. */
  const around = (deg: number) => {
    const a = (deg * Math.PI) / 180;
    return { clientX: 160 + 112 * Math.sin(a), clientY: 160 - 112 * Math.cos(a) };
  };

  it("shares the whole circle among five formats", async () => {
    const { container, onPick } = setup({ formats: formats.slice(0, 5), labels: labels.slice(0, 5) });
    expect(container.querySelectorAll("path.segment").length).toBe(5);
    await fireEvent.click(window, around(33));
    expect(onPick).toHaveBeenLastCalledWith(0);
    await fireEvent.click(window, around(300));
    expect(onPick).toHaveBeenLastCalledWith(4);
    await fireEvent.mouseMove(window, around(170));
    expect(screen.getByText("MP3 · audio")).toBeTruthy();
  });

  it("gives one format the whole ring", async () => {
    const { container, onPick } = setup({ formats: ["pdf"], labels: ["PDF"] });
    const paths = container.querySelectorAll("path.segment");
    expect(paths.length).toBe(1);
    // Two half-circle arcs each way: an SVG arc can't go all the way round.
    expect((paths[0].getAttribute("d") ?? "").match(/A /g)?.length).toBe(4);
    await fireEvent.click(window, around(200));
    expect(onPick).toHaveBeenLastCalledWith(0);
  });

  it("lights the segment the app says the pointer is over", async () => {
    let tell: (i: Hover) => void = () => {};
    const listenHover = (h: (i: Hover) => void) => { tell = h; return Promise.resolve(() => {}); };
    setup({ listenHover });
    tell(3);
    await tick();
    expect(screen.getByText("WebM · VP9")).toBeTruthy();
    tell(null);
    await tick();
    expect(screen.queryByText("WebM · VP9")).toBeNull();
  });

  it("the hint follows the mode", () => {
    const keys = (c: HTMLElement) => [...c.querySelectorAll(".hint kbd")].map((k) => k.textContent);
    const drag = setup();
    expect(keys(drag.container)).toEqual(["⇧", "esc"]);
    expect(drag.container.querySelector(".hint")?.textContent).toMatch(/Formats.*Cancel/);
    drag.unmount();
    const click = setup({ click: true });
    expect(keys(click.container)).toEqual(["←", "→", "⏎", "esc"]);
    expect(click.container.querySelector(".hint")?.textContent).toMatch(/Choose.*Convert.*Cancel/);
  });

  it("with no formats, draws the hub alone", () => {
    const { container } = setup({ formats: [], labels: [] });
    expect(container.querySelectorAll("path.segment").length).toBe(0);
    expect(screen.getByText("1 FILE")).toBeTruthy();
  });

  it("reading draws the recent formats dashed", () => {
    const { container } = setup({ formats: ["gif", "mp4"], labels: ["GIF · animated", "MPEG-4 · H.264"], hub: { top: "READING", bottom: "2 FILES" }, state: "reading" });
    const segments = [...container.querySelectorAll("path.segment")];
    expect(segments).toHaveLength(2);
    expect(segments.every((s) => s.classList.contains("reading"))).toBe(true);
  });

  it("nothing fits dims the ring", async () => {
    const { container, onPick } = setup({ formats: [], labels: [], hub: { top: "NOTHING FITS", bottom: "2 FILES" }, state: "dimmed" });
    const ring = container.querySelectorAll("path.ring");
    expect(ring).toHaveLength(1);
    expect(ring[0].classList.contains("dimmed")).toBe(true);
    await fireEvent.mouseMove(window, segment(0));
    expect(container.querySelector(".hovered")).toBeNull();
    // A click on the ring adds to the queue, as a drop there does.
    await fireEvent.click(window, segment(0));
    expect(onPick).toHaveBeenLastCalledWith(null);
  });

  type Confirm = { index: number | null; hub: { top: string; bottom: string } };
  function confirming() {
    let tell: (c: Confirm) => void = () => {};
    const listenConfirm = (h: (c: Confirm) => void) => { tell = h; return Promise.resolve(() => {}); };
    return { listenConfirm, confirm: (c: Confirm) => tell(c) };
  }

  it("a confirmation lights the pick and says added", async () => {
    const { listenConfirm, confirm } = confirming();
    const { container } = setup({ listenConfirm });
    confirm({ index: 1, hub: { top: "ADDED", bottom: "1 FILE" } });
    await tick();
    const segments = container.querySelectorAll("path.segment");
    expect(segments[1].classList.contains("picked")).toBe(true);
    expect(hubLines(container)).toEqual(["ADDED", "1 FILE"]);
    expect(container.querySelector("circle.hub")?.classList.contains("confirmed")).toBe(true);
  });

  it("a new showing clears the last confirmation", async () => {
    const { listenConfirm, confirm } = confirming();
    const { container, rerender } = setup({ listenConfirm });
    confirm({ index: 1, hub: { top: "ADDED", bottom: "1 FILE" } });
    await tick();
    await rerender({ formats: ["png", "webp"], labels: ["PNG", "WebP"], hub: { top: "JPEG", bottom: "1 FILE" } });
    await tick();
    expect(container.querySelector(".picked")).toBeNull();
    expect(container.querySelector(".confirmed")).toBeNull();
    expect(hubLines(container)).toEqual(["JPEG", "1 FILE"]);
  });

  it("an unarmed wheel lights nothing", async () => {
    let arm: () => void = () => {};
    const { container } = setup({ armed: false, listenArmed: (h) => { arm = h; return Promise.resolve(() => {}); } });
    await fireEvent.mouseMove(window, segment(0));
    expect(container.querySelector("path.segment.hovered")).toBeNull();
    expect(container.querySelector(".wheel")?.classList.contains("unarmed")).toBe(true);
    arm();
    await tick();
    await fireEvent.mouseMove(window, segment(0));
    expect(container.querySelectorAll("path.segment")[0].classList.contains("hovered")).toBe(true);
    expect(container.querySelector(".wheel")?.classList.contains("unarmed")).toBe(false);
  });

  it("a cleared wheel draws nothing", async () => {
    const { container, rerender } = setup();
    expect(container.querySelector(".wheel")?.classList.contains("cleared")).toBe(false);
    await rerender({ formats: [], labels: [], hub: { top: "", bottom: "" } });
    expect(container.querySelector(".wheel")?.classList.contains("cleared")).toBe(true);
  });

  it("a new showing forgets what was hovered", async () => {
    const { container, rerender } = setup();
    await fireEvent.mouseMove(window, segment(5));
    expect(container.querySelectorAll("path.segment")[5].classList.contains("hovered")).toBe(true);
    await rerender({ formats: [], labels: [], hub: { top: "", bottom: "" } });
    expect(container.querySelector(".wheel")?.classList.contains("cleared")).toBe(true);
    expect(container.querySelector(".hub-top")).toBeNull();
  });

  describe("in click mode", () => {
    const two = { formats: ["mp4", "gif"] as FormatId[], labels: ["MPEG-4 · H.264", "GIF · animated"] };
    const key = (k: string) => fireEvent.keyDown(document.activeElement ?? window, { key: k });

    it("the formats are a radio group named by the hub", () => {
      setup({ click: true });
      expect(screen.getByRole("radiogroup", { name: /MOV/ })).toBeTruthy();
      expect(screen.getByRole("radio", { name: "MP4, MPEG-4 · H.264" })).toBeTruthy();
      expect(screen.getAllByRole("radio")).toHaveLength(6);
      expect(screen.getByRole("button", { name: "Add to queue" })).toBeTruthy();
    });

    it("the first format has focus when it shows", async () => {
      setup({ click: true });
      await tick();
      await tick();
      expect(document.activeElement).toBe(screen.getByRole("radio", { name: "MP4, MPEG-4 · H.264" }));
      expect(document.activeElement?.getAttribute("aria-checked")).toBe("true");
    });

    it("arrows move and Return picks", async () => {
      const { onPick } = setup({ click: true, ...two });
      await tick();
      await tick();
      await key("ArrowRight");
      expect(document.activeElement).toBe(screen.getByRole("radio", { name: "GIF, GIF · animated" }));
      await key("Enter");
      expect(onPick).toHaveBeenLastCalledWith(1);
      await key("ArrowRight");
      await key("ArrowLeft");
      expect(document.activeElement).toBe(screen.getByRole("radio", { name: "GIF, GIF · animated" }));
    });

    it("a number picks its segment", async () => {
      const { onPick } = setup({ click: true, ...two });
      await tick();
      await key("2");
      expect(onPick).toHaveBeenLastCalledWith(1);
      onPick.mockClear();
      await key("6");
      expect(onPick).not.toHaveBeenCalled();
    });

    it("Tab reaches Add to queue", async () => {
      const { onPick } = setup({ click: true, ...two });
      await tick();
      const add = screen.getByRole("button", { name: "Add to queue" });
      expect(add.getAttribute("tabindex")).toBe("0");
      add.focus();
      await key(" ");
      expect(onPick).toHaveBeenLastCalledWith(null);
    });

    it("a drag's wheel takes no keys", async () => {
      const { onPick, container } = setup({ click: false, ...two });
      await tick();
      expect(container.querySelector("[role=radio]")).toBeNull();
      expect(screen.getByRole("img", { name: /MOV/ })).toBeTruthy();
      await key("ArrowRight");
      await key("Enter");
      await key("1");
      expect(onPick).not.toHaveBeenCalled();
      await key("Escape");
      expect(onPick).toHaveBeenLastCalledWith(-1);
    });
  });
});
