// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/svelte";
import AboutPane from "./AboutPane.svelte";

describe("AboutPane", () => {
  it("shows the mark, named Persimmon, beside the version", () => {
    render(AboutPane, { version: "0.6.0", onLicences: vi.fn(async () => true), onSources: vi.fn() });
    const mark = screen.getByRole("img", { name: "Persimmon" });
    expect(mark.hasAttribute("data-mark")).toBe(true);
    expect(screen.getByText("0.6.0")).toBeTruthy();
  });
});
