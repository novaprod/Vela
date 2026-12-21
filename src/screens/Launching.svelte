<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { fade, scale } from 'svelte/transition';
  import { quiet } from '../lib/api';
  import { ensureFocus, focusFirst, trap } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { t, vela } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import Cover from '../parts/Cover.svelte';
  import Hints from '../parts/Hints.svelte';

  let { game }: { game: Game } = $props();
  let slow = $state(false);
  let root: HTMLElement;
  const ms = $derived(vela.settings.motion === 'off' ? 0 : 420);

  function cancel() {
    sounds.back();
    void quiet('cancel_launch');
    void tick().then(ensureFocus);
  }
  onMount(() => {
    focusFirst();
    const timer = setTimeout(() => (slow = true), 20000);
    const off = trap(root, (b) => b === 'b' && (cancel(), true));
    return () => (clearTimeout(timer), off());
  });
</script>

<div class="launch" data-scope bind:this={root} transition:fade={{ duration: ms / 2 }}>
  {#if game.hero}<img class="bg" src={game.hero} alt="" />{/if}
  <div class="in" in:scale={{ start: 0.9, duration: ms }}>
    <div class="cover"><Cover {game} badge={false} /></div>
    <h1>{t('starting', { name: game.title })}</h1>
    <div class="wait" role="progressbar"><i></i></div>
    <p class="dim">{t(slow ? 'startingSlow' : 'startingText')}</p>
    <button class="btn" data-nav onclick={cancel}>{t('cancel')}</button>
  </div>
  <Hints name="launch-hints" list={[['b', t('cancel')]]} />
</div>

<style>
  .launch { position: absolute; inset: 0; z-index: 40; display: grid; place-items: center; background: var(--bg); }
  .bg { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; opacity: 0.25; filter: blur(1.5rem) var(--art, none); }
  .in { position: relative; display: flex; flex-direction: column; align-items: center; text-align: center; gap: 1.5rem; }
  .cover { width: min(20rem, 32vh); aspect-ratio: 2 / 3; }
  h1 { font-size: 3.2rem; margin-top: 0.6rem; }
  p { font-size: 1.25rem; max-width: 46rem; min-height: 3.4rem; }
  .wait { width: 22rem; height: 0.4rem; border-radius: 1rem; background: var(--line); overflow: hidden; }
  .wait i { display: block; width: 40%; height: 100%; border-radius: 1rem; background: var(--accent); animation: slide 1.3s var(--ease) infinite alternate; }
  @keyframes slide { to { transform: translateX(150%); } }
</style>
