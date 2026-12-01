<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The drop window (DD-41, the Drop panel artboard): a small target that
     stays on top, says what a drop will do, and confirms what it added. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import { ms } from "./lib/motion";
  import { panelLine, panelTitle } from "./lib/panel";
  import type { PresetView, QueueMode } from "./lib/types";

  type DragEvent = { payload: { type: string; paths?: string[] } };
  let { listenDrag, onDrop, running, mode = "convert", preset = null, added = 0 }: {
    listenDrag: (h: (e: DragEvent) => void) => Promise<() => void>;
    onDrop: (paths: string[]) => void;
    running: number;
    /** What new files get (spec D3); the line follows it. */
    mode?: QueueMode; preset?: PresetView | null;
    /** Files the last drop added, while its confirmation shows; else 0. */
    added?: number;
  } = $props();

  let hover = $state(false);
  const title = $derived(panelTitle(mode, preset, hover, added));
  const line = $derived(panelLine(mode, preset));
  onMount(() => {
    const off = listenDrag((e) => {
      const t = e.payload.type;
      if (t === "enter" || t === "over") hover = true;
      else if (t === "leave") hover = false;
      else if (t === "drop") { hover = false; if (e.payload.paths?.length) onDrop(e.payload.paths); }
    });
    return () => { off.then((f) => f()); };
  });
</script>

<div class="zone" class:hover role="region" aria-label="Drop files here: {line}">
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
    align-items: center; justify-content: center; gap: var(--space-1); padding: 0 var(--space-2);
    background: var(--surface); border: 1.5px solid var(--line); border-radius: var(--radius-card);
    color: var(--text); font-family: var(--font-ui); -webkit-user-select: none; user-select: none; cursor: default;
    text-align: center;
    transition: background-color var(--duration-fast) var(--ease-standard), border-color var(--duration-fast) var(--ease-standard);
  }
  .zone.hover { background: var(--accent-tint); border-color: var(--accent); }
  .label { font-weight: 600; }
  /* The only warning that a mode set hours ago still applies: it wraps,
     never truncates (DD-78). */
  .line { font-size: var(--text-meta); color: var(--muted); white-space: normal; overflow-wrap: anywhere; }
  .running { font-family: var(--font-data); font-size: var(--text-label); color: var(--accent-text); }
</style>
