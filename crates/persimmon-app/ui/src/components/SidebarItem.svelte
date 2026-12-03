<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- One sidebar entry (UI-02, the Interaction-States artboard): hover, press,
     focus and current. The shortcut shows beside the label and in the title
     until the Convert menu carries it (UI-25). -->
<script lang="ts">
  import Icon, { type IconName } from "./Icon.svelte";

  let { icon, label, title, current, quiet = false, ariaLabel, shortcut, showShortcut = true, badge, onclick, onkeydown, tabindex, role, ariaChecked, ariaPressed }: {
    /** None for a preset, which has no glyph of its own. */
    icon?: IconName; label: string;
    /** Defaults to "label (shortcut)"; a preset shows its command instead. */
    title?: string; current: boolean;
    /** Current, but not where the eye should go: the mode while a preset
     * or another view is in front (UI-05). */
    quiet?: boolean;
    /** When the visible label says less than the item is. */
    ariaLabel?: string;
    shortcut?: string;
    /** Beside the label, or (UI-25, the modes) in the title alone. */
    showShortcut?: boolean;
    badge?: { value: number; label: string };
    onclick: () => void; onkeydown?: (e: KeyboardEvent) => void;
    tabindex?: number; role?: "radio"; ariaChecked?: boolean; ariaPressed?: boolean;
  } = $props();
  let el: HTMLButtonElement | undefined = $state();
  /** For `bind:this`: the sidebar moves focus along its radio group. */
  export function focus(): void { el?.focus(); }
</script>

<button bind:this={el} type="button" class:current class:quiet={quiet && !current} aria-label={ariaLabel} {role} {tabindex} aria-checked={ariaChecked} aria-pressed={ariaPressed}
  title={title ?? (shortcut ? `${label} (${shortcut})` : undefined)} {onclick} {onkeydown}>
  {#if icon}<Icon name={icon} size={16} />{/if} <span class="label">{label}</span>
  {#if shortcut && showShortcut}<span class="key">{shortcut}</span>{/if}
  {#if badge}<span class="badge" aria-label={badge.label}>{badge.value}</span>{/if}
</button>

<style>
  button {
    width: 100%; height: 30px; display: flex; align-items: center; gap: var(--space-2);
    font: inherit; font-size: var(--text-row); color: var(--muted); text-align: left;
    background: transparent; border: 0; border-radius: var(--radius-control); padding: 0 var(--space-2);
    cursor: pointer;
    transition: box-shadow var(--duration-fast) var(--ease-standard), color var(--duration-fast) var(--ease-standard);
  }
  button:hover { box-shadow: inset 0 0 0 999px var(--hover); }
  button:active { box-shadow: inset 0 0 0 999px var(--pressed); }
  button.current { background: var(--accent-tint); color: var(--accent-text); font-weight: 600; }
  button.quiet { background: var(--selected-bg); color: var(--text); font-weight: 600; }
  button:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  .label { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .key { margin-left: auto; font-family: var(--font-data); font-size: var(--text-label); font-weight: 400; color: var(--faint); }
  button.current .key { color: inherit; }
  .badge { margin-left: auto; font-family: var(--font-data); font-size: var(--text-label); color: var(--muted); border: 1px solid var(--line); border-radius: var(--radius-badge); padding: 0 6px; }
</style>
