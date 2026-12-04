<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Dialog from "./Dialog.svelte";
  let { open, running, rules = 0, onCancel, onQuit }: {
    open: boolean; running: number;
    /** Active watch rules, which stop while Persimmon is closed (spec D2). */
    rules?: number; onCancel: () => void; onQuit: () => void;
  } = $props();
  const question = $derived(
    running > 1 ? `${running} conversions are running. Quit and cancel them?${rules ? " Watch folders stop too." : ""}`
    : running === 1 ? `A conversion is running. Quit and cancel it?${rules ? " Watch folders stop too." : ""}`
    : "Watch folders stop while Persimmon is closed. Quit anyway?");
</script>

<Dialog {open} title="Quit Persimmon?" message={question} action="Quit" destructive {onCancel} onAction={onQuit} />
