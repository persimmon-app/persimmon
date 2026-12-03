<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Watch folders' toolbar (UI-06): New rule where the queue has Add files,
     notifications when they're off, and the rules' summary. -->
<script lang="ts">
  import ToolbarShell from "./ToolbarShell.svelte";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  let { summary, notificationsOff, onNew, onOpenNotifications }: {
    summary: string; notificationsOff: boolean; onNew: () => void; onOpenNotifications: () => void;
  } = $props();
</script>

<ToolbarShell>
  <Button size="toolbar" onclick={onNew} title="New watch rule (⇧⌘N)"><Icon name="add" size={14} /> New rule…</Button>
  <span class="spacer"></span>
  {#if notificationsOff}
    <Button variant="text" size="small" title="Open System Settings → Notifications" onclick={onOpenNotifications}><Icon name="warning" size={14} /> Notifications are off</Button>
  {/if}
  <span class="summary">{summary}</span>
</ToolbarShell>

<style>
  .spacer { flex: 1; }
  .summary { font-family: var(--font-data); font-size: var(--text-meta); color: var(--muted); white-space: nowrap; }
</style>
