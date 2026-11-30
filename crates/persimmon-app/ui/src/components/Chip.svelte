<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The chip (UI-02, the Interaction-States artboard): a tag names where
     something came from; a filter is a pressed-or-not button; a format is a
     fixed-width filled badge, darker while that format runs. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  let { kind, pressed = false, running = false, onclick, children }: {
    kind: "tag" | "filter" | "format"; pressed?: boolean; running?: boolean;
    onclick?: () => void; children: Snippet;
  } = $props();
</script>

{#if kind === "filter"}
  <button type="button" class="chip filter" aria-pressed={pressed} {onclick}>{@render children()}</button>
{:else}
  <span class={["chip", kind, { running: kind === "format" && running }]}>{@render children()}</span>
{/if}

<style>
  .tag {
    font-family: var(--font-data); font-size: 10px; font-weight: 700; letter-spacing: 0.08em;
    padding: 3px 7px; border-radius: var(--radius-badge); background: var(--raised); color: var(--faint);
  }
  .format {
    display: inline-flex; justify-content: center; width: 46px; padding: 3px 0;
    font-family: var(--font-data); font-size: var(--text-label); font-weight: 700;
    border-radius: var(--radius-badge); background: var(--chip-fill); color: var(--muted);
    transition: background-color var(--duration-base) var(--ease-standard);
  }
  .format.running { background: var(--chip-fill-running); }
  .filter {
    height: 26px; padding: 0 11px; font: inherit; font-size: var(--text-meta); color: var(--muted);
    background: transparent; border: 1px solid var(--line); border-radius: var(--radius-chip); cursor: pointer;
    transition: box-shadow var(--duration-fast) var(--ease-standard), color var(--duration-fast) var(--ease-standard);
  }
  .filter:hover { box-shadow: inset 0 0 0 999px var(--hover); }
  .filter:active { box-shadow: inset 0 0 0 999px var(--pressed); }
  .filter[aria-pressed="true"] { background: var(--accent-tint); color: var(--accent-text); border-color: transparent; }
  .filter:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
</style>
