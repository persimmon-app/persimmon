// SPDX-License-Identifier: GPL-3.0-or-later
// Keeping the window's rows: every view carries a revision, and an older
// view never replaces a newer one (events and command replies can arrive
// out of order).
import type { RowId, RowView } from "./types";

export function upsert(rows: RowView[], row: RowView): RowView[] {
  const i = rows.findIndex((r) => r.id === row.id);
  if (i === -1) return [...rows, row];
  if (rows[i].rev > row.rev) return rows;
  const next = rows.slice();
  next[i] = row;
  return next;
}

export function without(rows: RowView[], ids: RowId[]): RowView[] {
  return rows.filter((r) => !ids.includes(r.id));
}

/** The row ⌘. cancels: the active row if it's running or still coming,
 * else the first running row, else the first one still coming (UI-33). */
export function rowToCancel(rows: RowView[], activeId: RowId | null): RowView | undefined {
  const live = (r: RowView) => r.state === "running" || r.state === "receiving";
  return rows.find((r) => r.id === activeId && live(r))
    ?? rows.find((r) => r.state === "running")
    ?? rows.find((r) => r.state === "receiving");
}
