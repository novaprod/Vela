<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { fade, fly, slide } from 'svelte/transition';
  import { call, quiet } from '../lib/api';
  import { time } from '../lib/format';
  import { current, focus, focusFirst, onRelease, trap } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { ask, askClose, closeMenu, goTo, leave, panel, t, vela } from '../lib/state.svelte';
  import type { OpenWindow, Output, Perf, Sound } from '../lib/types';
  import Clock from '../parts/Clock.svelte';
  import Cover from '../parts/Cover.svelte';
  import Glyph from '../parts/Glyph.svelte';
  import Icon, { type IconName } from '../parts/Icon.svelte';
  import Slider from '../parts/Slider.svelte';

  // The menu behind the Home button. One column, the safest thing first:
  // pressing Home and then A by mistake just brings you back to the game.
  let root: HTMLElement;
  let sound = $state<Sound | null>(null);
  let light = $state<number | null>(null);
  let outputs = $state.raw<Output[]>([]);
  let windows = $state.raw<OpenWindow[]>([]);
  let perf = $state.raw<Perf | null>(null);
  let passed = $state(0);
  let padMouse = $state(false);

  const over = $derived(vela.mode === 'overlay');
  const game = $derived(vela.run?.phase === 'running' ? vela.playing : null);
  const ms = $derived(panel());

  const load = () => {
    void quiet<Sound>('sound').then((v) => (sound = v ?? null));
    void quiet<number | null>('brightness').then((v) => (light = v ?? null));
    void quiet<Output[]>('outputs').then((v) => (outputs = v ?? []));
    void quiet<OpenWindow[]>('open_windows').then((v) => (windows = (v ?? []).filter((w) => !w.game).slice(0, 3)));
    void quiet<boolean>('media_open').then((v) => (vela.media = !!v));
    void quiet<boolean>('pad_mouse').then((v) => (padMouse = !!v));
  };
  onMount(() => {
    load();
    focusFirst();
    const began = Date.now();
    const look = () => {
      passed = Math.round((Date.now() - began) / 1000);
      if (game) void quiet<Perf>('perf').then((v) => (perf = v ?? null));
    };
    look();
    const timer = setInterval(look, 2000);
    const off = trap(root, (button) => {
      if (button === 'b') {
        if (vela.power) power(false);
        else closeMenu();
        return true;
      }
      if (button === 'x') {
        hold(Number(current()?.dataset.window));
        return true;
      }
      // Moving on is letting go.
      letGo();
    });
    const up = onRelease(letGo);
    return () => (clearInterval(timer), letGo(), off(), up());
  });

  // Closing an app asks for a held button: the ring fills, and only a full one counts.
  let holding = $state(0);
  let filled: ReturnType<typeof setTimeout> | undefined;
  function hold(hwnd: number) {
    letGo();
    if (!hwnd) return;
    holding = hwnd;
    filled = setTimeout(() => shut(hwnd), 700);
  }
  function letGo() {
    clearTimeout(filled);
    holding = 0;
  }
  function shut(hwnd: number) {
    holding = 0;
    sounds.back();
    const line = root.querySelector<HTMLElement>(`[data-window="${hwnd}"]`);
    const near = [line?.nextElementSibling, line?.previousElementSibling].find((el) => (el as HTMLElement | null)?.dataset.window) as HTMLElement | undefined;
    if (current() === line) focus(near ?? root.querySelector<HTMLElement>('[data-power]'));
    windows = windows.filter((w) => w.hwnd !== hwnd);
    // An app that asks to save first is still open: then it comes back to the list.
    void quiet('close_open_window', { hwnd }).then(() => setTimeout(load, 1200));
  }

  // Only the newest value is sent while a slider is moving.
  let busy = false;
  let next: number | null = null;
  async function volume(level: number) {
    if (sound) sound = { level, muted: false };
    next = level;
    if (busy) return;
    busy = true;
    while (next !== null) {
      const value: number = next;
      next = null;
      await quiet('set_sound', { level: value, muted: false });
    }
    busy = false;
  }
  function mute() {
    if (!sound) return;
    sound = { ...sound, muted: !sound.muted };
    if (sound.muted) sounds.toggleOff();
    else sounds.toggleOn();
    void quiet('set_sound', { muted: sound.muted });
  }
  function nextOutput() {
    const i = outputs.findIndex((o) => o.active);
    const to = outputs[(i + 1) % outputs.length];
    outputs = outputs.map((o) => ({ ...o, active: o.id === to.id }));
    sounds.select();
    void quiet('set_output', { id: to.id }).then(() => quiet<Sound>('sound')).then((v) => v && (sound = v));
  }
  function padMouseToggle() {
    padMouse = !padMouse;
    if (padMouse) sounds.toggleOn();
    else sounds.toggleOff();
    void quiet<boolean>('pad_mouse', { on: padMouse }).then((v) => v !== undefined && (padMouse = v));
  }
  function home() {
    sounds.select();
    if (over) {
      vela.menu = false;
      vela.screen = 'home';
      vela.page = null;
      vela.app = null;
      void quiet('to_shell');
    } else {
      closeMenu();
      goTo('home');
    }
  }
  function power(open: boolean) {
    if (open) sounds.select();
    else sounds.back();
    vela.power = open;
    void tick().then(() => focusFirst());
  }
  const powers: { id: string; icon: IconName; name: 'sleep' | 'restart' | 'shutdown' | 'exit'; text: 'sleepText' | 'restartText' | 'shutdownText' | 'exitText' }[] = [
    { id: 'sleep', icon: 'moon', name: 'sleep', text: 'sleepText' },
    { id: 'shutdown', icon: 'power', name: 'shutdown', text: 'shutdownText' },
    { id: 'restart', icon: 'restart', name: 'restart', text: 'restartText' },
    { id: 'exit', icon: 'exit', name: 'exit', text: 'exitText' },
  ];
  function act(id: string) {
    if (id === 'exit') void leave('quit');
    else if (id === 'sleep') {
      closeMenu();
      void call('power', { action: 'sleep' });
    } else ask({ title: t(id === 'restart' ? 'restartAsk' : 'shutdownAsk'), text: t('powerAskText'), yes: t(id === 'restart' ? 'restart' : 'shutdown'), danger: true, run: () => void quiet('power', { action: id }) });
  }
