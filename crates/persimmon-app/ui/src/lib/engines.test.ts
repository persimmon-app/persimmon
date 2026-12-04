// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { engineCards } from "./engines";
import type { EnginesView } from "./types";

const BUNDLED = "/Applications/Persimmon.app/Contents/MacOS/ffmpeg";
const all = (over: Partial<EnginesView> = {}): EnginesView => ({
  ffmpeg: { path: BUNDLED, version: "8.1" }, ffmpegError: null, images: true, rar: true, hardware: ["H.264", "HEVC"], version: "0.5.0", ...over,
});

describe("engines", () => {
  it("each engine's card", () => {
    expect(engineCards(all())).toEqual([
      { name: "FFmpeg", chip: "BUNDLED", detail: `8.1 · ${BUNDLED}`, scope: "Video and audio", fix: null },
      { name: "Images (libvips)", chip: "BUNDLED", detail: "Built in", scope: "Images", fix: null },
      { name: "RAR (libarchive)", chip: "BUNDLED", detail: "Built in", scope: "RAR archives", fix: null },
      { name: "VideoToolbox", chip: "FOUND", detail: "H.264, HEVC · used by presets with “Use hardware encoder” on", scope: "Hardware encode", fix: null },
    ]);
  });

  it("FFmpeg found outside the app, and no hardware encoder", () => {
    const [ffmpeg, images, rar, vt] = engineCards(all({ ffmpeg: { path: "/opt/homebrew/bin/ffmpeg", version: "8.1" }, images: false, rar: false, hardware: [] }));
    expect(ffmpeg).toMatchObject({ chip: "FOUND", detail: "8.1 · /opt/homebrew/bin/ffmpeg" });
    expect(images).toMatchObject({ chip: null, detail: "Not in this build" });
    expect(rar).toMatchObject({ chip: null, detail: "Not in this build" });
    expect(vt).toMatchObject({ chip: null, detail: "Not on this Mac — video uses the software encoders" });
  });

  it("FFmpeg missing", () => {
    const [ffmpeg, , , vt] = engineCards(all({ ffmpeg: null, hardware: [],
      ffmpegError: { code: "BACKEND_MISSING", file: null, reason: "Persimmon’s FFmpeg is missing", fix: "Reinstall Persimmon." } }));
    expect(ffmpeg).toEqual({ name: "FFmpeg", chip: "MISSING", detail: "Persimmon’s FFmpeg is missing", scope: "Video and audio", fix: "Reinstall Persimmon." });
    expect(vt).toMatchObject({ chip: null, detail: "Needs FFmpeg" });
  });
});
