// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { render } from "@testing-library/svelte";
import Icon from "./Icon.svelte";

const NAMES = ["done", "error", "stop", "queued", "arrow", "add", "close", "folder", "retry", "compress",
  "convert", "extract", "watch", "combine", "history", "settings", "info", "warning", "receiving", "cloud", "flag"] as const;

describe("Icon", () => {
  it("each icon draws its own glyph", () => {
    const drawn = NAMES.map((name) => render(Icon, { name }).container.querySelector("svg")!.innerHTML.trim());
    expect(drawn.every((d) => d.length > 0)).toBe(true);
    expect(new Set(drawn).size).toBe(NAMES.length);
  });
});
