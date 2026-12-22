<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { call, quiet } from '../lib/api';
  import { LAYOUTS, SOUND_PACKS, THEMES } from '../lib/catalog';
  import { languageNames } from '../lib/i18n';
  import { current, focus, focusFirst, onPad } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { openPage, say, search, set, setAll, t, vela } from '../lib/state.svelte';
  import type { Output, Settings, Sound } from '../lib/types';
  import Hints from '../parts/Hints.svelte';
  import Icon, { type IconName } from '../parts/Icon.svelte';
  import Slider from '../parts/Slider.svelte';
  import HomeView from '../parts/HomeView.svelte';

  const sections: { id: string; icon: IconName; name: 'look' | 'controller' | 'soundScreen' | 'stores' | 'startup' | 'thisPc' | 'about' }[] = [
    { id: 'look', icon: 'look', name: 'look' },
    { id: 'controller', icon: 'pad', name: 'controller' },
    { id: 'sound', icon: 'volume', name: 'soundScreen' },
    { id: 'stores', icon: 'store', name: 'stores' },
    { id: 'startup', icon: 'power', name: 'startup' },
    { id: 'pc', icon: 'pc', name: 'thisPc' },
    { id: 'about', icon: 'info', name: 'about' },
  ];
  const pages: { id: string; icon: IconName; name: 'wifi' | 'bluetooth' | 'display' | 'updates' | 'storage' | 'uninstall' }[] = [
    { id: 'wifi', icon: 'wifi', name: 'wifi' },
    { id: 'bluetooth', icon: 'bluetooth', name: 'bluetooth' },
    { id: 'display', icon: 'pc', name: 'display' },
    { id: 'update', icon: 'update', name: 'updates' },
    { id: 'storage', icon: 'disk', name: 'storage' },
    { id: 'uninstall', icon: 'trash', name: 'uninstall' },
  ];

  let content: HTMLElement;
  let sound = $state<Sound | null>(null);
  let outputs = $state.raw<Output[]>([]);
  let light = $state<number | null>(null);
  let guideFree = $state<boolean | null>(null);
  const s = $derived(vela.settings);
  const launchers = $derived([...vela.launchers].sort((a, b) => Number(b.installed) - Number(a.installed) || b.games - a.games));

  const readGameBar = () => void quiet<boolean>('game_bar').then((v) => (guideFree = v === undefined ? null : !v));
  const inside = () => !!current()?.closest('.content');
  onMount(() => {
    void quiet<Sound>('sound').then((v) => (sound = v ?? null));
    void quiet<Output[]>('outputs').then((v) => (outputs = v ?? []));
    void quiet<number | null>('brightness').then((v) => (light = v ?? null));
    readGameBar();
    // Left always leads back to the section you are in, never to the one that
    // happens to be beside.
    const back = (event: Event) => {
      const { dir } = (event as CustomEvent<{ dir: string }>).detail;
      const el = event.target as HTMLElement;
      if (dir !== 'left' || el.dataset.held || !inside()) return;
      event.preventDefault();
      event.stopPropagation();
      sounds.move();
      focus(document.querySelector<HTMLElement>(`[data-section="${vela.section}"]`));
    };
    content.addEventListener('steer', back, true);
    return onPad((button) => {
      if (button === 'b' && inside()) {
        sounds.back();
        focus(document.querySelector<HTMLElement>(`[data-section="${vela.section}"]`));
        return true;
      }
    });
  });
  function show(id: string) {
    if (vela.section === id) return;
    vela.section = id;
    void tick().then(() => content?.scrollTo(0, 0));
  }

  type Choice = 'text' | 'motion' | 'lang' | 'glyphs';
  const choices = $derived<Record<Choice, { title: string; options: { id: string; label: string }[] }>>({
    text: { title: t('textSize'), options: [['1', t('textNormal')], ['1.15', t('textLarge')], ['1.3', t('textHuge')]].map(([id, label]) => ({ id, label })) },
    motion: { title: t('motion'), options: [['full', t('motionFull')], ['soft', t('motionSoft')], ['off', t('motionOff')]].map(([id, label]) => ({ id, label })) },
    lang: { title: t('language'), options: [{ id: 'auto', label: t('automatic') }, ...Object.entries(languageNames).map(([id, label]) => ({ id, label }))] },
    glyphs: { title: t('buttons'), options: [['auto', t('automatic')], ['xbox', 'Xbox'], ['playstation', 'PlayStation'], ['nintendo', 'Nintendo']].map(([id, label]) => ({ id, label })) },
  });
  function choose(key: Choice) {
    sounds.open();
    vela.picker = { ...choices[key], value: String(s[key]), run: (id) => set(key, (key === 'text' ? Number(id) : id) as never) };
  }
  type Switch = { [K in keyof Settings]: Settings[K] extends boolean ? K : never }[keyof Settings];
  function flip(key: Switch) {
    const on = !s[key];
    const patch = { [key]: on } as Partial<Settings>;
    // Opening on the pad brings hiding along; turning it off leaves hiding alone.
    if (key === 'openOnPad' && on) patch.hideOnPadOff = true;
    setAll(patch);
    if (on) sounds.toggleOn();
    else sounds.toggleOff();
  }
  function source(id: string) {
    const off = s.disabledSources.includes(id);
    set('disabledSources', off ? s.disabledSources.filter((x) => x !== id) : [...s.disabledSources, id]);
    if (off) sounds.toggleOn();
    else sounds.toggleOff();
    search();
  }
  function output() {
    sounds.open();
    vela.picker = {
      title: t('soundOutput'),
      value: outputs.find((o) => o.active)?.id ?? '',
      options: outputs.map((o) => ({ id: o.id, label: o.name })),
      run: (id) => {
        outputs = outputs.map((o) => ({ ...o, active: o.id === id }));
        void quiet('set_output', { id }).then(() => quiet<Sound>('sound')).then((v) => v && (sound = v));
      },
    };
  }
  const LEVELS = $derived([[1, t('rumbleHigh')], [0.5, t('rumbleMedium')], [0.2, t('rumbleLow')], [0, t('rumbleOff')]] as [number, string][]);
  const level = $derived(LEVELS.reduce((best, l) => (l[0] ? s.rumbleLevel > 0 && Math.abs(l[0] - s.rumbleLevel) < Math.abs(best[0] - s.rumbleLevel) : !s.rumbleLevel) ? l : best));
  function shake() {
    sounds.open();
    vela.picker = {
      title: t('rumble'), value: String(level[0]), options: LEVELS.map(([id, label]) => ({ id: String(id), label })),
      run: (id) => {
        setAll({ rumble: +id > 0, rumbleLevel: +id });
        // Felt at once, at the strength just chosen.
        void quiet('rumble', { strength: 0.6, ms: 220, level: +id });
      },
    };
  }
  function gameBar() {
    const free = !guideFree;
    call('set_game_bar', { on: !free }).then(
      () => {
        guideFree = free;
        if (free) sounds.toggleOn();
        else sounds.toggleOff();
      },
      // The Microsoft Store copy cannot change it: the page of Windows that can
      // opens instead, and the switch is read again on the way back.
      () => {
        window.addEventListener('focus', readGameBar, { once: true });
        void quiet('open_page', { page: 'gamebar' });
      },
    );
  }
  async function add() {
    const title = await quiet<string | null>('add_game');
    if (title) say(t('madeGameToast', { name: title }));
  }
  const nameOf = (list: typeof THEMES, id: string) => t((list.find((x) => x.id === id) ?? list[0]).name);
  let wide = $state(0);
