<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Settings → Finder & menus (spec D3): where Finder's two Services are, and how to show or hide them. -->
<script lang="ts">
  import Button from "./Button.svelte";
  import Switch from "./Switch.svelte";
  let { onShortcuts, wheel, onWheel }: { onShortcuts: () => void; wheel: boolean; onWheel: (on: boolean) => void } = $props();
</script>

<section aria-labelledby="finder-title">
  <h2 id="finder-title">Finder & menus</h2>
  <div class="wheel">
    <div>
      <p class="name">The format wheel</p>
      <p class="what">Hold ⇧ while dragging files anywhere to pick a format at the pointer.</p>
      <p class="what">It needs no Accessibility or Input Monitoring access. The first time you turn it on, macOS asks whether Persimmon may send notifications, so a conversion that fails while the window is closed can tell you.</p>
    </div>
    <Switch checked={wheel} label="The format wheel" text={wheel ? "ON" : "OFF"} onchange={onWheel} />
  </div>
  <p>In Finder, select files or folders, then right-click → Services → Convert with Persimmon or Open in Persimmon.</p>
  <dl>
    <dt>Convert with Persimmon</dt>
    <dd>Shows the format wheel at the pointer, for the selected files.</dd>
    <dt>Open in Persimmon</dt>
    <dd>Adds the files to the queue and brings the window forward.</dd>
  </dl>
  <p>To show or hide them: System Settings → Keyboard → Keyboard Shortcuts → Services.</p>
  <Button size="toolbar" onclick={onShortcuts}>Open Keyboard Shortcuts…</Button>
</section>

<style>
  h2 { margin: 0 0 var(--space-4); font-size: var(--text-section); font-weight: 600; }
  p, dd { max-width: 52ch; color: var(--text); }
  dl { margin: var(--space-3) 0; }
  dt { font-weight: 600; margin-top: var(--space-2); }
  dd { margin: var(--space-1) 0 0; color: var(--muted); }
  .wheel { display: flex; align-items: flex-start; gap: var(--space-4); margin-bottom: var(--space-5); }
  .wheel p { margin: 0; }
  .name { font-weight: 600; }
  .what { color: var(--muted); margin-top: var(--space-1) !important; }
</style>
