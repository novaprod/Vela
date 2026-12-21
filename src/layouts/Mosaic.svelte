<script lang="ts">
  import { time } from '../lib/format';
  import { total, week } from '../lib/activity';
  import { goTo, t, vela } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import AppTile, { findApp } from '../parts/AppTile.svelte';
  import MoreTile from '../parts/MoreTile.svelte';
  import Tile from '../parts/Tile.svelte';
  import WeekBars from '../parts/WeekBars.svelte';

  // The last game is the largest, the two before it are medium, everything else
  // is small and regular. Six small tiles make a row, and the last two tiles,
  // the week and the library, stretch so that no row ever ends with a hole.
  let { games }: { games: Game[] } = $props();
  const days = $derived(week());
  const apps = $derived(vela.settings.pinnedApps.map(findApp).filter((a) => !!a));
  const plan = $derived.by(() => {
    let small = games.slice(3);
    let free = 6 - ((small.length + apps.length) % 6);
    // With one place left there is no room for both: the library shows that game anyway.
    if (free === 1 && small.length) [small, free] = [small.slice(0, -1), 2];
    const days = free === 1 ? 0 : Math.ceil(free / 2);
    return { small, days, more: free - days };
  });
</script>

<div class="page scroll" data-scroll="y">
  <div class="grid">
    {#each games.slice(0, 3) as game, i (game.id)}
      <div style:grid-column="span {i === 0 ? (games.length === 1 ? 12 : 6) : games.length === 2 ? 6 : 3}"><Tile {game} shape="wide" title first={i === 0} /></div>
    {/each}
    {#each plan.small as game (game.id)}<div class="small"><Tile {game} /></div>{/each}
    {#each apps as app (app.id)}<div class="small"><AppTile {app} shape="tall" /></div>{/each}
    {#if plan.days}
      <button class="week" style:grid-column="span {plan.days * 2}" data-nav onclick={() => goTo('activity')}>
        <span>{t('thisWeek')}</span>
        <strong class="num">{time(total(days) / 60)}</strong>
        <WeekBars {days} small />
      </button>
    {/if}
    <div style:grid-column="span {plan.more * 2}"><MoreTile /></div>
  </div>
</div>

<style>
  .page { padding-bottom: 8rem; mask-image: linear-gradient(transparent calc(6.8rem + var(--tabs, 0rem)), #000 calc(8rem + var(--tabs, 0rem)) calc(100% - 6rem), transparent calc(100% - 3.6rem)); }
  .grid { display: grid; grid-template-columns: repeat(12, 1fr); grid-template-rows: 22rem; grid-auto-rows: minmax(14rem, auto); gap: 1.4rem; padding-top: 0.6rem; }
  .grid > * { grid-column: span 2; min-width: 0; min-height: 0; }
  .small { aspect-ratio: 2 / 3; }
  .week { display: flex; flex-direction: column; padding: 1.5rem; border-radius: var(--radius); background: var(--panel); transition: transform var(--slow) var(--ease), background var(--quick); }
  .week:focus { background: var(--panel-up); transform: scale(1.04); }
  .week span { color: var(--dim); font-weight: 600; }
  .week strong { font: var(--weight) 2.1rem / 1.05 var(--display); margin: 0.5rem 0 1.4rem; }
  .week :global(.bars) { flex: 1; justify-self: auto; max-width: none; }
</style>
