<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Settings → Finder & menus (spec D3, UI-43): Finder's two Services and how
     to show or hide them, then the ⇧-drag wheel's switch — two groups, each
     under its own heading. -->
<script lang="ts">
  import Button from "./Button.svelte";
  import Switch from "./Switch.svelte";
  let { onShortcuts, wheel, onWheel }: { onShortcuts: () => void; wheel: boolean; onWheel: (on: boolean) => void } = $props();
</script>

<section aria-labelledby="finder-title">
  <h2 id="finder-title">Finder & menus</h2>

  <section class="group" aria-labelledby="finder-menu">
    <h3 id="finder-menu">Finder’s right-click menu</h3>
    <p>In Finder, select files or folders, then right-click → Services:</p>
    <dl>
      <dt>Convert with Persimmon</dt>
      <dd>Shows the format wheel at the pointer, for the selected files.</dd>
      <dt>Open in Persimmon</dt>
      <dd>Adds the files to the queue and brings the window forward.</dd>
    </dl>
    <p>To show, hide or give them a shortcut:</p>
    <Button size="toolbar" onclick={onShortcuts}>Open Keyboard Shortcuts…</Button>
  </section>

  <section class="group" aria-labelledby="finder-wheel">
    <h3 id="finder-wheel">The ⇧-drag wheel</h3>
    <div class="row">
      <span class="name" aria-hidden="true">Show the wheel when I ⇧-drag</span>
      <Switch checked={wheel} label="Show the wheel when I ⇧-drag" text={wheel ? "ON" : "OFF"} onchange={onWheel} />
    </div>
    <p class="what">Hold ⇧ while dragging files anywhere and the formats they can become appear at the pointer. This switch is only for the drag: Finder’s Convert with Persimmon shows the wheel either way.</p>
    <p class="what">It needs no Accessibility or Input Monitoring access. The first time you turn it on, macOS asks whether Persimmon may send notifications, so a conversion that fails while the window is closed can tell you.</p>
  </section>
</section>

<style>
  h2 { margin: 0 0 var(--space-4); font-size: var(--text-section); font-weight: 600; }
  .group { margin-bottom: var(--space-6); }
  h3 {
    margin: 0 0 var(--space-2); font-size: var(--text-label); font-weight: 500;
    letter-spacing: 0.14em; text-transform: uppercase; color: var(--faint);
  }
  p, dd { max-width: 52ch; color: var(--text); }
  p { margin: 0 0 var(--space-2); }
  dl { margin: var(--space-2) 0 var(--space-3); }
  dt { font-weight: 600; margin-top: var(--space-2); }
  dd { margin: var(--space-1) 0 0; color: var(--muted); }
  .row { display: flex; align-items: center; justify-content: space-between; gap: var(--space-4); max-width: 52ch; margin-bottom: var(--space-2); }
  .name { font-weight: 600; }
  .what { color: var(--muted); }
</style>
