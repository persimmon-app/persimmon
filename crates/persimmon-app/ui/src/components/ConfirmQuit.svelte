<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Button from "./Button.svelte";
  let { open, running, rules = 0, onCancel, onQuit }: {
    open: boolean; running: number;
    /** Active watch rules, which stop while Persimmon is closed (spec D2). */
    rules?: number; onCancel: () => void; onQuit: () => void;
  } = $props();
  const question = $derived(
    running > 1 ? `${running} conversions are running. Quit and cancel them?${rules ? " Watch folders stop too." : ""}`
    : running === 1 ? `A conversion is running. Quit and cancel it?${rules ? " Watch folders stop too." : ""}`
    : "Watch folders stop while Persimmon is closed. Quit anyway?");
  let dialog: HTMLDialogElement | undefined = $state();
  $effect(() => {
    if (!dialog) return;
    if (open && !dialog.open) dialog.showModal();
    if (!open && dialog.open) dialog.close();
  });
</script>

<dialog bind:this={dialog} oncancel={(e) => { e.preventDefault(); onCancel(); }} aria-labelledby="quit-title">
  <p id="quit-title">{question}</p>
  <div class="buttons">
    <Button size="toolbar" onclick={onCancel}>Cancel</Button>
    <Button variant="destructive" size="toolbar" onclick={onQuit}>Quit</Button>
  </div>
</dialog>

<style>
  dialog {
    background: var(--surface); color: var(--text);
    border: 1px solid var(--line); border-radius: var(--radius-card);
    padding: var(--space-5); max-width: 360px;
  }
  dialog::backdrop { background: var(--backdrop); }
  p { margin: 0 0 var(--space-4); }
  .buttons { display: flex; justify-content: flex-end; gap: var(--space-2); }
</style>
