// SPDX-License-Identifier: GPL-3.0-or-later
// What the queue's toolbar shows (spec D3, the Modes artboard): the control
// for the job of the rows it acts on, and a primary button that says what
// Start will do.
import { plural } from "./format";
import type { FormatId, Operation, Quality, QueueMode, RowId, RowView } from "./types";

export type Control =
  /** `held`: a row in scope waits for a format, so none counts as picked. */
  | { kind: "output" | "into"; current: FormatId | null; held: boolean }
  | { kind: "quality"; current: Quality | null }
  | { kind: "extract" }
  | { kind: "none" };

export interface Primary {
  label: string;
  enabled: boolean;
  title: string;
}

const MODE_JOB: Record<QueueMode, Operation> = { convert: "convert", compress: "compress", extract: "extract", combine: "merge" };
const VERB: Partial<Record<Operation, string>> = { convert: "Convert", compress: "Compress", extract: "Extract", merge: "Combine" };

/** The one value every row shares, or null. */
function shared<T>(values: T[]): T | null {
  const set = new Set(values);
  return set.size === 1 ? ([...set][0] ?? null) : null;
}

function controlOf(job: Operation, rows: RowView[]): Control {
  switch (job) {
    case "convert":
    case "merge": {
      // A held row shows a default it can't run as: asking again must be
      // possible, so nothing reads as already picked (UI-45).
      const held = rows.some((r) => r.held);
      return { kind: job === "convert" ? "output" : "into", current: held ? null : shared(rows.map((r) => r.to)), held };
    }
    case "compress": return { kind: "quality", current: shared(rows.map((r) => r.quality)) };
    case "extract": return { kind: "extract" };
    default: return { kind: "none" };
  }
}

/** The control for the rows in `scope`: their job's, none when they mix
 * jobs, or the mode's when the queue is empty. */
export function controlFor(rows: RowView[], scope: RowId[], mode: QueueMode): Control {
  const chosen = rows.filter((r) => scope.includes(r.id));
  if (!chosen.length) return controlOf(MODE_JOB[mode], []);
  const job = shared(chosen.map((r) => r.op));
  return job ? controlOf(job, chosen) : { kind: "none" };
}

/** A row Start would run now: queued, and not waiting for a format. */
const runnable = (r: RowView) => r.state === "queued" && !r.held;

/** The primary button: the job's verb and how many files Start runs. */
export function primary(rows: RowView[], mode: QueueMode): Primary {
  const run = rows.filter(runnable);
  const coming = rows.some((r) => r.state === "receiving");
  const title = coming ? "Start (⌘↩) — files still coming run as they arrive" : "Start (⌘↩)";
  if (!run.length) return { label: VERB[MODE_JOB[mode]] ?? "Start", enabled: coming, title };
  const job = shared(run.map((r) => r.op));
  const n = run.reduce((sum, r) => sum + (r.op === "merge" ? r.inputs.length : 1), 0);
  const noun = job === "extract" ? plural(n, "archive") : plural(n, "file");
  return { label: `${(job && VERB[job]) ?? "Start"} ${noun}`, enabled: true, title };
}
