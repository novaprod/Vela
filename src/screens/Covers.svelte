<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { fade, fly } from 'svelte/transition';
  import { call, on, quiet } from '../lib/api';
  import { ensureFocus, focusFirst, trap, used } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { panel, say, t, vela } from '../lib/state.svelte';
  import type { FoundCover, Game } from '../lib/types';
  import Cover from '../parts/Cover.svelte';
  import Hints from '../parts/Hints.svelte';
  import Icon from '../parts/Icon.svelte';
  import Keys from '../parts/Keys.svelte';

  // Another cover for a game: found by title, taken from this PC, or the original.
  let { game }: { game: Game } = $props();
  let root: HTMLElement;
  // svelte-ignore state_referenced_locally
  let title = $state(game.title);
  let writing = $state(false);
  let looking = $state(false);
  let found = $state.raw<FoundCover[]>([]);
  let over = $state.raw<FoundCover | null>(null);
  let asked = '';
  let ask = 0;
  let later: ReturnType<typeof setTimeout> | undefined;

  function look() {
    clearTimeout(later);
    const name = title.trim();
    if (!vela.settings.onlineArt || name === asked) return;
    asked = name;
    found = [];
    over = null;
    const mine = (ask = Date.now());
    looking = name.length > 1;
    if (looking) void quiet('find_covers', { title: name, ask: mine }).then(() => mine === ask && (looking = false));
  }
  function write(text: string) {
    title = text;
    clearTimeout(later);
    later = setTimeout(look, 800);
  }
  function keys(open: boolean) {
    writing = open;
    if (open) sounds.open();
    else {
      sounds.back();
      look();
    }
    void tick().then(() => (open ? focusFirst(root.querySelector<HTMLElement>('.find')!) : ensureFocus()));
  }
  function close() {
    vela.covering = null;
    void tick().then(ensureFocus);
  }
  async function change(command: string, args: Record<string, unknown>) {
    try {
      // False: the window to pick a file was closed without choosing.
      if ((await call<boolean | null>(command, { id: game.id, ...args })) === false) return;
      sounds.select();
      say(t('coverChanged'));
      close();
    } catch {
      sounds.error();
      say(t('coverFailed'));
    }
  }
  onMount(() => {
    const off = on<FoundCover>('cover-found', (f) => {
      if (f.ask === ask && !found.some((x) => x.key === f.key)) found = [...found, f].sort((a, b) => a.at - b.at);
    });
    focusFirst();
    look();
    const stop = trap(root, (button) => {
      if (button === 'b') {
        if (writing) keys(false);
        else {
          sounds.back();
          close();
        }
      } else if (button === 'x' && writing) {
        write(title.slice(0, -1));
        sounds.key();
      } else if (button === 'y') {
        if (writing) {
          write(title + ' ');
          sounds.key();
        } else keys(true);
      } else return false;
      return true;
    });
    return () => {
      ask = 0;
      clearTimeout(later);
      // An empty title stops the search that may still be running.
      void quiet('find_covers', { title: '', ask: 0 });
      off();
      stop();
    };
  });
  function typed(event: KeyboardEvent) {
    if (!writing || event.ctrlKey || vela.menu) return;
    if (event.key === 'Enter') keys(false);
    else if (event.key === 'Backspace') write(title.slice(0, -1));
    else if (event.key.length === 1) write(title + event.key);
    else return;
    used('key');
    event.preventDefault();
    event.stopImmediatePropagation();
  }
</script>

<svelte:window onkeydowncapture={typed} />

