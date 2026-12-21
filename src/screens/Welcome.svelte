<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { READY } from '../lib/catalog';
  import { languageNames } from '../lib/i18n';
  import { focus, focusFirst, onPad } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { applyLook, change, openPage, search, set, setAll, t, vela } from '../lib/state.svelte';
  import type { Launcher } from '../lib/types';
  import Cover from '../parts/Cover.svelte';
  import Glyph from '../parts/Glyph.svelte';
  import Hints from '../parts/Hints.svelte';
  import Icon, { type IconName } from '../parts/Icon.svelte';
  import PadPicture from '../parts/PadPicture.svelte';
  import ReadyMade from '../parts/ReadyMade.svelte';
  import LookPicker from '../parts/LookPicker.svelte';

  type Step = 'hello' | 'scan' | 'how' | 'ready' | 'theme' | 'layout' | 'start' | 'learn';
  // One question splits the guide: a ready look, or everything by hand.
  let quick = $state(false);
  const steps = $derived<Step[]>(['hello', 'scan', 'how', ...(quick ? (['ready'] as const) : (['theme', 'layout', 'start'] as const)), 'learn']);
  let at = $state(0);
  const step = $derived(steps[at]);
  const stores = $derived([...(vela.launchers.length ? vela.launchers : vela.found)].sort((a, b) => Number(b.installed) - Number(a.installed) || b.games - a.games));
  const covers = $derived(vela.recent.slice(0, 7));
  // The store the player opened from the list, to look inside before going on.
  let store = $state<Launcher | null>(null);
  const storeGames = $derived.by(() => {
    const l = store;
    if (!l) return [];
    // By name, so the player can find their own at a glance. All of them, to match the count.
    return vela.games.filter((g) => g.source === l.id).sort((a, b) => a.title.localeCompare(b.title));
  });

  function go(to: number) {
    if (to < 0) return sounds.edge();
    const way = to > at ? 'right' : 'left';
    if (way === 'right') sounds.select();
    else sounds.back();
    applyLook();
    change(() => (at = to), way);
  }
  function pickHow(short: boolean) {
    quick = short;
    go(at + 1);
  }
  function pickReady(set: (typeof READY)[0]) {
    // The questions it skips get the answers most people want.
    setAll({ theme: set.theme, layout: set.layout, openAtLogin: false, openOnPad: true, hideOnPadOff: true });
    go(at + 1);
  }
  function pickLang(id: 'en' | 'it') {
    if (vela.settings.lang === id) return sounds.edge();
    set('lang', id);
    sounds.select();
  }
  function openStore(l: Launcher) {
    sounds.open();
    change(() => (store = l), 'page');
  }
  function closeStore() {
    sounds.back();
    const back = store?.id;
    change(
      () => (store = null),
      'page',
      () => void tick().then(() => {
        const line = document.querySelector<HTMLElement>(back ? `[data-store="${CSS.escape(back)}"]` : '[data-store]');
        line ? focus(line) : focusFirst();
      }),
    );
  }
  function scrollGames(dir: 1 | -1, repeat: boolean) {
    const box = document.querySelector<HTMLElement>('.picked');
    if (!box) return;
    const end = dir > 0 && box.scrollTop + box.clientHeight >= box.scrollHeight - 1;
    if ((dir < 0 && box.scrollTop <= 0) || end) return sounds.edge();
    // A press moves most of the pane, a held stick walks: the next row is always in plain sight.
    box.scrollBy({ top: dir * box.clientHeight * (repeat ? 0.14 : 0.72), behavior: vela.settings.motion === 'off' ? 'instant' : 'smooth' });
    sounds.move();
  }
  function finish() {
    sounds.launch();
    change(() => {
      vela.screen = 'home';
      set('ready', true);
    });
  }
  onMount(() => {
    vela.guideTaught = false;
    if (!vela.games.length) search();
    focusFirst();
    return onPad((button, repeat) => {
      if (button === 'b') {
        if (store) closeStore();
        else go(at - 1);
      } else if (store && (button === 'up' || button === 'down')) {
        scrollGames(button === 'down' ? 1 : -1, repeat);
      } else if (['up', 'down', 'left', 'right', 'a'].includes(button)) return false;
      return true;
    });
  });
  $effect(() => {
    if (vela.guideTaught && step === 'learn') {
      sounds.launch();
      void tick().then(() => focusFirst());
    }
  });

  const starts: { icon: IconName; name: 'startLogin' | 'startPad' | 'startManual'; text: 'startLoginText' | 'startPadText' | 'startManualText'; login: boolean; pad: boolean }[] = [
    { icon: 'power', name: 'startLogin', text: 'startLoginText', login: true, pad: false },
    { icon: 'pad', name: 'startPad', text: 'startPadText', login: false, pad: true },
    { icon: 'desktop', name: 'startManual', text: 'startManualText', login: false, pad: false },
  ];
  function pickStart(s: (typeof starts)[0]) {
    // One picture, one save: choosing the controller brings hiding along, the other choices leave it alone.
    setAll({ openAtLogin: s.login, openOnPad: s.pad, ...(s.pad ? { hideOnPadOff: true } : {}) });
    go(at + 1);
  }
