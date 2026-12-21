<script lang="ts">
  import { focus } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { openGame, play, vela } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import AppRow from '../parts/AppRow.svelte';
  import Cover from '../parts/Cover.svelte';
  import DetailsPill from '../parts/DetailsPill.svelte';

  let { games }: { games: Game[] } = $props();
  const columns = $derived(games.length <= 5 ? games.length : games.length <= 8 ? 4 : 5);
  const selected = $derived(games.find((g) => g.id === vela.spot?.id) ?? games[0]);
  let grid: HTMLElement;

  // Reach a short last row before moving down to the apps.
  function steer(e: CustomEvent<{ dir: string }>, i: number) {
    const { dir } = e.detail;
    const row = i - i % columns;
    if (dir !== 'up' && dir !== 'down') return;
    if (dir === 'up' ? row === 0 : row + columns >= games.length) return;
    e.preventDefault();
    const next = dir === 'up' ? i - columns : Math.min(i + columns, games.length - 1);
    focus(grid.children[next] as HTMLElement);
    sounds.move();
  }
</script>

<div class="page">
  <div class={['grid scroll', { single: games.length <= columns }]} data-scroll="y" bind:this={grid} style:--columns={columns}>
    {#each games as game, i (game.id)}
      <button data-nav data-game={game.id} data-first={i === 0 || undefined} aria-label={game.title}
        onpick={() => (vela.spot = game)} onsteer={(e) => steer(e, i)}
        onclick={() => play(game)} oncontextmenu={(e) => (e.preventDefault(), openGame(game))}>
        <Cover {game} badge={game !== selected} />
        <DetailsPill {game} on />
      </button>
    {/each}
  </div>
  <h1 class={{ long: selected.title.length > 42 }}>{selected.title}</h1>
  <AppRow middle />
</div>

<style>
  .page { display: flex; flex-direction: column; }
  .grid { flex: 1; min-height: 0; container-type: size; display: grid; grid-template-columns: repeat(var(--columns), auto); place-content: safe center; gap: 1.6rem; padding: 1rem; mask-image: linear-gradient(#000 calc(100% - 7rem), transparent); scroll-padding-block: 1rem 7rem; }
  .single { mask-image: none; }
  /* Leave the start of the next row in sight. */
  button { position: relative; width: min(calc((100cqw + 1.6rem) / var(--columns) - 1.6rem), 46cqh); aspect-ratio: 2 / 3; border-radius: var(--radius); }
  .single button { width: min(calc((100cqw + 1.6rem) / var(--columns) - 1.6rem), 100cqh / 1.5); }
  button:not(:focus) :global(.pill) { visibility: hidden; }
  h1 { flex: none; margin: 0.6rem 0; text-align: center; font-size: 3.2rem; overflow-wrap: anywhere; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .long { font-size: 2.2rem; }
</style>
