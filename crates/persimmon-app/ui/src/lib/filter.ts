// SPDX-License-Identifier: GPL-3.0-or-later
// The queue's filter (UI-21): past twenty rows a field narrows what's shown,
// and "every row" then means every row shown.
import type { RowView } from "./types";

/** The queue offers its filter once it holds more rows than this. */
export const FILTER_FROM = 20;

/** The rows whose name holds `text`, ignoring case; all of them for none. */
export function shown(rows: RowView[], text: string): RowView[] {
  const t = text.trim().toLowerCase();
  return t ? rows.filter((r) => r.name.toLowerCase().includes(t)) : rows;
}
