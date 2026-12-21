<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { fly } from 'svelte/transition';
  import { sourceName, summary } from '../lib/format';
  import { ensureFocus, focusFirst, onPad, used } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { openGame, panel, t, vela } from '../lib/state.svelte';
  import Glyph from '../parts/Glyph.svelte';
  import Hints from '../parts/Hints.svelte';
  import Icon from '../parts/Icon.svelte';
  import Keys from '../parts/Keys.svelte';
  import Tile from '../parts/Tile.svelte';
  import type { Game } from '../lib/types';

  let query = $state('');
  const plain = (s: string) => s.toLowerCase().normalize('NFD').replace(/[^\p{L}\p{N} ]/gu, '');

  // Where a game is comes first: three tabs, and everything else is a filter.
  const shown = $derived(vela.showHidden ? vela.games : vela.visible);
  const onPc = $derived(shown.filter((g) => g.installed !== false));
  const away = $derived(shown.filter((g) => g.installed === false));
  const favorites = $derived(shown.filter((g) => g.favorite));
  // A tab with no games left, or a value from an older Vela, falls back to "On this PC".
  const tab = $derived(vela.tab === 'toInstall' && away.length ? 'toInstall' : vela.tab === 'favorites' && favorites.length ? 'favorites' : 'pc');
  const onTab = $derived(tab === 'toInstall' ? away : tab === 'favorites' ? favorites : onPc);
  const tabs = $derived([
    { id: 'pc' as const, name: t('tabPc'), n: onPc.length },
    ...(away.length ? [{ id: 'toInstall' as const, name: t('tabInstall'), n: away.length }] : []),
    ...(favorites.length ? [{ id: 'favorites' as const, name: t('favorites'), n: favorites.length }] : []),
  ]);

  /** The order in use; hidden games, and what is not on this PC, always stay at the end. */
  function order(list: Game[]): Game[] {
    const name = (a: Game, b: Game) => a.title.localeCompare(b.title);
    const rank = (g: Game) => (g.hidden ? 2 : g.installed === false ? 1 : 0);
    return [...list].sort((a, b) => rank(a) - rank(b)
      || (vela.sort === 'time' ? b.minutes - a.minutes : vela.sort === 'recent' ? b.last - a.last : 0)
      || name(a, b));
  }
  const list = $derived.by(() => {
    const word = plain(query).trim();
    // Search looks through the whole library, whatever the tab and the filters.
    if (word) return order(vela.games.filter((g) => !g.hidden && plain(g.title).includes(word)));
    return order(onTab.filter((g) => vela.store === 'all' || g.source === vela.store));
  });

  const sorts = ['recent', 'name', 'time'] as const;
  const sortNames = $derived({ recent: t('sortRecent'), name: t('sortName'), time: t('sortTime') });
  const stores = $derived([...new Set(onTab.map((g) => g.source))].sort((a, b) => sourceName(a).localeCompare(sourceName(b))));
  const storeOpts = $derived([{ id: 'all', label: t('allStores') }, ...stores.map((id) => ({ id, label: sourceName(id) }))]);
  const hiddenCount = $derived(vela.games.filter((g) => g.hidden).length);
  // Every empty view says what to do next.
  const empty = $derived.by(() => {
    if (plain(query).trim()) return [t('nothingFound'), t('noMatchText')];
    if (vela.store !== 'all') return [t('nothingFound'), t('emptyStore', { store: sourceName(vela.store) })];
    if (!onPc.length && !away.length && hiddenCount) return [t('noGames'), t('allHiddenText')];
    return [t('noGames'), t('noGamesText')];
  });

  function turn(step: number) {
    const at = tabs.findIndex((f) => f.id === tab);
    const next = tabs[(at + step + tabs.length) % tabs.length];
    if (next.id === tab) return sounds.edge();
    sounds.move();
    vela.tab = next.id;
    void tick().then(() => focusFirst());
  }
  function pickStore() {
    sounds.open();
    vela.picker = { title: t('storeGroup'), options: storeOpts, value: vela.store, run: (id) => (vela.store = id) };
  }
  function pickOrder() {
    sounds.open();
    vela.picker = { title: t('sortBy'), options: sorts.map((id) => ({ id, label: sortNames[id] })), value: vela.sort, run: (id) => (vela.sort = id as typeof vela.sort) };
  }
  function closeSearch() {
    vela.searching = false;
    query = '';
    sounds.back();
    void tick().then(ensureFocus);
  }

  function typed(event: KeyboardEvent) {
    if (!vela.searching || event.ctrlKey || vela.menu || vela.question) return;
    if (event.key.length === 1) query += event.key;
    else if (event.key === 'Backspace') query = query.slice(0, -1);
    else return;
    used('key');
    event.preventDefault();
    event.stopImmediatePropagation();
  }

  onMount(() => {
    const off = onPad((button) => {
      // Turning tabs would change nothing behind the keyboard: search reads every tab.
      if ((button === 'l2' || button === 'r2') && !vela.searching) turn(button === 'r2' ? 1 : -1);
      else if (button === 'x') {
        if (vela.searching) {
          query = query.slice(0, -1);
          sounds.key();
        } else if (vela.spot && list.length) openGame(vela.spot);
      } else if (button === 'y') {
        if (vela.searching) {
          query += ' ';
          sounds.key();
        } else {
          vela.searching = true;
          sounds.open();
          void tick().then(() => focusFirst(document.querySelector<HTMLElement>('.find')!));
        }
      } else if (button === 'b' && vela.searching) closeSearch();
      else return false;
      return true;
    });
    return () => {
      off();
      if (!vela.page) vela.searching = false;
    };
  });
