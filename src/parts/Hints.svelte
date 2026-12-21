<script lang="ts">
  import { press } from '../lib/nav';
  import type { Button } from '../lib/types';
  import Glyph from './Glyph.svelte';

  // The line at the bottom that always says what each button does here.
  let { list, name = 'hints' }: { list: ([Button, string] | false | null | undefined | '')[]; name?: string } = $props();
</script>

<footer style:view-transition-name={name}>
  {#each list.filter((x) => !!x) as [button, text] (button)}
    <button tabindex="-1" onclick={() => press(button, false, 'mouse')}><Glyph {button} /> {text}</button>
  {/each}
</footer>

<style>
  footer { position: absolute; z-index: 20; right: 5.5rem; bottom: 1.5rem; display: flex; gap: 2rem; }
  button { display: flex; align-items: center; gap: 0.65rem; font-weight: 600; font-size: 1.1rem; }
</style>
