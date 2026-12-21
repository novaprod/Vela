<script lang="ts" module>
  import { WEB_APPS } from '../lib/catalog';
  import { openApp, vela } from '../lib/state.svelte';
  import type { App } from '../lib/types';

  export function findApp(id: string): App | undefined {
    return WEB_APPS.find((a) => a.id === id) ?? vela.pcApps.find((a) => a.id === id);
  }
</script>

<script lang="ts">
  import AppSign from './AppSign.svelte';

  // Quiet until you land on it: then the app's own colour fills it. The shape
  // follows the layout: "bar" sign and name side by side, "tall" like a cover,
  // "round" a disc with the name below.
  let { app, first = false, pinned = false, shape = 'bar' }: { app: App; first?: boolean; pinned?: boolean; shape?: 'bar' | 'tall' | 'round' } = $props();
</script>

<button class={['app', shape, { web: app.color }]} data-nav data-app={app.id} data-first={first || undefined} aria-label={app.name} style:--c={app.color} style:--i={app.ink} onclick={() => openApp(app)}>
  <span class="face" data-ring-here>
    <span class="sign"><AppSign {app} /></span>
    {#if shape !== 'round'}<b>{app.name}</b>{/if}
  </span>
  {#if shape === 'round'}<b class="one">{app.name}</b>{/if}
  {#if pinned}<em></em>{/if}
</button>

<style>
  .app { position: relative; display: block; width: 100%; height: 100%; transition: transform var(--slow) var(--ease); }
  .app:focus { transform: scale(1.04); z-index: 2; }
  .face { display: flex; align-items: center; width: 100%; height: 100%; background: var(--panel); border-radius: calc(var(--radius) * 0.9); transition: background var(--quick), color var(--quick); }
  .app:focus .face { background: var(--panel-up); }
  .sign { flex: none; transition: color var(--quick); }
  /* Mixed with the ink, so a dark brand can be read on a dark theme and a light one on paper. */
  .web .sign { color: color-mix(in oklab, var(--c) 72%, var(--ink)); }
  .web:focus .face { background: var(--c); color: var(--i); }
  .web:focus .sign { color: var(--i); }
  b { font-weight: 650; font-size: 1.2rem; line-height: 1.15; }

  .bar .face { gap: 1.1rem; min-height: 5.2rem; padding: 0.8rem 1.4rem; }
  .bar .sign { width: 2.5rem; height: 2.5rem; }
  .bar b { display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }

  .tall .face { flex-direction: column; align-items: flex-start; justify-content: space-between; padding: 11%; border-radius: var(--radius); }
  .tall .sign { width: 46%; max-width: 6rem; aspect-ratio: 1; }
  .tall b { font-family: var(--display); font-weight: var(--weight); letter-spacing: var(--tracking); text-transform: var(--case); font-size: 1.45rem; line-height: 1.05; overflow-wrap: anywhere; }

  .round { display: flex; flex-direction: column; align-items: center; gap: 0.6rem; }
  .round .face { justify-content: center; width: 5.2rem; height: 5.2rem; border-radius: 50%; }
  .round .sign { width: 2.5rem; height: 2.5rem; }
  .round b { max-width: 100%; font-size: 1.1rem; color: var(--dim); transition: color var(--quick); }
  .round:focus b { color: var(--ink); }

  em { position: absolute; top: 0.7rem; right: 0.7rem; width: 0.6rem; height: 0.6rem; border-radius: 50%; background: var(--accent); outline: 0.16rem solid var(--bg); }
</style>
