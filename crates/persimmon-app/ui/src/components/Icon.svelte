<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The canvas's icon style: a 20 px grid, 1.6 stroke, round caps, never filled.
     One meaning per glyph (UI-22): convert, compress, extract, watch and
     settings are the canvas's own; history and combine are drawn on its grid. -->
<script lang="ts">
  export type IconName = "done" | "error" | "stop" | "queued" | "arrow" | "add" | "close" | "folder" | "retry"
    | "convert" | "compress" | "extract" | "watch" | "combine" | "history" | "settings" | "info" | "warning" | "receiving" | "cloud" | "flag";
  let { name, size = 16 }: { name: IconName; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 20 20" fill="none" stroke="currentColor"
  stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" data-icon={name}>
  {#if name === "done"}<path d="M4.5 10.5l3.5 3.5 7.5-8" />
  {:else if name === "error"}<circle cx="10" cy="10" r="7" /><path d="M10 6.5v4.5M10 13.5v.01" />
  {:else if name === "stop"}<rect x="5" y="5" width="10" height="10" rx="1.5" />
  {:else if name === "queued"}<circle cx="10" cy="10" r="7" /><path d="M10 6.5V10l2.5 1.5" />
  {:else if name === "arrow"}<path d="M4 10h11M11 6l4 4-4 4" />
  {:else if name === "add"}<path d="M10 4v12M4 10h12" />
  {:else if name === "close"}<path d="M5.5 5.5l9 9M14.5 5.5l-9 9" />
  {:else if name === "folder"}<path d="M3 6.5V15a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V8a1 1 0 0 0-1-1H9.5L8 5H4a1 1 0 0 0-1 1.5z" />
  {:else if name === "retry"}<path d="M15.5 10a5.5 5.5 0 1 1-1.6-3.9M15.5 4.5v3h-3" />
  {:else if name === "convert"}<path d="M3 7h11l-2.5-2.5M17 13H6l2.5 2.5" />
  {:else if name === "compress"}<path d="M10 3v9m0 0l-3.2-3.2M10 12l3.2-3.2M4 15.5h12" />
  {:else if name === "extract"}<path d="M3.5 6.5h13v9a1 1 0 0 1-1 1h-11a1 1 0 0 1-1-1v-9zM3.5 6.5l1.6-3h9.8l1.6 3M8 10h4" />
  {:else if name === "watch"}<path d="M2.5 10S5.5 5 10 5s7.5 5 7.5 5-3 5-7.5 5-7.5-5-7.5-5z" /><circle cx="10" cy="10" r="2.2" />
  {:else if name === "combine"}<path d="M3 5h4l4 5h6M3 15h4l4-5M14.5 7.5L17 10l-2.5 2.5" />
  {:else if name === "history"}<path d="M3.6 10a6.4 6.4 0 1 0 1.9-4.5M3.5 3.5v3h3" /><path d="M10 7v3.2l2.2 1.4" />
  {:else if name === "settings"}<circle cx="10" cy="10" r="2.6" /><path d="M10 2.6v2M10 15.4v2M17.4 10h-2M4.6 10h-2M15.2 4.8l-1.4 1.4M6.2 13.8l-1.4 1.4M15.2 15.2l-1.4-1.4M6.2 6.2L4.8 4.8" />
  {:else if name === "info"}<circle cx="10" cy="10" r="7" /><path d="M10 9v4.5M10 6.5v.01" />
  {:else if name === "receiving"}<path d="M10 3a7 7 0 1 1-7 7" /><path d="M10 7v3.5" />
  {:else if name === "cloud"}<path d="M6 15.5h8.5a3.5 3.5 0 0 0 .4-7A5 5 0 0 0 5.3 9.6 3 3 0 0 0 6 15.5z" />
  {:else if name === "flag"}<path d="M5 17V3.5M5 4h9l-2 3.5 2 3.5H5" />
  {:else if name === "warning"}<path d="M10 3.5l7 12.5H3z" /><path d="M10 8.5v3.5M10 14v.01" />
  {/if}
</svg>
