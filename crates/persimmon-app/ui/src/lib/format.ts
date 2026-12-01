// SPDX-License-Identifier: GPL-3.0-or-later
import type { FormatId, QueueMode, RowView, Shown } from "./types";

/** Sizes in decimal units, as Finder shows them (DD-33). */
export function size(bytes: number): string {
  if (bytes < 1000) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let v = bytes;
  let i = -1;
  while (v >= 1000 && i < units.length - 1) {
    v /= 1000;
    i++;
  }
  return `${v < 10 ? v.toFixed(1) : Math.round(v)} ${units[i]}`;
}

/** A format's badge: "JPEG", "TAR.GZ". */
export function badge(id: FormatId | null): string {
  return id ? id.toUpperCase() : "—";
}

/** The target badge: the format, EXTRACT for archives, or for Compress
 * the format it keeps. */
export function target(row: RowView): string {
  if (row.op === "extract") return "EXTRACT";
  if (row.op === "compress") return badge(row.to ?? row.from);
  return badge(row.to);
}

/** The status bar's note when added files were already in the queue. */
export function alreadyMessage(n: number): string {
  return `${plural(n, "file")} ${n === 1 ? "is" : "are"} already in the queue`;
}

const DONE: Record<QueueMode, string> = { convert: "converted", compress: "compressed", extract: "extracted", combine: "combined" };

/** The note when the mode changes with rows still to run (spec D3). */
export function modeChangeMessage(mode: QueueMode, n: number): string {
  const here = n === 1 ? "The file already here keeps its job." : `The ${n} files already here keep their job.`;
  return `New files will be ${DONE[mode]}. ${here}`;
}

/** The confirmation after a preset fits every row it was applied to. */
export function appliedMessage(name: string, n: number): string {
  return `${name} applied to ${plural(n, "file")}`;
}

/** The note when a picked format skips rows that can't become it. */
export function cantBecomeMessage(n: number, to: FormatId): string {
  return `${plural(n, "file")} can’t become ${badge(to)} — ${n === 1 ? "it keeps its format" : "they keep their format"}`;
}

/** Why files inside a dropped folder were left out. */
export type SkipWhy = { kind: "convert" } | { kind: "become"; name: string } | { kind: "compress" };

/** What a dropped folder left out: the count, and why. */
export interface SkipNote {
  count: number;
  why: SkipWhy;
}

/** The status bar's note when a dropped folder held files it left out. */
export function skippedMessage(note: SkipNote): string {
  const why =
    note.why.kind === "become" ? `become ${note.why.name}` : note.why.kind === "compress" ? "be compressed" : "be converted";
  return `${plural(note.count, "file")} skipped: can't ${why}`;
}

/** What the status bar says after an add. */
export interface AddNote {
  already: number;
  skipped: SkipNote | null;
}

/** An add's notes in one message: already queued, then skipped. */
export function noteMessage(note: AddNote): string {
  const parts: string[] = [];
  if (note.already > 0) parts.push(alreadyMessage(note.already));
  if (note.skipped) parts.push(skippedMessage(note.skipped));
  return parts.join(" · ");
}

/** Names that keep their capital mid-sentence. */
const PROPER = ["Photos", "Persimmon", "Finder", "Settings", "System", "Terminal"];

/** A failure's reason and fix on one quiet line (UI-12): "The disk is full —
 * free some space, then drag it in again." */
export function whyLine(e: Shown): string {
  if (!e.fix) return e.reason;
  const first = e.fix.split(/\s/)[0].replace(/'s$/, "");
  const keep = PROPER.includes(first) || /[A-Z]/.test(first.slice(1));
  return `${e.reason} — ${keep ? e.fix : e.fix[0].toLowerCase() + e.fix.slice(1)}`;
}

export function plural(n: number, one: string, many = `${one}s`): string {
  return `${n} ${n === 1 ? one : many}`;
}
