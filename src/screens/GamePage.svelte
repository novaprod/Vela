<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { quiet } from '../lib/api';
  import { bytes, sourceName, time } from '../lib/format';
  import { focus, onPad } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { ask, askClose, closeGamePage, goTo, openPage, play, say, t, updateGame, vela } from '../lib/state.svelte';
  import type { Key } from '../lib/i18n';
  import type { Game, Live } from '../lib/types';
  import Cover from '../parts/Cover.svelte';
  import Hints from '../parts/Hints.svelte';
  import Icon, { type IconName } from '../parts/Icon.svelte';
  import StoreLive from '../parts/StoreLive.svelte';

  interface Details {
    short: string;
    about: string;
    developers: string[];
    publishers: string[];
    genres: string[];
    features: string[];
    release: string;
    score: number | null;
    needs: [string, string][];
    link: string;
    screenshots: string[];
    stale: boolean;
  }

  let { game }: { game: Game } = $props();
  let size = $state<number | null>(null);
  let info = $state<{ update: string; progress: number | null; installed: number }>({ update: '', progress: null, installed: 0 });
  let details = $state<Details | null>();
  let live = $state<Live | null>(null);
  /** A few silent seconds of the game in motion, over its picture. */
  let clip = $state('');
  /** It is moving: the picture under it leaves, or it would show through the soft edges. */
  let rolling = $state(false);
  let heading = $state('');
  let shots = $state<string[]>([]);
  let gallery = $state<string[]>([]);
  let selected = $state(-1);
  let reading = $state('');
  let viewer: HTMLDialogElement;
  let article = $state<HTMLElement>();
  let origin: HTMLElement;
  let strip = $state<HTMLElement>();
  let onShot = $state(false);
  const web = $derived(!!game.app?.startsWith('web:'));
  const running = $derived(vela.run?.id === game.id && vela.run.phase === 'running');
  const missing = $derived(game.installed === false);
  const loading = $derived(details === undefined && !web);
  const hero = $derived(game.hero || game.wide);
  const intro = $derived(details?.short || details?.about || '');
  const year = $derived(details?.release.match(/\b\d{4}\b/)?.[0]);
  const subtitle = $derived([details?.developers[0], year, details?.genres.slice(0, 3).join(', ')].filter(Boolean).join(' · '));
  const status = $derived(info.update === 'updating' ? t('updating') + (info.progress == null ? '' : ` ${info.progress}%`)
    : info.update === 'waiting' ? t('updateWaiting') : info.update === 'current' ? t('upToDate') : '');
  const date = (d: Date) => new Intl.DateTimeFormat(vela.lang, { day: 'numeric', month: 'long', year: 'numeric' }).format(d);
  const release = $derived(details?.release ?? '');
  const released = $derived(/^\d{4}-\d\d-\d\d$/.test(release) ? new Date(release + 'T12:00:00') : null);
  // What people look for first, big and few.
  const facts = $derived([
    [details?.score ? String(details.score) : '', t('metacritic')],
    [game.minutes ? time(game.minutes) : '', t('timePlayed')],
    [size ? bytes(size) : '', t('onDisk')],
    [year ?? '', t('releaseYear')],
  ].filter(([value]) => value));
  // The stores list dozens of features in their own words: only how you play it matters here.
  const WAYS: [IconName, Key, RegExp][] = [
    ['pad', 'wayPad', /controller/i],
    ['person', 'waySingle', /single|singolo/i],
    ['people', 'wayCoop', /co-?op/i],
    ['wifi', 'wayOnline', /online|mmo|multi-?player|multigiocatore/i],
    ['pc', 'wayLocal', /split|shared|condivis|local/i],
  ];
  const ways = $derived(WAYS.filter(([, , words]) => details?.features.some((f) => words.test(f) && !/remote play/i.test(f))));
  const made = $derived.by(() => {
    const by = details?.developers.join(', ') ?? '', from = details?.publishers.join(', ') ?? '';
    const day = released && !isNaN(released.getTime()) ? date(released) : release;
    return [by && t('madeBy', { name: by }), from && from !== by && t('publishedBy', { name: from }), day && t('outOn', { date: day })].filter(Boolean).join(' · ');
  });
  const NEEDS: Record<string, Key> = { cpu: 'needCpu', ram: 'needRam', gpu: 'needGpu', disk: 'needDisk', os: 'needOs' };

  onMount(() => {
    vela.spot = game;
    const id = game.id;
    let gone = false;
    let timer: ReturnType<typeof setTimeout>;
    async function local() {
      const result = await quiet<typeof info>('game_info', { id });
      if (gone || !result) return;
      info = result;
      if (info.update) timer = setTimeout(local, info.update === 'updating' ? 3000 : 15000);
    }
    async function load(refresh = false) {
      const page = await quiet<Details>('store_info', { id, lang: vela.lang, refresh });
      if (gone) return;
      details = page ?? details ?? null;
      if (!page) return;
      // Keep the store order even if the last picture arrives first.
      shots = page.screenshots.slice();
      if (page.stale) return void load(true);
      void quiet<Live>('store_live', { id, lang: vela.lang }).then((v) => {
        if (gone) return;
        live = v ?? null;
        if (vela.settings.motion === 'full') void quiet<ArrayBuffer>('game_clip', { id }).then((b) => {
          if (!gone && b?.byteLength) clip = URL.createObjectURL(new Blob([b], { type: 'video/mp4' }));
        });
      });
      await Promise.all(shots.map(async (key, index) => {
        if (key) return;
        const picture = await quiet<string>('game_shot', { id, index });
        if (!gone && picture) shots[index] = picture;
      }));
      if (!gone) shots = shots.filter(Boolean);
    }
    if (!web) {
      void quiet<number>('game_size', { id }).then((n) => (size = n ?? 0));
      void local();
      void load();
    }
    const stop = onPad((button) => {
      if (viewer.open) {
        if (button === 'b' || button === 'a') dismiss();
        else if (reading && (button === 'up' || button === 'down')) scrollText(button === 'up' ? -1 : 1);
        else if (!reading && (button === 'left' || button === 'right')) step(button === 'left' ? -1 : 1);
        return true;
      }
      if (button === 'b') closeGamePage();
      else if (button === 'y') favorite();
      else return false;
      return true;
    });
    return () => {
      gone = true;
      clearTimeout(timer);
      if (clip) URL.revokeObjectURL(clip);
      stop();
    };
  });

  async function show(button: HTMLElement, index: number, text = '', title = game.title) {
    heading = title;
    origin = button;
    gallery = shots.filter(Boolean);
    selected = index < 0 ? -1 : gallery.indexOf(shots[index]);
    reading = text;
    sounds.open();
    await tick();
    viewer.showModal();
  }
  function step(by: number) {
    selected = (selected + by + gallery.length) % gallery.length;
    sounds.move();
  }
  function scrollText(by: number) {
    article?.scrollBy({ top: by * article.clientHeight * 0.6, behavior: vela.settings.motion === 'full' ? 'smooth' : 'instant' });
  }
  function dismiss() {
    sounds.back();
    viewer.close();
    const index = shots.filter(Boolean).indexOf(gallery[selected]);
    focus(index < 0 ? origin : strip?.querySelectorAll('button')[index]);
    selected = -1;
    reading = '';
  }

  function favorite() {
    sounds.select();
    updateGame(game, { favorite: !game.favorite });
    say(t(game.favorite ? 'favoriteToast' : 'unfavoriteToast'));
  }
  function hide() {
    say(t(game.hidden ? 'shownToast' : 'hiddenToast'));
    updateGame(game, { hidden: !game.hidden });
    closeGamePage();
  }
  function remove() {
    ask({ title: `${t(game.app ? 'unmakeGame' : 'remove')}?`, text: game.title, yes: t(game.app ? 'unmakeGame' : 'remove'), danger: true, run: () => {
      void quiet('remove_custom', { id: game.id });
      say(t('removed'));
      closeGamePage();
    } });
  }
  // The store or the game's own uninstaller does the work, never Vela itself.
  function uninstall() {
    ask({
      title: t('uninstallAsk', { name: game.title }),
      text: t('uninstallText', { size: size === null ? t('measuring') : bytes(size) }),
      yes: t('uninstallGame'),
      danger: true,
      run: () => {
        // The page closes at once; the next scan drops the game once its files are gone.
        closeGamePage();
        void quiet<string>('uninstall', { id: game.id }).then((what) => {
          if (what === 'epic') say(t('uninstallEpic'));
          else if (what === 'gog') say(t('uninstallGog'));
          else if (what === 'none') say(t('uninstallCant'));
        });
      },
    });
  }
  // The store keeps the work: Vela only opens it on the right game, like uninstall.
  function install() {
    ask({
      title: t('installAsk', { name: game.title }),
      text: t('installText'),
      yes: t('installGame'),
      run: () => {
        void quiet<string>('install', { id: game.id }).then((what) => {
          if (what === 'steam') say(t('installSteam'));
          else if (what === 'epic') say(t('installEpic'));
          else if (what === 'none') say(t('installCant'));
        });
      },
    });
  }
  // Moving happens on Home, among the other covers.
  function move() {
    if (vela.group === 'favorites' && !game.favorite) vela.group = 'recent';
    if (game.hidden) updateGame(game, { hidden: false });
    const id = game.id;
    closeGamePage();
    if (vela.screen !== 'home') goTo('home');
    vela.moving = id;
  }
  function free() {
    updateGame(game, { pin: 0 });
    say(t('freedToast', { name: game.title }));
  }
  function more() {
    sounds.open();
    const custom = game.source === 'custom';
    vela.picker = {
      title: game.title,
      options: [
        // What is not on this PC has no place on Home and nothing to uninstall.
        ...(missing ? [] : [{ id: 'move', label: t('moveGame'), note: t('moveGameNote') }]),
        ...(game.pin ? [{ id: 'free', label: t('freeGame'), note: t('freeGameNote') }] : []),
        { id: 'cover', label: t('changeCover') },
        // Apps stand in for other programs: uninstalling them is not Vela's to do.
        ...(game.app || missing ? [] : [{ id: 'uninstall', label: t('uninstallGame') }]),
        custom ? { id: 'remove', label: t(game.app ? 'unmakeGame' : 'remove') } : { id: 'hide', label: t(game.hidden ? 'unhide' : 'hide') }],
      value: '',
      run: (id) => (id === 'move' ? move() : id === 'free' ? free() : id === 'cover' ? (vela.covering = game.id) : id === 'uninstall' ? uninstall() : custom ? remove() : hide()),
    };
  }