</script>

<div class="welcome" data-scope>
  {#if step === 'ready'}<ReadyMade onchoose={pickReady} />
  {:else if step === 'theme' || step === 'layout'}
    {#key step}<LookPicker kind={step} title={t(step === 'theme' ? 'styleTitle' : 'arrangeTitle')} text={t(step === 'theme' ? 'styleText' : 'arrangeText')} onchoose={(id) => (set(step as 'theme' | 'layout', id), go(at + 1))} />{/key}
  {:else}<div class="scene"></div>{/if}
  {#if step !== 'ready' && step !== 'theme' && step !== 'layout'}
  <div class="dots" aria-hidden="true">{#each steps as _, i}<i class={{ on: i <= at }}></i>{/each}</div>

  <div class="step">
    {#if step === 'hello'}
      <svg class="sail" viewBox="84 84 344 356" aria-hidden="true"><g><path d="M214 92C330 150 400 226 424 322C352 306 282 306 214 322Z" fill="var(--ink)" /><path d="M186 168C150 214 118 266 98 322C128 314 158 312 186 316Z" fill="#ff5b35" /><path d="M92 362C196 340 316 340 420 362C388 412 332 432 256 432C180 432 124 412 92 362Z" fill="var(--ink)" /></g></svg>
      <div class="hello">
        <h1>{t('welcome')}</h1>
        <p>{t('welcomeText')}</p>
        <div class="langs" role="group" aria-label={t('language')}>
          {#each Object.entries(languageNames) as [id, name] (id)}
            <button class={['btn', { on: vela.lang === id }]} data-nav onclick={() => pickLang(id as 'en' | 'it')}>{name}{#if vela.lang === id}<Icon name="check" />{/if}</button>
          {/each}
        </div>
        <button class="btn main" data-nav data-first onclick={() => go(1)}><Glyph button="a" /> {t('pressToStart')}</button>
        <p class="dim pad"><Icon name="pad" />{t(vela.pad.connected ? 'padFound' : 'padNone')}</p>
      </div>
    {:else if step === 'scan'}
      {#if store}
        <h1>{store.name}</h1>
        <p class="dim">{storeGames.length === 1 ? t('oneGame') : t('games', { n: storeGames.length })}</p>
        {#if storeGames.length}
          <div class="picked scroll">
            {#each storeGames as game, i (game.id)}
              <div style:animation-delay="{Math.min(i, 10) * 50}ms"><span class="c"><Cover {game} badge={false} /></span><b class="one">{game.title}</b></div>
            {/each}
          </div>
        {:else}
          <p>{t('noGames')}</p>
        {/if}
        <button class="btn back" data-nav data-first onclick={closeStore}><Glyph button="b" /> {t('back')}</button>
      {:else}
        <h1>{vela.scanning ? t('scanTitle') : vela.visible.length ? t('scanDone') : t('scanNone')}</h1>
        <p class="dim">{!vela.scanning && !vela.visible.length ? t('scanNoneText') : t('scanText')}</p>
        {#if covers.length}
          <div class="found">{#each covers as game, i (game.id)}<div style:animation-delay="{i * 70}ms"><Cover {game} badge={false} /></div>{/each}{#if vela.visible.length > covers.length}<b>{t('moreGames', { n: vela.visible.length - covers.length })}</b>{/if}</div>
        {/if}
        <div class="stores scroll" data-scroll="y">
          {#each stores as l, i (l.id)}
            <button class="line" data-nav data-store={l.id} style:animation-delay="{i * 60}ms" onclick={() => (l.installed ? openStore(l) : openPage(`launcher:${l.id}`, l.name))}>
              <b class="grow">{l.name}</b>
              {#if l.installed}<span class="num">{l.games === 1 ? t('oneGame') : t('games', { n: l.games })}</span>{:else}<span class="dim">{t('get')}</span>{/if}<Icon name="right" size={1.4} />
            </button>
          {/each}
        </div>
        <button class="btn main next" data-nav onclick={() => go(at + 1)}>{t('next')}</button>
      {/if}
    {:else if step === 'how'}
      <h1>{t('howTitle')}</h1>
      <p class="dim">{t('howText')}</p>
      <div class="starts two">
        <button data-nav data-first onclick={() => pickHow(true)}><Icon name="play" size={4} /><b>{t('howQuick')}</b><span class="dim">{t('howQuickText')}</span></button>
        <button data-nav onclick={() => pickHow(false)}><Icon name="look" size={4} /><b>{t('howOwn')}</b><span class="dim">{t('howOwnText')}</span></button>
      </div>
    {:else if step === 'start'}
      <h1>{t('startTitle')}</h1>
      <p class="dim">{t('startText')}</p>
      <div class="starts">
        {#each starts as s, i (s.name)}
          <button data-nav data-first={i === 0 || undefined} onclick={() => pickStart(s)}><Icon name={s.icon} size={4} /><b>{t(s.name)}</b><span class="dim">{t(s.text)}</span></button>
        {/each}
      </div>
    {:else}
      <div class="learn">
        <div class="pic"><PadPicture pulse={!vela.guideTaught} lit={vela.guideTaught ? 'guide' : ''} /></div>
        <div>
          <h1>{vela.guideTaught ? t('learnDone') : t('learnTitle')}</h1>
          <p>{vela.guideTaught ? t('learnHold') : t('learnText')}</p>
          <p class="dim">{t('learnKeyboard')}</p>
          <button class={['btn', { main: vela.guideTaught }]} data-nav data-first onclick={finish}>{vela.guideTaught ? t('letsPlay') : t('skip')}</button>
        </div>
      </div>
    {/if}
  </div>
  {/if}
  <Hints list={[at > 0 && ['b', t('back')], ['a', t('select')]]} />
</div>

<style>
  .welcome { position: absolute; inset: 0; background: var(--bg); }
  .scene { position: absolute; inset: 0; background: var(--scene); view-transition-name: room; }
  .dots { position: absolute; top: 3.6rem; left: 5.5rem; display: flex; gap: 0.6rem; }
  .dots i { width: 3.4rem; height: 0.4rem; border-radius: 1rem; background: var(--line); transition: background var(--slow); }
  .dots .on { background: var(--accent); }
  .step { position: absolute; inset: 0; padding: 7rem 5.5rem 6rem; display: flex; flex-direction: column; view-transition-name: screen; }
  .step > p { font-size: 1.4rem; margin: 0.8rem 0 2rem; }
  .hello { margin: auto 0; display: flex; flex-direction: column; align-items: flex-start; gap: 1.6rem; }
  .sail { position: absolute; right: 5rem; top: 50%; width: 44rem; translate: 0 -50%; animation: appear 0.9s both; }
  .sail g { transform-origin: 256px 430px; animation: rock 3.6s ease-in-out infinite alternate; }
  @keyframes rock { from { transform: rotate(-3.5deg); } to { transform: rotate(3.5deg) translateY(-6px); } }
  .hello h1 { font-size: 6.4rem; max-width: 12ch; }
  .hello p { font-size: 1.6rem; }
  .hello .btn { margin-top: 1rem; font-size: 1.5rem; min-height: 4.6rem; }
  .hello .btn :global(.glyph i) { background: var(--bg); color: var(--ink); }
  .hello .btn :global(.glyph .fill) { fill: var(--bg); }
  .hello .pad { display: flex; align-items: center; gap: 0.8rem; font-size: 1.2rem; }
  .found { display: flex; align-items: center; gap: 1.2rem; margin-bottom: 2rem; }
  .found > div { width: min(11rem, 18vh); aspect-ratio: 2 / 3; animation: rise var(--slow) var(--ease) both; }
  .found > b { font-size: 2rem; padding-left: 0.6rem; }
  .langs { display: flex; gap: 0.9rem; }
  .langs .btn.on { background: var(--ink); color: var(--bg); }
  .langs .btn.on:focus { background: var(--accent); color: var(--on-accent); }
  .picked { flex: 1; min-height: 0; display: grid; grid-template-columns: repeat(6, minmax(0, 10.5rem)); gap: 1.5rem 1.3rem; align-content: start; padding: 0.6rem; margin: 0 -0.6rem 0.8rem; mask-image: linear-gradient(transparent, #000 1rem calc(100% - 2.5rem), transparent); }
  .picked > div { animation: rise var(--slow) var(--ease) both; content-visibility: auto; contain-intrinsic-size: 10.5rem 19rem; }
  .picked .c { display: block; aspect-ratio: 2 / 3; }
  .picked b { display: block; margin-top: 0.7rem; font-weight: 620; font-size: 1.15rem; }
  .back { align-self: flex-start; }
  .stores { flex: 1; min-height: 0; display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.7rem; align-content: start; padding: 0.6rem; margin: 0 -0.6rem; }
  .stores .line { background: var(--panel); animation: rise var(--slow) var(--ease) both; min-height: 4.2rem; }
  .stores .line:focus { background: var(--panel-up); }
  .next { align-self: flex-start; margin-top: 1.2rem; }
  .starts { display: grid; grid-template-columns: repeat(3, 1fr); gap: 1.6rem; margin: auto 0; }
  .two { grid-template-columns: repeat(2, 1fr); max-width: 78rem; }
  .starts button { display: flex; flex-direction: column; gap: 0.5rem; padding: 2.6rem; min-height: 22rem; border-radius: calc(var(--radius) * 1.3); background: var(--panel); font-size: 1.25rem; transition: background var(--quick), transform var(--slow) var(--ease); }
  .starts button:focus { background: var(--panel-up); transform: scale(1.02); }
  .starts b { font-size: 1.8rem; line-height: 1.15; margin-top: auto; }
  .learn { margin: auto 0; display: grid; grid-template-columns: 1fr 1fr; gap: 6rem; align-items: center; }
  .learn p { font-size: 1.5rem; margin-top: 1.2rem; }
  .learn .btn { margin-top: 2.4rem; }
  .learn h1 { font-size: 4.4rem; }
</style>
