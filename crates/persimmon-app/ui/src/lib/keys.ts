// SPDX-License-Identifier: GPL-3.0-or-later
// Whether the queue's shortcuts should act on a key press.

/** The app's own chords, which work even from a text field: ⌘O, ⌘↩, ⌘.,
 * ⌥⌘., ⇧⌘K, ⌘R, ⇧⌘R, ⌃⌘1–4 and ⌘1–9. */
function appChord(e: KeyboardEvent): boolean {
  return e.ctrlKey || /^[1-9]$/.test(e.key) || ["o", "Enter", ".", "r", "R"].includes(e.key)
    || e.code === "Period" || e.code === "KeyK";
}

/** Not while the quit dialog is open; plain keys (⌫, arrows) belong to a
 * focused form control such as the Output menu, and a text field (the
 * queue's filter) keeps its own ⌘A, ⌘⌫, ⌘ arrows and editing keys. */
export function queueOwnsKey(e: KeyboardEvent, dialogOpen: boolean): boolean {
  if (dialogOpen) return false;
  const t = e.target as HTMLInputElement | null;
  const text = !!t && (t.tagName === "TEXTAREA" || (t.tagName === "INPUT" && ["text", "search"].includes(t.type)));
  if (text) return e.metaKey && appChord(e);
  const inControl = !!t && ["INPUT", "SELECT", "TEXTAREA", "BUTTON"].includes(t.tagName);
  return !inControl || e.metaKey;
}