</script>

{#snippet toggle(key: Switch, name: string, note = '')}
  <button class="line" role="switch" aria-checked={s[key]} data-nav onclick={() => flip(key)}><span class="grow"><b>{name}</b>{#if note}<small>{note}</small>{/if}</span><i class={['switch', { yes: s[key] }]}></i></button>
{/snippet}
{#snippet choice(key: Choice)}
  <button class="line" data-nav onclick={() => choose(key)}><b class="grow">{choices[key].title}</b><span class="value">{choices[key].options.find((o) => o.id === String(s[key]))?.label}</span><Icon name="right" size={1.4} /></button>
{/snippet}

<div class="page">
  <nav>
    {#each sections as x (x.id)}
      <button class={['line', { on: vela.section === x.id }]} data-nav data-section={x.id} data-first={vela.section === x.id || undefined} onpick={() => show(x.id)} onclick={() => focusFirst(content)}><Icon name={x.icon} /><b class="grow">{t(x.name)}</b></button>
    {/each}
  </nav>
  <div class="content scroll" data-scroll="y" bind:this={content}>
    {#key vela.section}
      <div class="in">
        {#if vela.section === 'look'}
          <div class="yours">
            <div class="mini" style:--k={wide / innerWidth} bind:clientWidth={wide} aria-hidden="true"><div style:width="{innerWidth}px" style:height="{innerHeight}px"><HomeView theme={s.theme} layout={s.layout} /></div></div>
            <div class="changes">
              <button class="line" data-nav data-look="theme" onclick={() => (sounds.open(), (vela.looking = 'theme'))}><Icon name="look" size={2.2} /><span class="grow"><b>{t('changeTheme')}</b><small>{nameOf(THEMES, s.theme)}</small></span></button>
              <button class="line" data-nav data-look="layout" onclick={() => (sounds.open(), (vela.looking = 'layout'))}><Icon name="home" size={2.2} /><span class="grow"><b>{t('changeLayout')}</b><small>{nameOf(LAYOUTS, s.layout)}</small></span></button>
              <button class="line" data-nav data-look="sound" onclick={() => (sounds.open(), (vela.looking = 'sound'))}><Icon name="volume" size={2.2} /><span class="grow"><b>{t('changeSounds')}</b><small>{t((SOUND_PACKS.find((p) => p.id === s.soundPack) ?? SOUND_PACKS[0]).name)}</small></span></button>
            </div>
          </div>
          {@render choice('text')}{@render choice('motion')}{@render choice('lang')}
        {:else if vela.section === 'controller'}
          <div class="line info"><Icon name="pad" size={2.2} /><span class="grow"><b>{t(vela.pad.connected ? 'padConnected' : 'padMissing')}</b><small>{vela.pad.connected ? (vela.pad.battery !== null ? t('padBattery', { n: vela.pad.battery }) : '') : t('padHelp')}</small></span></div>
          <button class="line" data-nav onclick={() => (vela.testing = true)}><b class="grow">{t('testPad')}</b><Icon name="right" size={1.4} /></button>
          {@render choice('glyphs')}
          <button class="line" data-nav onclick={shake}><b class="grow">{t('rumble')}</b><span class="value">{level[1]}</span><Icon name="right" size={1.4} /></button>
          {#if guideFree !== null}<button class="line" role="switch" aria-checked={guideFree} data-nav onclick={gameBar}><span class="grow"><b>{t('homeKey')}</b><small>{t('homeKeyText')}</small></span><i class={['switch', { yes: guideFree }]}></i></button>{/if}
        {:else if vela.section === 'sound'}
          {#if sound}<Slider hold icon={sound.muted ? 'mute' : 'volume'} label={t('volume')} value={sound.muted ? 0 : sound.level} text={sound.muted ? t('muted') : undefined} onchange={(level) => ((sound = { level, muted: false }), void quiet('set_sound', { level, muted: false }))} />{/if}
          {#if outputs.length}<button class="line" data-nav onclick={output}><Icon name="speaker" /><b class="grow">{t('soundOutput')}</b><span class="value one">{outputs.find((o) => o.active)?.name ?? ''}</span><Icon name="right" size={1.4} /></button>{/if}
          {#if light !== null}<Slider hold icon="sun" label={t('brightness')} value={light} onchange={(v) => ((light = v), void quiet('brightness', { level: v }))} />{/if}
          {@render toggle('sound', t('menuSounds'))}
          <button class="line" data-nav data-look="sound" onclick={() => (sounds.open(), (vela.looking = 'sound'))}><b class="grow">{t('soundPack')}</b><span class="value">{t((SOUND_PACKS.find((p) => p.id === s.soundPack) ?? SOUND_PACKS[0]).name)}</span><Icon name="right" size={1.4} /></button>
        {:else if vela.section === 'stores'}
          <button class="line" data-nav onclick={search}><Icon name="restart" /><b class="grow">{t('findGames')}</b><span class="value">{vela.scanning ? t('searching') : vela.visible.length === 1 ? t('oneGame') : t('games', { n: vela.visible.length })}</span></button>
          <button class="line" data-nav onclick={add}><Icon name="plus" /><b class="grow">{t('addGame')}</b></button>
          {@render toggle('onlineArt', t('onlineArt'), t('onlineArtText'))}
          <hr />
          {#each launchers as l (l.id)}
            {#if l.installed}
              <button class="line" role="switch" aria-checked={!s.disabledSources.includes(l.id)} data-nav onclick={() => source(l.id)}><span class="grow"><b>{l.name}</b><small>{l.games === 1 ? t('oneGame') : t('games', { n: l.games })}</small></span><i class={['switch', { yes: !s.disabledSources.includes(l.id) }]}></i></button>
            {:else}
              <button class="line" data-nav onclick={() => openPage(`launcher:${l.id}`, l.name)}><span class="grow"><b>{l.name}</b><small>{t('notInstalled')}</small></span><span class="value">{t('get')}</span><Icon name="right" size={1.4} /></button>
            {/if}
          {/each}
          <p class="dim note">{t('restoreHidden')}</p>
        {:else if vela.section === 'startup'}
          {@render toggle('openAtLogin', t('openLogin'), t('openLoginText'))}
          {@render toggle('openOnPad', t('openPad'), t('openPadText'))}
          {@render toggle('hideOnPadOff', t('hidePad'), t('hidePadText'))}
        {:else if vela.section === 'pc'}
          {#each pages as p (p.id)}<button class="line" data-nav onclick={() => openPage(p.id, t(p.name))}><Icon name={p.icon} /><b class="grow">{t(p.name)}</b><Icon name="right" size={1.4} /></button>{/each}
          <p class="dim note">{t('opensWindows')}</p>
        {:else}
          <div class="about"><img src="/mark.svg" alt="" /><div><h1>Vela</h1><p class="dim">{t('version', { v: vela.version })}</p></div></div>
          <p class="note big">{t('aboutText')}</p>
          <button class="line" data-nav onclick={() => set('ready', false)}><Icon name="restart" /><b class="grow">{t('replayGuide')}</b></button>
        {/if}
      </div>
    {/key}
  </div>
</div>
<Hints list={[['b', t('back')], ['a', t('select')]]} />

<style>
  .page { display: grid; grid-template-columns: 25rem 1fr; gap: 4rem; padding-bottom: 0; }
  nav { display: flex; flex-direction: column; gap: 0.3rem; padding-top: 1rem; }
  nav .line { color: var(--dim); min-height: 4.2rem; }
  nav .line.on { color: var(--ink); }
  nav .line.on:not(:focus) { background: var(--panel); }
  .content { padding: 1rem 5.5rem 9rem 1rem; margin-right: -5.5rem; mask-image: linear-gradient(transparent, #000 1rem calc(100% - 8rem), transparent calc(100% - 4.5rem)); }
  .in { max-width: 76rem; animation: rise var(--slow) var(--ease); }
  /* The real Home, small: whoever sees it knows at once that it can be changed. */
  .yours { display: grid; grid-template-columns: 1.35fr 1fr; gap: 2rem; align-items: center; margin-bottom: 2.2rem; }
  .mini { position: relative; aspect-ratio: 16 / 9; overflow: hidden; border-radius: var(--radius); box-shadow: 0 1.2rem 3rem rgb(0 0 0 / 0.35); }
  .mini > div { position: absolute; left: 0; top: 0; transform: scale(var(--k)); transform-origin: 0 0; }
  .changes { display: flex; flex-direction: column; gap: 0.6rem; }
  .changes .line { min-height: 6rem; background: var(--panel); }
  .changes .line:focus { background: var(--panel-up); }
  .changes b { font-size: 1.45rem; }
  .info { background: var(--panel); margin-bottom: 0.8rem; }
  .value { color: var(--dim); font-size: 1.2rem; max-width: 26rem; }
  hr { border: 0; height: 0.1rem; background: var(--line); margin: 0.9rem 1.6rem; }
  .note { padding: 1.2rem 1.6rem; }
  .big { font-size: 1.35rem; max-width: 46rem; padding-left: 0; }
  .about { display: flex; align-items: center; gap: 1.6rem; padding: 1rem 0; }
  .about img { width: 6rem; }
</style>
