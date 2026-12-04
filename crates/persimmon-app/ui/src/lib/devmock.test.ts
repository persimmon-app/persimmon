// SPDX-License-Identifier: GPL-3.0-or-later
import { afterEach, describe, expect, it } from "vitest";
import ipcSource from "./ipc.ts?raw";
import { emitMock, installDevMock, mockedCommands } from "./devmock";
import { scenario } from "./scenarios";

const invoked = (): string[] =>
  [...new Set([...ipcSource.matchAll(/invoke(?:<[^>]*>)?\("([a-z_]+)"/g)].map((m) => m[1]))].sort();

describe("the dev mock", () => {
  afterEach(() => {
    delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
  });

  it("every command the app invokes is mocked", () => {
    const missing = invoked().filter((c) => !mockedCommands().includes(c));
    expect(invoked().length).toBe(62);
    expect(missing).toEqual([]);
  });

  it("an unknown scenario is the default", () => {
    expect(scenario("?scenario=nope")).toEqual(scenario(""));
  });

  it("receiving shows every receiving state", () => {
    const rows = scenario("?scenario=receiving").rows;
    const receiving = rows.filter((r) => r.state === "receiving") as Extract<(typeof rows)[number], { state: "receiving" }>[];
    expect(receiving.some((r) => r.photos && !r.slow)).toBe(true);
    expect(receiving.some((r) => r.slow)).toBe(true);
    expect(receiving.some((r) => !r.photos)).toBe(true);
    expect(rows.some((r) => r.state === "failed" && r.error.reason.includes("disk is full"))).toBe(true);
    expect(rows.some((r) => r.state === "cancelled" && r.name.endsWith(".HEIC"))).toBe(true);
    expect(rows.some((r) => r.state === "queued" && r.held && (r.note ?? "").startsWith("song.mp3 can’t become JPEG"))).toBe(true);
  });

  it("receiving-only has nothing but receiving rows", () => {
    const rows = scenario("?scenario=receiving-only").rows;
    expect(rows.length).toBeGreaterThan(0);
    expect(rows.every((r) => r.state === "receiving")).toBe(true);
  });

  it("first-run and upgrade-tip set the cards' flags", () => {
    const first = scenario("?scenario=first-run");
    expect(first.rows).toEqual([]);
    expect(first.settings).toMatchObject({ newInstall: true, firstRunSeen: false });
    const tip = scenario("?scenario=upgrade-tip");
    expect(tip.rows).toEqual([]);
    expect(tip.settings).toMatchObject({ newInstall: false, wheelTipSeen: false, wheel: false });
  });

  it("watch has a rule in every state", () => {
    const states = scenario("?scenario=watch").rules.map((r) => r.status);
    const has = (f: (s: (typeof states)[number]) => boolean) => expect(states.some(f)).toBe(true);
    has((s) => s.state === "watching");
    has((s) => s.state === "converting" && s.done === 3 && s.total === 7);
    has((s) => s.state === "missing");
    has((s) => s.state === "unreadable" && !!s.error.fix && !s.error.fix.startsWith("Press Scan now"));
    has((s) => s.state === "unreadable" && s.error.fix === "Press Scan now to try again, or choose another folder for this rule.");
    has((s) => s.state === "paused");
    has((s) => !!s.lastFailed);
    has((s) => !!s.note);
  });

  it("the wheel page takes its offer from the URL", () => {
    expect(scenario("?offer=mixed").wheel).toMatchObject({ hub: { top: "NOTHING FITS", bottom: "2 FILES" }, state: "dimmed" });
    expect(scenario("?offer=none").wheel?.formats).toEqual([]);
    expect(scenario("?offer=reading").wheel).toMatchObject({ hub: { top: "READING", bottom: "2 FILES" }, state: "reading" });
    expect(scenario("?offer=mov").wheel?.formats[0]).toBe("mp4");
  });

  it("events reach the handlers pages register", async () => {
    installDevMock("");
    const internals = (window as unknown as { __TAURI_INTERNALS__: { transformCallback: (f: (e: unknown) => void) => number; invoke: (c: string, a: unknown) => Promise<unknown> } }).__TAURI_INTERNALS__;
    const got: unknown[] = [];
    const handler = internals.transformCallback((e) => got.push(e));
    await internals.invoke("plugin:event|listen", { event: "row", target: { kind: "Any" }, handler });
    emitMock("row", { id: 9 });
    expect(got).toEqual([expect.objectContaining({ event: "row", payload: { id: 9 } })]);
  });
});
