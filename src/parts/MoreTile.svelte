<script lang="ts">
  import { goTo, t, vela } from '../lib/state.svelte';
  import Icon from './Icon.svelte';
</script>

<button class="more" data-nav onclick={() => goTo('library')}>
  <Icon name="grid" size={2.4} />
  <b>{t('seeLibrary')}</b>
  <span class="dim">{vela.visible.length === 1 ? t('oneGame') : t('games', { n: vela.visible.length })}</span>
</button>

<style>
  .more { display: flex; flex-direction: column; justify-content: flex-end; gap: 0.3rem; width: 100%; height: 100%; padding: 1.5rem; border-radius: var(--radius); background: linear-gradient(var(--panel), var(--panel)), color-mix(in srgb, var(--bg) 60%, transparent); transition: transform var(--slow) var(--ease), background var(--quick); }
  .more:focus { transform: scale(1.05); background: var(--panel-up); }
  b { font-size: 1.3rem; line-height: 1.15; margin-top: auto; }
</style>
