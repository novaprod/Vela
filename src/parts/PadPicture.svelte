<script lang="ts">
  import type { Button } from '../lib/types';

  // A plain drawing of a controller. `lit` lights one button, `held` a whole
  // set of them while they are held down, "guide" is the Home button.
  let { lit = '', held = new Set(), pulse = false }: { lit?: Button | 'guide' | ''; held?: Set<Button | 'guide'>; pulse?: boolean } = $props();
  const on = (id: string) => lit === id || held.has(id as Button | 'guide');
  const pads: [string, number, number][] = [['l2', 88, 10], ['r2', 264, 10], ['l1', 88, 31], ['r1', 264, 31]];
  const arrows: [string, number, number, number, number][] = [['up', 143, 134, 14, 18], ['down', 143, 164, 14, 18], ['left', 126, 151, 18, 14], ['right', 156, 151, 18, 14]];
  const faces: [string, number, number][] = [['y', 290, 82], ['x', 266, 106], ['b', 314, 106], ['a', 290, 130]];
</script>

<svg viewBox="0 0 400 270" aria-hidden="true">
  <path class="body" d="M112 50c-40 0-62 28-74 80-12 54-18 118 18 124 34 5 46-52 78-60 22-5 110-5 132 0 32 8 44 65 78 60 36-6 30-70 18-124-12-52-34-80-74-80-20 0-24 10-38 10H150c-14 0-18-10-38-10Z" />
  {#each pads as [id, x, y]}<rect class={['key', { lit: on(id) }]} x={x} y={y} width="48" height="15" rx="7" />{/each}
  <circle class={['key', { lit: on('l3') }]} cx="112" cy="106" r="23" /><circle class={['key', { lit: on('r3') }]} cx="250" cy="156" r="23" />
  {#each arrows as [id, x, y, w, h]}<rect class={['key', { lit: on(id) }]} x={x} y={y} width={w} height={h} rx="4" />{/each}
  {#each faces as [id, x, y]}<circle class={['key', { lit: on(id) }]} cx={x} cy={y} r="11.500" />{/each}
  <circle class={['key', { lit: on('view') }]} cx="172" cy="106" r="7" /><circle class={['key', { lit: on('menu') }]} cx="228" cy="106" r="7" />
  <circle class={['key home', { lit: on('guide'), pulse }]} cx="200" cy="80" r="14" />
</svg>

<style>
  svg { width: 100%; display: block; overflow: visible; }
  .body { fill: var(--panel-up); stroke: var(--line); stroke-width: 2; }
  .key { fill: var(--ink); opacity: 0.3; transition: opacity var(--quick), fill var(--quick); transform-box: fill-box; transform-origin: center; }
  .lit { fill: var(--accent); opacity: 1; transition: none; }
  .pulse { fill: var(--accent); opacity: 1; animation: beat 1.3s var(--ease) infinite alternate; }
  @keyframes beat { to { transform: scale(1.4); } }
</style>
