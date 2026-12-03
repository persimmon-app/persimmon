<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The bar every view's toolbar sits in (UI-06): one height, padding and
     surface, so switching views changes what's in it, not the bar. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  let { children }: { children: Snippet } = $props();
</script>

<div class="toolbar">{@render children()}</div>

<style>
  .toolbar {
    container-type: inline-size;
    height: var(--toolbar); flex-shrink: 0;
    display: flex; align-items: center; gap: var(--space-3);
    padding: 0 var(--space-4);
    border-bottom: 1px solid var(--line); background: var(--surface);
  }
</style>
