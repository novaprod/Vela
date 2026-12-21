<script lang="ts">
  import { summary } from '../lib/format';
  import { vela } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import AppRow from '../parts/AppRow.svelte';
  import MoreTile from '../parts/MoreTile.svelte';
  import Tile from '../parts/Tile.svelte';

  // One big picture. Below it a few covers, the one in the picture clearly the largest.
  let { games }: { games: Game[] } = $props();
  const shown = $derived(vela.spot ?? games[0]);
</script>

<div class="page">
  <div class="about">
    {#key shown.id}
      <div class="text">
        {#if shown.logo}<img src={shown.logo} alt={shown.title} />{:else}<h1 class={{ long: shown.title.length > 26 }}>{shown.title}</h1>{/if}
        <p>{summary(shown)}</p>
      </div>
    {/key}
  </div>
  <div class="rail scroll" data-row data-scroll="x">
    {#each games as game, i (game.id)}<div class={{ on: game.id === shown.id }}><Tile {game} first={i === 0} /></div>{/each}
    <div><MoreTile /></div>
  </div>
  <AppRow />
</div>

<style>
  .page { display: flex; flex-direction: column; }
  .about { flex: 1; min-height: 0; display: flex; align-items: flex-end; padding-bottom: 1rem; }
  .text { animation: rise var(--slow) var(--ease); }
  img { max-width: 34rem; max-height: 12rem; object-fit: contain; object-position: left bottom; filter: var(--art); }
  h1 { font-size: 5rem; max-width: 14ch; }
  h1.long { font-size: 3.6rem; max-width: 20ch; }
  p { margin-top: 0.9rem; font-size: 1.35rem; }
  .rail { --h: min(24rem, 36vh); display: flex; flex: none; gap: 0.3rem; padding: 1.6rem 5.5rem 1rem; margin: 0 -5.5rem; }
  .rail > div { flex: none; height: var(--h); width: calc(var(--h) * 2 / 3); transform: scale(0.84); transform-origin: 50% 100%; transition: transform var(--slow) var(--ease); }
  .rail > .on, .rail > div:focus-within { transform: none; }
  .rail :global(.tile:focus), .rail :global(.more:focus) { transform: none; }
</style>
