<script lang="ts">
  import { onMount } from 'svelte';
  import { fade } from 'svelte/transition';
  import { READY } from '../lib/catalog';
  import { applyLook, panel, t, vela } from '../lib/state.svelte';
  import { fullArt, SAMPLES, viewOf } from '../lib/layouts';
  import Backdrop from './Backdrop.svelte';
  import TopBar from './TopBar.svelte';

  // The real Home with the player's own games, dressed in one ready combination
  // at a time. It is only looked at: nothing in it can be pressed, and nothing
  // is saved until one is chosen.
  let { onchoose }: { onchoose: (set: (typeof READY)[0]) => void } = $props();
  const saved = READY.findIndex((r) => r.theme === vela.settings.theme && r.layout === vela.settings.layout);
  let at = $state(Math.max(0, saved));
  const Layout = $derived(viewOf(READY[at].layout));
  const ms = $derived(panel());

  const games = $derived(vela.recent.length ? vela.recent.slice(0, 15) : SAMPLES);

  function show(i: number) {
    at = i;
    applyLook({ theme: READY[i].theme });
  }
  onMount(() => {
    vela.spot = games[0];
    vela.app = null;
    return () => (vela.spot = vela.recent[0] ?? null);
  });
</script>

<div class="try">
  <Backdrop level={fullArt(READY[at].layout, READY[at].theme) ? 'full' : 'soft'} />
  <div class="home" inert>
    <TopBar />
    {#key at}<div class="still" in:fade={{ duration: ms }}><Layout {games} /></div>{/key}
  </div>
  <div class="bar">
    <h2>{t('readyTitle')}</h2>
    <div class="sets" data-row>
      {#each READY as set, i (set.name)}
        <button data-nav data-first={i === at || undefined} onpick={() => show(i)} onclick={() => onchoose(set)}>
          <svg viewBox="0 0 64 40" fill="currentColor" aria-hidden="true">
            {#if set.layout === 'carousel'}
              <path opacity=".55" d="M2 9h15v22H2zM47 9h15v22H47z" />
              <path d="M21 3h22v34H21z" />
            {:else if set.layout === 'showcase'}
              <path d="M2 2h60v20H2z" />
              <path opacity=".55" d="M2 26h12v12H2zM18 26h12v12H18zM34 26h12v12H34zM50 26h12v12H50z" />
            {:else}
              <path d="M2 4h18v24H2zM23 4h18v24H23zM44 4h18v24H44z" />
              <path opacity=".55" d="M2 32h26v4H2z" />
            {/if}
          </svg>
          <span><b>{t(set.name)}</b><small>{t(set.note)}</small></span>
        </button>
      {/each}
    </div>
    <p class="dim">{t('readyText')}</p>
  </div>
</div>

<style>
  .try { position: absolute; inset: 0; view-transition-name: screen; }
  .home { position: absolute; inset: 0 0 15rem; overflow: hidden; }
  .still { position: absolute; inset: 0; }
  /* Leave room for the choices below the preview. */
  .still :global(.page) { padding-bottom: 0; }
  .still :global(.side .cover) { width: min(30rem, (100vh - 29rem) * 2 / 3); }
  .still :global(.rail) { --h: min(20rem, 27vh); }
  .still :global(.rail ~ .apps) { display: none; }
  .still :global(.about .text h1) { font-size: 3rem; max-width: 24ch; }
  .bar { position: absolute; inset: auto 0 0; height: 15rem; padding: 1.3rem 5.5rem 0; background: var(--solid); border-top: 0.1rem solid var(--line); }
  h2 { font-size: 1.6rem; }
  .sets { display: grid; grid-template-columns: repeat(3, 1fr); gap: 1.2rem; margin: 1rem 0 1.1rem; }
  .sets button { display: flex; align-items: center; gap: 1.2rem; min-height: 5.6rem; padding: 0.7rem 1.2rem; border-radius: var(--radius); background: var(--panel); transition: background var(--quick), color var(--quick); }
  .sets button:focus { background: var(--ink); color: var(--bg); }
  svg { width: 5rem; flex: none; }
  .sets b { font-size: 1.4rem; line-height: 1.15; }
  .sets small { display: block; font-size: 1.15rem; line-height: 1.2; }
  p { max-width: 62rem; }
</style>
