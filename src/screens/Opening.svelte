<script lang="ts">
  import { onMount } from 'svelte';
  import { fade } from 'svelte/transition';
  import { trap } from '../lib/nav';
  import { panel, t, vela } from '../lib/state.svelte';
  import Glyph from '../parts/Glyph.svelte';

  // Shown for a moment before anything that is not made for a controller.
  let { app }: { app: { name: string; tv: boolean; web: boolean } } = $props();
  let root: HTMLElement;
  // The lesson is about the pad, whatever device was used to get here.
  const pad = $derived(vela.glyphs === 'keyboard' ? vela.pad.kind || 'xbox' : '');
  onMount(() => trap(root, () => true));
</script>

<div class="open" data-scope bind:this={root} transition:fade={{ duration: panel() }}>
  <h1>{app.name}</h1>
  {#if app.web && !app.tv && vela.pad.connected}
    <p><Glyph button="move" size={2.2} /><Glyph button="ls" size={2.2} />{t('appArrows')}</p>
    <p><Glyph button="guide" size={2.2} /> {t('howHome')}</p>
  {:else if !app.tv && vela.pad.connected}
    <p>{t('appHow')}</p>
    <ul>
      <li><Glyph button="ls" size={2.6} kind={pad} />{t('howMove')}</li>
      <li><Glyph button="a" size={2.6} kind={pad} />{t('howClick')}</li>
      <li><Glyph button="rs" size={2.6} kind={pad} />{t('howScroll')}</li>
      <li><Glyph button="y" size={2.6} kind={pad} />{t('howType')}</li>
      <li><Glyph button="guide" size={2.6} kind={pad} />{t('howHome')}</li>
    </ul>
  {:else}
    <p><Glyph button="guide" size={2.2} /> {t('howHome')}</p>
  {/if}
</div>

<style>
  .open { position: fixed; inset: 0; z-index: 50; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 1.2rem; background: var(--bg); }
  h1 { font-size: 4.6rem; }
  p { font-size: 1.5rem; display: flex; align-items: center; gap: 0.8rem; color: var(--dim); }
  ul { display: flex; gap: 3rem; list-style: none; padding: 0; margin-top: 2.4rem; }
  li { display: flex; flex-direction: column; align-items: center; gap: 0.9rem; font-weight: 600; font-size: 1.2rem; }
</style>
