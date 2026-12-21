<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { call, on, quiet } from './lib/api';
  import { focusFirst, onPad, press } from './lib/nav';
  import { sounds } from './lib/sound';
  import { applyLook, t, vela } from './lib/state.svelte';
  import type { Boot, Button, PadInfo } from './lib/types';
  import Board from './parts/Board.svelte';
  import FocusRing from './parts/FocusRing.svelte';
  import Glyph from './parts/Glyph.svelte';
  import Hints from './parts/Hints.svelte';

  // Types into whatever Windows app is in front. This window never takes the focus.
  let ready = $state(false);
  let top = $state(false);
  /** Slid off the screen for a moment, all but a strip, to see what is below. */
  let aside = $state(false);
  let board = $state<ReturnType<typeof Board>>();

  async function load() {
    const boot = await call<Boot>('boot');
    Object.assign(vela, { settings: boot.settings, locale: boot.locale, pad: boot.pad });
    applyLook();
    ready = true;
    place(false);
    await tick();
    board?.reset();
    await tick();
    focusFirst();
  }
  function place(up: boolean, away = false) {
    top = up;
    aside = away;
    void quiet('move_keyboard', { top: up, aside: away });
  }

  // Backspace held down keeps erasing, faster after a while.
  let erasing = 0;
  function erase(n = 0) {
    board?.send({ key: 'backspace' });
    if (n) sounds.key();
    erasing = window.setTimeout(() => erase(n + 1), n ? (n > 10 ? 38 : 75) : 380);
  }
  const letGo = () => clearTimeout(erasing);

  onMount(() => {
    // Sized on its own height: the window is a strip of the screen.
    document.documentElement.style.fontSize = '3.5vh';
    void load();
    on('keyboard-open', () => (letGo(), load()));
    on<PadInfo>('pad-info', (p) => (letGo(), (vela.pad = p)));
    on('pad-up', letGo);
    on<[Button, boolean]>('pad', ([button, repeat]) => press(button, repeat));
    onPad((button) => {
      if (button !== 'x') letGo();
      // Whatever is pressed brings it back first, and types nothing.
      if (aside && button !== 'b') return place(top), sounds.open(), true;
      if (button === 'b') void quiet('close_keyboard');
      else if (button === 'x') (letGo(), erase());
      else if (button === 'y') board?.send({ label: ' ' });
      else if (button === 'menu') board?.send({ key: 'enter' });
      else if (button === 'l2') board?.send({ key: 'left' });
      else if (button === 'r2') board?.send({ key: 'right' });
      else if (button === 'l1') board?.hold('shift');
      else if (button === 'l3') board?.hold('ctrl');
      else if (button === 'r1') board?.turn();
      else if (button === 'view') place(top, true);
      else if (button === 'r3') place(!top);
      else return false;
      if (button === 'b') sounds.back();
      else sounds.key();
      return true;
    });
  });
</script>

{#if ready}
  <div class={['board', { top, aside }]} data-scope>
    <Board bind:this={board} />
    <Hints list={[['view', t('kAside')], ['r3', t(top ? 'kDown' : 'kUp')], ['b', t('close')], ['a', t('select')]]} />
  </div>
  {#if aside}<button class={['strip', { top }]} tabindex="-1" onclick={() => place(top)}><Glyph button="view" size={2} />{t('kBack')}</button>
  {:else}<FocusRing />{/if}
{/if}

<style>
  .board { position: fixed; inset: 0; padding: 1.3rem 1.6rem; background: var(--bg); border: 0.1rem solid var(--line); border-bottom: 0; border-radius: 1.8rem 1.8rem 0 0; }
  .top { border: 0.1rem solid var(--line); border-top: 0; border-radius: 0 0 1.8rem 1.8rem; }
  .aside > :global(*) { visibility: hidden; }
  /* The only part still on screen: the edge nearest the middle. */
  .strip { position: fixed; left: 0; right: 0; top: 0; height: 10vh; display: flex; align-items: center; justify-content: center; gap: 0.9rem; font-size: 1.3rem; font-weight: 650; }
  .strip.top { top: auto; bottom: 0; }
  .board :global(footer) { right: 2rem; bottom: 0.9rem; }
</style>
