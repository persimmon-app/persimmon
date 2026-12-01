// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import type { ComponentProps } from "svelte";
import Toolbar from "./Toolbar.svelte";
import source from "./Toolbar.svelte?raw";

function show(over: Record<string, unknown> = {}) {
  const props = {
    control: { kind: "output", current: null }, targets: ["jpeg", "png", "webp"], empty: false,
    primary: { label: "Convert 6 files", enabled: true, title: "Start (⌘↩)" }, total: "6 files · 1.5 GB",
    onAdd: vi.fn(), onPick: vi.fn(), onQuality: vi.fn(), onStart: vi.fn(), ...over,
  };
  render(Toolbar, props as unknown as ComponentProps<typeof Toolbar>);
  return props;
}

describe("Toolbar", () => {
  it("shows the file count and total size", () => {
    show();
    expect(screen.getByText("6 files · 1.5 GB")).toBeTruthy();
  });

  it("the primary button says what Start will do, and is disabled with nothing to run", async () => {
    const p = show();
    await fireEvent.click(screen.getByRole("button", { name: "Convert 6 files" }));
    expect(p.onStart).toHaveBeenCalled();
    document.body.innerHTML = "";
    show({ primary: { label: "Compress", enabled: false, title: "Start (⌘↩)" } });
    expect((screen.getByRole("button", { name: "Compress" }) as HTMLButtonElement).disabled).toBe(true);
  });

  it("lists the targets it's given and reports the one picked", async () => {
    const p = show();
    const select = screen.getByLabelText("Output format") as HTMLSelectElement;
    const values = [...select.options].map((o) => o.value).filter(Boolean);
    expect(values).toEqual(["jpeg", "png", "webp"]);
    await fireEvent.change(select, { target: { value: "webp" } });
    expect(p.onPick).toHaveBeenCalledWith("webp");
  });

  it("Compress rows get a quality picker", async () => {
    const p = show({ control: { kind: "quality", current: "high" } });
    const select = screen.getByLabelText("Quality") as HTMLSelectElement;
    expect([...select.options].map((o) => o.textContent)).toEqual(["Low", "Medium", "High", "Max"]);
    expect(select.value).toBe("high");
    await fireEvent.change(select, { target: { value: "low" } });
    expect(p.onQuality).toHaveBeenCalledWith("low");
  });

  it("Combine rows pick what they go into", () => {
    show({ control: { kind: "into", current: "pdf" }, targets: ["pdf", "tar.gz", "zip"] });
    expect((screen.getByLabelText("Combine into") as HTMLSelectElement).value).toBe("pdf");
  });

  it("the empty queue's picker reads No files", () => {
    show({ empty: true, targets: [], total: null });
    const select = screen.getByLabelText("Output format") as HTMLSelectElement;
    expect(select.disabled).toBe(true);
    expect([...select.options].map((o) => o.textContent)).toEqual(["No files"]);
  });

  it("Extract says where files go", () => {
    show({ control: { kind: "extract" } });
    expect(screen.getByText("Into a folder beside each archive")).toBeTruthy();
    expect(screen.queryByRole("combobox")).toBeNull();
  });

  it("a mixed selection shows no picker", () => {
    show({ control: { kind: "none" } });
    expect(screen.queryByRole("combobox")).toBeNull();
  });

  it("adds files", async () => {
    const p = show();
    await fireEvent.click(screen.getByRole("button", { name: "Add files" }));
    expect(p.onAdd).toHaveBeenCalled();
  });
  it("a held row's picker asks for a format", () => {
    show({ control: { kind: "output", current: null, held: true } });
    const select = screen.getByLabelText("Output format") as HTMLSelectElement;
    expect(select.options[0].textContent).toBe("Pick a format…");
    expect(select.value).toBe("");
  });

  it("Extract's line gives way before the button does", () => {
    const where = source.slice(source.indexOf("  .where {"), source.indexOf("}", source.indexOf("  .where {")));
    expect(where).toContain("min-width: 0");
    expect(where).toContain("text-overflow: ellipsis");
  });
});
