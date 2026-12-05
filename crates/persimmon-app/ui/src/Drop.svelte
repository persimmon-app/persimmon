<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The drop window (DD-41, the Drop panel artboard): a small target that
     stays on top, says what a drop will do, and confirms what it added. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import Mark from "./components/Mark.svelte";
  import { ms } from "./lib/motion";
  import { panelLine, panelTitle } from "./lib/panel";
  import type { PresetView, QueueMode } from "./lib/types";

  type DragEvent = { payload: { type: string; paths?: string[] } };
  type Hover = { inside: boolean; photos: boolean };
  let { listenDrag, listenHover = () => Promise.resolve(() => {}), onDrop, onHide = () => {}, running, mode = "convert", preset = null, added = 0 }: {
    listenDrag: (h: (e: DragEvent) => void) => Promise<() => void>;
    /** A drag of promised files (Photos, Mail), which the page never sees. */
    listenHover?: (h: (e: Hover) => void) => Promise<() => void>;
    /** The ×: hide the panel, as ⌥⌘D does. */
    onHide?: () => void;
    onDrop: (paths: string[]) => void;
    running: number;
    /** What new files get (spec D3); the line follows it. */
    mode?: QueueMode; preset?: PresetView | null;
    /** Files the last drop added, while its confirmation shows; else 0. */
    added?: number;
  } = $props();

  let hover = $state(false);
  let photos = $state(false);
  const title = $derived(panelTitle(mode, preset, hover, added));
  const line = $derived(panelLine(mode, preset, hover && photos));
  onMount(() => {
    const off = listenDrag((e) => {
      const t = e.payload.type;
      if (t === "enter" || t === "over") hover = true;
      else if (t === "leave") hover = false;
      else if (t === "drop") { hover = false; if (e.payload.paths?.length) onDrop(e.payload.paths); }
    });
    const offHover = listenHover((e) => { hover = e.inside; photos = e.inside && e.photos; });
    return () => { off.then((f) => f()); offHover.then((f) => f()); };
  });
</script>

<div class="zone" class:hover role="region" aria-label="Drop files here: {line}">
  <!-- The native grip over this strip moves the panel (UI-51). -->
  <div class="grip" aria-hidden="true"><span></span><span></span><span></span></div>
  <button class="hide" type="button" aria-label="Hide Drop Window" title="Hide Drop Window ⌥⌘D" onclick={onHide}>×</button>
  <span class="mark"><Mark size={18} /></span>
  {#key title}
    <span class="label" role={added > 0 ? "status" : undefined} in:fade={{ duration: ms("--duration-change") }}>{title}</span>
  {/key}
  <span class="line">{line}</span>
  {#if running > 0}<span class="running">{running} running</span>{/if}
</div>

<style>
  :global(html), :global(body) { height: 100%; background: transparent; }
  .zone {
    height: 100vh; box-sizing: border-box; display: flex; flex-direction: column;
    align-items: center; justify-content: center; gap: var(--space-1);
    /* Below the grip's 14 px strip, tight enough for a line on three lines. */
    padding: 14px var(--space-2) 0; line-height: 1.3;
    background: var(--surface); border: 1.5px solid var(--line); border-radius: var(--radius-card);
    color: var(--text); font-family: var(--font-ui); -webkit-user-select: none; user-select: none; cursor: default;
    text-align: center;
    transition: background-color var(--duration-fast) var(--ease-standard), border-color var(--duration-fast) var(--ease-standard);
  }
  .zone { position: relative; }
  .zone.hover { background: var(--accent-tint); border-color: var(--accent); }
  /* The strip the native grip covers: three dots say it moves. */
  .grip {
    position: absolute; top: 0; left: 0; right: 0; height: 14px;
    display: flex; align-items: center; justify-content: center; gap: 3px;
  }
  .grip span { width: 3px; height: 3px; border-radius: 50%; background: var(--muted); opacity: 0.6; }
  /* Shown on hover and focus, below the grip so a click reaches it. */
  .hide {
    position: absolute; top: 16px; right: 6px; width: 18px; height: 18px; padding: 0;
    display: flex; align-items: center; justify-content: center;
    border: none; border-radius: 50%; background: transparent; color: var(--muted);
    font: inherit; font-size: var(--text-meta); line-height: 1; cursor: default;
    opacity: 0; transition: opacity var(--duration-fast) var(--ease-standard);
  }
  .zone:hover .hide, .hide:focus-visible { opacity: 1; }
  .hide:hover { background: var(--line); color: var(--text); }
  .hide:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 1px; }
  .mark { color: var(--accent); }
  .label { font-weight: 600; }
  /* The only warning that a mode set hours ago still applies: it wraps,
     never truncates (DD-78). */
  .line { font-size: var(--text-meta); color: var(--muted); white-space: normal; overflow-wrap: anywhere; }
  .running { font-family: var(--font-data); font-size: var(--text-label); color: var(--accent-text); }
</style>
