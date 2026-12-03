<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- History's toolbar (UI-06, the History artboard): search, the filters,
     and how much History holds. -->
<script lang="ts">
  import ToolbarShell from "./ToolbarShell.svelte";
  import Chip from "./Chip.svelte";
  import { plural } from "../lib/format";
  import type { HistoryFilter } from "../lib/types";
  let { text, filter, files, onSearch, onFilter }: {
    text: string; filter: HistoryFilter; files: number;
    onSearch: (t: string) => void; onFilter: (f: HistoryFilter) => void;
  } = $props();
  const chips: { id: HistoryFilter; label: string }[] = [
    { id: "all", label: "All" }, { id: "undoable", label: "Undoable" }, { id: "failed", label: "Failed" },
  ];
</script>

<ToolbarShell>
  <input type="search" placeholder="Search history" aria-label="Search history" value={text}
    oninput={(e) => onSearch(e.currentTarget.value)} />
  <span class="divider" aria-hidden="true"></span>
  {#each chips as c (c.id)}
    <Chip kind="filter" pressed={filter === c.id} onclick={() => onFilter(c.id)}>{c.label}</Chip>
  {/each}
  <span class="spacer"></span>
  <span class="count">{plural(files, "file")} · 30 days</span>
</ToolbarShell>

<style>
  input {
    width: 230px; height: var(--button-toolbar); padding: 0 var(--space-2);
    font: inherit; font-size: var(--text-meta); color: var(--text);
    background: var(--ground); border: 1px solid var(--control-border); border-radius: var(--radius-control);
  }
  input:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  .divider { width: 1px; height: 20px; background: var(--line); }
  .spacer { flex: 1; }
  .count { font-family: var(--font-data); font-size: var(--text-meta); color: var(--muted); white-space: nowrap; }
  @container (max-width: 560px) { .count { display: none; } }
</style>
