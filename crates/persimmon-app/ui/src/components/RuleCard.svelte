<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- One watch rule (canvas "Watch folders"; spec D2): its switch, its line and its command. -->
<script lang="ts">
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";
  import Switch from "./Switch.svelte";
  import { failedLine, statusLine } from "../lib/watch";
  import type { RuleView } from "../lib/types";

  let { view, onToggle, onCopy, onEdit, onScan, onRemove }: {
    view: RuleView; onToggle: (id: string, on: boolean) => void; onCopy: (id: string) => void;
    onEdit: (id: string) => void; onScan: (id: string) => void; onRemove: (id: string) => void;
  } = $props();
  let confirming = $state(false);
  const converting = $derived(view.status.state === "converting");
  const fix = $derived(view.status.state === "unreadable" ? view.status.error.fix : null);
  const failed = $derived(failedLine(view));
</script>

<article class="rule" class:converting aria-label="Watch rule for {view.folderLabel}">
  <div class="head">
    <span class="folder">{view.folderLabel}</span>
    <span class="target">→ {view.target.toUpperCase()}</span>
    <span class="spacer"></span>
    <Switch checked={view.enabled} label="Watch {view.folderLabel}" text={view.enabled ? "ACTIVE" : "PAUSED"}
      onchange={(on) => onToggle(view.id, on)} />
  </div>
  <p class="line">{statusLine(view)}</p>
  {#if fix}<p class="fix">{fix}</p>{/if}
  {#if failed}<p class="failed">{failed}</p>{/if}
  {#if view.status.note}<p class="note">{view.status.note}</p>{/if}
  <div class="command">
    <code>{view.command}</code>
    <Button variant="text" size="small" ariaLabel="Copy the command for {view.folderLabel}" onclick={() => onCopy(view.id)}>Copy</Button>
  </div>
  <div class="actions">
    <Button variant="text" size="small" ariaLabel="Edit the rule for {view.folderLabel}" onclick={() => onEdit(view.id)}>Edit</Button>
    <Button variant="text" size="small" ariaLabel="Scan now: {view.folderLabel}" onclick={() => onScan(view.id)}>Scan now</Button>
    <Button variant="text" size="small" ariaLabel="Remove the rule for {view.folderLabel}" onclick={() => (confirming = true)}>Remove</Button>
  </div>
  <Dialog open={confirming} title="Stop watching {view.folderLabel}?" message="Files there stay as they are."
    action="Stop watching" destructive onCancel={() => (confirming = false)}
    onAction={() => { confirming = false; onRemove(view.id); }} />
</article>

<style>
  .rule { border-bottom: 1px solid var(--line); padding: var(--space-3) var(--space-4); }
  .head { display: flex; align-items: center; gap: var(--space-3); }
  .folder { font-weight: 600; }
  .target, code { font-family: var(--font-data); font-size: var(--text-meta); color: var(--muted); }
  .spacer { flex: 1; }
  .line, .fix, .failed, .note { margin: var(--space-1) 0 0; font-size: var(--text-meta); color: var(--muted); }
  .converting .line { color: var(--accent-text); }
  .fix, .failed { color: var(--error-text); }
  .command { display: flex; align-items: center; gap: var(--space-2); margin-top: var(--space-2); }
  code { flex: 1; min-width: 0; overflow-x: auto; white-space: nowrap; }
  .actions { display: flex; gap: var(--space-2); margin-top: var(--space-2); }
</style>