</script>

<!-- The transition sits on the outer box too: while it closes, it no longer counts as open. -->
<div class="veil" data-scope bind:this={root} transition:fade={{ duration: ms }}>
  <button class="out" tabindex="-1" aria-label={t('close')} onclick={closeMenu}></button>
  <aside transition:fly={{ x: -500, duration: ms, opacity: 1 }} aria-label={t('quickMenu')}>
    <header>
      {#if game}
        <div class="thumb"><Cover {game} badge={false} /></div>
        <div class="grow">
          <h2>{game.title}</h2>
          <p class="dim">{vela.run!.secs + passed < 90 ? t('justStarted') : t('sessionTime', { time: time((vela.run!.secs + passed) / 60) })}</p>
        </div>
      {:else}
        <img src="/mark.svg" alt="" /><h2 class="grow">{t(vela.power ? 'power' : 'quickMenu')}</h2>
      {/if}
    </header>

    <div class="list scroll" data-scroll="y">
      {#if vela.power}
        {#each powers as p, i (p.id)}
          <button class="line" data-nav data-first={i === 0 || undefined} onclick={() => act(p.id)}><Icon name={p.icon} /><span class="grow"><b>{t(p.name)}</b><small>{t(p.text)}</small></span></button>
        {/each}
      {:else}
        {#if over || (game && !over)}
          <button class="line go" data-nav data-first onclick={() => (game && !over ? (sounds.close(), leave('resume')) : closeMenu())}><Icon name="play" /><b class="grow">{t('resume')}</b></button>
        {/if}
        <button class="line" data-nav onclick={home}><Icon name="home" /><b class="grow">{t('backToHome')}</b></button>
        {#if game}<button class="line" data-nav onclick={() => askClose(game)}><Icon name="close" /><b class="grow">{t('closeGame')}</b></button>{/if}
        {#if over && vela.media}<button class="line" data-nav onclick={home}><Icon name="close" /><b class="grow">{t('closeApp')}</b></button>{/if}
        {#if over}<button class="line" role="switch" aria-checked={padMouse} data-nav onclick={padMouseToggle}><Icon name="pad" /><span class="grow"><b>{t('padMouse')}</b><small>{t('padMouseText')}</small></span><i class={['switch', { yes: padMouse }]}></i></button>{/if}
        <hr />
        {#if sound}<Slider icon={sound.muted ? 'mute' : 'volume'} label={t('volume')} value={sound.muted ? 0 : sound.level} text={sound.muted ? t('muted') : undefined} onchange={volume} onpick={mute} />{/if}
        {#if outputs.length > 1}
          <button class="line" data-nav onclick={nextOutput}><Icon name="speaker" /><span class="grow"><b>{t('soundOutput')}</b><small class="one">{outputs.find((o) => o.active)?.name ?? ''}</small></span></button>
        {/if}
        {#if light !== null}<Slider icon="sun" label={t('brightness')} value={light} onchange={(v) => ((light = v), void quiet('brightness', { level: v }))} />{/if}
        {#if windows.length}
          <hr />
          {#each windows as w (w.hwnd)}
            <button class="line win" data-nav data-window={w.hwnd} out:slide={{ duration: ms }} onclick={() => leave('focus_window', w.hwnd)}>
              {#if w.icon}<img src={w.icon} alt="" onerror={(e) => ((e.currentTarget as HTMLElement).style.visibility = 'hidden')} />{:else}<Icon name="windows" />{/if}
              <b class="grow one">{w.title}</b><small class="how">{t('holdClose')}</small>
              <span class={['shut', { filling: holding === w.hwnd }]} role="presentation" onpointerdown={() => hold(w.hwnd)} onpointerup={letGo} onpointerleave={letGo} onclick={(e) => e.stopPropagation()}>
                <svg class="track" viewBox="0 0 36 36" aria-hidden="true"><circle cx="18" cy="18" r="16" /><circle class="fill" cx="18" cy="18" r="16" pathLength="1" /></svg>
                <Glyph button="x" />
              </span>
            </button>
          {/each}
        {/if}
        <hr />
        <button class="line" data-nav data-power onclick={() => power(true)}><Icon name="power" /><b class="grow">{t('power')}</b></button>
      {/if}
    </div>

    <footer>
      {#if game && perf && !vela.power}
        <p class="num dim">{t('processor')} {perf.cpu}%&ensp; {t('memory')} {perf.ram}%{#if perf.gpu !== null}&ensp; {t('graphics')} {perf.gpu}%{#if perf.gpu_temp !== null}, {perf.gpu_temp}°{/if}{/if}</p>
      {/if}
      <div>
        <Clock />
        <span class="dim num">{#if vela.pad.battery !== null}<Icon name="pad" size={1.5} /> {vela.pad.battery}%{/if}</span>
        <span class="back"><Glyph button="b" /> {t(vela.power ? 'back' : 'close')}</span>
      </div>
    </footer>
  </aside>
</div>

<style>
  .veil { position: fixed; inset: 0; z-index: 45; }
  .out { position: absolute; inset: 0; background: linear-gradient(90deg, rgb(0 0 0 / 0.72), rgb(0 0 0 / 0.25) 75%); }
  aside { position: absolute; inset: 0 auto 0 0; width: 37rem; display: flex; flex-direction: column; background: var(--bg); border-right: 0.1rem solid var(--line); }
  header { display: flex; align-items: center; gap: 1.5rem; padding: 3rem 2.8rem 1.8rem; }
  header img { width: 3rem; }
  header h2 { font-size: 1.9rem; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  header p { margin-top: 0.35rem; }
  .thumb { width: 5.6rem; height: 8.4rem; flex: none; --radius: 0.6rem; }
  .thumb :global(.made) { justify-content: center; }
  .thumb :global(.made img) { width: 100%; margin: 0; }
  .thumb :global(.made strong), .thumb :global(.made small) { display: none; }
  .grow { flex: 1; min-width: 0; }
  .list { flex: 1; padding: 0.5rem 1.6rem; }
  .line { min-height: 4.2rem; padding: 0.7rem 1.4rem; }
  .go { background: var(--panel); }
  .go:focus { background: var(--ink); color: var(--bg); }
  hr { border: 0; height: 0.1rem; background: var(--line); margin: 0.9rem 1.4rem; }
  .win img { width: 1.8rem; height: 1.8rem; object-fit: contain; }
  .how { display: none !important; white-space: nowrap; }
  .win:focus .how { display: block !important; }
  .shut { position: relative; flex: none; display: grid; place-items: center; width: 3rem; height: 3rem; opacity: 0.6; }
  .win:focus .shut { opacity: 1; }
  .track { position: absolute; inset: 0; width: 100%; height: 100%; rotate: -90deg; fill: none; stroke: var(--line); stroke-width: 3; }
  .shut .fill { stroke: var(--accent); stroke-dasharray: 1; stroke-dashoffset: 1; transition: stroke-dashoffset 0.15s; }
  .shut.filling .fill { stroke-dashoffset: 0; transition: stroke-dashoffset 0.7s linear; }
  footer { padding: 1.4rem 2.8rem 1.9rem; border-top: 0.1rem solid var(--line); }
  footer div { display: flex; align-items: center; gap: 1.6rem; }
  footer span { display: flex; align-items: center; gap: 0.5rem; }
  footer p { font-size: 1.05rem; margin-bottom: 0.6rem; }
  .back { margin-left: auto; font-weight: 600; }
</style>
