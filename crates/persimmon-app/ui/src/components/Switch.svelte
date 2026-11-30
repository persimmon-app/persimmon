<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The switch (UI-02, the Interaction-States artboard): the canvas's pill.
     Its accessible name is `label`; `text`, if given, shows beside the pill
     (the rule card's ACTIVE / PAUSED until UI-08). -->
<script lang="ts">
  let { checked, label, text, disabled = false, onchange }: {
    checked: boolean; label: string; text?: string; disabled?: boolean;
    onchange: (checked: boolean) => void;
  } = $props();
  function flip() { if (!disabled) onchange(!checked); }
  /** Space toggles on key down, as the system's switches do; the default
   * (a click on key up) is stopped on both keys so it toggles once. */
  function key(e: KeyboardEvent) {
    if (e.key !== " ") return;
    e.preventDefault();
    if (e.type === "keydown" && !e.repeat) flip();
  }
</script>

<button type="button" role="switch" aria-checked={checked} aria-label={label} class:on={checked} {disabled}
  onclick={flip} onkeydown={key} onkeyup={key}>
  <span class="pill"><span class="knob"></span></span>
  {#if text}<span class="text">{text}</span>{/if}
</button>

<style>
  button {
    display: inline-flex; align-items: center; gap: var(--space-2); padding: 0;
    font: inherit; background: transparent; border: 0; border-radius: var(--radius-chip); cursor: pointer;
  }
  .pill {
    display: flex; align-items: center; width: 38px; height: 22px; box-sizing: border-box;
    border: 1px solid var(--control-border); border-radius: var(--radius-chip); background: var(--raised);
    transition: background-color var(--duration-fast) var(--ease-standard), box-shadow var(--duration-fast) var(--ease-standard);
  }
  .knob {
    width: 16px; height: 16px; margin: 0 2px; border-radius: 50%; background: var(--faint);
    transition: transform var(--duration-base) var(--ease-standard);
  }
  .on .pill { background: var(--accent); border-color: transparent; }
  .on .knob { background: var(--on-accent); transform: translateX(16px); }
  button:hover:not(:disabled) .pill { box-shadow: inset 0 0 0 999px var(--hover); }
  button:active:not(:disabled) .pill { box-shadow: inset 0 0 0 999px var(--pressed); }
  .on:hover:not(:disabled) .pill { box-shadow: inset 0 0 0 999px var(--fill-hover); }
  .on:active:not(:disabled) .pill { box-shadow: inset 0 0 0 999px var(--fill-pressed); }
  button:focus-visible { outline: none; }
  button:focus-visible .pill { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  button:disabled { opacity: 0.4; cursor: default; }
  .text { font-family: var(--font-data); font-size: var(--text-label); letter-spacing: 0.08em; color: var(--muted); }
  .on .text { color: var(--accent-text); }
</style>
