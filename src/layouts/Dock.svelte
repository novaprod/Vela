<script lang="ts">
  import { summary } from '../lib/format';
  import { play, t, vela } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import AppRow from '../parts/AppRow.svelte';
  import Glyph from '../parts/Glyph.svelte';
  import MoreTile from '../parts/MoreTile.svelte';
  import Tile from '../parts/Tile.svelte';

  // The game takes the whole screen; its covers wait in one row by the bottom
  // edge, the chosen one taller. App.svelte turns the backdrop full for this.
  let { games }: { games: Game[] } = $props();
  const shown = $derived(games.find((g) => g.id === vela.spot?.id) ?? games[0]);
  const action = $derived(t(shown.app?.startsWith('web:') ? 'open' : 'play'));
</script>

<div class="page">
  <div class="hero">
    {#key shown.id}
      <div class="about">
        <h1 class={{ long: shown.title.length > 26 }}>{shown.title}</h1>
        <p class="dim">{summary(shown)}</p>
      </div>
    {/key}
    <!-- Says it out loud, so nobody has to know that A plays: up from the row, or a click. -->
    <button class="play" data-nav data-game={shown.id} aria-label="{action} {shown.title}" onclick={() => play(shown)}><Glyph button="a" size={1.8} />{action}</button>
  </div>
  <div class="rail scroll" data-row data-scroll="x">
    {#each games as game, i (game.id)}<div class={{ on: game.id === shown.id }}><Tile {game} first={i === 0} /></div>{/each}
    <div><MoreTile /></div>
  </div>
  <AppRow />
</div>

<style>
  .page { display: flex; flex-direction: column; }
  .hero { flex: 1; min-height: 0; display: flex; flex-direction: column; align-items: flex-start; justify-content: flex-end; padding-bottom: 1.4rem; }
  .about { animation: rise var(--slow) var(--ease); }
  h1 { font-size: 5rem; max-width: 15ch; }
  h1.long { font-size: 3.6rem; max-width: 22ch; }
  p { margin-top: 0.8rem; font-size: 1.45rem; }
  .play { display: inline-flex; align-items: center; gap: 0.8rem; margin-top: 1.3rem; padding: 0.6rem 1.6rem 0.6rem 0.9rem; border-radius: 3rem; background: var(--panel-up); color: var(--ink); font-weight: 650; font-size: 1.35rem; transition: transform var(--quick) var(--ease); }
  .play:active { transform: scale(0.97); }
  .play:focus { background: var(--ink); color: var(--bg); }
  .play:focus :global(.glyph) { --panel-up: var(--bg); }
  .rail { --h: 16rem; display: flex; flex: none; gap: 0.4rem; align-items: flex-end; padding: 1.2rem 5.5rem 1rem; margin: 0 -5.5rem; }
  .rail > div { flex: none; height: var(--h); width: calc(var(--h) * 2 / 3); transform: scale(0.76); transform-origin: 50% 100%; transition: transform var(--slow) var(--ease); }
  .rail > .on, .rail > div:focus-within { transform: none; }
  .rail :global(.tile:focus), .rail :global(.more:focus) { transform: none; }
</style>
