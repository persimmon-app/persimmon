// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { createRawSnippet } from "svelte";
import { fireEvent, render, screen } from "@testing-library/svelte";
import Button from "./Button.svelte";

const text = (t: string) => createRawSnippet(() => ({ render: () => `<span>${t}</span>` }));

describe("Button", () => {
  it("variants set their class", () => {
    for (const variant of ["primary", "secondary", "text", "destructive"] as const) {
      const { unmount } = render(Button, { variant, children: text(variant) });
      expect(screen.getByRole("button", { name: variant }).classList.contains(variant)).toBe(true);
      unmount();
    }
    render(Button, { children: text("Plain") });
    const plain = screen.getByRole("button", { name: "Plain" });
    expect(plain.classList.contains("secondary")).toBe(true);
    expect(plain.getAttribute("type")).toBe("button");
  });

  it("a disabled button never fires", async () => {
    const onclick = vi.fn();
    render(Button, { disabled: true, onclick, children: text("Start") });
    const b = screen.getByRole("button", { name: "Start" });
    expect(b.hasAttribute("disabled")).toBe(true);
    await fireEvent.click(b);
    expect(onclick).not.toHaveBeenCalled();
  });

  it("it keeps its accessible name", async () => {
    const onclick = vi.fn();
    const { unmount } = render(Button, { variant: "text", ariaLabel: "Retry hero.png", title: "Retry (⌘R)", onclick, children: text("Retry") });
    const b = screen.getByRole("button", { name: "Retry hero.png" });
    expect(b.getAttribute("title")).toBe("Retry (⌘R)");
    await fireEvent.click(b);
    expect(onclick).toHaveBeenCalledOnce();
    unmount();
    render(Button, { children: text("Add files") });
    expect(screen.getByRole("button", { name: "Add files" }).hasAttribute("aria-label")).toBe(false);
  });
});
