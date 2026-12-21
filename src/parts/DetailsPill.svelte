<script lang="ts">
  import { openGame, t } from '../lib/state.svelte';
  import type { Game } from '../lib/types';
  import Glyph from './Glyph.svelte';

  // Sits on the selected cover and says which button tells more about it. The
  // button has the colour it has on the pad: a plain X here read as "close".
  let { game, on = false }: { game: Game; on?: boolean } = $props();
</script>

<span class={['pill', { on }]} role="presentation" onclick={(e) => (e.stopPropagation(), openGame(game))}><Glyph button="x" size={1.7} vivid />{t('details')}</span>

<style>
  .pill { position: absolute; top: 0.7rem; left: 0.7rem; display: flex; align-items: center; gap: 0.55rem; padding: 0.35rem 1.1rem 0.35rem 0.4rem; border-radius: 3rem; background: rgb(0 0 0 / 0.8); color: #fff; font: 650 1.1rem / 1 var(--body); white-space: nowrap; opacity: 0; transition: opacity var(--quick); }
  .on { opacity: 1; }
</style>
