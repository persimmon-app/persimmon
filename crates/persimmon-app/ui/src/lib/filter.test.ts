// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { shown } from "./filter";
import type { RowView } from "./types";

const r = (id: number, name: string) => ({ id, name }) as RowView;

describe("filter", () => {
  it("matches the name, ignoring case", () => {
    const rows = [r(1, "Hero.PNG"), r(2, "memo.wav"), r(3, "cover.png")];
    expect(shown(rows, "png").map((x) => x.id)).toEqual([1, 3]);
    expect(shown(rows, "").map((x) => x.id)).toEqual([1, 2, 3]);
    expect(shown(rows, "  ").map((x) => x.id)).toEqual([1, 2, 3]);
  });
});
