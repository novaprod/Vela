<script lang="ts">
  import { vela } from '../lib/state.svelte';
  import type { Button } from '../lib/types';

  // Draws a button the way it looks on the player's own controller. `kind`
  // overrides the automatic choice, for lessons that are about the pad itself.
  let { button, size = 1.9, kind = '', vivid = false }: { button: Button | 'guide' | 'ls' | 'rs' | 'move'; size?: number; kind?: string; vivid?: boolean } = $props();
  const look = $derived(kind || vela.glyphs);
  const face = $derived(['a', 'b', 'x', 'y'].includes(button));

  const shapes: Record<string, string> = {
    a: 'M8 8l8 8M16 8l-8 8',
    b: 'M12 7.200a4.800 4.800 0 1 0 0 9.600 4.800 4.800 0 0 0 0-9.600',
    x: 'M7.800 7.800h8.400v8.400H7.800Z',
    y: 'M12 7l5 8.600H7Z',
  };
  const texts: Record<string, Record<string, string>> = {
    xbox: { a: 'A', b: 'B', x: 'X', y: 'Y', l1: 'LB', r1: 'RB', l2: 'LT', r2: 'RT', l3: 'L3', r3: 'R3', menu: '☰', view: '⧉', ls: 'L', rs: 'R' },
    playstation: { l1: 'L1', r1: 'R1', l2: 'L2', r2: 'R2', l3: 'L3', r3: 'R3', menu: '☰', view: '⧉', ls: 'L', rs: 'R' },
    // Same position, different letter: A is on the right on a Nintendo pad.
    nintendo: { a: 'B', b: 'A', x: 'Y', y: 'X', l1: 'L', r1: 'R', l2: 'ZL', r2: 'ZR', l3: 'L3', r3: 'R3', menu: '+', view: '−', ls: 'L', rs: 'R' },
    keyboard: { b: 'Esc', x: 'X', y: 'Y', l1: 'Q', r1: 'E', l2: 'Pag↑', r2: 'Pag↓', menu: 'M', view: 'V', guide: 'F1', ls: '', rs: '' },
  };
  const label = $derived(look === 'keyboard' && button === 'a' ? (vela.lang === 'it' ? 'Invio' : 'Enter') : (texts[look]?.[button] ?? ''));
</script>

<span class={['glyph', look, { vivid, face, wide: !face && button !== 'ls' && button !== 'rs' && button !== 'guide' && button !== 'move' }]} style:--s="{size}rem">
  {#if button === 'guide' && look !== 'keyboard'}
    <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10.500" class="fill" /><path d="M6.800 12.300 12 8l5.200 4.300M8.500 11.500V16h7v-4.500" /></svg>
  {:else if button === 'move'}
    <svg viewBox="0 0 24 24"><path class="fill" d="M9 2.500h6V9h6.500v6H15v6.500H9V15H2.500V9H9Z" /></svg>
  {:else if look === 'playstation' && face}
    <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10.500" class="fill" /><path d={shapes[button]} class={button} /></svg>
  {:else if button === 'x'}
    <i class="symbol"><svg viewBox="0 0 24 24" aria-label={label}><path d={label === 'Y' ? 'M8 7.5l4 5 4-5M12 12.5v4' : 'M8.300 6.800l7.400 10.400M15.700 6.800 8.300 17.200'} /></svg></i>
  {:else}
    <i class={button}>{label}</i>
  {/if}
</span>

<style>
  .glyph { display: inline-flex; height: var(--s); min-width: var(--s); flex: none; vertical-align: middle; }
  svg { width: var(--s); height: var(--s); fill: none; stroke: var(--ink); stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
  .fill { fill: var(--panel-up); stroke: none; }
  .symbol svg { stroke-width: 2.7; stroke-linecap: butt; }
  .vivid { --panel-up: #2c6fe0; --ink: #fff; }
  .vivid.nintendo, .vivid.keyboard { --panel-up: #55585f; }
  .vivid.playstation { --panel-up: #23252b; --ink: #f08fc0; }
  i { display: grid; place-items: center; min-width: var(--s); height: var(--s); border-radius: 99rem; background: var(--panel-up); color: var(--ink); font: 700 calc(var(--s) * 0.52) / 1 'Figtree Variable', sans-serif; text-transform: none; }
  .wide i { border-radius: calc(var(--s) * 0.28); padding: 0 calc(var(--s) * 0.26); }
  .keyboard i { border-radius: calc(var(--s) * 0.22); padding: 0 calc(var(--s) * 0.28); box-shadow: inset 0 -0.16rem 0 var(--line); }
  .keyboard .symbol { padding: 0; }
</style>
