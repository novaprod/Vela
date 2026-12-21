<script lang="ts">
  import { openGame, play, vela } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import Cover from './Cover.svelte';
  import DetailsPill from './DetailsPill.svelte';

  // A game you can land on. Looking at it changes the room, pressing A plays.
  let { game, shape = 'tall', first = false, title = false, opens = 'play' }: { game: Game; shape?: 'tall' | 'wide'; first?: boolean; title?: boolean; opens?: 'play' | 'page' } = $props();
</script>

<button
  class="tile {shape}"
  data-nav
  data-game={game.id}
  data-first={first || undefined}
  aria-label={game.title}
  onpick={() => (vela.spot = game)}
  onclick={() => (opens === 'play' ? play(game) : openGame(game))}
  oncontextmenu={(e) => (e.preventDefault(), openGame(game))}
>
  <Cover {game} {shape} />
  {#if title}<span class="name one">{game.title}</span>{/if}
  {#if opens === 'play'}<DetailsPill {game} />{/if}
</button>

<style>
  .tile { position: relative; display: block; flex: none; width: 100%; height: 100%; border-radius: var(--radius); transition: transform var(--slow) var(--ease), filter var(--quick); }
  .tile:focus { transform: scale(1.05); z-index: 2; }
  .tile:focus > :global(.pill) { opacity: 1; }
  .tile:active { transform: scale(1.01); }
  .wide:focus { transform: scale(1.025); }
  .name { position: absolute; inset: auto 0 0; padding: 4.5rem 1.4rem 1.1rem; border-radius: 0 0 var(--radius) var(--radius); background: linear-gradient(transparent, rgb(0 0 0 / 0.8)); color: #fff; font-family: var(--display); font-weight: var(--weight); font-size: 1.55rem; text-transform: var(--case); letter-spacing: var(--tracking); }
</style>
