<script lang="ts">
  import { sourceName } from '../lib/format';
  import { vela } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import { WEB_APPS } from '../lib/catalog';
  import AppSign from './AppSign.svelte';
  import Icon from './Icon.svelte';

  // Box art. Games without any get a simple one made from their icon and name.
  let { game, shape = 'tall', badge = true }: { game: Game; shape?: 'tall' | 'wide'; badge?: boolean } = $props();
  let broken = $state('');
  // A picture still on its way fades in; one already in memory is simply there.
  let late = $state('');
  const watch = (img: HTMLImageElement) => void (img.complete || (late = picture));
  const picture = $derived(shape === 'wide' ? game.hero || game.wide || game.cover : game.cover);
  const web = $derived(WEB_APPS.find((a) => a.id === game.app));
  const playing = $derived(vela.run?.id === game.id);
  const missing = $derived(game.installed === false);
</script>

<div class={['cover', shape, { missing }]} style:--own={game.color || 'var(--glow)'}>
  {#if picture && broken !== picture}
    <img class={{ late: late === picture }} src={picture} alt="" loading="lazy" decoding="async" draggable="false" {@attach watch} onload={() => (late = '')} onerror={() => (broken = picture)} />
    {#if shape === 'wide' && game.logo && game.hero}<img class="logo" src={game.logo} alt="" />{/if}
  {:else if web}
    <div class="made web" style:--c={web.color} style:--i={web.ink}>
      <span><AppSign app={web} /></span>
      <strong>{game.title}</strong>
    </div>
  {:else}
    <div class="made">
      {#if game.icon}<img class="haze" src={game.icon} alt="" /><img src={game.icon} alt="" />{/if}
      <strong>{game.title}</strong>
      <small>{sourceName(game.source)}</small>
    </div>
  {/if}
  {#if badge && (playing || missing || game.favorite)}
    <span class={['badge', { playing }]}><Icon name={playing ? 'play' : missing ? 'download' : 'heartFull'} size={1} /></span>
  {/if}
</div>

<style>
  .cover { position: relative; width: 100%; height: 100%; overflow: hidden; border-radius: var(--radius); background: var(--solid); filter: var(--art); }
  .cover > img { width: 100%; height: 100%; object-fit: cover; }
  .cover > img { transition: opacity var(--quick); }
  .cover > .late { opacity: 0; }
  .cover > .logo { position: absolute; left: 8%; bottom: 9%; width: auto; height: auto; max-width: 55%; max-height: 42%; object-fit: contain; object-position: left bottom; }
  .made { position: absolute; inset: 0; display: flex; flex-direction: column; justify-content: flex-end; padding: 10%; background: linear-gradient(160deg, rgb(var(--own) / 0.55), rgb(var(--own) / 0.1) 70%), #14191c; color: #fff; }
  .web { justify-content: space-between; background: var(--c); color: var(--i); }
  .web span { width: 52%; max-width: 9rem; aspect-ratio: 1; }
  .made img { width: 46%; margin: auto auto auto 0; max-height: 45%; object-fit: contain; object-position: left; }
  /* The icon again, huge and out of focus, so the cover has its colours. */
  .made .haze { position: absolute; inset: -20%; width: 140%; height: 140%; max-height: none; margin: 0; object-fit: cover; filter: blur(2.2rem) saturate(1.4); opacity: 0.42; }
  .made > :not(.haze) { position: relative; }
  .made strong { font-family: var(--display); font-weight: var(--weight); font-size: 1.5rem; line-height: 1.05; overflow-wrap: anywhere; text-transform: var(--case); }
  /* A wide tile already writes the name at the bottom. */
  .wide .made :is(strong, small) { display: none; }
  .made small { margin-top: 0.4rem; opacity: 0.75; font-size: 0.95rem; }
  .badge { position: absolute; top: 0.7rem; right: 0.7rem; display: grid; place-items: center; width: 2rem; height: 2rem; border-radius: 50%; background: rgb(0 0 0 / 0.6); color: #fff; }
  .badge.playing { background: var(--accent); color: var(--on-accent); }
</style>
