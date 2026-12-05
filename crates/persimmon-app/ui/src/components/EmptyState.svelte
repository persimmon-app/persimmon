<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The empty queue (the First run and Modes artboards): what a drop will do
     in this mode, and the three ways in. -->
<script lang="ts">
  import Button from "./Button.svelte";
  import Mark from "./Mark.svelte";
  import type { QueueMode } from "../lib/types";
  let { mode, onAdd, onInstallHelp }: { mode: QueueMode; onAdd: () => void; onInstallHelp: () => void } = $props();
  /** Spec D3: each mode's headline and subline. */
  const LINES: Record<QueueMode, [string, string]> = {
    convert: ["Drop files to convert", "Each file can become a different format. A folder adds the files inside it."],
    compress: ["Drop files to compress", "Each result is kept only if it’s smaller."],
    extract: ["Drop archives to extract", "ZIP, TAR, 7z and RAR. Nothing is written outside its folder."],
    combine: ["Drop files to combine", "Images and PDFs become one PDF; anything goes into an archive."],
  };
  const lines = $derived(LINES[mode]);
</script>

<div class="empty">
  <div class="zone">
    <span class="mark"><Mark size={46} /></span>
    <p class="title">{lines[0]}</p>
    <p class="sub">{lines[1]}</p>
    <Button onclick={onAdd}>Choose files… <span class="key">⌘O</span></Button>
    <p class="panel">Or use the drop window, ⌥⌘D.</p>
  </div>
  <p class="label">THREE WAYS IN — ALL THE SAME ENGINE</p>
  <div class="cards">
    <div class="card">
      <p class="card-title">⇧ Drag & hold</p>
      <p>Pick a format at the pointer without leaving Finder.</p>
    </div>
    <div class="card">
      <p class="card-title">Right-click</p>
      <p>Services → Convert with Persimmon.</p>
    </div>
    <div class="card">
      <p class="card-title">Terminal</p>
      <p class="cmd">prsm convert a.mov --to mp4</p>
      <Button variant="text" size="small" onclick={onInstallHelp}>How to install prsm</Button>
    </div>
  </div>
</div>

<style>
  .empty { padding: var(--space-6); max-width: 640px; margin: 0 auto; }
  .zone {
    display: flex; flex-direction: column; align-items: center; gap: var(--space-2);
    padding: var(--space-6) var(--space-5); border: 1.5px dashed var(--control-border);
    border-radius: var(--radius-card); color: var(--muted); text-align: center;
  }
  .mark { color: var(--faint); margin-bottom: var(--space-2); }
  .title { margin: 0; font-size: var(--text-section); font-weight: 600; color: var(--text); }
  .sub { margin: 0 0 var(--space-3); }
  .panel { margin: var(--space-1) 0 0; font-size: var(--text-meta); }
  .key { font-family: var(--font-data); font-size: var(--text-label); color: var(--faint); margin-left: var(--space-1); }
  .label { margin: var(--space-6) 0 var(--space-3); font-size: var(--text-label); font-weight: 500; letter-spacing: 0.14em; color: var(--faint); }
  .cards { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: var(--space-3); }
  .card { padding: var(--space-4); border: 1px solid var(--line); border-radius: var(--radius-card); background: var(--surface); color: var(--muted); }
  .card p { margin: 0 0 var(--space-1); }
  .card-title { color: var(--text); font-weight: 600; }
  .cmd { font-family: var(--font-data); font-size: var(--text-meta); color: var(--text); }
</style>
