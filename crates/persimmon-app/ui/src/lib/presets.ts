// SPDX-License-Identifier: GPL-3.0-or-later
// What the preset editor shows beside its fields (UI-19).
import type { FormatId, QueueMode } from "./types";

const VIDEO: string[] = ["mp4", "webm", "mov"];
const AUDIO: string[] = ["mp3", "m4a", "wav", "flac", "opus"];
/** A format id whose files the engine names differently (format.rs `extensions[0]`). */
const EXT: Record<string, string> = { jpeg: "jpg" };

/** One file through the preset: "photo.png → photo.webp". */
export function exampleLine(mode: QueueMode, target: FormatId | null): string {
  switch (mode) {
    case "compress": return "photo.jpg → photo (compressed).jpg";
    case "extract": return "photos.zip → photos/";
    case "combine": return `a.pdf, b.jpg → merged.${target ?? "pdf"}`;
    default:
      if (!target) return "";
      if (target === "pdf") return "scan.jpg → scan.pdf";
      if (VIDEO.includes(target)) return `clip.mov → clip.${target}`;
      if (AUDIO.includes(target)) return `talk.wav → talk.${target}`;
      return `photo.png → photo.${EXT[target] ?? target}`;
  }
}
