<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { fade } from "svelte/transition";
  import Button from "./Button.svelte";
  import Icon, { type IconName } from "./Icon.svelte";
  import { ms } from "../lib/motion";
  import type { Message, MessageKind } from "../lib/messages.svelte";
  import type { RowView } from "../lib/types";

  let { rows, message, output, onOutput, onDismiss, undoable = false, onUndoLast = () => {} }: {
    rows: RowView[]; message: Message | null; output: string; onOutput: () => void;
    /** A warning's ×. */
    onDismiss: () => void;
    undoable?: boolean; onUndoLast?: () => void;
  } = $props();
  const glyph: Record<MessageKind, IconName> = { confirmation: "done", note: "info", warning: "warning" };
  const change = () => ms("--duration-change");
  const count = (s: string) => rows.filter((r) => r.state === s).length;
  const held = $derived(rows.filter((r) => r.state === "queued" && r.held).length);
  /** Rows still coming and rows waiting for a format count too (UI-33, UI-45). */
  const parts = $derived(
    [
      { n: count("done") + count("notSmaller"), word: "done", cls: "" },
      { n: count("running"), word: "running", cls: "running" },
      { n: count("queued") - held, word: "queued", cls: "" },
      { n: count("receiving"), word: "receiving", cls: "" },
      { n: held, word: "needs a format", cls: "" },
      { n: count("failed"), word: "failed", cls: "failed" },
    ].filter((p) => p.n > 0),
  );
</script>

<div class="status" role="status">
  {#if rows.length === 0}
    <span>Queue empty</span>
  {:else}
    <span class="counts" title={parts.map((p) => `${p.n} ${p.word}`).join(" · ")}>{#each parts as p, i (p.word)}{#if i > 0}{" · "}{/if}<span class={p.cls}>{p.n} {p.word}</span>{/each}</span>
  {/if}
  {#if message}
    {#key message}
      <span class="message {message.kind}" transition:fade={{ duration: change() }}>
        <Icon name={glyph[message.kind]} size={14} /><span class="text" title={message.text}>{message.text}</span>
        {#if message.kind === "warning"}
          <Button variant="text" size="small" ariaLabel="Dismiss" title="Dismiss" onclick={onDismiss}><Icon name="close" size={12} /></Button>
        {/if}
      </span>
    {/key}
  {/if}
  <span class="spacer"></span>
  {#if rows.length === 0}
    <span class="offline">
      <svg width="14" height="14" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M10 2.5l6 2.5v4.5c0 4-2.6 6.8-6 8-3.4-1.2-6-4-6-8V5z" /></svg>
      Offline — no network access
    </span>
  {/if}
  {#if undoable}<Button variant="text" size="small" title="Undo last batch (⌥⌘Z)" onclick={onUndoLast}>Undo last batch</Button>{/if}
  <Button variant="text" size="small" onclick={onOutput}>Output → <span class="path">{output}</span></Button>
</div>

<style>
  .status {
    height: var(--statusbar); display: flex; align-items: center; gap: var(--space-3);
    padding: 0 var(--space-4); border-top: 1px solid var(--line); background: var(--surface);
    font-size: var(--text-meta); color: var(--muted);
  }
  .running { color: var(--accent-text); }
  .failed { color: var(--error-text); }
  .status > span { white-space: nowrap; }
  /* At the window's narrowest the counts give way, never the buttons. */
  .counts { min-width: 0; overflow: hidden; text-overflow: ellipsis; flex-shrink: 4; }
  .message { display: inline-flex; align-items: center; gap: var(--space-1); min-width: 0; color: var(--text); }
  .message .text { overflow: hidden; text-overflow: ellipsis; }
  .message.warning { color: var(--error-text); }
  .spacer { flex: 1; }
  .offline { display: inline-flex; align-items: center; gap: var(--space-1); }
  .path { font-family: var(--font-data); }
</style>
