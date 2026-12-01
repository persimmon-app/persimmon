<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The one card that introduces the wheel (UI-44, the First run artboard):
     on first run, or as a tip for someone who had Persimmon before it. It
     says before it happens that macOS will ask about notifications (UI-38),
     and after an answer says what happened and where to change it. -->
<script lang="ts">
  import { slide } from "svelte/transition";
  import Button from "./Button.svelte";
  import { ms } from "../lib/motion";

  let { variant, onTurnOn, onNotNow }: {
    variant: "first-run" | "upgrade"; onTurnOn: () => void; onNotNow: () => void;
  } = $props();
  let answer: "on" | "later" | null = $state(null);
  let said: HTMLParagraphElement | undefined = $state();
  $effect(() => { if (answer) said?.focus(); });
  const title = $derived(variant === "first-run" ? "You don’t have to open this window" : "New: the format wheel");
</script>

<section class="card" aria-label={title}>
  {#if answer === null}
    <div transition:slide={{ duration: ms("--duration-base") }}>
      <h2>{title}</h2>
      <p class="sub">Hold ⇧ while dragging files and pick a format at the pointer.</p>
      <div class="actions">
        <Button variant="primary" onclick={() => { onTurnOn(); answer = "on"; }}>Turn on the wheel</Button>
        <Button variant="text" onclick={() => { onNotNow(); answer = "later"; }}>Not now</Button>
      </div>
      <p class="notice">Turning it on asks once to send notifications.</p>
    </div>
  {:else}
    <p class="said" role="status" tabindex="-1" bind:this={said}>
      {answer === "on" ? "The wheel is on. Try it: hold ⇧ while dragging a file from Finder." : "You can turn it on later in Settings → Finder & menus."}
    </p>
  {/if}
</section>

<style>
  .card {
    max-width: 640px; margin: var(--space-6) auto 0; padding: var(--space-4) var(--space-5);
    border: 1px solid var(--accent); border-radius: var(--radius-card); background: var(--accent-tint);
  }
  h2 { margin: 0 0 var(--space-1); font-size: var(--text-row); font-weight: 600; color: var(--text); }
  .sub { margin: 0 0 var(--space-3); color: var(--text); }
  .actions { display: flex; gap: var(--space-2); margin-bottom: var(--space-2); }
  .notice { margin: 0; font-size: var(--text-meta); color: var(--muted); }
  .said { margin: 0; font-weight: 600; color: var(--text); }
  .said:focus { outline: none; }
  .said:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
</style>
