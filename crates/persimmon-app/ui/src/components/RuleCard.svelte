<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- One watch rule (canvas "Watch folders"; spec D2; UI-08, UI-16): folded,
     one line with its chip and switch; open, its lines, its command and what
     you can do with it. -->
<script lang="ts">
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";
  import Icon from "./Icon.svelte";
  import RuleChip from "./RuleChip.svelte";
  import Switch from "./Switch.svelte";
  import { failedLine, ruleSummary, statusLine, stopped } from "../lib/watch";
  import type { RuleView } from "../lib/types";

  let { view, preset = null, expanded = false, onExpand = () => {}, onToggle, onCopy, onEdit, onScan, onRemove,
    onOpenPrivacy = () => {}, onChooseFolder = () => {}, onShowFailure = () => {} }: {
    view: RuleView;
    /** The rule's preset by name, if it has one. */
    preset?: string | null;
    expanded?: boolean; onExpand?: (open: boolean) => void;
    onToggle: (id: string, on: boolean) => void; onCopy: (id: string) => void;
    onEdit: (id: string) => void; onScan: (id: string) => void; onRemove: (id: string) => void;
    /** The fixes a stopped rule offers (UI-39). */
    onOpenPrivacy?: () => void; onChooseFolder?: (id: string) => void;
    /** History, searched for the file that last failed. */
    onShowFailure?: (name: string) => void;
  } = $props();
  let confirming = $state(false);
  /** Which fixes a stopped rule offers: none while it waits for its folder. */
  const fixes = $derived(view.status.state !== "unreadable" ? null
    : view.status.error.code === "UNSUPPORTED_INPUT" ? "privacy" : "retry");
  const failed = $derived(failedLine(view));
</script>

<article class="rule" aria-label="Watch rule for {view.folderLabel}">
  <div class="head">
    <span class="folder">{view.folderLabel}</span>
    <span class="summary" title={ruleSummary(view, preset)}>{ruleSummary(view, preset)}</span>
    <RuleChip {view} />
    <Switch checked={view.enabled} label="Watch {view.folderLabel}" onchange={(on) => onToggle(view.id, on)} />
    <button type="button" class="disclose" aria-expanded={expanded}
      aria-label="{expanded ? 'Hide' : 'Show'} details for {view.folderLabel}"
      onclick={() => onExpand(!expanded)}><span class="chev" class:open={expanded}>›</span></button>
  </div>
  {#if expanded}
    <div class="body">
      {#if stopped(view)}
        <p class="reason"><Icon name="error" size={14} /><span>{statusLine(view)}</span></p>
        {#if fixes}
          <div class="fixes" role="group" aria-label="Fix {view.folderLabel}">
            {#if fixes === "privacy"}
              <Button size="small" onclick={onOpenPrivacy}>Open Privacy & Security</Button>
            {:else}
              <Button size="small" onclick={() => onScan(view.id)}>Scan now</Button>
              <Button size="small" onclick={() => onChooseFolder(view.id)}>Choose another folder…</Button>
            {/if}
          </div>
        {/if}
      {/if}
      {#if failed && view.status.lastFailed}
        {@const name = view.status.lastFailed.name}
        <p class="reason"><Icon name="error" size={14} /><span>{failed}</span>
          <Button variant="text" size="small" onclick={() => onShowFailure(name)}>Show in History</Button></p>
      {/if}
      {#if view.status.note}<p class="note">{view.status.note}</p>{/if}
      <div class="command">
        <code class="ellipsis" title={view.command}>{view.command}</code>
        <Button variant="text" size="small" ariaLabel="Copy the command for {view.folderLabel}" onclick={() => onCopy(view.id)}>Copy</Button>
      </div>
      <div class="actions">
        <Button variant="text" size="small" ariaLabel="Edit the rule for {view.folderLabel}" onclick={() => onEdit(view.id)}>Edit</Button>
        <Button variant="text" size="small" ariaLabel="Scan now: {view.folderLabel}" disabled={!view.enabled}
          title={view.enabled ? undefined : "Turn the rule on to scan"} onclick={() => onScan(view.id)}>Scan now</Button>
        <Button variant="text" size="small" ariaLabel="Remove the rule for {view.folderLabel}" onclick={() => (confirming = true)}>Remove</Button>
      </div>
    </div>
  {/if}
  <Dialog open={confirming} title="Stop watching {view.folderLabel}?" message="Files there stay as they are."
    action="Stop watching" destructive onCancel={() => (confirming = false)}
    onAction={() => { confirming = false; onRemove(view.id); }} />
</article>

<style>
  .rule { border-bottom: 1px solid var(--line); padding: var(--space-3) var(--space-4); }
  .head { display: flex; align-items: center; gap: var(--space-3); min-width: 0; }
  .folder { font-weight: 600; white-space: nowrap; }
  .summary {
    flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    font-family: var(--font-data); font-size: var(--text-meta); color: var(--muted);
  }
  .disclose {
    display: inline-flex; align-items: center; justify-content: center; width: 24px; height: 24px; padding: 0;
    font: inherit; color: var(--muted); background: transparent; border: 0; border-radius: var(--radius-control); cursor: pointer;
  }
  .disclose:hover { box-shadow: inset 0 0 0 999px var(--hover); }
  .disclose:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  .chev { display: inline-block; transition: transform var(--duration-fast) var(--ease-standard); }
  .chev.open { transform: rotate(90deg); }
  @media (prefers-reduced-motion: reduce) { .chev { transition: none; } }
  .body { margin-top: var(--space-1); }
  .reason, .note { margin: var(--space-1) 0 0; font-size: var(--text-meta); }
  .reason { display: flex; align-items: center; gap: var(--space-1); color: var(--text); }
  .reason :global(svg) { flex-shrink: 0; color: var(--error-text); }
  .note { color: var(--muted); }
  .fixes { display: flex; gap: var(--space-2); margin-top: var(--space-2); }
  .command { display: flex; align-items: center; gap: var(--space-2); margin-top: var(--space-2); }
  code { font-family: var(--font-data); font-size: var(--text-meta); color: var(--muted); }
  .ellipsis { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .actions { display: flex; gap: var(--space-2); margin-top: var(--space-2); }
</style>
