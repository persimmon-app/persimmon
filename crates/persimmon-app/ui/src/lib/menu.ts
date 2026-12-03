// SPDX-License-Identifier: GPL-3.0-or-later
// The menu bar's side in the window (UI-07): the items the window carries
// out (src/menu.rs routes them here), and the state it keeps the menu in.
import { primary } from "./toolbar";
import type { MenuState, QueueMode, RowId, RowView } from "./types";

/** Every menu item the window handles, besides the presets (`preset:{id}`). */
export const WINDOW_ITEMS = [
  "add-files", "new-rule", "mode-convert", "mode-compress", "mode-extract", "mode-combine",
  "start", "cancel", "cancel-all", "retry", "reveal", "clear-finished", "scan-now", "pause-rule",
  "view-queue", "view-history", "view-watch",
] as const;

export type WindowItem = (typeof WINDOW_ITEMS)[number];

/** Done, already small and cancelled: what Clear Finished takes (week 2). */
const FINISHED: RowView["state"][] = ["done", "notSmaller", "cancelled"];

/** The menu's enabled items and checks, from what the window holds (the
 * Menus artboard; ruling 1: Start and Clear Finished as week 2 has them). */
export function menuState(w: {
  rows: RowView[]; selected: RowId[]; anchor: RowId | null; view: MenuState["view"]; mode: QueueMode;
  preset: string | null; undoable: boolean; rule: { paused: boolean } | null;
}): MenuState {
  const chosen = w.rows.filter((r) => w.selected.includes(r.id));
  const live = w.rows.some((r) => r.state === "running" || r.state === "receiving");
  return {
    start: primary(w.rows, w.mode).enabled,
    cancel: live,
    cancelAll: live,
    retry: chosen.some((r) => (r.state === "failed" || r.state === "cancelled") && r.inputs.length > 0),
    reveal: chosen.some((r) => r.state === "done"),
    clearFinished: w.rows.some((r) => FINISHED.includes(r.state)),
    undoLast: w.undoable,
    rule: w.rule,
    view: w.view,
    mode: w.mode,
    preset: w.preset,
  };
}
