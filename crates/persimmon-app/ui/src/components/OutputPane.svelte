<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Settings → Output (spec D3): where converted files go, and the fallback. -->
<script lang="ts">
  import Button from "./Button.svelte";
  import type { SettingsView } from "../lib/types";

  let { settings, onBeside, onChooseFolder, onChooseFallback }: {
    settings: SettingsView; onBeside: () => void; onChooseFolder: () => void; onChooseFallback: () => void;
  } = $props();
  const folder = $derived(settings.output.mode === "folder");
</script>

<section aria-labelledby="output-title">
  <h2 id="output-title">Output</h2>
  <fieldset>
    <legend>Save converted files</legend>
    <!-- A radio only shows what the settings say: a click asks for the
         change (a folder panel the user may cancel), and the ticked radio
         follows the settings that come back. -->
    <label><input type="radio" name="output" checked={!folder} aria-describedby="output-beside-what"
      onclick={(e) => { e.preventDefault(); if (folder) onBeside(); }} /> Beside the original</label>
    <p class="what" id="output-beside-what">Each file is saved next to the one it came from.</p>
    <label class="folder">
      <input type="radio" name="output" checked={folder} aria-describedby="output-folder-what"
        onclick={(e) => { e.preventDefault(); onChooseFolder(); }} /> In a folder:
      {#if folder}<span class="path">{settings.outputLabel}</span>{/if}
      <Button size="small" ariaLabel="Choose output folder" onclick={onChooseFolder}>Choose…</Button>
    </label>
    <p class="what" id="output-folder-what">Everything goes to one folder you choose.</p>
  </fieldset>
  <fieldset>
    <legend>When the original's folder can't be written, save to</legend>
    <div class="fallback">
      <span class="path">{settings.fallbackLabel}</span>
      <Button size="small" ariaLabel="Change fallback folder" onclick={onChooseFallback}>Change…</Button>
    </div>
    <p class="hint">Files from the Photos library, Mail or a read-only disk can't be saved beside the original. Persimmon saves them here and says so on the row.</p>
  </fieldset>
</section>

<style>
  h2 { margin: 0 0 var(--space-4); font-size: var(--text-section); font-weight: 600; }
  fieldset { border: 0; padding: 0; margin: 0 0 var(--space-5); }
  legend { font-size: var(--text-label); font-weight: 500; letter-spacing: 0.14em; text-transform: uppercase; color: var(--faint); margin-bottom: var(--space-2); }
  label { display: flex; align-items: center; gap: var(--space-2); }
  .what { margin: var(--space-1) 0 var(--space-3) 24px; font-size: var(--text-meta); color: var(--muted); }
  .fallback { display: flex; align-items: center; gap: var(--space-2); }
  .path { font-family: var(--font-data); font-size: var(--text-meta); color: var(--text); }
  .hint { color: var(--muted); font-size: var(--text-meta); margin: var(--space-2) 0 0; }
  input:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
</style>
