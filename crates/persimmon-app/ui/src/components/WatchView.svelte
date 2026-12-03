<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Watch folders (canvas "Watch folders"; spec D2, D9): every rule, a new one, and start at login. -->
<script lang="ts">
  import RuleCard from "./RuleCard.svelte";
  import type { RuleView } from "../lib/types";

  let { views, startAtLogin, loginError = null, onFocusRule = () => {}, onEdit, onToggle, onCopy, onScan, onRemove, onStartAtLogin }: {
    views: RuleView[]; startAtLogin: boolean; loginError?: string | null;
    /** The rule with focus, for the Convert menu's Scan Now and Pause/Resume. */
    onFocusRule?: (id: string | null) => void;
    onEdit: (id: string) => void; onToggle: (id: string, on: boolean) => void;
    onCopy: (id: string) => void; onScan: (id: string) => void; onRemove: (id: string) => void;
    onStartAtLogin: (on: boolean) => void;
  } = $props();
</script>

<section class="watch" aria-labelledby="watch-title">
  <h2 id="watch-title" class="vh">Watch folders</h2>
  <div class="rules">
    {#each views as v (v.id)}
      <div class="rule" onfocusin={() => onFocusRule(v.id)}
        onfocusout={(e) => { if (!(e.relatedTarget instanceof Node && e.currentTarget.contains(e.relatedTarget))) onFocusRule(null); }}>
        <RuleCard view={v} {onToggle} {onCopy} {onEdit} {onScan} {onRemove} />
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
  footer { display: flex; align-items: center; gap: var(--space-4); padding: var(--space-2) var(--space-4); border-top: 1px solid var(--line); font-size: var(--text-meta); color: var(--muted); }
  footer label { display: flex; align-items: center; gap: var(--space-2); color: var(--text); }
  .error { color: var(--error-text); }
  input:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
</style>
