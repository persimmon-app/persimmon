<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The one button (UI-02, the Interaction-States artboard): four variants,
     each answering hover, press and keyboard focus; disabled takes neither.
     Other attributes (tabindex, aria-expanded, type …) pass to the <button>. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  type Props = Omit<HTMLButtonAttributes, "children"> & {
    variant?: "primary" | "secondary" | "text" | "destructive";
    /** default 36 px; toolbar 32 px; small sits in a row or card. */
    size?: "default" | "toolbar" | "small";
    ariaLabel?: string;
    children: Snippet;
  };
  let { variant = "secondary", size = "default", disabled = false, ariaLabel, onclick, type = "button",
    class: extra = "", children, ...rest }: Props = $props();
</script>

<button {...rest} {type} class={["btn", variant, size, extra]} {disabled} aria-label={ariaLabel}
  onclick={disabled ? undefined : onclick}>{@render children()}</button>

<style>
  .btn {
    display: inline-flex; align-items: center; justify-content: center; gap: var(--space-2);
    height: var(--button); padding: 0 14px; white-space: nowrap;
    font: inherit; font-size: var(--text-row); font-weight: 500; color: var(--text);
    background: transparent; border: 1px solid transparent; border-radius: var(--radius-control);
    cursor: pointer;
    transition: box-shadow var(--duration-fast) var(--ease-standard), color var(--duration-fast) var(--ease-standard);
  }
  .toolbar { height: var(--button-toolbar); }
  .small { height: auto; padding: 3px 10px; font-size: var(--text-meta); }
  .secondary { border-color: var(--control-border); }
  .text { color: var(--muted); }
  .destructive { border-color: var(--error); color: var(--error-text); }
  .primary { background: var(--accent); color: var(--on-accent); font-weight: 600; }
  /* The layers: an inset shadow paints over the fill, inside the border. */
  .btn:hover:not(:disabled) { box-shadow: inset 0 0 0 999px var(--hover); }
  .btn:active:not(:disabled) { box-shadow: inset 0 0 0 999px var(--pressed); }
  .text:hover:not(:disabled) { color: var(--text); }
  .primary:hover:not(:disabled) { box-shadow: inset 0 0 0 999px var(--fill-hover); }
  .primary:active:not(:disabled) { box-shadow: inset 0 0 0 999px var(--fill-pressed); }
  .btn:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  .btn:disabled { opacity: 0.4; cursor: default; }
</style>
