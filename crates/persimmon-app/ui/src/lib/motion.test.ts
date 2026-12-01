// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { ms } from "./motion";

const root = (style: string) => { const el = document.createElement("div"); el.setAttribute("style", style); document.body.append(el); return el; };

describe("ms", () => {
  it("ms reads a duration token", () => {
    expect(ms("--x", root("--x: 150ms"))).toBe(150);
    expect(ms("--x", root("--x: 0ms"))).toBe(0);
    expect(ms("--x", root(""))).toBe(0);
  });
});
