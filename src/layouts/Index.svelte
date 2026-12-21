<script lang="ts">
  import { untrack } from 'svelte';
  import { summary } from '../lib/format';
  import { focus } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { goTo, openApp, openGame, play, t, vela } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import AppSign from '../parts/AppSign.svelte';
  import { findApp } from '../parts/AppTile.svelte';
  import Cover from '../parts/Cover.svelte';
  import DetailsPill from '../parts/DetailsPill.svelte';
  import Icon from '../parts/Icon.svelte';

  // The names in large type, and beside them a strip of covers that runs along:
  // both stop on the same game, at the same height.
  let { games }: { games: Game[] } = $props();
  const apps = $derived(vela.settings.pinnedApps.map(findApp).filter((a) => !!a));
  const total = $derived(games.length + apps.length + 1);
  let at = $state(0);
  let list: HTMLElement;

  // The game in the spotlight leads, also when it was not chosen from here.
  $effect(() => {
    const i = games.findIndex((g) => g.id === vela.spot?.id);
    untrack(() => i >= 0 && at < games.length && (at = i));
  });
  // Left and right hop between the games and the apps below them.
  function steer(e: CustomEvent<{ dir: string }>) {
    const { dir } = e.detail;
    if (dir !== 'left' && dir !== 'right') return;
    e.preventDefault();
    const to = dir === 'right' ? games.length : 0;
    if (dir === 'right' ? at >= games.length : at === 0) return sounds.edge();
    focus(list.children[to].querySelector('button'));
    sounds.move();
  }
  const side = (i: number) => (i === at ? 'chosen' : i < at ? 'before' : 'after');
</script>

{#snippet row(i: number, title: string, note: string, pick: () => void, open: () => void, game?: Game, app = '')}
  <li class={side(i)} style:--far={Math.min(Math.abs(i - at), 6)}>
    <button data-nav data-ring="none" data-game={game?.id} data-app={app || undefined} data-first={i === 0 || undefined} class={{ long: title.length > 24 }} onsteer={steer} onpick={() => (pick(), (at = i))} onclick={open} oncontextmenu={(e) => game && (e.preventDefault(), openGame(game))}>
      <b class="one">{title}</b>
    </button>
    <p class="dim one">{note}</p>
  </li>
{/snippet}

<div class="page">
  <div class="window">
    <ol bind:this={list} style:--at={at}>
      {#each games as g, i (g.id)}{@render row(i, g.title, summary(g), () => (vela.spot = g), () => play(g), g)}{/each}
      {#each apps as a, i (a.id)}{@render row(games.length + i, a.name, t('yourApps'), () => {}, () => openApp(a), undefined, a.id)}{/each}
      {@render row(total - 1, t('seeLibrary'), vela.visible.length === 1 ? t('oneGame') : t('games', { n: vela.visible.length }), () => {}, () => goTo('library'))}
    </ol>
  </div>
  <div class="strip" aria-hidden="true">
    <div class="film" style:--at={at}>
      {#each games as g, i (g.id)}<div class={['frame', side(i)]}><Cover game={g} />{#if i === at}<DetailsPill game={g} on />{/if}</div>{/each}
      {#each apps as a, i (a.id)}<div class={['frame', side(games.length + i)]}><div class="plate" style:--c={a.color} style:--i={a.ink}><span><AppSign app={a} /></span></div></div>{/each}
      <div class={['frame', side(total - 1)]}><div class="plate"><span><Icon name="grid" size={9} /></span></div></div>
    </div>
  </div>
</div>

<style>
  .page { isolation: isolate; padding-bottom: 0; --mid: calc((100vh - 8.4rem - var(--tabs, 0rem)) / 2 - 2.8rem); }
  /* Both columns fade out before the bar above and the hints below. */
  .window { position: absolute; left: 0; right: 42rem; top: calc(8.4rem + var(--tabs, 0rem)); bottom: 0; overflow: clip; mask-image: linear-gradient(transparent, #000 7rem calc(100% - 13rem), transparent calc(100% - 5rem)); }
  ol { --row: 5rem; position: absolute; top: var(--mid); left: 5.5rem; right: 0; list-style: none; padding: 0; transform: translateY(calc((-0.5 - var(--at)) * var(--row))); transition: transform var(--slow) var(--ease); }
  li { position: relative; height: var(--row); display: flex; align-items: center; transition: transform var(--slow) var(--ease), opacity var(--slow); opacity: calc(0.62 - var(--far) * 0.07); }
  /* The chosen name grows, and the others make room for it. */
  .before { transform: translateY(-2.3rem); }
  .after { transform: translateY(2.9rem); }
  .chosen { opacity: 1; }
  li button { width: 100%; transform: scale(0.46); transform-origin: 0 50%; transition: transform var(--slow) var(--ease); }
  .chosen button { transform: none; }
  b { display: block; line-height: 1.2; font: var(--weight) 5.2rem / 1.25 var(--display); letter-spacing: var(--tracking); text-transform: var(--case); }
  .long b { font-size: 3.6rem; }
  li:not(.chosen) .long b { font-size: 5.2rem; width: 200%; }
  li p { position: absolute; left: 0.2rem; top: calc(50% + 3.2rem); font-size: 1.4rem; opacity: 0; transition: opacity var(--quick); }
  .chosen p { opacity: 1; }
  .strip { position: absolute; z-index: -1; right: 9rem; top: 0; bottom: 0; width: 25rem; mask-image: linear-gradient(transparent 6rem, #000 15rem calc(100% - 13rem), transparent calc(100% - 4rem)); }
  .film { --step: 39.5rem; position: absolute; inset: calc(8.4rem + var(--tabs, 0rem) + var(--mid)) 0 auto; transform: translateY(calc(var(--at) * -1 * var(--step))); transition: transform calc(var(--slow) * 1.25) var(--ease); }
  .frame { position: relative; height: 37.5rem; margin-bottom: 2rem; translate: 0 -50%; transition: transform calc(var(--slow) * 1.25) var(--ease), opacity var(--slow); }
  .frame:not(.chosen) { transform: scale(0.9); opacity: 0.4; }
  .frame :global(.pill) { font-size: 1.15rem; }
  .plate { height: 100%; display: grid; place-items: center; border-radius: var(--radius); background: var(--c, var(--panel)); color: var(--i, var(--ink)); }
  .plate span { width: 11rem; height: 11rem; display: grid; place-items: center; }
</style>
