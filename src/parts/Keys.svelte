<script lang="ts">
  import { sounds } from '../lib/sound';
  import { t, vela } from '../lib/state.svelte';
  import Glyph from './Glyph.svelte';

  // On-screen keys for searching inside Vela. Board.svelte is the whole keyboard.
  let { ontext, onkey }: { ontext: (text: string) => void; onkey: (name: 'backspace') => void } = $props();

  const rows = $derived(['1234567890', 'qwertyuiop', vela.lang === 'it' ? 'asdfghjklò' : "asdfghjkl'", vela.lang === 'it' ? 'zxcvbnmàèù' : 'zxcvbnm,.-']);
</script>

<div class="keys" data-keys>
  {#each rows as row, y (y)}
    <div data-row>
      {#each [...row] as key, x (x)}
        <button data-nav data-first={(y === 1 && x === 4) || undefined} onclick={() => (sounds.key(), ontext(key))}>{key}</button>
      {/each}
    </div>
  {/each}
  <div data-row>
    <button class="space" data-nav onclick={() => (sounds.key(), ontext(' '))}><Glyph button="y" size={1.5} /> {t('space')}</button>
    <button class="two" data-nav onclick={() => (sounds.key(), onkey('backspace'))}><Glyph button="x" size={1.5} /> ⌫</button>
  </div>
</div>

<style>
  .keys { display: grid; gap: 0.55rem; }
  .keys > div { display: flex; gap: 0.55rem; }
  button { flex: 1 1 0; display: flex; align-items: center; justify-content: center; gap: 0.6rem; height: 4rem; border-radius: calc(var(--radius) * 0.55); background: var(--panel); font-size: 1.5rem; font-weight: 600; transition: background var(--quick); }
  button:focus { background: var(--ink); color: var(--bg); }
  button:active { transform: scale(0.94); }
  .two { flex: 1.6 1 0; }
  .space { flex: 4 1 0; font-size: 1.15rem; }
</style>
