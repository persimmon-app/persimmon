<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The format wheel (spec D4): six formats round a hub, at the pointer. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { HUB, SIZE, badgeAt, hit, sector } from "./lib/wheel";
  import type { FormatId, HubText, OfferState, WheelConfirm } from "./lib/types";

  type DragEvent = { payload: { type: string; paths?: string[]; position?: { x: number; y: number } } };
  type Hover = number | "hub" | null;
  let { formats, labels, hub, queue, click: clickMode = false, state: offer = "ready", armed = true, listenArmed = () => Promise.resolve(() => {}), listenDrag, listenHover = () => Promise.resolve(() => {}), listenConfirm = () => Promise.resolve(() => {}), onPick, onDrop }: {
    formats: FormatId[];
    labels: string[];
    hub: HubText;
    /** What a drop on the hub adds to: the queue's mode or preset, in capitals. */
    queue: string;
    /** Shown by Convert with Persimmon: it waits for a click or a key. */
    click?: boolean;
    /** Ready, reading (the recent formats, dashed), or dimmed (UI-35). */
    state?: OfferState;
    /** False when an edge moved the wheel off the pointer: it lights
     * nothing until the pointer moves (UI-42). */
    armed?: boolean;
    /** The pointer moved: the wheel lights what's under it from now on. */
    listenArmed?: (h: () => void) => Promise<() => void>;
    /** What's under a drag's pointer, as the app follows it. */
    listenHover?: (h: (hover: Hover) => void) => Promise<() => void>;
    listenDrag: (h: (e: DragEvent) => void) => Promise<() => void>;
    /** The choice the app took, shown until the wheel goes or shows again. */
    listenConfirm?: (h: (c: WheelConfirm) => void) => Promise<() => void>;
    /** A click: a segment's index, null for the hub, -1 to cancel. */
    onPick: (index: number | null) => void;
    /** A drop, with its point in the window's points. */
    onDrop: (paths: string[], x: number, y: number) => void;
  } = $props();

  let hovered: Hover = $state(null);
  // Armed as the app sent it, until it says the pointer moved.
  let live = $state(true);
  $effect(() => {
    void formats;
    void hub;
    live = armed;
  });
  let confirmed = $state<WheelConfirm | null>(null);
  // A new showing (new formats or hub) clears the last confirmation and
  // what was hovered: its index may not be one of the new formats.
  $effect(() => {
    void formats;
    void hub;
    confirmed = null;
    hovered = null;
  });
  // Click mode (UI-36): the formats are radios with a roving focus, the
  // hub a button; drag mode takes no keys but Esc.
  let focus = $state(0);
  let radios: SVGGElement[] = $state([]);
  let hubEl: SVGCircleElement | undefined = $state();
  // A new showing that waits for a click puts the focus on its first format.
  $effect(() => {
    void formats;
    void hub;
    if (!clickMode) return;
    focus = 0;
    tick().then(() => (formats.length ? radios[0] : hubEl)?.focus());
  });
  function key(e: KeyboardEvent) {
    if (e.key === "Escape") { onPick(-1); return; }
    if (!clickMode) return;
    const n = formats.length;
    const by = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    if (by && n) {
      e.preventDefault();
      focus = (focus + by + n) % n;
      radios[focus]?.focus();
    } else if (/^[1-6]$/.test(e.key)) {
      const i = Number(e.key) - 1;
      if (i < n) { e.preventDefault(); onPick(i); }
    } else if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      onPick(document.activeElement === hubEl || !n ? null : focus);
    }
  }
  const lit = (h: Hover): Hover =>
    !live ? null
    : h === "hub" ? "hub" : typeof h === "number" && h < formats.length && offer !== "dimmed" ? h : null;
  function point(x: number, y: number) {
    const h = hit(x, y, formats.length);
    hovered = lit(h === "outside" || h === "ring" ? null : h);
  }
  function click(e: MouseEvent) {
    const h = hit(e.clientX, e.clientY, formats.length);
    // The ring of a wheel with no formats adds to the queue, as the hub does.
    onPick(h === "hub" || h === "ring" ? null : h === "outside" ? -1 : h);
  }

  /** The hub's two lines: a hovered segment's badge over its label, a
   * hovered hub's "ADD TO" over the queue, else what the app sent. */
  const lines = $derived(
    confirmed ? confirmed.hub
    : typeof hovered === "number" && hovered < formats.length ? { top: formats[hovered].toUpperCase(), bottom: labels[hovered] ?? "" }
    : hovered === "hub" ? { top: "ADD TO", bottom: `QUEUE · ${queue}` }
    : hub,
  );
  const C = SIZE / 2;
  const topY = $derived(lines.bottom ? C - 7 : C);
  const bottomY = $derived(lines.top ? C + 11 : C);

  onMount(() => {
    const off = listenDrag((e) => {
      // On macOS the webview gives a drag's place in points from the top
      // left, though Tauri labels it physical: used as it comes.
      const { type, paths, position: p } = e.payload;
      if ((type === "enter" || type === "over") && p) point(p.x, p.y);
      else if (type === "leave") hovered = null;
      else if (type === "drop") {
        hovered = null;
        if (paths?.length && p) onDrop(paths, p.x, p.y);
      }
    });
    const offHover = listenHover((h) => { hovered = lit(h); });
    const offConfirm = listenConfirm((c) => { confirmed = c; hovered = null; });
    const offArmed = listenArmed(() => { live = true; });
    return () => { for (const o of [off, offHover, offConfirm, offArmed]) o.then((f) => f()); };
  });