<div class="covers" data-scope bind:this={root} transition:fade={{ duration: panel() }}>
  <div class="side">
    <h1>{t('changeCover')}</h1>
    {#if writing}
      <div class="find" in:fly={{ x: -40, duration: panel() }}>
        <div class="field" data-nav tabindex="-1">{title}<i></i></div>
        <Keys ontext={(c) => write(title + c)} onkey={() => write(title.slice(0, -1))} />
      </div>
    {:else}
      <div class="now">
        <div class="big">{#if over}<img src={over.picture} alt="" />{:else}<Cover {game} badge={false} />{/if}</div>
        <p class="dim">{over?.title ?? t('coverNow')}</p>
      </div>
      <button class="line" data-nav data-first onpick={() => (over = null)} onclick={() => keys(true)}><Icon name="search" /><span class="grow"><b>{t('searchTitle')}</b><small class="one">{title}</small></span></button>
      <button class="line" data-nav onpick={() => (over = null)} onclick={() => change('cover_from_pc', {})}><Icon name="plus" /><b class="grow">{t('coverFromPc')}</b></button>
      {#if game.own}<button class="line" data-nav onpick={() => (over = null)} onclick={() => change('set_cover', { key: null })}><Icon name="restart" /><b class="grow">{t('coverOriginal')}</b></button>{/if}
    {/if}
  </div>
  <div class="found scroll" data-scroll="y">
    {#each found as f (f.key)}
      <button data-nav aria-label={f.title} onpick={() => (over = f)} onclick={() => change('set_cover', { key: f.key })}><span class="pic" data-ring-here><img src={f.picture} alt="" /></span><span class="name one">{f.title}</span></button>
    {:else}
      <p class="dim">{t(!vela.settings.onlineArt ? 'coversOff' : looking ? 'coversLooking' : 'coversNone')}</p>
    {/each}
  </div>
  <Hints list={writing ? [['x', t('erase')], ['y', t('space')], ['b', t('done')], ['a', t('select')]] : [['y', t('searchTitle')], ['b', t('back')], ['a', t('select')]]} name="none" />
</div>

<style>
  .covers { position: fixed; inset: 0; z-index: 44; display: grid; grid-template-columns: 39rem 1fr; gap: 4rem; padding: 4rem 5.5rem 5.6rem; background: var(--scene); background-color: var(--bg); }
  .side { display: flex; flex-direction: column; min-height: 0; }
  h1 { font-size: 2.8rem; margin-bottom: 1.8rem; }
  .now { display: flex; align-items: flex-end; gap: 1.6rem; flex: 1; min-height: 0; margin-bottom: 1.6rem; }
  .big { height: min(33rem, 100%); aspect-ratio: 2 / 3; flex: none; }
  .big img { width: 100%; height: 100%; object-fit: cover; border-radius: var(--radius); animation: appear var(--quick); }
  .now p { font-size: 1.25rem; }
  /* A title longer than the field shows its end, where the writing happens. */
  .field { height: 4.6rem; padding: 0 1.5rem; margin-bottom: 1.2rem; display: flex; align-items: center; justify-content: flex-end; border-radius: calc(var(--radius) * 0.8); background: var(--panel-up); font-size: 1.6rem; font-weight: 600; white-space: pre; overflow: hidden; }
  .field::after { content: ''; flex: 1 0 0; }
  .field i { flex: none; width: 0.15rem; height: 2rem; margin-left: 0.2rem; background: var(--accent); }
  .found { display: grid; grid-template-columns: repeat(auto-fill, minmax(12.5rem, 1fr)); gap: 1.6rem; align-content: start; padding: 1rem; margin: 0 -1rem; mask-image: linear-gradient(transparent, #000 1rem calc(100% - 2rem), transparent); }
  .found button { min-width: 0; animation: appear var(--slow) var(--ease); }
  .pic { display: block; aspect-ratio: 2 / 3; overflow: hidden; border-radius: var(--radius); background: var(--solid); }
  .pic img { width: 100%; height: 100%; object-fit: cover; }
  .name { display: block; margin-top: 0.7rem; font-size: 1.05rem; color: var(--dim); }
  .found button:focus .name { color: var(--ink); }
  .found p { grid-column: 1 / -1; padding: 8rem 0; max-width: 34rem; font-size: 1.4rem; }
</style>
