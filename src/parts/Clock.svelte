<script lang="ts">
  import { onMount } from 'svelte';
  import { vela } from '../lib/state.svelte';

  let now = $state(new Date());
  onMount(() => {
    const id = setInterval(() => (now = new Date()), 2000);
    return () => clearInterval(id);
  });
  const text = $derived(new Intl.DateTimeFormat(vela.locale || undefined, { hour: 'numeric', minute: '2-digit' }).format(now));
</script>

<time class="num">{text}</time>

<style>
  time { font-size: 1.5rem; font-weight: 650; white-space: nowrap; }
</style>