</script>

<!-- Losing the keyboard (a click in another app) cancels a wheel that
     waits for a click; a drag's wheel never has the keyboard. -->
<svelte:window onmousemove={(e) => point(e.clientX, e.clientY)} onclick={click}
  onkeydown={key} onblur={() => onPick(-1)} />

<!-- Hidden, the wheel is cleared: it never shows the last formats as it comes back. -->
<div class="wheel" class:unarmed={!live} class:cleared={!formats.length && !hub.top && !hub.bottom}>
  <svg width={SIZE} height={SIZE} viewBox="0 0 {SIZE} {SIZE}" role={clickMode ? "radiogroup" : "img"}
    aria-label={clickMode ? undefined : `${hub.top} ${hub.bottom}`.trim()} aria-labelledby={clickMode ? "hub-top hub-bottom" : undefined}>
    {#if !formats.length && offer !== "ready"}
      <path class="ring" class:dimmed={offer === "dimmed"} d={sector(0, 1)} fill-rule="evenodd" />
    {/if}
    {#each formats as f, i (f)}
      <!-- The role is radio whenever there's a tabindex (click mode). -->
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <g bind:this={radios[i]} role={clickMode ? "radio" : undefined} aria-label={clickMode ? `${f.toUpperCase()}, ${labels[i] ?? ""}` : undefined}
        aria-checked={clickMode ? focus === i : undefined} tabindex={clickMode ? (focus === i ? 0 : -1) : undefined}
        onfocus={() => (focus = i)}>
        <path class="segment" class:hovered={hovered === i} class:picked={confirmed?.index === i} class:reading={offer === "reading"} class:dimmed={offer === "dimmed"}
          d={sector(i, formats.length)} fill-rule="evenodd" />
        <text class="badge" class:picked={confirmed?.index === i} x={badgeAt(i, formats.length).x} y={badgeAt(i, formats.length).y}>{f.toUpperCase()}</text>
      </g>
    {/each}
    <!-- The role is button whenever there's a tabindex (click mode). -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <circle bind:this={hubEl} class="hub" class:hovered={hovered === "hub"} class:confirmed={confirmed !== null} cx={C} cy={C} r={HUB}
      role={clickMode ? "button" : undefined} aria-label={clickMode ? "Add to queue" : undefined} tabindex={clickMode ? 0 : undefined} />
    <!-- Drawn last, so no neighbour or the hub covers its edges. -->
    {#if clickMode && formats.length}<path class="focus-ring" d={sector(focus, formats.length)} fill-rule="evenodd" />{/if}
    {#if lines.top}<text id="hub-top" class="hub-top" x={C} y={topY}>{lines.top}</text>{/if}
    {#if lines.bottom}<text id="hub-bottom" class="hub-bottom" class:label={typeof hovered === "number"} x={C} y={bottomY}>{lines.bottom}</text>{/if}
  </svg>
  <p class="hint">
    {#if clickMode}
      <kbd>←</kbd><kbd>→</kbd> Choose · <kbd>⏎</kbd> Convert · <kbd>esc</kbd> Cancel
    {:else}
      <kbd>⇧</kbd> Formats · <kbd>esc</kbd> Cancel
    {/if}
  </p>
</div>

<style>
  :global(html), :global(body) { margin: 0; background: transparent; overflow: hidden; }
  .wheel {
    display: flex; flex-direction: column; align-items: center;
    font-family: var(--font-ui); -webkit-user-select: none; user-select: none; cursor: default;
  }
  .wheel.cleared { visibility: hidden; }
  .segment { fill: var(--surface); stroke: var(--line); stroke-width: 1.5; }
  /* Moved off the pointer by an edge: quieter until the pointer moves. */
  .unarmed .segment { opacity: 0.7; }
  .segment.hovered { fill: var(--accent-tint); stroke: var(--accent); }
  /* A real format arriving after the reading placeholder fades in. */
  .segment:not(.reading) { animation: appear var(--duration-change) var(--ease-standard); }
  @keyframes appear { from { opacity: 0; } }
  .segment.reading { stroke-dasharray: 4 3; }
  /* The focused format's second stroke, in click mode (UI-36). */
  g:focus { outline: none; }
  .focus-ring { display: none; fill: none; stroke: var(--focus-ring); stroke-width: 2; pointer-events: none; }
  svg:has(g:focus) > .focus-ring { display: inline; }
  .hub:focus { outline: none; stroke: var(--focus-ring); stroke-width: 2; }
  .ring { fill: var(--surface); stroke: var(--line); stroke-width: 1.5; }
  .ring.dimmed, .segment.dimmed { opacity: 0.45; }
  .hub { fill: var(--surface); stroke: var(--line); stroke-width: 1.5; }
  .hub.hovered { stroke: var(--accent); }
  .segment.picked { fill: var(--accent); stroke: var(--accent); }
  .badge.picked { fill: var(--on-accent); }
  .hub { transform-box: fill-box; transform-origin: center; transition: transform var(--duration-fast) var(--ease-standard); }
  .hub.confirmed { fill: var(--accent-tint); stroke: var(--accent); transform: scale(0.96); }
  text { text-anchor: middle; dominant-baseline: middle; pointer-events: none; }
  .badge { fill: var(--text); font-family: var(--font-data); font-size: var(--text-meta); font-weight: 600; }
  .hub-top { fill: var(--text); font-family: var(--font-data); font-size: var(--text-row); font-weight: 700; }
  .hub-bottom { fill: var(--muted); font-family: var(--font-data); font-size: var(--text-micro); letter-spacing: 0.06em; }
  .hub-bottom.label { fill: var(--accent-text); font-family: var(--font-ui); letter-spacing: 0.02em; }
  .hint {
    margin: var(--space-2) 0 0; padding: var(--space-1) var(--space-3);
    background: var(--surface); border: 1px solid var(--line); border-radius: var(--radius-chip);
    color: var(--muted); font-size: var(--text-label);
  }
  kbd {
    display: inline-block; min-width: 1.4em; margin-right: 2px; padding: 0 var(--space-1);
    border: 1px solid var(--line); border-radius: var(--radius-badge);
    font-family: var(--font-data); font-size: var(--text-label); text-align: center; color: var(--text);
  }
  /* Light mode: the ring's edge in the controls' stronger border, since the
     panel draws no shadow of its own. */
  @media (prefers-color-scheme: light) {
    .segment, .ring, .hub, kbd { stroke: var(--control-border); border-color: var(--control-border); }
    .segment.hovered, .segment.picked, .hub.hovered, .hub.confirmed { stroke: var(--accent); }
  }
</style>
