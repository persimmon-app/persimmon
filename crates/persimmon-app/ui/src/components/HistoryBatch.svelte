<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- One batch in History (canvas "History"; spec D3). -->
<script lang="ts">
  import Chip from "./Chip.svelte";
  import Button from "./Button.svelte";
  import { size, plural } from "../lib/format";
  import type { BatchView } from "../lib/types";

  let { batch, onUndo, onReveal, onRetry = () => {}, open: opened = false }: {
    batch: BatchView; onUndo: (id: string) => void; onReveal: (path: string) => void;
    /** Retry from History (spec D1): the batch and the item's index. */
    onRetry?: (batch: string, index: number) => void;
    /** Start with its files shown (a notification's Undo). */
    open?: boolean;
  } = $props();
  // svelte-ignore state_referenced_locally
  let open = $state(opened);
  /** A long batch shows its first files and a button for the rest (UI-48). */
  const FIRST = 5;
  let all = $state(false);
  const shown = $derived(all ? batch.items : batch.items.slice(0, FIRST));
  const parent = (p: string) => base(p.split("/").slice(0, -1).join("/"));

  const base = (p: string | null) => (p ? (p.split("/").pop() ?? p) : "");
  const time = $derived(new Date(batch.finished * 1000).toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" }));
  const target = $derived.by(() => {
    const out = batch.items.find((i) => i.output)?.output;
    const name = base(out ?? null);
    if (!name) return batch.mode.toUpperCase();
    const dot = name.indexOf(".");
    return dot > 0 ? name.slice(dot + 1).toUpperCase() : "FOLDER";
  });
  const source = $derived({ window: "WINDOW", drop: "DROP", opened: "OPEN WITH", watch: "WATCH", finder: "FINDER", wheel: "WHEEL" }[batch.source]);
  const inBytes = $derived(batch.items.reduce((n, i) => n + i.size, 0));
  const outBytes = $derived(batch.items.reduce((n, i) => n + (i.outputSize ?? 0), 0));
  const done = $derived(batch.items.filter((i) => i.outcome === "done").length);
  const failed = $derived(batch.items.filter((i) => i.outcome === "failed").length);
  const duration = $derived.by(() => {
    const s = Math.max(0, batch.finished - batch.started);
    return s >= 60 ? `${Math.floor(s / 60)} min ${s % 60} s` : `${s} s`;
  });
</script>

<article class="batch" class:undone={batch.undone} id="batch-{batch.id}">
  <div class="head">
    <button class="disclose" aria-expanded={open} aria-label="Show the {batch.items.length} files in this batch"
      onclick={() => (open = !open)}><span class="chev" class:open>›</span></button>
    <span class="time">{time}</span>
    <span class="what">{plural(batch.items.length, "file")} → {target}{batch.folderLabel ? ` · ${batch.folderLabel}` : ""}</span>
    <Chip kind="tag">{source}</Chip>
    {#if batch.preset}<span class="preset">{batch.preset}</span>{/if}
    <span class="spacer"></span>
    {#if batch.undone}
      <span class="state">Undone</span>
    {:else if batch.undoable}
      <Button variant="text" size="small" ariaLabel="Undo batch from {time}" onclick={() => onUndo(batch.id)}>Undo batch</Button>
    {/if}
  </div>
  <p class="summary">{size(inBytes)} → {size(outBytes)} · {done} done, {failed} failed · {duration}</p>
  {#if open}
    <ul class="files">
      {#each shown as item, i (i)}
        {@const name = base(item.inputs[0])}
        <li>
          <div class="line">
            <span class="names">{name}{#if item.output}{" → "}{base(item.output)}{/if}</span>
            {#if item.outcome === "done"}<span class="sizes">{size(item.size)} → {size(item.outputSize ?? 0)}</span>{/if}
            {#if item.outcome === "failed"}<span class="why">{item.error.reason}</span>{/if}
            {#if item.outcome === "cancelled"}<span class="state">Cancelled</span>{/if}
            {#if (item.outcome === "failed" || item.outcome === "cancelled") && !item.received}
              <Button variant="text" size="small" ariaLabel="Retry {name}" onclick={() => onRetry(batch.id, i)}>Retry</Button>
            {/if}
            {#if item.undone}<span class="state">In the Trash</span>
            {:else if item.output && item.outcome === "done"}
              <Button variant="text" size="small" ariaLabel="Reveal {base(item.output)} in Finder" onclick={() => onReveal(item.output!)}>Reveal</Button>
            {/if}
          </div>
          {#if item.note || item.moved || (item.received && item.outcome !== "done")}
            <div class="sub">
              {#if item.note}{#each item.note.split("\n") as line, n (n)}<span class="note">{line}</span>{/each}{/if}
              {#if item.moved}
                {#if item.restored}<span class="state">Original put back</span>
                {:else}
                  <span class="state">Original moved to {item.movedLabel ?? parent(item.moved.to)}</span>
                  <Button variant="text" size="small" ariaLabel="Reveal original of {name}" onclick={() => onReveal(item.moved!.to)}>Reveal original</Button>
                {/if}
              {/if}
              {#if item.received && item.outcome !== "done"}<span class="state">The original came from Photos or another app — drag it in again.</span>{/if}
            </div>
          {/if}
        </li>
      {/each}
    </ul>
    {#if !all && batch.items.length > FIRST}
      <div class="more"><Button variant="text" size="small" onclick={() => (all = true)}>and {batch.items.length - FIRST} more</Button></div>
    {/if}
  {/if}
</article>

<style>
  .batch { border-bottom: 1px solid var(--line); padding: var(--space-3) var(--space-4); }
  .batch.undone { color: var(--faint); }
  .head { display: flex; align-items: center; gap: var(--space-3); }
  .time, .sizes, .names { font-family: var(--font-data); font-size: var(--text-meta); }
  .what { font-weight: 600; }
  .preset { color: var(--muted); font-size: var(--text-meta); }
  .spacer { flex: 1; }
  .state { font-size: var(--text-meta); color: var(--faint); }
  .summary { margin: var(--space-1) 0 0 36px; font-family: var(--font-data); font-size: var(--text-meta); color: var(--muted); }
  .files { list-style: none; margin: var(--space-2) 0 0 36px; padding: 0; }
  li { padding: 3px 0; }
  .line { display: flex; align-items: center; gap: var(--space-3); }
  .sub { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-1) var(--space-3); margin-top: 2px; }
  .more { margin: var(--space-1) 0 0 36px; }
  .names { flex: 1; color: var(--text); }
  .why { font-size: var(--text-meta); color: var(--error-text); }
  .note { font-size: var(--text-meta); color: var(--muted); }
  .disclose { width: 24px; border: 0; background: transparent; color: var(--muted); font-size: 16px; padding: 0; }
  .chev { display: inline-block; transition: transform 0.15s; }
  .chev.open { transform: rotate(90deg); }
  @media (prefers-reduced-motion: reduce) { .chev { transition: none; } }
  button:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
</style>
