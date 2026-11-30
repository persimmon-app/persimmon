<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Button from "./Button.svelte";
  let { version, onLicences, onSources }: { version: string; onLicences: () => Promise<boolean>; onSources: () => void } = $props();
  let missing = $state(false);
</script>

<section aria-labelledby="about-title">
  <h2 id="about-title">About & licences</h2>
  <p>Persimmon <span class="data">{version}</span></p>
  <p>GPL-3.0-or-later</p>
  <Button size="toolbar" onclick={async () => { missing = !(await onLicences()); }}>Licences…</Button>
  {#if missing}<p class="hint">The full licence list comes with the released app.</p>{/if}
  <Button size="toolbar" onclick={onSources}>Source code…</Button>
  <p class="hint">The sources of FFmpeg, libvips and the libraries they use, with FFmpeg's configure line, are attached to this version's release.</p>
</section>

<style>
  h2 { margin: 0 0 var(--space-4); font-size: var(--text-section); font-weight: 600; }
  .data { font-family: var(--font-data); }
  .hint { color: var(--muted); font-size: var(--text-meta); }
</style>
