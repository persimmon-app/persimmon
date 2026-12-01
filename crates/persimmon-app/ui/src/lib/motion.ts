// SPDX-License-Identifier: GPL-3.0-or-later
// A duration token in milliseconds, for transitions that run in script
// (Svelte's): tokens.css stays the only source, and Reduce Motion's 0ms
// reaches them too.

export function ms(token: string, root: Element = document.documentElement): number {
  const v = getComputedStyle(root).getPropertyValue(token).trim();
  const n = parseFloat(v);
  if (!Number.isFinite(n)) return 0;
  return v.endsWith("ms") ? n : v.endsWith("s") ? n * 1000 : n;
}
