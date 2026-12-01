<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The sidebar's presets (spec D4): ⌘1–⌘9, active for new files. -->
<script lang="ts">
  import SidebarItem from "./SidebarItem.svelte";
  import type { PresetView } from "../lib/types";
  import { nextRadio } from "../lib/radio";
  let { presets, active, onPreset, inFront = true }: {
    presets: PresetView[]; active: string | null; onPreset: (id: string) => void;
    /** The queue is the view: the active preset is current, else quiet. */
    inFront?: boolean;
  } = $props();

  /** One tab stop: the active preset, else the first. Arrows move and
   * select, as the modes above do. */
  const stop = $derived(presets.some((p) => p.id === active) ? active : (presets[0]?.id ?? null));
  const buttons: { focus(): void }[] = $state([]);
  function key(e: KeyboardEvent, from: string) {
    const to = nextRadio(presets.map((p) => p.id), from, e.key);
    if (!to) return;
    e.preventDefault(); e.stopPropagation();
    onPreset(to);
    buttons[presets.findIndex((p) => p.id === to)]?.focus();
  }
</script>

<p class="label" id="presets-label">PRESETS</p>
<div role="radiogroup" aria-labelledby="presets-label">
  {#each presets as p, i (p.id)}
    <SidebarItem role="radio" ariaChecked={active === p.id} current={active === p.id && inFront} quiet={active === p.id}
      tabindex={stop === p.id ? 0 : -1} bind:this={buttons[i]} onkeydown={(e) => key(e, p.id)}
      label={p.name} title="{p.name} ({p.command})" shortcut={p.shortcut ? `⌘${p.shortcut}` : undefined}
      onclick={() => onPreset(p.id)} />
  {/each}
</div>

<style>
  .label { margin: var(--space-4) var(--space-2) var(--space-2); font-size: var(--text-label); font-weight: 500; letter-spacing: 0.14em; color: var(--faint); }
</style>
