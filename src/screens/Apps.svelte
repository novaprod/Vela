<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { fly } from 'svelte/transition';
  import { appOptions } from '../lib/apps';
  import { WEB_APPS } from '../lib/catalog';
  import { current, ensureFocus, focusFirst, onPad, used } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { leave, panel, t, vela } from '../lib/state.svelte';
  import AppTile, { findApp } from '../parts/AppTile.svelte';
  import Glyph from '../parts/Glyph.svelte';
  import Hints from '../parts/Hints.svelte';
  import Icon from '../parts/Icon.svelte';
  import Keys from '../parts/Keys.svelte';

  let on = $state<string | undefined>();
  let searching = $state(false);
  let query = $state('');
  let find = $state<HTMLElement>();
  const pins = $derived(vela.settings.pinnedApps);

  // Accents and signs do not matter; names that begin with the word come first.
  const plain = (s: string) => s.toLowerCase().normalize('NFD').replace(/[^\p{L}\p{N} ]/gu, '').trim();
  const found = $derived.by(() => {
    const word = plain(query);
    const all = [...WEB_APPS, ...vela.pcApps].map((app) => ({ app, name: plain(app.name) }));
    const place = (name: string) => (name.startsWith(word) ? 0 : name.includes(` ${word}`) ? 1 : 2);
    return all.filter((x) => x.name.includes(word)).sort((a, b) => place(a.name) - place(b.name)).map((x) => x.app);
  });

  function open() {
    searching = true;
    query = '';
    sounds.open();
    void tick().then(() => focusFirst(find));
  }
  function close() {
    searching = false;
    query = '';
    sounds.back();
    void tick().then(ensureFocus);
  }
  function erase() {
    query = query.slice(0, -1);
  }

  onMount(() =>
    onPad((button) => {
      if (button === 'y') {
        if (searching) (query += ' '), sounds.key();
        else open();
      } else if (button === 'b' && searching) close();
      else if (button === 'x') {
        const app = findApp(current()?.dataset.app ?? '');
        if (app) (sounds.open(), appOptions(app));
        else if (searching) (erase(), sounds.key());
      } else return false;
      return true;
    }),
  );
  function typed(event: KeyboardEvent) {
    if (!searching || event.ctrlKey || vela.menu || vela.question || vela.picker) return;
    if (event.key.length === 1) query += event.key;
    else if (event.key === 'Backspace') erase();
    else return;
    used('key');
    event.preventDefault();
    event.stopImmediatePropagation();
  }
  // The focused app also gives the room its colour.
  const look = (e: Event) => {
    const el = e.target as HTMLElement;
    on = el.dataset.app;
    vela.app = findApp(el.dataset.app ?? '') ?? null;
  };
</script>

<svelte:window onkeydowncapture={typed} />

{#if searching}
  <div class="page looking" onpickcapture={look}>
    <div class="find" bind:this={find} in:fly={{ x: -60, duration: panel() }}>
      <div class={['field', { empty: !query }]} data-nav tabindex="-1">{query || t('typeHere')}<i></i></div>
      <Keys ontext={(c) => (query += c)} onkey={erase} />
    </div>
    <div class="results scroll" data-scroll="y">
      {#each found as app (app.id)}<AppTile {app} pinned={pins.includes(app.id)} />{:else}<p class="dim">{t('noApps')}</p>{/each}
    </div>
  </div>
{:else}
  <div class="page scroll" data-scroll="y" onpickcapture={look}>
    <button class="search" data-nav data-block onclick={open}><Icon name="search" size={1.8} /><span class="grow">{t('searchApps')}</span></button>
    <section>
      <h2>{t('tvApps')}</h2>
      <div class="tv">{#each WEB_APPS as app, i (app.id)}<AppTile {app} first={i === 0} pinned={pins.includes(app.id)} />{/each}</div>
    </section>
    <section>
      <h2>{t('pcApps')}</h2>
      <div class="pc">
        <button class="desk" data-nav onclick={() => leave('desktop')}><Icon name="desktop" size={2.6} /><b>{t('windowsDesktop')}</b></button>
        {#each vela.pcApps as app (app.id)}<AppTile {app} pinned={pins.includes(app.id)} />{/each}
      </div>
    </section>
  </div>
{/if}
<Hints list={searching ? [['x', t(on ? 'appOptions' : 'erase')], ['y', t('space')], ['b', t('close')], ['a', t(on ? 'open' : 'select')]] : [['y', t('search')], !!on && ['x', t('appOptions')], ['b', t('back')], ['a', t(on ? 'open' : 'select')]]} />

<style>
  .page { padding-bottom: 8rem; mask-image: linear-gradient(transparent 6.8rem, #000 8.6rem calc(100% - 6rem), transparent calc(100% - 3.6rem)); }
  section { margin-bottom: 2.6rem; }
  h2 { margin-bottom: 1.2rem; }
  .tv { display: grid; grid-template-columns: repeat(5, 1fr); gap: 1.2rem; grid-auto-rows: 8.4rem; }
  .pc { display: grid; grid-template-columns: repeat(auto-fill, minmax(19rem, 1fr)); gap: 1rem; }
  .search { display: flex; align-items: center; gap: 1.1rem; width: 100%; height: 4.6rem; padding: 0 1.6rem; margin-bottom: 2.2rem; border-radius: calc(var(--radius) * 0.9); background: var(--panel); box-shadow: inset 0 0 0 0.1rem var(--line); color: var(--dim); font-size: 1.35rem; font-weight: 600; text-align: left; transition: background var(--quick), color var(--quick); }
  .search:focus { background: var(--panel-up); color: var(--ink); }
  .looking { display: flex; gap: 3rem; padding-bottom: 5rem; mask-image: none; }
  .find { width: 39rem; flex: none; padding-top: 1rem; }
  .field { height: 4.6rem; padding: 0 1.5rem; margin-bottom: 1.2rem; display: flex; align-items: center; border-radius: calc(var(--radius) * 0.8); background: var(--panel-up); font-size: 1.8rem; font-weight: 600; white-space: pre; overflow: hidden; }
  .field.empty { color: var(--dim); }
  .field i { width: 0.2rem; height: 2.2rem; margin-left: 0.2rem; background: var(--accent); animation: blink 1.1s steps(2, jump-none) infinite; }
  .empty i { order: -1; margin: 0 0.3rem 0 0; }
  @keyframes blink { to { opacity: 0; } }
  .results { flex: 1; min-width: 0; padding: 1rem 5.5rem 2rem 1rem; margin-right: -5.5rem; display: grid; grid-template-columns: repeat(auto-fill, minmax(19rem, 1fr)); grid-auto-rows: 6.4rem; gap: 1rem; align-content: start; }
  .desk { display: flex; align-items: center; gap: 1.1rem; padding: 0.8rem 1.4rem; border-radius: calc(var(--radius) * 0.9); background: var(--ink); color: var(--bg); transition: transform var(--slow) var(--ease); }
  .desk:focus { transform: scale(1.04); }
  .desk b { font-size: 1.15rem; line-height: 1.15; }
</style>
