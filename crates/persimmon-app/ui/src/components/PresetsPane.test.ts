// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { tick } from "svelte";
import PresetsPane from "./PresetsPane.svelte";

// jsdom has no modal dialogs.
HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) { this.open = true; };
HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) { this.open = false; };
import { presets } from "../test/fixtures";

describe("PresetsPane", () => {
  it("previews the command as fields change, and saves a built-in as a copy", async () => {
    const onSave = vi.fn().mockResolvedValue(null);
    render(PresetsPane, { presets, onSave, onDelete: vi.fn() });
    await fireEvent.click(screen.getByRole("button", { name: "Web image" }));
    expect(screen.getByText("prsm convert <files> --to webp --quality medium --max-size 2048 --strip-metadata")).toBeTruthy();
    await fireEvent.input(screen.getByLabelText("Max size (px)"), { target: { value: "1024" } });
    await tick();
    expect(screen.getByText("prsm convert <files> --to webp --quality medium --max-size 1024 --strip-metadata")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Save as copy" }));
    expect(onSave.mock.calls[0][0].options.maxSize).toBe(1024);
  });

  it("Save as copy selects the copy", async () => {
    const copy = { ...presets[0], id: "web-image-copy", name: "Web image copy", builtin: false, shortcut: null };
    let rerender: (p: object) => Promise<void> = async () => {};
    const onSave = vi.fn(async () => { await rerender({ presets: [...presets, copy] }); return null; });
    ({ rerender } = render(PresetsPane, { presets, onSave, onDelete: vi.fn() }));
    await fireEvent.click(screen.getByRole("button", { name: "Web image" }));
    await fireEvent.click(screen.getByRole("button", { name: "Save as copy" }));
    await waitFor(() => expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Web image copy"));
  });

  it("an old Combine preset with options can be saved again", async () => {
    const old = { ...presets[0], id: "bundle", name: "Bundle", builtin: false, mode: "combine" as const, target: "zip" as const,
      options: { ...presets[0].options, quality: "high" as const, stripMetadata: true }, shortcut: null };
    const onSave = vi.fn().mockResolvedValue(null);
    render(PresetsPane, { presets: [...presets, old], onSave, onDelete: vi.fn() });
    await fireEvent.click(screen.getByRole("button", { name: "Bundle" }));
    await fireEvent.click(screen.getByRole("button", { name: "Save" }));
    const saved = onSave.mock.calls[0][0];
    expect([saved.options.quality, saved.options.stripMetadata, saved.options.maxSize]).toEqual([null, false, null]);
  });

  it("shows why a preset can't be saved", async () => {
    const onSave = vi.fn().mockResolvedValue("A size limit is for images and video");
    render(PresetsPane, { presets, onSave, onDelete: vi.fn() });
    await fireEvent.click(screen.getByRole("button", { name: "Thumbs" }));
    await fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await tick();
    expect(await screen.findByText("A size limit is for images and video")).toBeTruthy();
  });

  const HARDWARE = "Use hardware encoder when available — faster, slightly larger files";

  it("offers hardware encoding for Convert and Compress video presets, and saves it", async () => {
    const onSave = vi.fn().mockResolvedValue(null);
    render(PresetsPane, { presets, onSave, onDelete: vi.fn() });
    await fireEvent.click(screen.getByRole("button", { name: "New preset" }));
    expect(screen.queryByLabelText(HARDWARE)).toBeNull();
    const [mode, target] = screen.getAllByRole("combobox");
    await fireEvent.change(target, { target: { value: "mp4" } });
    await fireEvent.click(screen.getByLabelText(HARDWARE));
    expect(screen.getByText("prsm convert <files> --to mp4 --hardware")).toBeTruthy();
    await fireEvent.change(target, { target: { value: "webm" } });
    expect(screen.queryByLabelText(HARDWARE)).toBeNull();
    await fireEvent.change(mode, { target: { value: "compress" } });
    expect((screen.getByLabelText(HARDWARE) as HTMLInputElement).checked).toBe(true);
    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Fast" } });
    await fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(onSave.mock.calls[0][0].options.hardware).toBe(true);
  });

  it("a preset whose target can't use it saves without hardware encoding", async () => {
    const onSave = vi.fn().mockResolvedValue(null);
    render(PresetsPane, { presets, onSave, onDelete: vi.fn() });
    await fireEvent.click(screen.getByRole("button", { name: "New preset" }));
    const [, target] = screen.getAllByRole("combobox");
    await fireEvent.change(target, { target: { value: "mov" } });
    await fireEvent.click(screen.getByLabelText(HARDWARE));
    await fireEvent.change(target, { target: { value: "png" } });
    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Stills" } });
    await fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(onSave.mock.calls[0][0].options.hardware).toBe(false);
    expect(screen.queryByText(/--hardware/)).toBeNull();
  });

  it("deletes only your own presets", async () => {
    const onDelete = vi.fn().mockResolvedValue(null);
    render(PresetsPane, { presets, onSave: vi.fn(), onDelete });
    await fireEvent.click(screen.getByRole("button", { name: "Web image" }));
    expect(screen.queryByRole("button", { name: "Delete…" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Thumbs" }));
    await fireEvent.click(screen.getByRole("button", { name: "Delete…" }));
    await fireEvent.click(screen.getByRole("button", { name: "Delete" }));
    expect(onDelete).toHaveBeenCalledWith("thumbs");
  });

  it("saving an edited preset clears EDITED", async () => {
    let rerender: (p: object) => Promise<void> = async () => {};
    const onSave = vi.fn(async (p: { id?: string | null; name: string }) => {
      await rerender({ presets: presets.map((q) => (q.id === p.id ? { ...q, name: p.name } : q)) });
      return null;
    });
    ({ rerender } = render(PresetsPane, { presets, onSave, onDelete: vi.fn() }));
    await fireEvent.click(screen.getByRole("button", { name: "Thumbs" }));
    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Tiny" } });
    expect(screen.getByText("EDITED")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.queryByText("EDITED")).toBeNull());
    expect((screen.getByRole("button", { name: "Revert" }) as HTMLButtonElement).disabled).toBe(true);
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Tiny");
  });

  it("an edited preset says so and can be reverted", async () => {
    const onDirty = vi.fn();
    render(PresetsPane, { presets, onSave: vi.fn(), onDelete: vi.fn(), onDirty });
    await fireEvent.click(screen.getByRole("button", { name: "Thumbs" }));
    const revert = screen.getByRole("button", { name: "Revert" }) as HTMLButtonElement;
    expect(revert.disabled).toBe(true);
    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Tiny" } });
    expect(screen.getByText("EDITED")).toBeTruthy();
    expect(onDirty).toHaveBeenLastCalledWith(true);
    await fireEvent.click(revert);
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Thumbs");
    expect(screen.queryByText("EDITED")).toBeNull();
    expect(onDirty).toHaveBeenLastCalledWith(false);
  });

  it("leaving an edited preset asks first", async () => {
    render(PresetsPane, { presets, onSave: vi.fn(), onDelete: vi.fn() });
    await fireEvent.click(screen.getByRole("button", { name: "Thumbs" }));
    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Tiny" } });
    await fireEvent.click(screen.getByRole("button", { name: "Web image" }));
    const ask = screen.getByRole("dialog", { name: "Discard changes to Thumbs?" });
    expect(screen.getByRole("button", { name: "Discard" }).classList.contains("destructive")).toBe(true);
    await fireEvent.click(screen.getByRole("button", { name: "Keep editing" }));
    expect((ask as HTMLDialogElement).open).toBe(false);
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Tiny");
    await fireEvent.click(screen.getByRole("button", { name: "New preset" }));
    expect(screen.getByRole("dialog", { name: "Discard changes to Thumbs?" })).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Discard" }));
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("");
  });

  it("deleting asks", async () => {
    const onDelete = vi.fn().mockResolvedValue(null);
    render(PresetsPane, { presets, onSave: vi.fn(), onDelete });
    await fireEvent.click(screen.getByRole("button", { name: "Thumbs" }));
    await fireEvent.click(screen.getByRole("button", { name: "Delete…" }));
    expect(onDelete).not.toHaveBeenCalled();
    expect(screen.getByRole("dialog", { name: "Delete Thumbs?" })).toBeTruthy();
    expect(screen.getByText("Rows and rules using it keep their settings.")).toBeTruthy();
    const action = screen.getByRole("button", { name: "Delete" });
    expect(action.classList.contains("destructive")).toBe(true);
    await fireEvent.click(action);
    expect(onDelete).toHaveBeenCalledWith("thumbs");
  });

  it("the shortcut is shown, not edited", async () => {
    render(PresetsPane, { presets, onSave: vi.fn(), onDelete: vi.fn() });
    await fireEvent.click(screen.getByRole("button", { name: "Email video" }));
    const shortcut = screen.getByLabelText("Shortcut");
    expect(shortcut.tagName).toBe("OUTPUT");
    expect(shortcut.textContent).toBe("⌘2");
    expect(screen.getByText("Follows the order in the sidebar")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "New preset" }));
    expect(screen.getByLabelText("Shortcut").textContent).toBe("None");
    expect(screen.getByText("photo.png → photo.jpg")).toBeTruthy();
  });

  it("the hardware checkbox has its scope", async () => {
    const { unmount } = render(PresetsPane, { presets, hardware: ["h264_videotoolbox"], onSave: vi.fn(), onDelete: vi.fn() });
    await fireEvent.click(screen.getByRole("button", { name: "Email video" }));
    const video = screen.getByRole("group", { name: "VIDEO" });
    expect(within(video).getByLabelText(HARDWARE)).toBeTruthy();
    expect(screen.queryByText("Applies to video only.")).toBeNull();
    expect(screen.queryByText(/has no hardware encoder/)).toBeNull();
    const [mode] = screen.getAllByRole("combobox");
    await fireEvent.change(mode, { target: { value: "compress" } });
    expect(screen.getByText("Applies to video only.")).toBeTruthy();
    unmount();
    render(PresetsPane, { presets, hardware: [], onSave: vi.fn(), onDelete: vi.fn() });
    await fireEvent.click(screen.getByRole("button", { name: "Email video" }));
    expect(screen.getByText("This Mac’s FFmpeg has no hardware encoder, so video uses software.")).toBeTruthy();
  });
});
