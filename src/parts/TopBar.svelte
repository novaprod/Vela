<script lang="ts">
  import { goTo, SCREENS, t, toggleMenu, vela } from '../lib/state.svelte';
  import Clock from './Clock.svelte';
  import Glyph from './Glyph.svelte';
  import Icon from './Icon.svelte';

  // `at` is for previews of Home, drawn while another screen is open.
  let { at = '' }: { at?: string } = $props();
</script>

<header>
  <button class="mark" tabindex="-1" onclick={() => goTo('home')} aria-label="Vela"><img src="/mark.svg" alt="" /></button>
  <nav>
    <Glyph button="l1" size={1.7} />
    {#each SCREENS as screen (screen)}
      <button tabindex="-1" class={{ on: (at || vela.screen) === screen }} onclick={() => goTo(screen)}>{t(screen)}</button>
    {/each}
    <Glyph button="r1" size={1.7} />
  </nav>
  <div class="status">
    {#if !vela.status.online}<span title={t('offline')}><Icon name="wifiOff" size={1.5} /></span>{/if}
    {#if vela.pad.connected}
      <span class={{ low: vela.pad.battery !== null && vela.pad.battery <= 15 }}><Icon name="pad" size={1.6} />{#if vela.pad.battery !== null}<em class="num">{vela.pad.battery}%</em>{/if}</span>
    {/if}
    {#if vela.status.battery !== null}
      <span class={{ low: vela.status.battery <= 15 && !vela.status.charging }}><i class="cell" style:--level="{vela.status.battery}%"></i><em class="num">{vela.status.battery}%</em></span>
    {/if}
    <Clock />
    <button class="more" tabindex="-1" onclick={toggleMenu} aria-label={t('quickMenu')}><Glyph button="guide" size={2.1} /></button>
  </div>
</header>

<style>
  header { position: absolute; z-index: 20; inset: 0 0 auto; height: 7.4rem; padding: 0 5.5rem; display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; view-transition-name: bar; }
  .mark { width: 3.2rem; }
  .mark img { width: 100%; }
  nav { display: flex; align-items: center; gap: 0.5rem; }
  nav button { position: relative; padding: 0.8rem 1.3rem; font-size: 1.25rem; font-weight: 600; color: var(--dim); transition: color var(--quick); }
  nav button.on, nav button:hover { color: var(--ink); }
  nav button.on::after { content: ''; position: absolute; left: 1.3rem; right: 1.3rem; bottom: 0.25rem; height: 0.26rem; border-radius: 1rem; background: var(--accent); view-transition-name: tab; }
  .status { display: flex; justify-content: flex-end; align-items: center; gap: 1.6rem; font-weight: 600; }
  .status span { display: flex; align-items: center; gap: 0.5rem; color: var(--dim); }
  .status .low { color: #ff6b6b; }
  em { font-style: normal; font-size: 1.05rem; }
  .cell { width: 1.75rem; height: 0.95rem; border: 0.13rem solid currentColor; border-radius: 0.25rem; padding: 0.12rem; background: linear-gradient(currentColor, currentColor) 0 / var(--level) 100% no-repeat content-box; }
  .more { display: flex; }
</style>
