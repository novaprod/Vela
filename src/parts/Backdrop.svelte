<script lang="ts">
  import { fade } from 'svelte/transition';
  import { rgbOf } from '../lib/format';
  import { vela } from '../lib/state.svelte';

  // The room behind everything: the theme's own scene, plus the art of the game
  // in the spotlight, or the colour of the app in focus. `level` says how much
  // of the art to show.
  let { level }: { level: 'full' | 'soft' | 'none' } = $props();
  let image = $state('');
  let wash = $state('');

  $effect(() => {
    const game = vela.spot;
    const app = vela.app;
    // An app in focus gives the room its colour instead of a picture.
    const next = app?.color ? '' : game?.hero || game?.wide || '';
    // Wait until the player settles on something, so fast browsing stays calm.
    let gone = false;
    const timer = setTimeout(() => {
      // The picture fades in when it is ready to be drawn, not while it loads.
      const ready = next ? Object.assign(new Image(), { src: next }).decode().catch(() => {}) : Promise.resolve();
      void ready.then(() => !gone && (image = next));
      wash = app?.color || '';
      document.documentElement.style.setProperty('--glow', app?.color ? rgbOf(app.color) : game?.color || '255 122 77');
    }, 130);
    return () => ((gone = true), clearTimeout(timer));
  });
  const ms = $derived(vela.settings.motion === 'off' ? 0 : 500);
</script>

<div class="room" aria-hidden="true">
  <div class="scene"></div>
  {#key wash}
    {#if wash}<div class="wash" style:--c={wash} in:fade={{ duration: ms }} out:fade={{ duration: ms, delay: ms / 3 }}></div>{/if}
  {/key}
  <div class="art {level}">
    {#key image}
      {#if image}<img src={image} alt="" in:fade={{ duration: ms }} out:fade={{ duration: ms, delay: ms / 3 }} />{/if}
    {/key}
  </div>
  <div class="shade {level}"></div>
</div>

<style>
  .room { position: absolute; inset: 0; overflow: hidden; background: var(--bg); view-transition-name: room; }
  .scene, .art, .shade, .wash, .art img { position: absolute; inset: 0; width: 100%; height: 100%; }
  .scene { background: var(--scene); transition: background var(--slow); }
  .wash { background: radial-gradient(70rem 50rem at 82% 0%, color-mix(in srgb, var(--c) 34%, transparent), transparent 70%), linear-gradient(0deg, color-mix(in srgb, var(--c) 15%, transparent), transparent 48%); }
  .art { transition: opacity var(--slow); filter: var(--art); }
  .art img { object-fit: cover; object-position: 60% 25%; }
  .art.none { opacity: 0; }
  .art.soft { opacity: var(--soft, 0.2); }
  .art.full { mask-image: linear-gradient(90deg, rgb(0 0 0 / 0.12) 6%, rgb(0 0 0 / 0.4) 32%, #000 66%); }
  .shade.full { background: linear-gradient(0deg, var(--bg) 3%, color-mix(in srgb, var(--bg) 82%, transparent) 34%, transparent 70%), linear-gradient(180deg, color-mix(in srgb, var(--bg) var(--veil), transparent) var(--veil-to), transparent 24%); }
</style>
