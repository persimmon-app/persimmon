<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The queue's toolbar (the Modes artboard, spec D3): the control for the
     rows' job, and a primary button that says what Start will do. -->
<script lang="ts">
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { badge } from "../lib/format";
  import type { Control, Primary } from "../lib/toolbar";
  import type { FormatId, Quality } from "../lib/types";

  let {
    control, targets, empty, primary, total, onAdd, onPick, onQuality, onStart,
  }: {
    control: Control; targets: FormatId[];
    /** No rows: the picker reads "No files" (UI-27). */
    empty: boolean;
    primary: Primary;
    /** "6 files · 1.5 GB", or null to leave it out. */
    total: string | null;
    onAdd: () => void; onPick: (to: FormatId) => void; onQuality: (q: Quality) => void; onStart: () => void;
  } = $props();
  const QUALITIES: { id: Quality; label: string }[] = [
    { id: "low", label: "Low" }, { id: "medium", label: "Medium" }, { id: "high", label: "High" }, { id: "max", label: "Max" },
  ];
</script>

<div class="toolbar">
  <Button size="toolbar" onclick={onAdd} title="Add files (⌘O)"><Icon name="add" size={14} /> Add files</Button>
  {#if control.kind === "output" || control.kind === "into"}
    <label class="control">
      <span>{control.kind === "output" ? "Output" : "Into"}</span>
      <select aria-label={control.kind === "output" ? "Output format" : "Combine into"} disabled={empty || targets.length === 0}
        value={empty ? "" : (control.current ?? "")} onchange={(e) => { const v = e.currentTarget.value; if (v) onPick(v); }}>
        {#if empty}
          <option value="">No files</option>
        {:else}
          <option value="" disabled>{control.held ? "Pick a format…" : control.current === null && targets.length > 0 ? "Mixed" : "—"}</option>
          {#each targets as t (t)}<option value={t}>{badge(t)}</option>{/each}
        {/if}
      </select>
    </label>
  {:else if control.kind === "quality"}
    <label class="control">
      <span>Quality</span>
      <select aria-label="Quality" disabled={empty} value={empty ? "" : (control.current ?? "")}
        onchange={(e) => { const v = e.currentTarget.value as Quality | ""; if (v) onQuality(v); }}>
        {#if empty}
          <option value="">No files</option>
        {:else}
          {#if control.current === null}<option value="" disabled>Mixed</option>{/if}
          {#each QUALITIES as q (q.id)}<option value={q.id}>{q.label}</option>{/each}
        {/if}
      </select>
    </label>
  {:else if control.kind === "extract"}
    <span class="where">Into a folder beside each archive</span>
  {/if}
  <span class="spacer"></span>
  {#if total}<span class="total">{total}</span>{/if}
  <Button variant="primary" size="toolbar" disabled={!primary.enabled} onclick={onStart} title={primary.title}>{primary.label}</Button>
</div>

<style>
  .toolbar {
    container-type: inline-size;
    height: var(--toolbar);
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: 0 var(--space-4);
    border-bottom: 1px solid var(--line);
    background: var(--surface);
  }
  .control { display: flex; align-items: center; gap: var(--space-2); font-size: var(--text-meta); color: var(--muted); }
  /* At 720 px Extract's line gives way before the button does. */
  .where { min-width: 0; overflow: hidden; text-overflow: ellipsis; font-size: var(--text-meta); color: var(--muted); white-space: nowrap; }
  select {
    font-family: var(--font-data);
    font-size: var(--text-meta);
    color: var(--text);
    background: var(--ground);
    border: 1px solid var(--control-border);
    border-radius: var(--radius-control);
    height: var(--button-toolbar);
    padding: 0 var(--space-2);
  }
  .spacer { flex: 1; }
  .total { font-family: var(--font-data); font-size: var(--text-meta); color: var(--muted); white-space: nowrap; }
  select:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  @container (max-width: 600px) { .total { display: none; } }
</style>
