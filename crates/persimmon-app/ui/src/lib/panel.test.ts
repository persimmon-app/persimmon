// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { panelLine, panelTitle } from "./panel";
import { presets } from "../test/fixtures";
import type { PresetView } from "./types";

const web = presets.find((p) => p.id === "web-image")!;

describe("the drop panel", () => {
  it("the panel's line follows the mode or preset", () => {
    expect(panelLine("convert", null)).toBe("Convert");
    expect(panelLine("compress", null)).toBe("Compress");
    expect(panelLine("extract", null)).toBe("Extract");
    expect(panelLine("combine", null)).toBe("Combine");
    expect(panelLine("convert", web)).toBe("Web image → WEBP");
    const small: PresetView = { ...web, id: "small", name: "Small", mode: "compress", target: null };
    expect(panelLine("compress", small)).toBe("Small");
  });

  it("the title says what a drop does, and what one just did", () => {
    expect(panelTitle("convert", null, false, 0)).toBe("Drop here");
    expect(panelTitle("compress", null, true, 0)).toBe("Drop to compress");
    expect(panelTitle("convert", web, true, 0)).toBe("Drop to convert");
    expect(panelTitle("convert", null, false, 3)).toBe("3 added");
    expect(panelTitle("convert", null, true, 1)).toBe("1 added");
  });

  it("a Photos drag says where it's from", () => {
    expect(panelTitle("convert", null, true, 0)).toBe("Drop to convert");
    expect(panelLine("convert", null, true)).toBe("From Photos");
    expect(panelLine("convert", null, false)).toBe("Convert");
    expect(panelLine("compress", null, true)).toBe("From Photos");
  });
});
