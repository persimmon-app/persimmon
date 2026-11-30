// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { createRawSnippet } from "svelte";
import { fireEvent, render, screen } from "@testing-library/svelte";
import Chip from "./Chip.svelte";

const text = (t: string) => createRawSnippet(() => ({ render: () => `<span>${t}</span>` }));

describe("Chip", () => {
  it("a filter chip is a pressed button", async () => {
    const onclick = vi.fn();
    render(Chip, { kind: "filter", pressed: true, onclick, children: text("Failed") });
    const b = screen.getByRole("button", { name: "Failed" });
    expect(b.getAttribute("aria-pressed")).toBe("true");
    await fireEvent.click(b);
    expect(onclick).toHaveBeenCalledOnce();
  });

  it("a tag is not focusable", () => {
    const { container } = render(Chip, { kind: "tag", children: text("WATCH") });
    expect(screen.queryByRole("button")).toBeNull();
    const tag = container.querySelector(".chip")!;
    expect(tag.tagName).toBe("SPAN");
    expect(tag.hasAttribute("tabindex")).toBe(false);
    expect(tag.textContent).toBe("WATCH");
  });

  it("a format chip is fixed width", () => {
    const { container } = render(Chip, { kind: "format", running: true, children: text("WEBP") });
    const chip = container.querySelector(".chip")!;
    expect(chip.tagName).toBe("SPAN");
    expect(chip.classList.contains("format")).toBe(true);
    expect(chip.classList.contains("running")).toBe(true);
  });
});