</script>

<div class="page scroll" data-scroll="y">
  <section class="hero" data-block>
    {#if hero}
      <img class={['scene', { gone: rolling }]} src={hero} alt="" />
      {#if clip}<!-- svelte-ignore a11y_media_has_caption --><video class={['scene', { rolling }]} src={clip} autoplay muted loop playsinline disablepictureinpicture onplaying={() => (rolling = true)}></video>{/if}
    {:else}
      <div class="cover"><Cover {game} badge={false} /></div>
    {/if}
    <h1 class={{ long: game.title.length > 26 }}>{game.title}</h1>
    <p class="subtitle one">{subtitle || sourceName(game.source)}</p>
    {#if live && (live.positive !== null || live.players)}
      <p class="pulse">
        {#if live.positive !== null}<span><Icon name="thumb" size={1.5} /><b class="num">{live.positive}%</b> {live.verdict}</span>{/if}
        {#if live.players}<span><Icon name="people" size={1.6} />{t('playersNow', { n: new Intl.NumberFormat(vela.lang).format(live.players) })}</span>{/if}
      </p>
    {/if}
    <div class="actions" data-row>
      {#if missing}
        <button class="btn main play" data-nav data-first onclick={install}><Icon name="download" size={2.1} />{t('installGame')}</button>
      {:else}
        <button class="btn main play" data-nav data-first onclick={() => play(game)}><Icon name="play" size={2.1} />{t(running ? 'resume' : web ? 'open' : 'play')}</button>
      {/if}
      {#if running}<button class="btn" data-nav onclick={() => askClose(game)}><Icon name="close" />{t('closeGame')}</button>{/if}
      <button class="btn" data-nav onclick={favorite}><Icon name={game.favorite ? 'heartFull' : 'heart'} />{t(game.favorite ? 'unfavorite' : 'favorite')}</button>
      <button class="btn" data-nav onclick={more}>{t('otherThings')}</button>
    </div>
    <div class="update">{#if status}<Icon name="update" size={1.4} />{status}{/if}</div>
  </section>

  {#if !web}
    {#if loading}
      <div class="intro">{t('gameLoading')}</div>
    {:else if intro}
      <div class="intro" data-block>
        <p>{intro}</p>
        {#if details?.about && details.about !== intro || intro.length > 100 || intro.includes('\n')}
          <button class="btn" data-nav onclick={(e) => show(e.currentTarget, -1, details?.about || intro)}>{t('readMore')}<Icon name="right" /></button>
        {/if}
      </div>
    {/if}

    {#if loading || shots.length}
      <section data-block>
        <h2>{t('screenshots')}</h2>
        <div class="strip" bind:this={strip} data-row>
          {#each loading ? Array<string>(6).fill('') : shots as url, i}
            {#if url}
              <button data-nav onfocus={() => (onShot = true)} onblur={() => (onShot = false)}
                onclick={(e) => show(e.currentTarget, i)} aria-label={`${t('viewShot')} · ${i + 1}`}>
                <img src={url} alt="" />
              </button>
            {:else}
              <div class="placeholder"></div>
            {/if}
          {/each}
        </div>
      </section>
    {/if}

    {#if live}<StoreLive {live} onread={(button, title, text) => show(button, -1, text, title)} />{/if}

    {#if facts.length || ways.length || made}
      <section class="about">
        <h2>{t('gameAbout')}</h2>
        {#if facts.length}
          <div class="group big" data-nav tabindex="-1" role="group">
            {#each facts as [value, name] (name)}<div><b class="num">{value}</b><span class="dim">{name}</span></div>{/each}
          </div>
        {/if}
        {#if ways.length}
          <div class="group ways" data-nav tabindex="-1" role="group">
            {#each ways as [icon, name] (name)}<div><Icon name={icon} size={1.9} />{t(name)}</div>{/each}
          </div>
        {/if}
        {#if made || details?.genres.length}
          <div class="group" data-nav tabindex="-1" role="group">
            {#if details?.genres.length}<p>{details.genres.join(', ')}</p>{/if}
            {#if made}<p class="dim">{made}</p>{/if}
          </div>
        {/if}
      </section>
    {/if}

    {#if details?.needs.length}
      <section class="about">
        <h2>{t('requirements')}</h2>
        <div class="group needs" data-nav tabindex="-1" role="group">
          {#each details.needs as [kind, value] (kind)}<div><span class="dim">{t(NEEDS[kind])}</span><p>{value}</p></div>{/each}
        </div>
      </section>
    {/if}

    {#if details?.link}
      <section class="about actions" data-row>
        <button class="btn" data-nav onclick={() => openPage(details!.link, game.title)}>{t('openStore')}<Icon name="right" /></button>
      </section>
    {/if}
  {/if}
</div>
<Hints list={[['y', t(game.favorite ? 'unfavorite' : 'favorite')], ['b', t('back')], ['a', t(onShot ? 'viewShot' : 'select')]]} />

<dialog bind:this={viewer} data-scope={reading || selected >= 0 ? '' : undefined} aria-label={game.title} oncancel={(e) => { e.preventDefault(); dismiss(); }}>
  {#if reading}
    <div class="reader">
      <h2>{heading}</h2>
      <article bind:this={article}>{reading}</article>
      <div class="controls">
        <button class="btn" onclick={() => scrollText(-1)}>↑</button>
        {t('scrollText')}
        <button class="btn" onclick={() => scrollText(1)}>↓</button>
      </div>
    </div>
  {:else if selected >= 0}
    <img class="full" src={gallery[selected]} alt={game.title} />
    {#if gallery.length > 1}
      <button class="arrow prev" aria-label={t('prevImage')} onclick={() => step(-1)}><Icon name="left" size={2.3} /></button>
      <button class="arrow next" aria-label={t('nextImage')} onclick={() => step(1)}><Icon name="right" size={2.3} /></button>
    {/if}
    <span class="counter num">{selected + 1} / {gallery.length}</span>
  {/if}
  <div class="close"><Hints name="viewer" list={[['b', t('close')]]} /></div>
</dialog>

<style>
  .page { padding-bottom: 9rem; mask-image: linear-gradient(transparent 6.8rem, #000 8rem calc(100% - 6rem), transparent calc(100% - 3.6rem)); background: var(--bg); }
  .hero { position: relative; isolation: isolate; display: flex; flex-direction: column; justify-content: flex-end; min-height: 27rem; padding-top: 1.5rem; }
  .scene { position: absolute; z-index: -1; right: -5.5rem; top: -1rem; width: 68%; height: 100%; object-fit: cover; object-position: center; mask-image: linear-gradient(to right, transparent 30%, #000 58%), linear-gradient(to top, transparent, #000 36%); mask-composite: intersect; }
  img.scene { animation: settle calc(var(--slow) * 3) var(--ease) backwards; }
  .scene { transition: opacity 0.9s; }
  video.scene:not(.rolling), .gone { opacity: 0; }
  /* The page arrives in steps while it comes up: name, words, buttons, the rest. */
  .hero > :not(.scene), .intro, section:not(.hero) { animation: rise calc(var(--slow) * 1.5) var(--ease) backwards; animation-delay: calc(var(--slow) * var(--step, 0.9)); }
  .hero > h1 { --step: 0.35; }
  .hero > .subtitle { --step: 0.5; }
  .hero > .pulse { --step: 0; }
  .hero > .actions { --step: 0.65; }
  .intro { --step: 0.8; }
  @keyframes settle { from { transform: scale(1.12); opacity: 0; } }
  .cover { position: absolute; right: 6rem; height: 95%; aspect-ratio: 2 / 3; }
  .pulse { display: flex; gap: 2.4rem; margin: -0.7rem 0 1.7rem; font-size: 1.3rem; }
  .pulse span { display: flex; align-items: center; gap: 0.6rem; }
  h1 { font-size: 4.8rem; max-width: 56%; overflow-wrap: anywhere; }
  h1.long { font-size: 3.4rem; }
  .subtitle { margin: 1rem 0 1.7rem; width: 55%; font-size: 1.45rem; }
  .actions, .controls { display: flex; align-items: center; flex-wrap: wrap; gap: 1rem; }
  .actions .btn:not(.main) { background: color-mix(in srgb, var(--ink) 12%, var(--bg)); }
  .actions .btn:not(.main):focus { background: color-mix(in srgb, var(--ink) 18%, var(--bg)); }
  .play { min-width: 18rem; min-height: 5rem; justify-content: center; font-size: 1.9rem; }
  .update { display: flex; align-items: center; gap: 0.65rem; height: 3.6rem; font-size: 1.25rem; font-weight: 650; }
  .intro { min-height: 5.6rem; display: flex; align-items: center; gap: 2rem; font-size: 1.45rem; line-height: 1.4; }
  .intro p { max-width: 80ch; display: -webkit-box; line-clamp: 2; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; overflow-wrap: anywhere; }
  h2 { margin: 1.6rem 0 1.2rem; font-size: 2rem; }
  .strip { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 1rem; }
  .strip > * { aspect-ratio: 16 / 9; background: var(--panel); }
  .strip img { width: 100%; height: 100%; object-fit: cover; }
  .about { margin-top: 2.4rem; }
  /* Each group is one stop for the pad; its text stays in line with the titles. */
  .group { margin: 0 -1.4rem 0.4rem; padding: 1.1rem 1.4rem; border-radius: var(--radius); font-size: 1.4rem; line-height: 1.45; overflow-wrap: anywhere; }
  .group p { margin: 0; max-width: 90ch; }
  .group p + p { margin-top: 0.4rem; font-size: 1.25rem; }
  .big, .ways { display: flex; flex-wrap: wrap; gap: 1.4rem 4.5rem; }
  .big b { display: block; font-size: 2.7rem; line-height: 1.15; }
  .big span, .needs span { font-size: 1.2rem; }
  .ways { gap: 1rem 3rem; }
  .ways div { display: flex; align-items: center; gap: 0.8rem; font-weight: 600; }
  .needs { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 1.8rem 3.5rem; }
  dialog { position: fixed; width: 100vw; height: 100vh; max-width: none; max-height: none; padding: 0; border: 0; background: var(--bg); color: var(--ink); }
  .full { width: 100%; height: 100%; object-fit: contain; background: black; }
  .arrow, .counter { position: absolute; display: grid; place-items: center; color: white; background: #000c; }
  .arrow { top: calc(50% - 2.5rem); width: 4rem; height: 5rem; }
  .prev { left: 2rem; }
  .next { right: 2rem; }
  .counter { bottom: 1.5rem; left: 50%; transform: translateX(-50%); padding: 0.5rem 1rem; font-size: 1.3rem; }
  .reader { width: min(80rem, 85vw); height: 100%; margin: auto; padding: 4rem 0 2rem; display: flex; flex-direction: column; gap: 1.5rem; }
  article { overflow: auto; white-space: pre-line; font-size: 1.5rem; line-height: 1.55; padding-right: 2rem; overflow-wrap: anywhere; }
  .controls { justify-content: center; font-size: 1.3rem; }
  .close :global(footer) { padding: 0.6rem 1rem; background: var(--bg); }
  .close :global(button), .page + :global(footer button) { font-size: 1.2rem; }
</style>
