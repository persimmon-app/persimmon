// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, within } from "@testing-library/svelte";
import EnginesPane from "./EnginesPane.svelte";
import PrivacyPane from "./PrivacyPane.svelte";
import AboutPane from "./AboutPane.svelte";
import StatusBar from "./StatusBar.svelte";
import GeneralPane from "./GeneralPane.svelte";
import OutputPane from "./OutputPane.svelte";
import type { SettingsView } from "../lib/types";

describe("the Settings panes", () => {
  it("Engines draws a card per engine, and Persimmon's version below them", () => {
    render(EnginesPane, { engines: { ffmpeg: { path: "/opt/homebrew/bin/ffmpeg", version: "8.1" }, ffmpegError: null, images: true, rar: true, version: "0.3.0", hardware: ["H.264", "HEVC"] } });
    const ffmpeg = screen.getByRole("listitem", { name: "FFmpeg" });
    expect(within(ffmpeg).getByText("FOUND")).toBeTruthy();
    expect(within(ffmpeg).getByText("8.1 · /opt/homebrew/bin/ffmpeg")).toBeTruthy();
    expect(within(ffmpeg).getByText("Video and audio")).toBeTruthy();
    expect(screen.getAllByRole("listitem")).toHaveLength(4);
    expect(screen.getByText("Persimmon 0.3.0")).toBeTruthy();
  });

  it("a missing FFmpeg's card says so, with its fix", () => {
    render(EnginesPane, { engines: { ffmpeg: null, images: true, rar: false, version: "0.1.0", hardware: [],
      ffmpegError: { code: "BACKEND_MISSING", file: null, reason: "ffmpeg isn't installed", fix: "Persimmon's FFmpeg is missing or damaged. Reinstall Persimmon." } } });
    const ffmpeg = screen.getByRole("listitem", { name: "FFmpeg" });
    expect(ffmpeg.classList.contains("missing")).toBe(true);
    expect(within(ffmpeg).getByText("MISSING")).toBeTruthy();
    expect(within(ffmpeg).getByText(/Reinstall Persimmon/)).toBeTruthy();
    expect(within(screen.getByRole("listitem", { name: "VideoToolbox" })).getByText("Needs FFmpeg")).toBeTruthy();
    expect(screen.getByText("Not in this build")).toBeTruthy();
  });

  it("Privacy says there is no network code", () => {
    render(PrivacyPane);
    expect(screen.getByText(/Persimmon has no network code/)).toBeTruthy();
    expect(screen.getByText("Updates come from the Releases page.")).toBeTruthy();
  });

  it("About explains when the licence list isn't here yet", async () => {
    const onLicences = vi.fn().mockResolvedValue(false);
    render(AboutPane, { version: "0.1.0", onLicences, onSources: () => {} });
    expect(screen.getByText("GPL-3.0-or-later")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Licences…" }));
    expect(await screen.findByText("The full licence list comes with the released app.")).toBeTruthy();
  });

  it("About links to the sources", async () => {
    const onSources = vi.fn();
    render(AboutPane, { version: "0.2.0", onLicences: vi.fn().mockResolvedValue(true), onSources });
    expect(screen.getByText("The sources of FFmpeg, libvips and the libraries they use, with FFmpeg's configure line, are attached to this version's release.")).toBeTruthy();
    expect(screen.queryByText("FFmpeg's source arrives with the packaged app.")).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Source code…" }));
    expect(onSources).toHaveBeenCalledOnce();
  });

  it("the status bar offers to undo the last batch only while it can", async () => {
    const onUndoLast = vi.fn();
    const { rerender } = render(StatusBar, { rows: [], message: null, output: "beside original", onOutput: () => {}, onDismiss: () => {}, undoable: false, onUndoLast });
    expect(screen.queryByRole("button", { name: /Undo last batch/ })).toBeNull();
    await rerender({ rows: [], message: null, output: "beside original", onOutput: () => {}, onDismiss: () => {}, undoable: true, onUndoLast });
    await fireEvent.click(screen.getByRole("button", { name: /Undo last batch/ }));
    expect(onUndoLast).toHaveBeenCalled();
  });

  it("General starts Persimmon at login", async () => {
    const onStartAtLogin = vi.fn();
    const settings: SettingsView = { output: { mode: "beside" }, fallback: "", mode: "convert", dropWindow: false, preset: null, outputLabel: "", fallbackLabel: "", startAtLogin: false, wheel: false, wheelRecent: [], firstRunSeen: false, wheelTipSeen: false, newInstall: false };
    render(GeneralPane, { settings, onDropWindow: vi.fn(), onStartAtLogin, loginError: "Persimmon couldn't be added to Login Items" });
    await fireEvent.click(screen.getByLabelText("Start at login"));
    expect(onStartAtLogin).toHaveBeenCalledWith(true);
    expect(screen.getByText("Persimmon couldn't be added to Login Items")).toBeTruthy();
  });

  it("each option says what it does", () => {
    const settings: SettingsView = { output: { mode: "beside" }, fallback: "", mode: "convert", dropWindow: false, preset: null, outputLabel: "", fallbackLabel: "~/Downloads/Persimmon", startAtLogin: false, wheel: false, wheelRecent: [], firstRunSeen: false, wheelTipSeen: false, newInstall: false };
    const described = (el: HTMLElement) => (el.getAttribute("aria-describedby") ?? "").split(" ").map((id) => document.getElementById(id)?.textContent ?? "").join(" ");
    const general = render(GeneralPane, { settings, onDropWindow: vi.fn() });
    expect(described(screen.getByRole("checkbox", { name: "Open the drop window at launch" }))).toBe("A small window that stays on top, for dropping files without opening this one.");
    expect(described(screen.getByRole("checkbox", { name: "Start at login" }))).toBe("Persimmon opens hidden when you log in, so watch rules keep working.");
    general.unmount();
    render(OutputPane, { settings, onBeside: vi.fn(), onChooseFolder: vi.fn(), onChooseFallback: vi.fn() });
    expect(described(screen.getByRole("radio", { name: "Beside the original" }))).toBe("Each file is saved next to the one it came from.");
    expect(described(screen.getByRole("radio", { name: /In a folder/ }))).toBe("Everything goes to one folder you choose.");
    expect(screen.getByText(/can't be saved beside the original/)).toBeTruthy();
  });
});
