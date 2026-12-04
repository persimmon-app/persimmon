// SPDX-License-Identifier: GPL-3.0-or-later
// Settings › Engines (UI-20, UI-50): one card per engine.
import type { EnginesView } from "./types";

export interface EngineCard {
  name: string;
  /** BUNDLED: came with the app. FOUND: on this Mac. MISSING: needed and not there. */
  chip: "BUNDLED" | "FOUND" | "MISSING" | null;
  detail: string;
  /** What the engine is for. */
  scope: string;
  fix: string | null;
}

const builtIn = (name: string, has: boolean, scope: string): EngineCard =>
  ({ name, chip: has ? "BUNDLED" : null, detail: has ? "Built in" : "Not in this build", scope, fix: null });

export function engineCards(e: EnginesView): EngineCard[] {
  const ffmpeg: EngineCard = e.ffmpeg
    ? { name: "FFmpeg", chip: e.ffmpeg.path.includes(".app/Contents/") ? "BUNDLED" : "FOUND",
        detail: `${e.ffmpeg.version} · ${e.ffmpeg.path}`, scope: "Video and audio", fix: null }
    : { name: "FFmpeg", chip: "MISSING", detail: e.ffmpegError?.reason ?? "Not found", scope: "Video and audio", fix: e.ffmpegError?.fix ?? null };
  const vt: EngineCard = { name: "VideoToolbox", chip: null, scope: "Hardware encode", fix: null,
    detail: !e.ffmpeg ? "Needs FFmpeg" : "Not on this Mac — video uses the software encoders" };
  if (e.ffmpeg && e.hardware.length) {
    vt.chip = "FOUND";
    vt.detail = `${e.hardware.join(", ")} · used by presets with “Use hardware encoder” on`;
  }
  return [ffmpeg, builtIn("Images (libvips)", e.images, "Images"), builtIn("RAR (libarchive)", e.rar, "RAR archives"), vt];
}
