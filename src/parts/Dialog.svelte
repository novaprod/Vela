<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { fade, fly } from 'svelte/transition';
  import { ensureFocus, focusFirst, trap } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { panel, t, vela, type Question } from '../lib/state.svelte';

  let { question }: { question: Question } = $props();
  const ms = $derived(panel());

  function answer(yes: boolean) {
    const q = question;
    vela.question = null;
    if (yes) {
      sounds.select();
      q.run();
    } else {
      sounds.back();
      q.otherwise?.();
    }
    void tick().then(ensureFocus);
  }
  let root: HTMLElement;
  onMount(() => {
    focusFirst();
    return trap(root, (b) => b === 'b' && (answer(false), true));
  });
</script>

<div class="veil" data-scope bind:this={root} transition:fade={{ duration: ms }}>
  <div class="box" role="alertdialog" aria-label={question.title} transition:fly={{ y: 30, duration: ms }}>
    <h2>{question.title}</h2>
    <p class="dim">{question.text}</p>
    <div data-row>
      <button class="btn" data-nav data-first={question.danger || undefined} onclick={() => answer(false)}>{question.no ?? t('cancel')}</button>
      <button class={['btn main', { danger: question.danger }]} data-nav data-first={!question.danger || undefined} onclick={() => answer(true)}>{question.yes}</button>
    </div>
  </div>
</div>

<style>
  .veil { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; background: rgb(0 0 0 / 0.6); }
  .box { width: 46rem; padding: 3rem; border-radius: calc(var(--radius) * 1.4); background: var(--solid); border: 0.1rem solid var(--line); }
  h2 { font-size: 2.3rem; }
  p { margin: 1rem 0 2.4rem; font-size: 1.3rem; }
  div[data-row] { display: flex; gap: 1.1rem; }
</style>
