<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { fade, fly } from 'svelte/transition';
  import { ensureFocus, focusFirst, trap } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { panel, vela, type Picker } from '../lib/state.svelte';
  import Icon from './Icon.svelte';

  // A short list to choose one thing from.
  let { picker }: { picker: Picker } = $props();
  const ms = $derived(panel());
  let root: HTMLElement;

  function choose(id: string | null) {
    const { run } = picker; // `picker` is gone as soon as the list closes.
    vela.picker = null;
    if (id === null) sounds.back();
    else {
      sounds.select();
      run(id);
    }
    void tick().then(ensureFocus);
  }
  onMount(() => {
    focusFirst();
    return trap(root, (b) => b === 'b' && (choose(null), true));
  });
</script>

<div class="veil" data-scope bind:this={root} transition:fade={{ duration: ms }}>
  <button class="out" tabindex="-1" aria-label="close" onclick={() => choose(null)}></button>
  <section transition:fly={{ y: 30, duration: ms }}>
    <h2>{picker.title}</h2>
    <div class="scroll" data-scroll="y">
      {#each picker.options as o (o.id)}
        <button class="line" data-nav data-first={o.id === picker.value || undefined} onclick={() => choose(o.id)}>
          <span class="grow"><b>{o.label}</b>{#if o.note}<small>{o.note}</small>{/if}</span>
          {#if o.id === picker.value}<Icon name="check" />{/if}
        </button>
      {/each}
    </div>
  </section>
</div>

<style>
  .veil { position: fixed; inset: 0; z-index: 55; display: grid; place-items: center; background: rgb(0 0 0 / 0.6); }
  .out { position: absolute; inset: 0; }
  section { position: relative; width: 42rem; padding: 2.4rem; border-radius: calc(var(--radius) * 1.4); background: var(--solid); border: 0.1rem solid var(--line); }
  h2 { margin: 0 1.6rem 1.4rem; font-size: 2rem; }
  .scroll { max-height: 34rem; padding: 0.4rem; }
</style>
