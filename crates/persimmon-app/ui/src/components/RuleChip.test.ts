// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/svelte";
import RuleChip from "./RuleChip.svelte";
import { view } from "../test/fixtures";

describe("RuleChip", () => {
  it("the accent only while converting", () => {
    const cases: [ReturnType<typeof view>, string, string][] = [
      [view(), "WATCHING", "neutral"],
      [view({}, { state: "converting", done: 2, total: 7 } as never), "CONVERTING 3 OF 7", "accent"],
      [view({}, { state: "missing" }), "WAITING FOR FOLDER", "attention"],
      [view({ enabled: false }, { state: "paused" }), "PAUSED", "off"],
    ];
    for (const [v, word, tone] of cases) {
      const { unmount } = render(RuleChip, { view: v });
      const chip = screen.getByText(word);
      expect(chip.classList.contains(tone)).toBe(true);
      expect(chip.classList.contains("accent")).toBe(tone === "accent");
      unmount();
    }
  });
});
