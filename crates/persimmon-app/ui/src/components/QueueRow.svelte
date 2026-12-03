<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- One queue row, as the canvas's macOS window draws it (DD-13 … DD-17). -->
<script lang="ts">
  import Button from "./Button.svelte";
  import Chip from "./Chip.svelte";
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  import { badge, size, target, whyLine } from "../lib/format";
  import type { FixAction, RowId, RowView } from "../lib/types";

  let {
    row, selected, active = false, focused = false, appear = false, onCancel, onRetry, onReveal, onSelect, onFix = () => {}, onRemove = () => {}, lead, after,
  }: {
    row: RowView; selected: boolean;
    /** The grid's active row: only its controls are in the tab order. */
    active?: boolean;
    /** The active row while the grid has keyboard focus: it draws the ring (UI-04). */
    focused?: boolean;
    /** Added after the window opened: it fades in (UI-24). */
    appear?: boolean;
    onCancel: (id: RowId) => void; onRetry: (id: RowId) => void;
    onReveal: (id: RowId) => void; onSelect: (id: RowId, e: MouseEvent) => void;
    /** A failure's fix, done (UI-12). */
    onFix?: (id: RowId, action: FixAction) => void;
    /** A file that never came, or was cancelled before it did: take it away. */
    onRemove?: (id: RowId) => void;
    /** Before the row's line, and below it: the Combine row's disclosure
     * and its inputs, inside the row's one grid cell. */
    lead?: Snippet; after?: Snippet;
  } = $props();
  const tab = $derived(active ? 0 : -1);
  /** A finished or cancelled row's action waits for hover, selection or the
   * active row (D7); a failed row's Retry never does. */
  const quiet = $derived(!selected && !active ? "quiet" : "");
  const FIX_WORDS: Record<FixAction, string> = {
    remove: "Remove this file", pickFormat: "Pick a format", chooseOutputFolder: "Choose a folder", install: "How to install",
  };

  const percent = $derived(row.state === "running" && row.fraction !== null ? Math.round(row.fraction * 100) : null);
  const outputName = $derived(row.output ? row.output.split("/").pop() : "");
  /** A Combine row combines many files: say which one failed (DD-17). */
  const culprit = $derived(
    row.op === "merge" && row.state === "failed" && row.error.file ? `${row.error.file.split("/").pop()}: ` : "",
  );
  /** A file still coming from Photos (spec D5). */
  const waiting = $derived.by(() => {
    if (row.state !== "receiving") return "";
    if (row.photos) return row.slow ? "Downloading from iCloud…" : "Getting the original from Photos…";
    return row.slow ? "Still receiving the file…" : "Receiving the file…";
  });
  /** Waiting for a format to be picked (UI-45). */
  const held = $derived(row.state === "queued" && row.held);
  /** A file that never came: nothing to retry, only to remove (UI-46). */
  const dead = $derived((row.state === "failed" || row.state === "cancelled") && row.inputs.length === 0);
  /** "Pick a format" only where a picker can take one: a converted file, or
   * a Combine row (UI-12). Elsewhere the fix stays words. */
  const pickable = $derived(row.op === "merge" || (row.op === "convert" && row.from !== null));
  /** An iCloud original that runs as it arrives says so (the Receiving rows artboard). */
  const icloud = $derived(row.state === "receiving" && row.photos && row.slow && row.armed);
  /** The promised name's extension, before the file is here. */
  const promised = $derived(row.name.includes(".") ? (row.name.split(".").pop() ?? "").toUpperCase() : "");
  /** What VoiceOver reads for the row: its state, and why or its note (DD-17). */
  const label = $derived.by(() => {
    const note = row.note ? `: ${row.note.replace(/\n/g, " ")}` : "";
    switch (row.state) {
      case "running": return `${row.name}, running, ${percent === null ? "working" : `${percent}%`}${note}`;
      case "failed": return `${row.name}, failed: ${culprit}${row.error.reason}.${row.error.fix ? ` ${row.error.fix}` : ""}`;
      case "notSmaller": return `${row.name}, already small${note}`;
      case "receiving": return `${row.name}, ${waiting}`;
      case "queued": return held ? `${row.name}, needs a format${note}` : `${row.name}, queued${note}`;
      default: return `${row.name}, ${row.state}${note}`;
    }
  });
  const sizes = $derived(
    row.state === "receiving" ? "" :
    row.state === "done" && row.outputSize !== null ? `${size(row.size)} → ${size(row.outputSize)}` : size(row.size),
  );
</script>

