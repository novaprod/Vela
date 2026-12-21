<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { fade } from 'svelte/transition';
  import { LAYOUTS, SOUND_PACKS, THEMES } from '../lib/catalog';
  import type { Key } from '../lib/i18n';
  import { SAMPLES } from '../lib/layouts';
  import { focusFirst, onPad, reveal, trap } from '../lib/nav';
  import { previewPack, setSound, sounds } from '../lib/sound';
  import type { SoundPack } from '../lib/types';
  import { applyLook, panel, t, vela } from '../lib/state.svelte';
  import Glyph from './Glyph.svelte';
  import Hints from './Hints.svelte';
  import HomeView from './HomeView.svelte';
  import Icon from './Icon.svelte';

  // Theme, layout or sounds, chosen while looking at the real Home with your own games.
  // Up and down go through the names and change the Home at once, left and right
  // go through its games, so its movement can be tried too. Nothing is saved
  // until A. Sounds are heard at once, and again on every move. `alone` is the full screen version, closed with B.
  let { kind, title, text = '', alone = false, onchoose, oncancel }: { kind: 'theme' | 'layout' | 'sound'; title: string; text?: string; alone?: boolean; onchoose: (id: string) => void; oncancel?: () => void } = $props();
  let root: HTMLElement;
  // svelte-ignore state_referenced_locally
  const list: { id: string; name: Key; note: Key }[] = { theme: THEMES, layout: LAYOUTS, sound: SOUND_PACKS }[kind];
  // svelte-ignore state_referenced_locally
  const saved: string = vela.settings[kind === 'sound' ? 'soundPack' : kind];
  let at = $state(saved);
  let wide = $state(0);
  const theme = $derived(kind === 'theme' ? at : vela.settings.theme);
  const layout = $derived(kind === 'layout' ? at : vela.settings.layout);
  const games = $derived(vela.recent.length ? vela.recent.slice(0, 15) : SAMPLES);

  function show(id: string) {
    at = id;
    if (kind === 'theme') applyLook({ theme: id });
    if (kind === 'sound') {
      // Heard even with the menu sounds off: that is what this list is for.
      setSound(true, id as SoundPack, theme);
      previewPack(id as SoundPack, theme);
    }
    void tick().then(mark);
  }
  function choose(id: string) {
    sounds.select();
    onchoose(id);
  }
  function mark() {
    root?.querySelectorAll('.home [data-shown]').forEach((el) => el.removeAttribute('data-shown'));
    const own = vela.spot && `.home [data-nav][data-game="${CSS.escape(vela.spot.id)}"]`;
    // The cover, not a Play button that belongs to the same game.
    const tile = own && (root?.querySelector<HTMLElement>(`${own}:has(.cover)`) ?? root?.querySelector<HTMLElement>(own));
    if (!tile) return;
    tile.setAttribute('data-shown', '');
    reveal(tile, false);
  }
  function browse(step: number) {
    const next = games[games.findIndex((g) => g.id === vela.spot?.id) + step];
    if (!next) return sounds.edge();
    vela.spot = next;
    sounds.move();
    void tick().then(mark);
  }

  onMount(() => {
    const spot = vela.spot;
    vela.spot = games[0];
    vela.app = null;
    focusFirst(root);
    mark();
    const stop = alone
      ? trap(root, (button) => {
          if (button !== 'b') return false;
          sounds.back();
          applyLook();
          oncancel?.();
          return true;
        })
      : () => {};
    const sideways = onPad((button) => {
      if (root.closest('[inert]') || (button !== 'left' && button !== 'right')) return false;
      browse(button === 'right' ? 1 : -1);
      return true;
    });
    return () => {
      sideways();
      stop();
      vela.spot = spot ?? vela.recent[0] ?? null;
    };
  });
</script>

<div class={['pick', { alone }]} data-scope={alone || undefined} bind:this={root} transition:fade={{ duration: alone ? panel() : 0 }}>
  <!-- The whole screen, in the room the list leaves: nothing of it is ever cut. -->
  <div class="stage"><div class="screen" bind:clientWidth={wide} style:--k={wide / innerWidth}><div style:width="{innerWidth}px" style:height="{innerHeight}px"><HomeView {theme} {layout} /></div></div></div>
  <div class="side">
    <h1>{title}</h1>
    {#if text}<p class="dim">{text}</p>{/if}
    <div class="names scroll" data-scroll="y">
      {#each list as item, i (item.id)}
        <button class={['line', { on: item.id === saved }]} data-nav data-first={item.id === saved || (i === 0 && !list.some((x) => x.id === saved)) || undefined} onpick={() => show(item.id)} onclick={() => choose(item.id)}>
          <span class="grow"><b>{t(item.name)}</b><small>{t(item.note)}</small></span>
          {#if item.id === saved}<Icon name="check" size={1.5} />{/if}
        </button>
      {/each}
    </div>
    <p class="how"><Glyph button="move" size={2} />{t(kind === 'sound' ? 'browseSounds' : 'browseGames')}</p>
  </div>
  {#if alone}<Hints list={[['b', t('back')], ['a', t('select')]]} name="none" />{/if}
</div>

<style>
  .pick { position: absolute; inset: 0; overflow: hidden; background: var(--bg); }
  .stage { position: absolute; inset: 0 0 0 36rem; display: grid; place-items: center; padding: 0 3rem; }
  .screen { position: relative; width: 100%; aspect-ratio: 16 / 9; overflow: hidden; border-radius: calc(var(--radius) * 1.2); box-shadow: 0 0 0 0.12rem var(--line), 0 2rem 5rem rgb(0 0 0 / 0.45); }
  .screen > div { position: absolute; left: 0; top: 0; transform: scale(var(--k)); transform-origin: 0 0; }
  .alone { position: fixed; z-index: 44; background: var(--bg); }
  .side { position: absolute; z-index: 60; inset: 0 auto 0 0; width: 36rem; display: flex; flex-direction: column; padding: 4.2rem 1.6rem 3rem 4.4rem; }
  h1 { font-size: 2.6rem; line-height: 1.1; }
  p { margin: 0.8rem 0 0; font-size: 1.2rem; max-width: 30rem; }
  .names { flex: 1; min-height: 0; display: flex; flex-direction: column; gap: 0.3rem; margin: 2rem -1rem 0; padding: 0.6rem 1rem; }
  .names .line { min-height: 4.6rem; }
  .names .line b { font-size: 1.45rem; }
  .names .line small { font-size: 1.12rem; }
  .names .on:not(:focus) { background: var(--panel); }
  .how { display: flex; align-items: center; gap: 0.8rem; font-weight: 600; }
</style>
