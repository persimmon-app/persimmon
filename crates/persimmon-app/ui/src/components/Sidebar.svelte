<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The sidebar's modes (canvas "macOS — Main window"): how new files become rows. -->
<script lang="ts">
  import { type IconName } from "./Icon.svelte";
  import SidebarItem from "./SidebarItem.svelte";
  import PresetList from "./PresetList.svelte";
  import { nextRadio } from "../lib/radio";
  import type { PresetView, QueueMode } from "../lib/types";

  let { mode, onMode, preset = null, presets = [], onPreset = () => {}, view = "queue", onHistory = () => {}, onWatch = () => {}, watchBadge = 0 }: {
    mode: QueueMode; onMode: (m: QueueMode) => void;
    preset?: string | null; presets?: PresetView[]; onPreset?: (id: string) => void;
    view?: "queue" | "history" | "watch"; onHistory?: () => void;
    /** Watch folders (spec D2), badged with the number of active rules. */
    onWatch?: () => void; watchBadge?: number;
  } = $props();
  const modes: { id: QueueMode; label: string; key: string; icon: IconName }[] = [
    { id: "convert", label: "Convert", key: "⌃⌘1", icon: "convert" },
    { id: "compress", label: "Compress", key: "⌃⌘2", icon: "compress" },
    { id: "extract", label: "Extract", key: "⌃⌘3", icon: "extract" },
    { id: "combine", label: "Combine", key: "⌃⌘4", icon: "combine" },
  ];
  /** The active preset's name, for the checked mode's label (UI-05). */
  const presetName = $derived(presets.find((p) => p.id === preset)?.name ?? null);
  /** One tab stop for the group: the checked mode, or the current one
   * while a preset is active. The arrow keys move and select (macOS). */
  const buttons: { focus(): void }[] = $state([]);
  function key(e: KeyboardEvent, from: QueueMode) {
    const to = nextRadio(modes.map((m) => m.id), from, e.key) as QueueMode | null;
    if (!to) return;
    e.preventDefault(); e.stopPropagation();
    onMode(to);
    buttons[modes.findIndex((m) => m.id === to)]?.focus();
  }
</script>

<nav class="sidebar" aria-label="Sidebar">
  <p class="label" id="mode-label">MODE</p>
  <div role="radiogroup" aria-labelledby="mode-label">
    {#each modes as m, i (m.id)}
      <SidebarItem role="radio" ariaChecked={mode === m.id} current={mode === m.id && !preset && view === "queue"} quiet={mode === m.id}
        ariaLabel={mode === m.id && presetName ? `${m.label} · ${presetName}` : undefined}
        tabindex={mode === m.id ? 0 : -1} bind:this={buttons[i]} onkeydown={(e) => key(e, m.id)}
        icon={m.icon} label={m.label} shortcut={m.key} showShortcut={false} onclick={() => onMode(m.id)} />
    {/each}
  </div>
  {#if presets.length}<PresetList {presets} active={preset} {onPreset} inFront={view === "queue"} />{/if}
  <p class="label">AUTOMATION</p>
  <SidebarItem ariaPressed={view === "watch"} current={view === "watch"} onclick={onWatch} icon="watch" label="Watch folders"
    badge={watchBadge > 0 ? { value: watchBadge, label: `${watchBadge} active` } : undefined} />
  <SidebarItem ariaPressed={view === "history"} current={view === "history"} onclick={onHistory} icon="history" label="History" />
</nav>

<style>
  .sidebar { width: var(--sidebar); flex-shrink: 0; overflow-y: auto; padding: 0 var(--space-3) var(--space-4); border-right: 1px solid var(--line); background: var(--surface); }
  .label { margin: var(--space-4) var(--space-2) var(--space-2); font-size: var(--text-label); font-weight: 500; letter-spacing: 0.14em; color: var(--faint); }
</style>
