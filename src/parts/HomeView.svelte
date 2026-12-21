<script lang="ts">
  import { fade } from 'svelte/transition';
  import { fullArt, SAMPLES, viewOf } from '../lib/layouts';
  import { panel, vela } from '../lib/state.svelte';
  import Backdrop from './Backdrop.svelte';
  import TopBar from './TopBar.svelte';

  // The player's real Home, only to be looked at: the pickers put it beside
  // their list, Settings shows it small.
  let { theme, layout }: { theme: string; layout: string } = $props();
  const View = $derived(viewOf(layout));
  const games = $derived(vela.recent.length ? vela.recent.slice(0, 15) : SAMPLES);
</script>

<div class="home" data-theme={theme} inert>
  <Backdrop level={fullArt(layout, theme) ? 'full' : 'soft'} />
  <TopBar at="home" />
  {#key layout}<div class="still" in:fade={{ duration: panel() }}><View {games} /></div>{/key}
</div>

<style>
  .home { position: absolute; inset: 0; overflow: hidden; background: var(--bg); color: var(--ink); font-family: var(--body); }
  /* A copy must not take part in page transitions: the real Home does. */
  .home, .home :global(*) { view-transition-name: none !important; }
  .still { position: absolute; inset: 0; }
  /* Nothing here can hold the focus, so the game being looked at is marked by hand. */
  .home :global([data-shown]:not([data-ring='none'])) { outline: 0.25rem solid var(--ink); outline-offset: 0.25rem; border-radius: var(--radius); }
</style>
