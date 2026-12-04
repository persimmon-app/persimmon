<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Watch folders (canvas "Watch folders"; spec D2, D9): every rule, a new one, and start at login. -->
<script lang="ts">
  import RuleCard from "./RuleCard.svelte";
  import type { PresetView, RuleView } from "../lib/types";

  let { views, presets = [], startAtLogin, loginError = null, onFocusRule = () => {}, onEdit, onToggle, onCopy, onScan, onRemove, onStartAtLogin,
    onOpenPrivacy = () => {}, onChooseFolder = () => {}, onShowFailure = () => {} }: {
    views: RuleView[]; presets?: Pick<PresetView, "id" | "name">[]; startAtLogin: boolean; loginError?: string | null;
    /** The rule with focus, for the Convert menu's Scan Now and Pause/Resume. */
    onFocusRule?: (id: string | null) => void;
    onEdit: (id: string) => void; onToggle: (id: string, on: boolean) => void;
    onCopy: (id: string) => void; onScan: (id: string) => void; onRemove: (id: string) => void;
    onOpenPrivacy?: () => void; onChooseFolder?: (id: string) => void; onShowFailure?: (name: string) => void;
    onStartAtLogin: (on: boolean) => void;
  } = $props();
  /** Cards opened or folded by hand; the rest are open while in trouble. */
  let folded: Record<string, boolean> = $state({});
  const trouble = (v: RuleView) => v.status.state === "missing" || v.status.state === "unreadable";
  const isOpen = (v: RuleView) => folded[v.id] ?? trouble(v);
  const presetName = (id: string | null) => presets.find((p) => p.id === id)?.name ?? null;
  /** WebKit doesn't focus a button on click: the card takes focus itself, so
   * the menu's Scan Now and Pause know which rule is meant. */
  function grab(e: PointerEvent) {
    const card = e.currentTarget as HTMLElement;
    if (!card.contains(document.activeElement)) card.focus({ preventScroll: true });
  }
</script>

<section class="watch" aria-labelledby="watch-title">
  <h2 id="watch-title" class="vh">Watch folders</h2>
  <div class="rules">
    {#each views as v (v.id)}
      <!-- The pointerdown only moves focus to the card; the card's own controls act. -->
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="rule" tabindex="-1" onpointerdown={grab} onfocusin={() => onFocusRule(v.id)}
        onfocusout={(e) => { if (!(e.relatedTarget instanceof Node && e.currentTarget.contains(e.relatedTarget))) onFocusRule(null); }}>
        <RuleCard view={v} preset={presetName(v.preset)} expanded={isOpen(v)} onExpand={(open) => (folded[v.id] = open)}
          {onToggle} {onCopy} {onEdit} {onScan} {onRemove} {onOpenPrivacy} {onChooseFolder} {onShowFailure} />
      </div>
    {/each}
  </div>
  <footer>
    <span>Rules keep working when this window is closed</span>
    <label><input type="checkbox" checked={startAtLogin} onchange={(e) => onStartAtLogin(e.currentTarget.checked)} /> Start at login</label>
    {#if loginError}<span class="error">{loginError}</span>{/if}
  </footer>
</section>

<style>
  .watch { flex: 1; display: flex; flex-direction: column; min-height: 0; }
  .vh { width: 1px; height: 1px; margin: -1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  .rules { flex: 1; overflow-y: auto; }
  .rule:focus { outline: none; }
  footer { display: flex; align-items: center; gap: var(--space-4); padding: var(--space-2) var(--space-4); border-top: 1px solid var(--line); font-size: var(--text-meta); color: var(--muted); }
  footer label { display: flex; align-items: center; gap: var(--space-2); color: var(--text); }
  .error { color: var(--error-text); }
  input:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
</style>