<!-- No tabindex: focus stays on the grid, whose aria-activedescendant
     names this row, so VoiceOver keeps following the arrows after a click. -->
<!-- svelte-ignore a11y_interactive_supports_focus -->
<div id="row-{row.id}" role="row" aria-selected={selected} aria-label={label} onclick={(e) => onSelect(row.id, e)} onkeydown={() => {}}>
<div role="gridcell" class="cell">
<!-- Every row keeps the disclosure's column, so the chips line up with a
     Combine row's (UI-10). -->
{#if lead}{@render lead()}{:else}<span class="lead-space"></span>{/if}
<div
  class="row {row.state}"
  class:running={row.state === "running"}
  class:selected
  class:focused
  class:appear
>
  <Chip kind="format">
    {#if row.state === "receiving"}{promised}
    {:else if row.op === "merge" && row.inputs.length}<span aria-hidden="true">×{row.inputs.length}</span><span class="vh">{row.inputs.length} files</span>
    {:else}{badge(row.from)}{/if}
  </Chip>
  <span class="arrow"><Icon name="arrow" size={14} /></span>
  <span class="to"><Chip kind="format" running={row.state === "running"}>
    {#if row.op === "extract"}<Icon name="folder" size={13} /><span class="vh">into a folder</span>
    {:else}{target(row)}{/if}
  </Chip></span>
  <div class="file">
    <span class="name">{row.name}</span>
    {#if row.state === "running"}
      {#if percent !== null}
        <div class="bar" role="progressbar" aria-label="Progress of {row.name}" aria-valuemin="0" aria-valuemax="100" aria-valuenow={percent}>
          <div class="fill" style:width="{percent}%"></div>
        </div>
      {:else}
        <div class="bar indeterminate" role="progressbar" aria-label="Progress of {row.name}"><div class="fill"></div></div>
      {/if}
    {/if}
    {#if row.note}{#each row.note.split("\n") as line, i (i)}<span class="note">{line}</span>{/each}{/if}
    {#if row.state === "receiving"}<span class="note">{waiting}</span>{/if}
    {#if icloud}<span class="note">This one is only in iCloud; it converts when it arrives.</span>{/if}
    {#if row.state === "failed"}
      <span class="why">{culprit}{whyLine(row.error)}
        {#if row.error.action && (row.error.action !== "pickFormat" || pickable)}
          {@const action = row.error.action}
          <Button variant="text" size="small" class="fix" tabindex={tab} onclick={(e) => { e.stopPropagation(); onFix(row.id, action); }}>{FIX_WORDS[action]}</Button>
        {/if}
      </span>
    {/if}
  </div>
  <span class="sizes">{sizes}</span>
  <span class="status" class:held>
    {#if held}<Icon name="flag" /> <span class="word">Needs a format</span>
    {:else if row.state === "queued"}<Icon name="queued" /> Queued
    {:else if row.state === "running"}{#if percent !== null}<span class="pct">{percent}%</span>{:else}<span class="pct">Working</span>{/if}
    {:else if row.state === "done"}<Icon name="done" /> Done
    {:else if row.state === "notSmaller"}<Icon name="done" /> Already small
    {:else if row.state === "failed"}<Icon name="error" /> Failed
    {:else if row.state === "receiving"}<Icon name={row.photos && row.slow ? "cloud" : "receiving"} /> <span class="word">{row.photos && row.slow ? "Downloading" : "Receiving"}</span>
    {:else}<Icon name="stop" /> Cancelled{/if}
  </span>
  <span class="action">
    {#if row.state === "running" || row.state === "receiving"}
      <button class="icon" tabindex={tab} aria-label="Cancel {row.name}" title="Cancel (⌘.)" onclick={(e) => { e.stopPropagation(); onCancel(row.id); }}><Icon name="close" size={14} /></button>
    {:else if row.state === "done"}
      <Button variant="text" size="small" class={quiet} tabindex={tab} ariaLabel="Reveal {outputName} in Finder" title="Reveal in Finder (⇧⌘R)" onclick={(e) => { e.stopPropagation(); onReveal(row.id); }}>Reveal</Button>
    {:else if dead}
      <Button variant="text" size="small" tabindex={tab} ariaLabel="Remove {row.name}" title="Remove (⌫)" onclick={(e) => { e.stopPropagation(); onRemove(row.id); }}>Remove</Button>
    {:else if (row.state === "failed" || row.state === "cancelled") && row.inputs.length > 0}
      <Button variant="text" size="small" class={row.state === "cancelled" ? quiet : ""} tabindex={tab} ariaLabel="Retry {row.name}" title="Retry (⌘R)" onclick={(e) => { e.stopPropagation(); onRetry(row.id); }}>Retry</Button>
    {/if}
  </span>
</div>
{#if after}<div class="after">{@render after()}</div>{/if}
</div>
</div>


<style>
  .cell { display: grid; grid-template-columns: 24px 1fr; }
  .lead-space { border-bottom: 1px solid var(--line); }
  .after { grid-column: 1 / -1; }
  .row {
    display: grid;
    grid-template-columns: 46px auto 46px 1fr auto minmax(104px, max-content) 72px;
    align-items: center;
    gap: var(--space-3);
    padding: 13px 20px;
    border-bottom: 1px solid var(--line);
    color: var(--text);
    border-left: 2px solid transparent;
    cursor: default;
    transition: color var(--duration-change) var(--ease-standard), background-color var(--duration-change) var(--ease-standard);
  }
  /* A row added after the window opened fades in (the Motion artboard);
     Reduce Motion makes the duration 0 ms. */
  .row.appear {
    animation: appear var(--duration-change) var(--ease-standard);
  }
  @keyframes appear { from { opacity: 0; } }
  .row.selected {
    box-shadow: inset 0 0 0 999px var(--selected-bg);
    border-left-color: var(--selected-edge);
  }
  .row.focused { outline: 2px solid var(--focus-ring); outline-offset: -2px; }
  .row.queued { color: var(--muted); }
  .row.running { background: var(--raised); }
  .row.done, .row.notSmaller, .row.cancelled { color: var(--faint); }
  .row.failed {
    border-left-color: var(--error);
    background: color-mix(in srgb, var(--error) 7%, transparent);
  }
  .arrow { display: flex; color: var(--faint); }
  .file { min-width: 0; display: flex; flex-direction: column; gap: 6px; }
  .name {
    font-family: var(--font-data);
    font-size: var(--text-row);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .why { font-size: var(--text-meta); color: var(--muted); }
  .why :global(.fix) { color: var(--accent-text); height: auto; padding: 0 var(--space-1); }
  .action :global(.quiet) { opacity: 0; transition: opacity var(--duration-fast) var(--ease-standard); }
  .row:hover .action :global(.quiet), .action:focus-within :global(.quiet) { opacity: 1; }
  .note { font-size: var(--text-meta); color: var(--muted); }
  .bar { height: 3px; border-radius: 2px; background: var(--line); overflow: hidden; }
  .fill { height: 100%; background: var(--accent); transition: width var(--duration-base) linear; }
  .indeterminate .fill { width: 30%; animation: slide 1.2s ease-in-out infinite; }
  @keyframes slide { from { transform: translateX(-100%); } to { transform: translateX(340%); } }
  @media (prefers-reduced-motion: reduce) { .indeterminate .fill { animation: none; width: 100%; opacity: 0.4; } }
  .sizes { font-family: var(--font-data); font-size: var(--text-meta); white-space: nowrap; }
  /* A long word ("Getting the original from Photos…") never runs under the
     row's button (UI-32): the status cell clips it with an ellipsis. */
  .status { display: flex; align-items: center; gap: var(--space-1); min-width: 0; overflow: hidden; text-overflow: ellipsis; font-size: var(--text-meta); white-space: nowrap; }
  .status .word { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  .status.held { color: var(--accent-text); }
  .to { display: flex; }
  /* At the window's narrowest the sizes give way, so a row keeps its name. */
  @container queue (max-width: 600px) {
    .row { grid-template-columns: 46px auto 46px 1fr minmax(104px, max-content) 64px; gap: var(--space-2); padding: 13px var(--space-3); }
    .sizes { display: none; }
  }
  /* Until the file is here, nothing is known about where it goes. */
  .row.receiving .arrow, .row.receiving .to { visibility: hidden; }
  .pct { font-family: var(--font-data); color: var(--accent-text); }
  .failed .status { color: var(--error-text); }
  .action { display: flex; justify-content: flex-end; }
  button {
    font: inherit;
    font-size: var(--text-meta);
    color: var(--text);
    background: transparent;
    border: 1px solid var(--control-border);
    border-radius: var(--radius-control);
    padding: 3px 10px;
  }
  button.icon { padding: 3px; display: flex; }
  button:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  /* Read, not seen. Not absolute: with no positioned ancestor it would
     escape the queue's scroll box and stretch the window. */
  .vh { display: inline-block; width: 1px; height: 1px; margin: -1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
</style>
