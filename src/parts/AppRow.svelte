<script lang="ts">
  import { vela } from '../lib/state.svelte';
  import AppTile, { findApp } from './AppTile.svelte';

  let { shape = 'bar', middle = false }: { shape?: 'bar' | 'tall' | 'round'; middle?: boolean } = $props();
  const apps = $derived(vela.settings.pinnedApps.map(findApp).filter((a) => !!a));
</script>

{#if apps.length}
  <div class={['apps scroll', shape, { middle }]} data-row data-scroll="x">
    {#each apps as app (app.id)}<div><AppTile {app} {shape} /></div>{/each}
  </div>
{/if}

<style>
  .apps { display: flex; gap: 1.1rem; padding: 0.9rem 5.5rem; margin: 0 -5.5rem; }
  .apps > div { flex: none; width: 15rem; }
  .middle { justify-content: safe center; }
  .round { gap: 0.6rem; }
  .round > div { width: 8rem; }
  .tall { gap: 1.5rem; padding-block: 1.3rem; }
  .tall > div { width: 14rem; height: 21rem; }
</style>
