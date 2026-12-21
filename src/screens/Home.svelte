<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { quiet } from '../lib/api';
  import { current, focus, onPad } from '../lib/nav';
  import { arrange, shift } from '../lib/order';
  import { appOptions } from '../lib/apps';
  import { viewOf } from '../lib/layouts';
  import { sounds } from '../lib/sound';
  import { change, goTo, openGame, search, t, updateGame, vela } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import { findApp } from '../parts/AppTile.svelte';
  import AppRow from '../parts/AppRow.svelte';
  import Glyph from '../parts/Glyph.svelte';
  import Hints from '../parts/Hints.svelte';
  import Icon from '../parts/Icon.svelte';

  const Layout = $derived(viewOf(vela.settings.layout));
  // Home is for what you are playing. The full collection lives in the library.
  let on = $state<'game' | 'web' | 'app' | 'other'>('game');
  const look = (e: Event) => {
    const el = e.target as HTMLElement;
    const game = vela.games.find((g) => g.id === el.dataset.game);
    on = game ? (game.app?.startsWith('web:') ? 'web' : 'game') : el.dataset.app ? 'app' : 'other';
    // The room takes the colour of the app in focus, and gives it back when the focus moves on.
    vela.app = findApp(el.dataset.app ?? '') ?? null;
  };
  const favorites = $derived(vela.recent.filter((g) => g.favorite));
  // Shelves has its own row of favorites; everywhere else two tabs lead to them.
  const tabs = $derived(favorites.length > 0 && vela.settings.layout !== 'shelves');
  const group = $derived(tabs ? vela.group : 'recent');
  // The player's own order: favorites as arranged, recent games around the ones pinned in place.
  const pool = $derived(group === 'favorites' ? arrange(favorites, (g) => g.order ?? 0) : arrange(vela.recent, (g) => g.pin ?? 0));
  // While a game is being moved, Home shows this list instead.
  let work = $state<Game[] | null>(null);
  const games = $derived((work ?? pool).slice(0, 15));
  const SHOWN = 15;

  const tileOf = (id: string) => document.querySelector<HTMLElement>(`[data-nav][data-game="${CSS.escape(id)}"]`);
  async function follow(id: string) {
    await tick();
    document.querySelectorAll('[data-moving]').forEach((el) => el.removeAttribute('data-moving'));
    const tile = tileOf(id);
    tile?.setAttribute('data-moving', '');
    focus(tile);
  }

  // Moving a game: arrows carry it, A keeps the new place, B puts it back.
  let stop: (() => void) | null = null;
  $effect(() => {
    const id = vela.moving;
    if (!id || work) return;
    let list = [...pool];
    const at = list.findIndex((g) => g.id === id);
    if (at < 0) return void (vela.moving = null);
    if (at >= SHOWN) list = shift(list, at, SHOWN - 1);
    work = list;
    sounds.select();
    void follow(id);
    stop = onPad((button) => {
      if (button === 'a') finish(true);
      else if (button === 'b') finish(false);
      else if (button === 'up' || button === 'down' || button === 'left' || button === 'right') carry(button);
      return true;
    });
  });

  function carry(dir: 'up' | 'down' | 'left' | 'right') {
    const id = vela.moving;
    const tile = id && tileOf(id);
    if (!work || !tile) return;
    // The cover nearest in that direction, as the arrows would reach it.
    const me = tile.getBoundingClientRect();
    const [mx, my] = [me.left + me.width / 2, me.top + me.height / 2];
    let best = -1;
    let bestScore = Infinity;
    games.forEach((g, i) => {
      if (g.id === id) return;
      const r = tileOf(g.id)?.getBoundingClientRect();
      if (!r) return;
      const [dx, dy] = [r.left + r.width / 2 - mx, r.top + r.height / 2 - my];
      const [along, across] = dir === 'left' ? [-dx, dy] : dir === 'right' ? [dx, dy] : dir === 'up' ? [-dy, dx] : [dy, dx];
      if (along < 4) return;
      const score = along + Math.abs(across) * 3;
      if (score < bestScore) [best, bestScore] = [i, score];
    });
    if (best < 0) return sounds.edge();
    work = shift(work, work.findIndex((g) => g.id === id), best);
    sounds.move();
    void follow(id);
  }

  function finish(keep: boolean) {
    const id = vela.moving;
    stop?.();
    stop = null;
    if (keep && work) {
      const list = work.slice(0, SHOWN);
      const key = group === 'favorites' ? 'order' : 'pin';
      list.forEach((g, i) => {
        // Every favorite gets its place; among the recent ones only the moved game and those already pinned.
        if (key === 'order' ? g.order !== i + 1 : (g.id === id || g.pin) && g.pin !== i + 1) updateGame(g, { [key]: i + 1 });
      });
      sounds.select();
    } else sounds.back();
    work = null;
    vela.moving = null;
    document.querySelectorAll('[data-moving]').forEach((el) => el.removeAttribute('data-moving'));
    if (id) void tick().then(() => focus(tileOf(id)));
  }
  // A click while moving drops the game where it is.
  function grab(e: Event) {
    if (!vela.moving) return;
    e.preventDefault();
    e.stopPropagation();
    finish(true);
  }
  const movingTitle = $derived(vela.games.find((g) => g.id === vela.moving)?.title ?? '');
  function show(to: 'recent' | 'favorites') {
    if (!tabs || to === group || vela.moving) return sounds.edge();
    sounds.tab();
    change(() => {
      vela.group = to;
      vela.spot = (to === 'favorites' ? favorites : vela.recent)[0];
    }, to === 'favorites' ? 'right' : 'left');
  }

  onMount(() => {
    const off = onPad((button) => {
      if (button === 'x') {
        const app = findApp(current()?.dataset.app ?? '');
        if (app) {
          sounds.open();
          appOptions(app);
          return true;
        }
        const id = current()?.dataset.game;
        const game = vela.games.find((g) => g.id === id);
        if (game) openGame(game);
        return !!game;
      }
      if (tabs && (button === 'l2' || button === 'r2')) {
        show(button === 'r2' ? 'favorites' : 'recent');
        return true;
      }
      if (button === 'y') {
        vela.searching = true;
        goTo('library');
        return true;
      }
    });
    return () => {
      off();
      if (vela.moving) finish(false);
    };
  });
