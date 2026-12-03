// SPDX-License-Identifier: GPL-3.0-or-later
// The menu bar's side in the window (UI-07): the items the window carries
// out (src/menu.rs routes them here), and the state it keeps the menu in.

/** Every menu item the window handles, besides the presets (`preset:{id}`). */
export const WINDOW_ITEMS = [
  "add-files", "new-rule", "mode-convert", "mode-compress", "mode-extract", "mode-combine",
  "start", "cancel", "cancel-all", "retry", "reveal", "clear-finished", "scan-now", "pause-rule",
  "view-queue", "view-history", "view-watch",
] as const;

export type WindowItem = (typeof WINDOW_ITEMS)[number];
