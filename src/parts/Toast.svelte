<script lang="ts">
  import { fly } from 'svelte/transition';
  import { panel, vela } from '../lib/state.svelte';
</script>

<div class="place" role="status">
  {#key vela.toast?.id}
    {#if vela.toast}<p in:fly={{ y: 40, duration: panel() }} out:fly={{ y: 20, duration: panel() * 0.6 }}>{vela.toast.text}</p>{/if}
  {/key}
</div>

<style>
  .place { position: fixed; z-index: 80; left: 50%; bottom: 5.4rem; translate: -50% 0; display: grid; pointer-events: none; }
  p { grid-area: 1 / 1; justify-self: center; padding: 1rem 2rem; border-radius: 10rem; background: var(--ink); color: var(--bg); font-weight: 650; font-size: 1.2rem; white-space: nowrap; }
</style>