</script>

<svelte:window onkeydowncapture={typed} />

<div class={['page', { searching: vela.searching }]}>
  <div class="bar">
    <Glyph button="l2" size={1.7} />
    <div class="filters">
      {#each tabs as f (f.id)}
        <button tabindex="-1" class={{ on: f.id === tab }} onclick={() => (vela.tab = f.id, sounds.select())}>{f.name}<small class="num">{f.n}</small></button>
      {/each}
    </div>
    <Glyph button="r2" size={1.7} />
    <div class="choices" data-row>
      {#if stores.length > 1 || vela.store !== 'all'}
        <button class={{ on: vela.store !== 'all' }} data-nav onclick={pickStore}><Icon name="store" size={1.4} /><span class="one">{vela.store === 'all' ? t('allStores') : sourceName(vela.store)}</span><Icon name="down" size={1} /></button>
      {/if}
      <button data-nav onclick={pickOrder}><Icon name="chart" size={1.4} />{sortNames[vela.sort]}<Icon name="down" size={1} /></button>
      {#if hiddenCount}
        <button class={{ on: vela.showHidden }} data-nav aria-pressed={vela.showHidden} onclick={() => (vela.showHidden = !vela.showHidden, vela.showHidden ? sounds.toggleOn() : sounds.toggleOff())}><Icon name={vela.showHidden ? 'eye' : 'eyeOff'} size={1.4} />{t('hidden')} <span class="num">{hiddenCount}</span></button>
      {/if}
    </div>
  </div>

  <div class="body">
    {#if vela.searching}
      <div class="find" in:fly={{ x: -60, duration: panel() }}>
        <div class={['field', { empty: !query }]} data-nav tabindex="-1">{query || t('typeHere')}<i></i></div>
        <Keys ontext={(c) => (query += c)} onkey={() => (query = query.slice(0, -1))} />
      </div>
    {/if}
    {#if list.length}
      <div class="grid scroll" data-scroll="y">
        {#each list as game, i (game.id)}
          <div class="cell"><Tile {game} first={i === 0 && !vela.searching} opens={vela.searching || tab !== 'toInstall' ? 'page' : 'play'} /></div>
        {/each}
      </div>
    {:else}
      <div class="none"><h2>{empty[0]}</h2><p class="dim">{empty[1]}</p></div>
    {/if}
  </div>
  {#if vela.spot && list.length}<p class="now one"><b>{vela.spot.title}</b> <span class="dim">{summary(vela.spot)}</span></p>{/if}
</div>

<Hints list={vela.searching ? [['x', t('erase')], ['y', t('space')], ['b', t('close')], ['a', t('select')]] : [['y', t('search')], ['x', t('details')], ['b', t('back')], ['a', tab === 'toInstall' ? t('installGame') : t('open')]]} />

<style>
  .page { display: flex; flex-direction: column; padding-bottom: 4.9rem; }
  .bar { display: flex; align-items: center; gap: 1rem; padding-bottom: 1rem; }
  .filters { display: flex; gap: 0.3rem; overflow: hidden; }
  .filters button { padding: 0.6rem 1.2rem; border-radius: 10rem; font-weight: 600; color: var(--dim); white-space: nowrap; transition: background var(--quick), color var(--quick); }
  .filters button.on { background: var(--ink); color: var(--bg); }
  .filters button small { margin-left: 0.55rem; font-size: 1.15rem; font-weight: 500; }
  .choices { display: flex; gap: 0.8rem; margin-left: auto; }
  .choices button { display: flex; align-items: center; gap: 0.7rem; max-width: 20rem; padding: 0.6rem 1.2rem; border-radius: 10rem; background: var(--panel); font-weight: 600; white-space: nowrap; }
  .choices button:focus, .choices .on { background: var(--panel-up); }
  .choices :global(svg) { color: var(--dim); }
  .choices .one { min-width: 0; }
  .body { flex: 1; min-height: 0; display: flex; gap: 3rem; }
  .find { width: 39rem; flex: none; padding-top: 1rem; }
  .field { height: 4.6rem; padding: 0 1.5rem; margin-bottom: 1.2rem; display: flex; align-items: center; border-radius: calc(var(--radius) * 0.8); background: var(--panel-up); font-size: 1.8rem; font-weight: 600; white-space: pre; overflow: hidden; }
  .field.empty { color: var(--dim); }
  .field i { width: 0.15rem; height: 2rem; margin-left: 0.2rem; background: var(--accent); animation: blink 1s steps(2) infinite; }
  .field.empty i { order: -1; margin: 0 0.3rem 0 0; }
  @keyframes blink { 50% { opacity: 0; } }
  .grid { flex: 1; display: grid; grid-template-columns: repeat(auto-fill, minmax(13.4rem, 1fr)); gap: 1.6rem; align-content: start; padding: 1rem 5.5rem 4rem; margin: 0 -5.5rem; mask-image: linear-gradient(transparent, #000 1rem calc(100% - 3rem), transparent); }
  /* The tile pill says X opens details, but the line at the bottom already does. */
  .grid :global(.pill) { display: none; }
  .searching .grid { margin-left: -1rem; padding-left: 1rem; }
  .cell { aspect-ratio: 2 / 3; content-visibility: auto; contain-intrinsic-size: 14rem 21rem; overflow: visible; }
  .none { padding: 6rem 0; }
  .none p { margin-top: 0.6rem; font-size: 1.3rem; }
  .now { position: absolute; left: 5.5rem; bottom: 1.75rem; max-width: 46rem; font-size: 1.2rem; }
  .now b { margin-right: 0.8rem; }
</style>
