<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The queue's own bar (UI-21, the Foundations artboard's components):
     a filter past twenty rows, Clear finished and Cancel all while they
     apply. It sits under the toolbar, which has no room left at 720 px. -->
<script lang="ts">
  import Button from "./Button.svelte";
  let { filter, showFilter, canClear, canCancel, onFilter, onClear, onCancelAll }: {
    filter: string; showFilter: boolean; canClear: boolean; canCancel: boolean;
    onFilter: (text: string) => void; onClear: () => void; onCancelAll: () => void;
  } = $props();
</script>

{#if showFilter || canClear || canCancel}
<div class="bar">
  {#if showFilter}
    <input type="search" aria-label="Filter queue" placeholder="Filter queue" value={filter}
      oninput={(e) => onFilter(e.currentTarget.value)}
      onkeydown={(e) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); onFilter(""); } }} />
  {/if}
  <span class="spacer"></span>
  {#if canClear}<Button variant="text" size="small" title="Clear finished (⇧⌘K)" onclick={onClear}>Clear finished</Button>{/if}
  {#if canCancel}<Button variant="destructive" size="small" title="Cancel all (⌥⌘.)" onclick={onCancelAll}>Cancel all</Button>{/if}
</div>
{/if}

<style>
  .bar {
    height: 32px; flex-shrink: 0; display: flex; align-items: center; gap: var(--space-2);
    padding: 0 var(--space-4); border-bottom: 1px solid var(--line); background: var(--ground);
  }
  .spacer { flex: 1; }
  input {
    width: 200px; height: 24px; padding: 0 var(--space-2);
    font: inherit; font-size: var(--text-meta); color: var(--text);
    background: var(--surface); border: 1px solid var(--control-border); border-radius: var(--radius-control);
  }
  input:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
</style>
