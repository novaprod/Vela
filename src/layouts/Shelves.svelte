<script lang="ts">
  import { t, vela } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import AppRow from '../parts/AppRow.svelte';
  import MoreTile from '../parts/MoreTile.svelte';
  import Tile from '../parts/Tile.svelte';

  let { games }: { games: Game[] } = $props();
  const going = $derived(games.filter((g) => g.last || g.used).slice(0, 8));
  // All of them, also the ones not played for a long time.
  const favorites = $derived([...new Map([...games, ...vela.recent].map((g) => [g.id, g])).values()].filter((g) => g.favorite));
</script>

{#snippet shelf(title: string, list: Game[], shape: 'tall' | 'wide', first = false, more = false)}
  {#if list.length}
    <section data-block>
      <h2>{title}</h2>
      <div class="rail scroll {shape}" data-row data-scroll="x">
        {#each list as game, i (game.id)}<div><Tile {game} {shape} title={shape === 'wide'} first={first && i === 0} /></div>{/each}
        {#if more}<div><MoreTile /></div>{/if}
      </div>
    </section>
  {/if}
{/snippet}

<div class="page scroll" data-scroll="y">
  {@render shelf(t('keepPlaying'), going, 'wide', true)}
  {@render shelf(t('favorites'), favorites, 'tall')}
  {@render shelf(t('allGames'), games, 'tall', !going.length, true)}
  {#if vela.settings.pinnedApps.length}<section data-block><h2>{t('yourApps')}</h2><AppRow shape="tall" /></section>{/if}
</div>

<style>
  .page { padding-bottom: 8rem; mask-image: linear-gradient(transparent 6.8rem, #000 8.6rem calc(100% - 6rem), transparent calc(100% - 3.6rem)); }
  /* The row you are on is full size and bright; the others wait a step behind. */
  section { margin-bottom: 1.2rem; opacity: 0.55; transition: opacity var(--slow); }
  section:focus-within { opacity: 1; }
  section > :global(*) { transform: scale(0.93); transform-origin: 0 50%; transition: transform var(--slow) var(--ease); }
  section:focus-within > :global(*) { transform: none; }
  .rail { display: flex; gap: 1.5rem; padding: 1.3rem 5.5rem; margin: 0 -5.5rem; }
  .rail > div { flex: none; width: 14rem; height: 21rem; }
  .rail.wide > div { width: 33rem; height: 18.6rem; }
</style>
