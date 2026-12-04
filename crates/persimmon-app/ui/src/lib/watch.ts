// SPDX-License-Identifier: GPL-3.0-or-later
// What the Watch folders view says about each rule (spec D2, D9).
import { plural } from "./format";
import type { RuleView } from "./types";

function today(n: number, none = "No files today"): string {
  return n ? `${plural(n, "file")} today` : none;
}

/** The rule's line: what it's doing now, else today's count. */
export function statusLine(v: RuleView): string {
  const s = v.status;
  switch (s.state) {
    case "converting": return `Converting ${Math.min(s.done + 1, s.total)} of ${s.total}…`;
    case "missing": return "Folder not found — waiting for it";
    case "unreadable": return s.error.reason;
    case "paused": return "Paused";
    default: return today(v.today);
  }
}

export type ChipTone = "accent" | "neutral" | "attention" | "off";

/** The rule's status chip (the Interaction states artboard): the accent
 * only while it converts. */
export function chipFor(v: RuleView): { word: string; tone: ChipTone } {
  const s = v.status;
  switch (s.state) {
    case "converting": return { word: `CONVERTING ${Math.min(s.done + 1, s.total)} OF ${s.total}`, tone: "accent" };
    case "missing": return { word: "WAITING FOR FOLDER", tone: "attention" };
    case "unreadable":
      return { word: s.error.code === "UNSUPPORTED_INPUT" ? "CAN’T READ" : "NEEDS ATTENTION", tone: "attention" };
    case "paused": return { word: "PAUSED", tone: "off" };
    default: return { word: "WATCHING", tone: "neutral" };
  }
}

/** A collapsed card's one line: "*.jpg, *.png → WEBP · Web image · 24 files today". */
export function ruleSummary(v: RuleView, preset: string | null): string {
  const patterns = v.patterns.split(",").map((p) => p.trim()).filter(Boolean).join(", ");
  return [`${patterns} → ${v.target.toUpperCase()}`, preset, today(v.today)].filter(Boolean).join(" · ");
}

/** The last file the rule couldn't convert, if any (UI-39). */
export function failedLine(v: RuleView): string | null {
  const f = v.status.lastFailed;
  if (!f) return null;
  const at = new Date(f.at * 1000).toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" });
  return `Last failed at ${at}: ${f.name} — ${f.reason}`;
}

/** A rule that is on but can't watch its folder (UI-39). */
export function stopped(v: RuleView): boolean {
  return v.status.state === "missing" || v.status.state === "unreadable";
}

/** Rules that are on and working: the sidebar's badge (UI-39). */
export function workingRules(views: RuleView[]): number {
  return views.filter((v) => v.enabled && !stopped(v)).length;
}

/** "2 active · 1 needs attention · 24 files today", over every rule. */
export function summary(views: RuleView[]): string {
  if (!views.length) return "No rules yet";
  const attention = views.filter((v) => v.enabled && stopped(v)).length;
  const n = views.reduce((sum, v) => sum + v.today, 0);
  return [`${workingRules(views)} active`, attention ? `${attention} needs attention` : null, today(n, "no files today")]
    .filter(Boolean).join(" · ");
}

/** Local midnight of `now`, in Unix seconds: where "today" starts. */
export function midnight(now: Date): number {
  const d = new Date(now);
  d.setHours(0, 0, 0, 0);
  return Math.floor(d.getTime() / 1000);
}
