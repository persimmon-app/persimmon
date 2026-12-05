// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/svelte";
import Mark from "./Mark.svelte";
import source from "./Mark.svelte?raw";

describe("Mark", () => {
  it("draws in the text colour and hides from VoiceOver without a label", () => {
    const { container } = render(Mark, {});
    const svg = container.querySelector("svg[data-mark]")!;
    expect(svg.getAttribute("aria-hidden")).toBe("true");
    expect(svg.getAttribute("width")).toBe("20");
    expect(source).toContain("currentColor");
    expect(source).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
  });

  it("is an image named by its label", () => {
    render(Mark, { size: 48, label: "Persimmon" });
    const img = screen.getByRole("img", { name: "Persimmon" });
    expect(img.getAttribute("width")).toBe("48");
    expect(img.hasAttribute("aria-hidden")).toBe(false);
  });

  it("two marks on one page clip with their own ids", () => {
    const { container } = render(Mark, {});
    render(Mark, {}, { container: container.appendChild(document.createElement("div")) } as never);
    const ids = [...document.querySelectorAll("svg[data-mark] clipPath")].map((c) => c.id);
    expect(ids.length).toBe(6);
    expect(new Set(ids).size).toBe(6);
  });
});
