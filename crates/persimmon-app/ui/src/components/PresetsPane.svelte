<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Settings → Presets (spec D4): the list and the editor, with the prsm line. -->
<script lang="ts">
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";
  import { tick } from "svelte";
  import { commandLine } from "../lib/command";
  import { exampleLine } from "../lib/presets";
  import type { FormatId, JobOptions, PresetView, QueueMode } from "../lib/types";

  type Draft = { id: string; name: string; builtin: boolean; mode: QueueMode; target: FormatId | null; options: JobOptions };
  let { presets, hardware = null, onSave, onDelete, onDirty = () => {} }: {
    presets: PresetView[];
    /** This Mac's hardware encoders (Engines); null until known. */
    hardware?: string[] | null;
    onSave: (p: Draft) => Promise<string | null>;
    onDelete: (id: string) => Promise<string | null>;
    /** Whether the open preset has edits not saved (UI-19). */
    onDirty?: (dirty: boolean) => void;
  } = $props();

  const blank = (): Draft => ({ id: "", name: "", builtin: false, mode: "convert", target: "jpeg",
    options: { quality: null, preset: null, pages: null, maxSize: null, stripMetadata: false, hardware: false } });
  let draft: Draft | null = $state(null);
  /** The open preset as it was opened, to tell an edit and to revert to. */
  let base: string | null = $state(null);
  let error: string | null = $state(null);
  let copied = $state(false);
  /** Where to go once the edits are discarded; null while not asking. */
  let leaving: (() => void) | null = $state(null);
  let deleting = $state(false);

  const targetsFor: Record<QueueMode, FormatId[]> = {
    convert: ["jpeg", "png", "webp", "avif", "tiff", "pdf", "mp4", "webm", "mov", "gif", "mp3", "m4a", "wav", "flac", "opus"],
    compress: [], extract: [], combine: ["pdf", "zip", "tar.gz"],
  };
  const builtins = $derived(presets.filter((p) => p.builtin));
  const mine = $derived(presets.filter((p) => !p.builtin));
  /** Hardware encoding makes H.264 and HEVC only: MP4 and MOV targets,
   * and Compress, which keeps a video's codec (presets.rs check()). */
  const hardwareFits = (d: Draft | null): boolean =>
    !!d && (d.mode === "compress" || (d.mode === "convert" && (d.target === "mp4" || d.target === "mov")));
  const canHardware = $derived(hardwareFits(draft));
  /** The draft as it would be saved: a hidden hardware box counts as off. */
  const effective = (d: Draft): Draft => ({ ...d, options: { ...d.options, hardware: d.options.hardware && canHardware } });
  const line = $derived(draft ? commandLine(effective(draft)) : "");
  const dirty = $derived(!!draft && base !== null && JSON.stringify(effective(draft)) !== base);
  $effect(() => onDirty(dirty));
  const saved = $derived.by((): PresetView | null => {
    const id = (draft as Draft | null)?.id;
    return id ? presets.find((p) => p.id === id) ?? null : null;
  });
  const shortcut = $derived(saved?.shortcut ? `⌘${saved.shortcut}` : "None");
  const openName = $derived(saved?.name ?? ((draft as Draft | null)?.name || "the new preset"));

  function open(d: Draft) {
    draft = d;
    base = JSON.stringify(effective(d));
    error = null;
  }
  /** Leave the open preset, asking first when it has edits. */
  function leave(then: () => void) {
    if (dirty) leaving = then; else then();
  }
  function revert() {
    if (base) { draft = JSON.parse(base); error = null; }
  }

  function edit(p: PresetView) {
    // A Combine or Extract preset saved before options were refused for
    // them would never save again, with the controls hidden: drop them.
    const options = p.mode === "combine" || p.mode === "extract" ? blank().options : { ...p.options };
    open({ id: p.id, name: p.name, builtin: p.builtin, mode: p.mode, target: p.target, options });
  }
  function setMode(m: QueueMode) {
    if (!draft) return;
    draft.mode = m;
    draft.target = targetsFor[m][0] ?? null;
    // Combine and Extract take none of the options (presets.rs check()).
    if (m === "combine" || m === "extract") draft.options = blank().options;
  }
  /** After a save, the editor shows what was saved, unedited: a built-in
   * saves as a new copy, so the copy (the one preset that wasn't there
   * before) is selected; a preset of the user's keeps its id and reopens. */
  async function save() {
    if (!draft) return;
    const before = new Set(presets.map((p) => p.id));
    const id = draft.id;
    error = await onSave(effective($state.snapshot(draft)));
    if (error) return;
    await tick();
    const saved = presets.find((p) => !before.has(p.id)) ?? presets.find((p) => p.id === id);
    if (saved) edit(saved);
  }
  async function remove() {
    deleting = false;
    if (draft && !draft.builtin && draft.id) {
      error = await onDelete(draft.id);
      if (!error) { draft = null; base = null; }
    }
  }
