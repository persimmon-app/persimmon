// SPDX-License-Identifier: GPL-3.0-or-later
// The state and motion tokens (UI-02, the Interaction-States and Motion artboards).
import { describe, expect, it } from "vitest";
import css from "./tokens.css?raw";

const [darkPart, lightPart] = css.split("@media (prefers-color-scheme: light)");
const rootBlock = (part: string): string => {
  const start = part.indexOf(":root {");
  return part.slice(start, part.indexOf("}", start));
};
const tokens = (block: string): Map<string, string> =>
  new Map([...block.matchAll(/--([a-z-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2].trim()]));
const dark = tokens(rootBlock(darkPart));
const light = tokens(rootBlock(lightPart));

/** WCAG 2.x contrast of two #rrggbb colours. */
function contrast(a: string, b: string): number {
  const lum = (hex: string) => {
    const c = (i: number) => {
      const v = parseInt(hex.slice(i, i + 2), 16) / 255;
      return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
    };
    return 0.2126 * c(1) + 0.7152 * c(3) + 0.0722 * c(5);
  };
  const [x, y] = [lum(a), lum(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

const STATE = ["hover", "pressed", "selected-bg", "selected-edge", "focus-ring"];

describe("tokens", () => {
  it("every state token is defined in both themes", () => {
    for (const t of STATE) {
      expect(dark.get(t), `dark --${t}`).toBeTruthy();
      expect(light.get(t), `light --${t}`).toBeTruthy();
    }
    expect(dark.get("hover")).toBe("rgba(244, 241, 236, 0.06)");
    expect(light.get("pressed")).toBe("rgba(27, 25, 23, 0.09)");
    expect(dark.get("duration-fast")).toBe("120ms");
    expect(dark.get("duration-base")).toBe("200ms");
    expect(dark.get("ease-standard")).toBe("cubic-bezier(0.2, 0, 0, 1)");
  });

  it("focus ring and selection edge meet 3:1", () => {
    const low: string[] = [];
    for (const [name, theme] of [["dark", dark], ["light", light]] as const) {
      for (const fg of ["focus-ring", "selected-edge"]) {
        for (const bg of ["ground", "surface"]) {
          const r = contrast(theme.get(fg)!, theme.get(bg)!);
          if (r < 3) low.push(`${name} --${fg} on --${bg}: ${r.toFixed(2)}`);
        }
      }
    }
    expect(low).toEqual([]);
  });

  it("reduced motion zeroes every duration", () => {
    const at = css.indexOf("@media (prefers-reduced-motion: reduce)");
    expect(at).toBeGreaterThan(-1);
    const reduced = tokens(rootBlock(css.slice(at)));
    expect(reduced.get("duration-fast")).toBe("0ms");
    expect(reduced.get("duration-base")).toBe("0ms");
    expect(reduced.get("duration-change")).toBe("0ms");
  });

  it("the change duration is 150ms", () => {
    expect(dark.get("duration-change")).toBe("150ms");
  });
});

describe("native controls (UI-17)", () => {
  it("draw checkboxes, radios and ranges in the accent, not system blue", () => {
    expect(rootBlock(darkPart)).toMatch(/\baccent-color:\s*var\(--accent\);/);
  });
});
