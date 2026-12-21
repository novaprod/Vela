<script lang="ts">
  import type { Day } from '../lib/activity';
  import { time } from '../lib/format';
  import { t, vela } from '../lib/state.svelte';

  // Time played, one bar per day. The number is written on today and on the day
  // you are looking at; the full list of sessions sits below the chart.
  let { days, small = false, chosen = $bindable(6) }: { days: Day[]; small?: boolean; chosen?: number } = $props();
  const top = $derived(Math.max(...days.map((d) => d.secs), 3600));
  const name = (d: Day, long: boolean) => new Intl.DateTimeFormat(vela.lang, { weekday: long ? 'short' : 'narrow' }).format(new Date((d.start + 43200) * 1000));
</script>

{#if small}
  <span class="bars small" aria-hidden="true">
    {#each days as d, i (d.start)}<span class={['day', { today: i === 6 }]}><i style:height="{(d.secs / top) * 100}%"></i></span>{/each}
  </span>
{:else}
  <div class="bars" data-row role="group" aria-label={t('dayBars')}>
    {#each days as d, i (d.start)}
      <button class={['day', { today: i === 6, on: chosen === i }]} data-nav data-first={i === 6 || undefined} onpick={() => (chosen = i)} aria-label="{name(d, true)}: {time(d.secs / 60)}">
        <span class="col"><i style:height="{(d.secs / top) * 100}%">{#if d.secs && (chosen === i || i === 6)}<em class="num">{time(d.secs / 60)}</em>{/if}</i></span>
        <small>{i === 6 ? t('today') : name(d, true)}</small>
      </button>
    {/each}
  </div>
{/if}

<style>
  .bars { display: grid; grid-template-columns: repeat(7, 1fr); height: 100%; }
  .day { display: flex; flex-direction: column; align-items: center; border-radius: calc(var(--radius) * 0.7); padding: 3rem 0 0.7rem; }
  button.day { container-type: inline-size; }
  .col { flex: 1; width: 100%; display: flex; align-items: flex-end; justify-content: center; border-bottom: 0.12rem solid var(--line); min-height: 0; }
  i { position: relative; width: 1.5rem; min-height: 0; border-radius: 0.35rem 0.35rem 0 0; background: var(--accent); opacity: 0.5; transition: height var(--slow) var(--ease), opacity var(--quick); }
  .on i, .today i { opacity: 1; }
  em { position: absolute; bottom: calc(100% + 0.5rem); left: 50%; translate: -50%; width: 96cqw; text-align: center; font: 650 1.1rem / 1.1 var(--body); color: var(--ink); }
  small { padding-top: 0.7rem; color: var(--dim); font-size: 1.1rem; }
  .on small { color: var(--ink); }
  .small { display: grid; align-self: stretch; gap: 0.3rem; max-width: 10rem; width: 100%; justify-self: end; }
  .small .day { padding: 0; justify-content: flex-end; }
  .small i { width: 0.7rem; border-radius: 0.2rem 0.2rem 0 0; }
</style>
