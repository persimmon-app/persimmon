// SPDX-License-Identifier: GPL-3.0-or-later
// What the drop panel says (spec D3, UI-15, DD-78, the Drop panel artboard):
// its title says what a drop does, its line which mode or preset it follows.
import { badge } from "./format";
import type { PresetView, QueueMode } from "./types";

const VERB: Record<QueueMode, string> = { convert: "Convert", compress: "Compress", extract: "Extract", combine: "Combine" };

/** The panel's second line. A plain Convert can't name its target before
 * the files arrive, and Combine's depends on them (ruling 4). A Photos drag
 * hovering says where it's from (the Drop panel artboard). */
export function panelLine(mode: QueueMode, preset: PresetView | null, photos = false): string {
  if (photos) return "From Photos";
  if (preset) return preset.target ? `${preset.name} → ${badge(preset.target)}` : preset.name;
  return VERB[mode];
}

/** The panel's title: how many a drop just added, else what a drop does. */
export function panelTitle(mode: QueueMode, preset: PresetView | null, hover: boolean, added: number): string {
  if (added > 0) return `${added} added`;
  if (hover) return `Drop to ${VERB[preset?.mode ?? mode].toLowerCase()}`;
  return "Drop here";
}
