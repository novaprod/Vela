<script lang="ts">
  import { total, week } from '../lib/activity';
  import { capital, time, when } from '../lib/format';
  import { openGame, t, vela } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import Hints from '../parts/Hints.svelte';
  import WeekBars from '../parts/WeekBars.svelte';

  let chosen = $state(6);
  const days = $derived(week());
  const now = $derived(total(days) / 60);
  const change = $derived(Math.round(now - total(week(1)) / 60));
  const find = (id: string) => vela.games.find((g) => g.id === id);
  const day = $derived(days[chosen].games.map(([id, secs]) => ({ game: find(id), secs })).filter((x) => x.game).slice(0, 4));
  const top = $derived(vela.games.filter((g) => g.minutes).sort((a, b) => b.minutes - a.minutes).slice(0, 5));
  const latest = $derived([...vela.sessions].sort((a, b) => b.start - a.start).slice(0, 12).map((s) => ({ ...s, game: find(s.id) })).filter((s) => s.game));
  const clock = (unix: number) => new Intl.DateTimeFormat(vela.locale || undefined, { hour: 'numeric', minute: '2-digit' }).format(new Date(unix * 1000));
  const title = $derived(capital(chosen === 6 ? t('today') : new Intl.DateTimeFormat(vela.lang, { weekday: 'long', day: 'numeric', month: 'long' }).format(new Date((days[chosen].start + 43200) * 1000))));
</script>

{#snippet row(game: Game, text: string, note = '')}
  <button class="line" data-nav data-game={game.id} onclick={() => openGame(game)}>
    <span class="thumb">{#if game.cover}<img src={game.cover} alt="" loading="lazy" />{:else if game.icon}<img class="icon" src={game.icon} alt="" />{/if}</span>
    <span class="grow"><b class="one">{game.title}</b>{#if note}<small>{note}</small>{/if}</span>
    <span class="num">{text}</span>
  </button>
{/snippet}

<div class="page scroll" data-scroll="y">
  {#if top.length || latest.length}
    <div class="first" data-block>
      <div class="sum">
        <h1 class="num">{time(now)}</h1>
        <p>{t('weekTotal')}</p>
        <p class="dim">{!vela.sessions.length ? t('countingFrom') : Math.abs(change) < 5 ? t('sameAsBefore') : t(change > 0 ? 'moreThanBefore' : 'lessThanBefore', { time: time(Math.abs(change)) })}</p>
      </div>
      <div class="chart"><WeekBars {days} bind:chosen /></div>
      <div class="day">
        <h2>{title}</h2>
        {#if day.length}
          {#each day as d (d.game!.id)}<p><span class="one">{d.game!.title}</span><span class="num dim">{time(d.secs / 60)}</span></p>{/each}
        {:else}<p class="dim">{t('noPlay')}</p>{/if}
      </div>
    </div>
    <div class="two">
      {#if latest.length}<section><h2>{t('latest')}</h2>{#each latest as s (s.id + s.start)}{@render row(s.game!, time(s.secs / 60), `${capital(when(s.start))}, ${clock(s.start)}`)}{/each}</section>{/if}
      <section><h2>{t('mostPlayed')}</h2>{#each top as game (game.id)}{@render row(game, time(game.minutes))}{/each}</section>
    </div>
  {:else}
    <div class="none"><h1>{t('noActivity')}</h1><p class="dim">{t('noActivityText')}</p></div>
  {/if}
</div>
<Hints list={[['b', t('back')], ['a', t('details')]]} />

<style>
  .page { padding-bottom: 8rem; mask-image: linear-gradient(transparent 6.8rem, #000 8.6rem calc(100% - 6rem), transparent calc(100% - 3.6rem)); }
  .first { display: grid; grid-template-columns: 24rem 1fr 24rem; gap: 3.5rem; align-items: stretch; padding: 1rem 0 3rem; }
  .sum { align-self: end; }
  .sum h1 { font-size: 4.6rem; margin-bottom: 0.5rem; }
  .sum p { font-size: 1.3rem; }
  .chart { height: 24rem; }
  .day { padding-top: 3rem; }
  .day p { display: flex; justify-content: space-between; gap: 1rem; padding: 0.55rem 0; font-size: 1.2rem; }
  .day h2 { margin-bottom: 0.7rem; }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 3.5rem; }
  .two > * { min-width: 0; }
  .two h2 { margin: 0 0 0.7rem 1rem; }
  .line { padding: 0.6rem 1rem; }
  .line > .num { font-weight: 600; font-size: 1.2rem; }
  .thumb { width: 3rem; height: 4rem; flex: none; border-radius: 0.4rem; overflow: hidden; background: var(--panel); display: grid; filter: var(--art); }
  .thumb img { width: 100%; height: 100%; object-fit: cover; }
  .thumb .icon { object-fit: contain; padding: 0.4rem; }
  .none { padding-top: 16vh; }
  .none p { margin-top: 1.2rem; font-size: 1.4rem; }
</style>
