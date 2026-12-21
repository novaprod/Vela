<script lang="ts">
  import { summary } from '../lib/format';
  import { vela } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import AppRow from '../parts/AppRow.svelte';
  import MoreTile from '../parts/MoreTile.svelte';
  import Tile from '../parts/Tile.svelte';

  // A home for a small library: every game on stage at once, all the same
  // size. Too many to fit and the row keeps its sizes and scrolls.
  let { games }: { games: Game[] } = $props();
  const shown = $derived(games.find((g) => g.id === vela.spot?.id) ?? games[0]);
</script>

<div class="page">
  <div class="stage">
    <div class="row scroll" data-row data-scroll="x">
      {#each games as game, i (game.id)}<div><Tile {game} first={i === 0} /></div>{/each}
      <div><MoreTile /></div>
    </div>
  </div>
  <div class="about">
    {#key shown?.id}
      {#if shown}<div><h1 class={{ long: shown.title.length > 26 }}>{shown.title}</h1><p class="dim">{summary(shown)}</p></div>{/if}
    {/key}
  </div>
  <AppRow middle />
</div>

<style>
  .page { display: flex; flex-direction: column; }
  .stage { container-type: size; flex: 1; min-height: 0; display: grid; place-items: end center; margin: 0 -5.5rem; }
  .row { display: flex; align-items: flex-end; justify-content: safe center; gap: 1.3rem; width: 100%; padding: 2rem 5.5rem 1.8rem; }
  /* The room above and below is for the chosen cover, which grows: a row that
     scrolls cuts whatever sticks out of it. */
  /* Equal widths, so no game is first among equals; too many to fit and the row
     keeps its size and scrolls, instead of shrinking out of sight. */
  .row > div { flex: 1 1 0; min-width: 9.5rem; max-width: min(20rem, (100cqh - 3.8rem) / 1.5); aspect-ratio: 2 / 3; }
  .about { height: 9rem; display: grid; place-items: center; text-align: center; }
  .about > div { animation: rise var(--slow) var(--ease); }
  h1 { font-size: 4.2rem; overflow-wrap: anywhere; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .long { font-size: 3.4rem; }
  p { margin-top: 0.5rem; font-size: 1.45rem; }
</style>
