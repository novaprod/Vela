<script lang="ts">
  import { summary } from '../lib/format';
  import { vela } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import AppRow from '../parts/AppRow.svelte';
  import MoreTile from '../parts/MoreTile.svelte';
  import Tile from '../parts/Tile.svelte';

  let { games }: { games: Game[] } = $props();
  let more = $state(false);
  const at = $derived(more ? games.length : Math.max(0, games.findIndex((g) => g.id === vela.spot?.id)));
  const shown = $derived(games[at]);

  function place(i: number) {
    const d = i - at;
    const side = Math.sign(d);
    const far = Math.abs(d);
    const x = side * (far ? 0.565 + (far - 1) * 0.371 : 0); // in cover heights
    return `transform: translateX(calc(var(--h) * ${x})) perspective(90rem) rotateY(${-side * Math.min(far, 1) * 32}deg) scale(${far ? Math.max(0.5, 0.82 - far * 0.06) : 1}); z-index: ${50 - far}; opacity: ${far > 4 ? 0 : 1}; --shade: ${Math.min(far * 0.17, 0.75)}`;
  }
</script>

<div class="page">
  <div class="stage" data-row>
    {#each games as game, i (game.id)}
      <div class="slot" style={place(i)} onpickcapture={() => (more = false)}><Tile {game} first={i === 0} /></div>
    {/each}
    <div class="slot" style={place(games.length)} onpickcapture={() => (more = true)}><MoreTile /></div>
  </div>
  <div class="about">
    {#key shown?.id}
      {#if shown}<div><h1>{shown.title}</h1><p class="dim">{summary(shown)}</p></div>{/if}
    {/key}
  </div>
  <div class="apps"><AppRow shape="round" /></div>
</div>

<style>
  .page { display: flex; flex-direction: column; align-items: center; }
  .stage { container-type: size; position: relative; flex: 1; min-height: 0; width: 100%; }
  .slot { --h: min(31rem, 46vh, 100cqh - 1.5rem); position: absolute; left: 50%; bottom: 0.5rem; height: var(--h); width: calc(var(--h) * 2 / 3); margin-left: calc(var(--h) / -3); transition: transform var(--slow) var(--ease), opacity var(--slow); }
  .slot::after { content: ''; position: absolute; inset: 0; border-radius: var(--radius); background: var(--bg); opacity: var(--shade); pointer-events: none; transition: opacity var(--slow); }
  .slot :global(.tile:focus), .slot :global(.more:focus) { transform: none; }
  .about { height: 9.5rem; display: grid; place-items: center; text-align: center; }
  .about > div { animation: rise var(--slow) var(--ease); }
  h1 { font-size: 3.8rem; }
  p { margin-top: 0.6rem; font-size: 1.3rem; }
  .apps { max-width: 100%; }
</style>
