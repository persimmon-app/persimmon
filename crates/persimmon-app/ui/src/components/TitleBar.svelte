<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The unified title bar (UI-13, D6, DD-70; the canvas's 48 px bar): it
     drags and double-click zooms the window, keeps the traffic lights'
     corner clear, centres the title, and puts Settings one click away. -->
<script lang="ts">
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  let { onSettings }: { onSettings: () => void } = $props();
</script>

<header class="titlebar" data-tauri-drag-region>
  <span class="title" data-tauri-drag-region>Persimmon</span>
  <span class="gear">
    <Button variant="text" size="small" ariaLabel="Settings" title="Settings (⌘,)" onclick={onSettings}><Icon name="settings" size={16} /></Button>
  </span>
</header>

<style>
  .titlebar {
    height: var(--titlebar); box-sizing: border-box; flex-shrink: 0; position: relative;
    display: flex; align-items: center; justify-content: center;
    padding: 0 var(--space-3) 0 80px;
    border-bottom: 1px solid var(--line); background: var(--surface);
    -webkit-user-select: none; user-select: none;
  }
  .title { font-size: var(--text-row); font-weight: 600; color: var(--muted); }
  .gear { position: absolute; right: var(--space-3); top: 50%; transform: translateY(-50%); display: flex; }
</style>
