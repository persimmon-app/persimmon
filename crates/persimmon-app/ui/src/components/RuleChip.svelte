<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- A watch rule's status chip (the Interaction states artboard): what the
     rule is doing, in the accent only while it converts. -->
<script lang="ts">
  import { chipFor } from "../lib/watch";
  import type { RuleView } from "../lib/types";

  let { view }: { view: RuleView } = $props();
  const chip = $derived(chipFor(view));
</script>

<span class={["chip", chip.tone]}>{chip.word}</span>

<style>
  .chip {
    font-family: var(--font-data); font-size: 10px; font-weight: 700; letter-spacing: 0.08em; white-space: nowrap;
    padding: 3px 8px; border-radius: var(--radius-badge); border: 1px solid transparent;
  }
  .neutral { background: var(--raised); color: var(--muted); }
  .accent { background: var(--accent-tint); color: var(--accent-text); }
  .attention { background: color-mix(in srgb, var(--error) 16%, transparent); color: var(--error-text); }
  .off { border-color: var(--line); color: var(--faint); }
</style>
