// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { exampleLine } from "./presets";

describe("presets", () => {
  it("the example line follows the mode and target", () => {
    expect(exampleLine("convert", "webp")).toBe("photo.png → photo.webp");
    expect(exampleLine("convert", "jpeg")).toBe("photo.png → photo.jpg");
    expect(exampleLine("convert", "mp4")).toBe("clip.mov → clip.mp4");
    expect(exampleLine("convert", "mov")).toBe("clip.mov → clip.mov");
    expect(exampleLine("convert", "mp3")).toBe("talk.wav → talk.mp3");
    expect(exampleLine("convert", "pdf")).toBe("scan.jpg → scan.pdf");
    expect(exampleLine("compress", null)).toBe("photo.jpg → photo (compressed).jpg");
    expect(exampleLine("extract", null)).toBe("photos.zip → photos/");
    expect(exampleLine("combine", "zip")).toBe("a.pdf, b.jpg → merged.zip");
  });
});