</script>

{#if games.length}
  <div class={['all', { moving: !!vela.moving }]} style:--tabs={tabs ? '3.2rem' : null} onpickcapture={look} onclickcapture={grab} oncontextmenucapture={grab}>
    <Layout {games} />
    {#if vela.moving}
      <p class="mover"><b>{t('movingGame', { name: movingTitle })}</b>{t('movingHow')}</p>
    {:else if tabs}
      <div class={['tabs', { middle: ['carousel', 'grand'].includes(vela.settings.layout) }]} data-row>
        <Glyph button="l2" size={1.6} />
        {#each ['recent', 'favorites'] as const as id (id)}
          <button data-nav class={{ on: group === id }} onclick={() => show(id)}>{t(id === 'recent' ? 'recentTab' : 'favorites')}</button>
        {/each}
        <Glyph button="r2" size={1.6} />
      </div>
    {/if}
  </div>
  <Hints list={vela.moving ? [['b', t('cancel')], ['a', t('done')]] : [['b', t('hide')], ['y', t('search')], on === 'app' ? ['x', t('more')] : on !== 'other' && ['x', t('details')], ['a', t(on === 'game' ? 'play' : 'open')]]} />
{:else}
  <div class="page empty" onpickcapture={look}>
    <h1>{vela.scanning ? t('scanTitle') : t('noGames')}</h1>
    <p class="dim">{t('noGamesText')}</p>
    <div class="row" data-row>
      <button class="btn main" data-nav data-first onclick={() => ((vela.section = 'stores'), goTo('settings'))}><Icon name="store" />{t('getStore')}</button>
      <button class="btn" data-nav onclick={search}><Icon name="restart" />{vela.scanning ? t('searching') : t('lookAgain')}</button>
      <button class="btn" data-nav onclick={() => quiet('add_game')}><Icon name="plus" />{t('addGame')}</button>
    </div>
    <AppRow />
  </div>
  <Hints list={[['b', t('hide')], ['a', t('select')]]} />
{/if}

<style>
  .all { display: contents; }
  .mover { position: absolute; z-index: 60; top: 7.6rem; left: 50%; translate: -50% 0; margin: 0; padding: 0.6rem 1.6rem; border-radius: 3rem; background: var(--ink); color: var(--bg); font-size: 1.2rem; display: flex; gap: 0.9rem; white-space: nowrap; }
  .mover b { font-weight: 700; }
  .moving :global([data-game]:not([data-moving])) { opacity: 0.55; transition: opacity var(--quick); }
  .moving :global([data-moving]) { translate: 0 -0.8rem; transition: translate var(--quick); }
  .tabs { position: absolute; z-index: 60; top: 7.6rem; left: 5.5rem; display: flex; align-items: center; gap: 0.5rem; }
  .middle { left: 50%; translate: -50% 0; }
  .tabs button { padding: 0.55rem 1.3rem; border-radius: 3rem; font-weight: 620; font-size: 1.2rem; color: var(--dim); transition: background var(--quick), color var(--quick); }
  .tabs .on { background: var(--panel-up); color: var(--ink); }
  .tabs button:focus { background: var(--ink); color: var(--bg); }
  .empty { display: flex; flex-direction: column; justify-content: center; gap: 1.6rem; }
  .empty p { max-width: 46rem; font-size: 1.45rem; }
  .row { display: flex; gap: 1.1rem; margin: 1rem 0 3rem; }
</style>
