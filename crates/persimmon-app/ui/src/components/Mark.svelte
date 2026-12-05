<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The Persimmon mark (DD-64): icons/mark.svg drawn in the text colour, so
     it follows the theme. Decorative unless it has a label. -->
<script lang="ts">
  let { size = 20, label }: { size?: number; label?: string } = $props();
  const id = $props.id();
</script>

<svg data-mark xmlns="http://www.w3.org/2000/svg" viewBox="13 13 74 74" width={size} height={size}
  role={label ? "img" : undefined} aria-label={label} aria-hidden={label ? undefined : "true"}>
  <defs>
    <clipPath id="{id}-l"><path d="M-10,-2 L12.75,-2 L39.75,58 L12.75,118 L-10,118Z" /></clipPath>
    <clipPath id="{id}-m"><path d="M17.25,-2 L32.75,-2 L59.75,58 L32.75,118 L17.25,118 L44.25,58Z" /></clipPath>
    <clipPath id="{id}-r"><path d="M37.25,-2 L110,-2 L110,118 L37.25,118 L64.25,58Z" /></clipPath>
  </defs>
  <g clip-path="url(#{id}-l)"><circle cx="50" cy="58" r="24.75" fill="none" stroke="currentColor" stroke-width="6.5" /></g>
  <g clip-path="url(#{id}-m)"><circle cx="50" cy="58" r="28" fill="currentColor" fill-opacity="0.45" /></g>
  <g clip-path="url(#{id}-r)"><circle cx="50" cy="58" r="28" fill="currentColor" /></g>
  <path d="M50,28 C44,19 33,20 29,28 C36,31 44,31 50,28Z" fill="currentColor" />
  <path d="M50,28 C56,19 67,20 71,28 C64,31 56,31 50,28Z" fill="currentColor" />
  <path d="M50,26 L53,17" stroke="currentColor" stroke-width="4.5" stroke-linecap="round" fill="none" />
</svg>

<style>
  svg { flex-shrink: 0; display: block; }
</style>
