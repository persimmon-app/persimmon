<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import type { SettingsView } from "../lib/types";
  let { settings, onDropWindow, onStartAtLogin = () => {}, loginError = null }: {
    settings: SettingsView; onDropWindow: (on: boolean) => void;
    /** Start at login (spec D2): Persimmon opens with no window and its rules run. */
    onStartAtLogin?: (on: boolean) => void; loginError?: string | null;
  } = $props();
</script>

<section aria-labelledby="general-title">
  <h2 id="general-title">General</h2>
  <div class="option">
    <label><input type="checkbox" aria-describedby="general-drop-what" checked={settings.dropWindow} onchange={(e) => onDropWindow(e.currentTarget.checked)} /> Open the drop window at launch</label>
    <p class="what" id="general-drop-what">A small window that stays on top, for dropping files without opening this one.</p>
  </div>
  <div class="option">
    <label><input type="checkbox" aria-describedby="general-login-what" checked={settings.startAtLogin} onchange={(e) => onStartAtLogin(e.currentTarget.checked)} /> Start at login</label>
    <p class="what" id="general-login-what">Persimmon opens hidden when you log in, so watch rules keep working.</p>
    {#if loginError}<p class="error">{loginError}</p>{/if}
  </div>
</section>

<style>
  h2 { margin: 0 0 var(--space-4); font-size: var(--text-section); font-weight: 600; }
  .option { margin-bottom: var(--space-4); }
  label { display: flex; align-items: center; gap: var(--space-2); }
  .what, .error { margin: var(--space-1) 0 0 24px; font-size: var(--text-meta); max-width: 52ch; }
  .what { color: var(--muted); }
  .error { color: var(--error-text); }
  input:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
</style>
