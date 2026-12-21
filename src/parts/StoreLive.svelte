<script lang="ts">
  import { when } from '../lib/format';
  import { t, vela } from '../lib/state.svelte';
  import type { Live } from '../lib/types';
  import Icon from './Icon.svelte';

  // What players say, what is new, what you have earned: the part of a store
  // page that changes. The same shape for every store.
  let { live, onread }: { live: Live; onread: (button: HTMLElement, title: string, text: string) => void } = $props();
  const number = (n: number) => new Intl.NumberFormat(vela.lang).format(n);
  const trophies = $derived(live.trophies);
</script>

{#if trophies}
  <section data-block>
    <h2>{t('trophies')}</h2>
    <div class="trophies" data-nav tabindex="-1" role="group">
      <div class="sum">
        <b class="num">{trophies.done}<small> / {trophies.total}</small></b>
        <i style:--v={trophies.done / trophies.total}></i>
      </div>
      <div class="badges">
        {#each trophies.list.slice(0, 6) as a (a.name)}
          <figure class={{ done: a.done }}>
            {#if a.picture}<img src={a.picture} alt="" />{:else}<span></span>{/if}
            <figcaption>{a.name}</figcaption>
          </figure>
        {/each}
      </div>
    </div>
  </section>
{/if}

{#if live.positive !== null || live.reviews.length}
  <section data-block>
    <h2>{t('reviews')}</h2>
    <div class="opinions" data-row>
      {#if live.positive !== null}
        <div class="vote" data-nav tabindex="-1" role="group">
          <b class="num">{live.positive}%</b>
          <strong>{live.verdict}</strong>
          <span class="dim">{t('votes', { n: number(live.votes) })}</span>
          <i style:--v={live.positive / 100}></i>
        </div>
      {/if}
      {#each live.reviews as r, n (n)}
        <button class="said" data-nav onclick={(e) => onread(e.currentTarget, t(r.good ? 'recommended' : 'notRecommended'), r.text)}>
          <span class={['mark', { good: r.good }]}><Icon name={r.good ? 'thumb' : 'thumbDown'} size={1.5} />{t(r.good ? 'recommended' : 'notRecommended')}</span>
          <p>{r.text}</p>
          {#if r.hours}<span class="dim">{t('playedHours', { n: number(r.hours) })}</span>{/if}
        </button>
      {/each}
    </div>
  </section>
{/if}

{#if live.news.length}
  <section data-block>
    <h2>{t('news')}</h2>
    <div class="news" data-row>
      {#each live.news as n (n.title + n.date)}
        <button data-nav onclick={(e) => onread(e.currentTarget, n.title, n.text)}>
          {#if n.picture}<img src={n.picture} alt="" />{:else}<span class="none"></span>{/if}
          <b>{n.title}</b><span class="dim">{when(n.date)}</span>
        </button>
      {/each}
    </div>
  </section>
{/if}

<style>
  section { margin-top: 2.6rem; }
  h2 { margin: 0 0 1.2rem; font-size: 2rem; }
  i { display: block; height: 0.5rem; border-radius: 1rem; background: var(--line); overflow: hidden; }
  i::after { content: ''; display: block; height: 100%; border-radius: 1rem; background: var(--accent); transform-origin: left; transform: scaleX(var(--v)); }
  .trophies { display: grid; grid-template-columns: 17rem 1fr; gap: 3.5rem; align-items: center; padding: 1.8rem 2rem; border-radius: var(--radius); background: var(--panel); }
  .sum b { display: block; margin-bottom: 0.9rem; font-size: 3.4rem; line-height: 1; }
  .sum small { font-size: 1.6rem; color: var(--dim); font-weight: 600; }
  .badges { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 1.4rem; }
  figure { margin: 0; text-align: center; font-size: 1.1rem; color: var(--dim); }
  figure img, figure span { display: block; width: 5rem; height: 5rem; margin: 0 auto 0.6rem; border-radius: calc(var(--radius) * 0.7); object-fit: cover; background: var(--panel-up); }
  figure:not(.done) img { filter: grayscale(1); opacity: 0.45; }
  .done { color: var(--ink); }
  figcaption { display: -webkit-box; line-clamp: 2; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; line-height: 1.25; }
  .opinions, .news { display: grid; grid-auto-flow: column; grid-auto-columns: minmax(0, 1fr); gap: 1.2rem; }
  .vote, .said { display: flex; flex-direction: column; gap: 0.7rem; min-height: 15rem; padding: 1.6rem 1.8rem; border-radius: var(--radius); background: var(--panel); text-align: left; font-size: 1.2rem; }
  .vote b { font-size: 4.2rem; line-height: 1; }
  .vote strong { font-size: 1.45rem; }
  .vote i { margin-top: auto; }
  .said p { margin: 0; flex: 1; font-size: 1.25rem; line-height: 1.45; display: -webkit-box; line-clamp: 5; -webkit-line-clamp: 5; -webkit-box-orient: vertical; overflow: hidden; overflow-wrap: anywhere; }
  .mark { display: flex; align-items: center; gap: 0.6rem; font-weight: 650; color: #ff9d8a; }
  .mark.good { color: #7fd6a4; }
  .said:focus, .vote:focus, .trophies:focus { background: var(--panel-up); }
  .news { grid-auto-columns: minmax(0, calc((100% - 2.4rem) / 3)); }
  .news button { display: flex; flex-direction: column; gap: 0.5rem; padding: 0 0 1.3rem; border-radius: var(--radius); overflow: hidden; background: var(--panel); text-align: left; font-size: 1.15rem; }
  .news button:focus { background: var(--panel-up); }
  .news img, .none { width: 100%; aspect-ratio: 16 / 7; object-fit: cover; background: var(--panel-up); }
  .news b { margin: 0.7rem 1.5rem 0; font-size: 1.35rem; line-height: 1.3; display: -webkit-box; line-clamp: 2; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .news .dim { margin: 0 1.5rem; }
</style>
