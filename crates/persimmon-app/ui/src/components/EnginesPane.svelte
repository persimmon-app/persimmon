<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Settings › Engines (UI-20, UI-50): a card per engine, saying whether it
     came with the app, was found on this Mac, or is missing, and what it's for. -->
<script lang="ts">
  import Icon from "./Icon.svelte";
  import { engineCards } from "../lib/engines";
  import type { EnginesView } from "../lib/types";

  let { engines }: { engines: EnginesView | null } = $props();
  const cards = $derived(engines ? engineCards(engines) : []);
</script>

<section aria-labelledby="engines-title">
  <h2 id="engines-title">Engines</h2>
  {#if engines}
    <ul>
      {#each cards as card, i (card.name)}
        <li class={["card", card.chip === "MISSING" && "missing"]} aria-labelledby={`engine-${i}`}>
          <div class="main">
            <div class="head">
              <span class="name" id={`engine-${i}`}>{card.name}</span>
              {#if card.chip}
                <span class={["chip", card.chip.toLowerCase()]}>{#if card.chip === "MISSING"}<Icon name="warning" size={11} />{/if}{card.chip}</span>
              {/if}
            </div>
            <p class="detail">{card.detail}</p>
            {#if card.fix}<p class="fix">{card.fix}</p>{/if}
          </div>
          <span class="scope">{card.scope}</span>
        </li>
      {/each}
    </ul>
    <p class="footer">Persimmon {engines.version}</p>
  {/if}
</section>

<style>
  h2 { margin: 0 0 var(--space-4); font-size: var(--text-section); font-weight: 600; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: var(--space-2); }
  .card {
    display: flex; align-items: flex-start; gap: var(--space-4); padding: var(--space-3) var(--space-4);
    background: var(--raised); border: 1px solid var(--line); border-radius: var(--radius-card);
  }
  .card.missing { border-color: var(--error); }
  .main { flex: 1; min-width: 0; }
  .head { display: flex; align-items: center; gap: var(--space-2); }
  .name { font-weight: 600; }
  .chip {
    display: inline-flex; align-items: center; gap: 4px;
    font-family: var(--font-data); font-size: 10px; font-weight: 700; letter-spacing: 0.08em; white-space: nowrap;
    padding: 2px 7px; border-radius: var(--radius-badge); border: 1px solid var(--line); color: var(--muted);
  }
  .chip.missing { border-color: transparent; background: color-mix(in srgb, var(--error) 16%, transparent); color: var(--error-text); }
  .detail, .fix { margin: var(--space-1) 0 0; font-size: var(--text-meta); }
  .detail { font-family: var(--font-data); color: var(--muted); overflow-wrap: anywhere; }
  .missing .detail { color: var(--error-text); font-family: inherit; }
  .fix { color: var(--text); }
  .scope { flex-shrink: 0; font-size: var(--text-meta); color: var(--muted); }
  .footer { margin: var(--space-4) 0 0; font-family: var(--font-data); font-size: var(--text-meta); color: var(--faint); }
</style>