</script>

<section class="presets" aria-labelledby="presets-title">
  <h2 id="presets-title">Presets</h2>
  <div class="layout">
    <div class="list">
      <p class="label">BUILT IN</p>
      {#snippet item(p: PresetView)}
        <button class:current={draft?.id === p.id} onclick={() => { if (draft?.id !== p.id) leave(() => edit(p)); }}>
          <span class="name">{p.name}</span>{#if dirty && draft?.id === p.id}<span class="edited">EDITED</span>{/if}
        </button>
      {/snippet}
      {#each builtins as p (p.id)}{@render item(p)}{/each}
      <p class="label">MINE</p>
      {#each mine as p (p.id)}{@render item(p)}{/each}
      <button class="new" onclick={() => leave(() => open(blank()))}>New preset</button>
    </div>
    {#if draft}
      <form class="editor" onsubmit={(e) => { e.preventDefault(); save(); }}>
        <label>Name <input bind:value={draft.name} /></label>
        <label>Mode
          <select value={draft.mode} onchange={(e) => setMode(e.currentTarget.value as QueueMode)}>
            <option value="convert">Convert</option><option value="compress">Compress</option>
            <option value="extract">Extract</option><option value="combine">Combine</option>
          </select>
        </label>
        {#if targetsFor[draft.mode].length}
          <label>Target
            <select bind:value={draft.target}>{#each targetsFor[draft.mode] as t (t)}<option value={t}>{t.toUpperCase()}</option>{/each}</select>
          </label>
        {/if}
        {#if draft.mode === "convert" || draft.mode === "compress"}
        <label>Quality
          <select bind:value={draft.options.quality}>
            <option value={null}>Default</option><option value="low">Low</option><option value="medium">Medium</option>
            <option value="high">High</option><option value="max">Max</option>
          </select>
        </label>
        <label>Video preset
          <select bind:value={draft.options.preset}>
            <option value={null}>Keep the codec</option><option value="compatible">Compatible</option><option value="small">Small</option>
          </select>
        </label>
        <label>Max size (px)
          <input type="number" min="1" value={draft.options.maxSize ?? ""}
            oninput={(e) => { if (draft) { const v = e.currentTarget.valueAsNumber; draft.options.maxSize = Number.isFinite(v) && v > 0 ? v : null; } }} />
        </label>
        <label class="check"><input type="checkbox" bind:checked={draft.options.stripMetadata} /> Strip metadata</label>
        {#if canHardware}
          <div class="group" role="group" aria-labelledby="video-label">
            <p class="label" id="video-label">VIDEO</p>
            <label class="check"><input type="checkbox" bind:checked={draft.options.hardware} /> Use hardware encoder when available — faster, slightly larger files</label>
            {#if draft.mode === "compress"}<p class="hint">Applies to video only.</p>{/if}
            {#if hardware && hardware.length === 0}<p class="hint">This Mac’s FFmpeg has no hardware encoder, so video uses software.</p>{/if}
          </div>
        {/if}
        {/if}
        <div class="field">
          <span class="key" id="shortcut-label">Shortcut</span>
          <div><output aria-labelledby="shortcut-label">{shortcut}</output> <span class="hint">Follows the order in the sidebar</span></div>
        </div>
        {#if exampleLine(draft.mode, draft.target)}
          <div class="field"><span class="key">Example</span><code class="example">{exampleLine(draft.mode, draft.target)}</code></div>
        {/if}
        <div class="command">
          <code>{line}</code>
          <Button variant="text" size="small" type="button" onclick={() => { navigator.clipboard?.writeText(line); copied = true; setTimeout(() => (copied = false), 1500); }}>{copied ? "Copied" : "Copy"}</Button>
        </div>
        {#if error}<p class="error" role="alert">{error}</p>{/if}
        <div class="actions">
          <Button variant="text" size="small" type="button" disabled={!dirty} onclick={revert}>Revert</Button>
          <span class="spacer"></span>
          {#if !draft.builtin && draft.id}<Button variant="text" size="small" type="button" onclick={() => (deleting = true)}>Delete…</Button>{/if}
          <Button variant="primary" size="toolbar" type="submit">{draft.builtin ? "Save as copy" : "Save"}</Button>
        </div>
      </form>
    {:else}
      <p class="hint">Pick a preset to edit it, or make a new one. Built-in presets are saved as a copy.</p>
    {/if}
  </div>
  <Dialog open={leaving !== null} title="Discard changes to {openName}?" cancel="Keep editing" action="Discard" destructive
    onCancel={() => (leaving = null)} onAction={() => { const go = leaving; leaving = null; go?.(); }} />
  <Dialog open={deleting} title="Delete {openName}?" message="Rows and rules using it keep their settings."
    action="Delete" destructive onCancel={() => (deleting = false)} onAction={remove} />
</section>

<style>
  h2 { margin: 0 0 var(--space-4); font-size: var(--text-section); font-weight: 600; }
  .layout { display: grid; grid-template-columns: 180px 1fr; gap: var(--space-5); }
  .label { margin: var(--space-3) 0 var(--space-1); font-size: var(--text-label); font-weight: 500; letter-spacing: 0.14em; color: var(--faint); }
  .list button { display: block; width: 100%; text-align: left; font: inherit; color: var(--muted); background: transparent; border: 0; border-radius: var(--radius-control); padding: 5px var(--space-2); }
  .list button.current { background: var(--accent-tint); color: var(--accent-text); }
  .list button:not(.new) { display: flex; align-items: center; gap: var(--space-2); }
  .name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .edited { font-family: var(--font-data); font-size: 10px; font-weight: 700; letter-spacing: 0.08em; padding: 1px 6px; border-radius: var(--radius-badge); background: var(--raised); color: var(--muted); }
  .group { display: flex; flex-direction: column; gap: var(--space-1); }
  .group .label { margin-bottom: 0; }
  .group .hint { margin: 0; font-size: var(--text-meta); }
  .field { display: grid; grid-template-columns: 120px 1fr; align-items: center; gap: var(--space-2); }
  .key { color: var(--muted); }
  output { font-family: var(--font-data); color: var(--text); }
  .field .hint { font-size: var(--text-meta); margin-left: var(--space-2); }
  .example { color: var(--muted); }
  .list .new { margin-top: var(--space-3); color: var(--text); border: 1px solid var(--control-border); text-align: center; }
  .editor { display: flex; flex-direction: column; gap: var(--space-2); }
  label { display: grid; grid-template-columns: 120px 1fr; align-items: center; gap: var(--space-2); color: var(--muted); }
  label.check { display: flex; }
  input, select { font: inherit; color: var(--text); background: var(--ground); border: 1px solid var(--control-border); border-radius: var(--radius-control); padding: 3px var(--space-2); }
  .command { display: flex; align-items: center; gap: var(--space-2); margin-top: var(--space-2); padding: var(--space-2) var(--space-3); background: var(--surface); border: 1px solid var(--line); border-radius: var(--radius-control); }
  code { flex: 1; font-family: var(--font-data); font-size: var(--text-meta); color: var(--text); overflow-wrap: anywhere; }
  .error { margin: 0; color: var(--error-text); font-size: var(--text-meta); }
  .actions { display: flex; gap: var(--space-2); margin-top: var(--space-2); }
  .spacer { flex: 1; }
  .hint { color: var(--muted); }
  button:focus-visible, input:focus-visible, select:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
</style>
