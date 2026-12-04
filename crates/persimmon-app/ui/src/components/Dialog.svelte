<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Every question the app asks (UI-28): a title, what it means, a safe
     Cancel that holds focus (so Return takes it) and the answer, red-outlined
     when it can't be taken back. Esc cancels; focus goes back where it was. -->
<script lang="ts" module>
  let next = 0;
</script>

<script lang="ts">
  import Button from "./Button.svelte";

  let { open, title, message, cancel = "Cancel", action, destructive = false, onCancel, onAction }: {
    open: boolean; title: string; message?: string; cancel?: string; action: string;
    destructive?: boolean; onCancel: () => void; onAction: () => void;
  } = $props();
  const id = `dialog-${next++}`;
  let dialog: HTMLDialogElement | undefined = $state();
  let safe: HTMLDivElement | undefined = $state();
  let before: HTMLElement | null = null;
  $effect(() => {
    if (!dialog) return;
    if (open && !dialog.open) {
      before = document.activeElement as HTMLElement | null;
      dialog.showModal();
      safe?.querySelector("button")?.focus();
    }
    if (!open && dialog.open) {
      dialog.close();
      before?.focus();
      before = null;
    }
  });
</script>

<dialog bind:this={dialog} aria-labelledby={id} oncancel={(e) => { e.preventDefault(); onCancel(); }}>
  <h2 {id}>{title}</h2>
  {#if message}<p>{message}</p>{/if}
  <div class="buttons">
    <div class="safe" bind:this={safe}><Button size="toolbar" onclick={onCancel}>{cancel}</Button></div>
    <Button variant={destructive ? "destructive" : "primary"} size="toolbar" onclick={onAction}>{action}</Button>
  </div>
</dialog>

<style>
  dialog {
    background: var(--surface); color: var(--text);
    border: 1px solid var(--line); border-radius: var(--radius-card);
    padding: var(--space-5); max-width: 380px;
  }
  dialog::backdrop { background: var(--backdrop); }
  h2 { margin: 0; font-size: var(--text-row); font-weight: 600; }
  p { margin: var(--space-2) 0 0; font-size: var(--text-meta); color: var(--muted); }
  .buttons { display: flex; justify-content: flex-end; gap: var(--space-2); margin-top: var(--space-4); }
  .safe { display: contents; }
</style>
