<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { LAYOUTS, THEMES } from '../lib/catalog';
  import { t } from '../lib/state.svelte';
  import type { Button } from '../lib/types';
  import HomeView from '../parts/HomeView.svelte';
  import PadPicture from '../parts/PadPicture.svelte';
  import Pad3D from './Pad3D.svelte';
  import Boat from './Boat.svelte';
  import { actor, over, roll, type Cue } from './stage';
  import { said } from './words';

  // The wide films: the trailer, and a short one with the same pieces.
  let { id }: { id: string } = $props();

  type Pose = 'full' | 'right' | 'left' | 'stand' | 'back' | 'above' | 'gone';
  let ready = $state(false);
  let pose = $state<Pose>('full');
  /** How the logo stands: not yet, drawn, with its name beside, with words below. */
  let logo = $state<'none' | 'hull' | 'sail' | 'name' | 'line' | 'open' | 'away' | 'end' | 'black'>('none');
  let say = $state<{ at: 'right' | 'left' | 'under' | 'over' | 'big'; big: string; small?: string; list?: string[] } | null>(null);
  let wall = $state<'none' | 'near' | 'far' | 'gone'>('none');
  let theme = $state(-1);
  let worn = $state(false);
  let tint = $state('#0a1a1d');
  let pad = $state(false);
  let lit = $state<Button | 'guide' | ''>('');
  let cut = $state('');
  let glide = $state(0);
  let demo: HTMLIFrameElement;
  let boat: ReturnType<typeof Boat>;
  const { press: tap, menu, look, dress, home } = actor(() => demo);
  function press(button: Button) {
    tap(button);
    if (!pad) return;
    lit = button;
    setTimeout(() => lit === button && (lit = ''), 230);
  }

  // The nine layouts end on the one in the middle of the wall.
  const wallOrder = ['mosaic', 'carousel', 'dock', 'grid', 'index', 'front', 'showcase', 'grand', 'shelves'];
  const parade = ['grand', 'mosaic', 'dock', 'front', 'grid', 'showcase', 'shelves', 'carousel', 'index'];
  const nameOf = (list: { id: string; name: Parameters<typeof t>[0] }[], id: string) => t(list.find((x) => x.id === id)!.name);
  const dressed = [['notte', 'grand'], ['tramonto', 'mosaic'], ['abisso', 'carousel'], ['nero', 'front'], ['arte', 'showcase'], ['maestrale', 'dock']];
  const tints = ['#0c2354', '#3a2430', '#04323f', '#141414', '#2a1a14', '#12302c'];

  async function iris(open: boolean) {
    glide = 0;
    cut = boat.outline(open ? 1 : 42);
    await tick();
    void document.body.offsetWidth;
    glide = open ? 1150 : 950;
    cut = boat.outline(open ? 42 : 1);
  }

  const trailer: Cue[] = [
    // The boat, then its name.
    [1, () => (logo = 'hull')],
    [2, () => (logo = 'sail')],
    [5, () => (logo = 'name')],
    [7, () => (logo = 'line')],
    // Through the sail, into the Home.
    [11, () => ((logo = 'open'), void iris(true))],
    [14, () => ((logo = 'away'), press('right'))], [15, () => press('right')], [16, () => press('right')], [17, () => press('right')],
    [18, () => ((cut = ''), (pose = 'right'), (tint = '#2a1418'))],
    [19.7, () => (say = { at: 'left', big: 'All your games, together.', list: ['Steam', 'Epic Games', 'GOG', 'Xbox', 'Ubisoft Connect', 'EA app', 'Battle.net', 'Riot Games', 'Rockstar Games', 'Roblox', 'Minecraft'] })],
    [20, () => press('right')], [21, () => press('right')], [22, () => press('right')], [23, () => press('left')], [24, () => press('left')], [25, () => press('left')],
    // One Home, nine ways.
    [26, () => ((say = null), (pose = 'stand'), (tint = '#10283a'), dress('notte'))],
    [27, () => (say = { at: 'under', big: 'Choose the layout' })],
    ...parade.map((id, i): Cue => [29 + i, () => (look(id), (say = { at: 'under', big: nameOf(LAYOUTS, id) }))]),
    [38.4, () => (wall = 'near')],
    [39, () => ((wall = 'far'), (pose = 'gone'), (say = null))],
    [40.5, () => (say = { at: 'over', big: 'Nine ways to see them' })],
    // Colours.
    [43, () => ((say = null), (wall = 'gone'), (theme = 0), (tint = tints[0]))],
    ...dressed.map(([id], i): Cue => [44 + i * 1.5, () => ((theme = i), (tint = tints[i]), (say = { at: 'under', big: nameOf(THEMES, id) }))]),
    // A game's own page.
    [53, () => ((theme = -1), (worn = true), (say = null), dress('notte'), look('grand', 'none'), (pose = 'full'), (tint = '#0c1c3c'))],
    [54, () => press('right')], [55, () => press('left')],
    [56, () => press('x')],
    [58, () => (pose = 'left')],
    [59.7, () => (say = { at: 'right', big: 'Every game gets its own page.', list: ['Trailer', 'Pictures', 'Achievements', 'Reviews', 'News', 'Requirements'] })],
    [60, () => press('down')], [61.5, () => press('down')], [63, () => press('down')], [64.5, () => press('down')], [66, () => press('down')],
    // The library.
    [68, () => ((say = null), (pose = 'stand'), (tint = '#0f2a2c'), press('b'))],
    [69.5, () => (press('r1'), (say = { at: 'under', big: 'Your library' }))],
    [70.5, () => press('right')], [71, () => press('down')], [71.5, () => press('right')], [72, () => press('down')],
    [73, () => (press('r2'), (say = { at: 'under', big: 'Also the games to install' }))], [74.5, () => press('right')],
    // In your hands.
    [76, () => ((say = null), (pose = 'back'), (pad = true), (tint = '#2b1a12'), press('l1'))],
    [77, () => (say = { at: 'over', big: 'All from the controller. Even Windows.' })],
    [78, () => press('right')], [79, () => press('right')], [80, () => press('down')], [81, () => press('right')], [82, () => press('up')],
    [83, () => ((lit = 'guide'), (say = { at: 'over', big: 'One button opens the menu.' }), menu())],
    [85, () => press('down')], [86, () => press('down')], [87, () => press('down')],
    // Plain facts.
    [89, () => ((pad = false), (pose = 'gone'), (tint = '#081214'), (say = null), press('b'))],
    [90, () => (say = { at: 'big', big: 'Free.' })],
    [92, () => (say = { at: 'big', big: 'Open source.' })],
    [94, () => (say = { at: 'big', big: 'Your data stays on your PC.' })],
    // And play.
    [97, () => ((say = null), dress('maestrale'), look('carousel', 'none'), (pose = 'full'))],
    [98.5, () => press('left')], [99.5, () => press('left')],
    [101, () => press('a')],
    [104, () => ((logo = 'open'), void iris(false))],
    [106, () => (logo = 'end')],
    [115, () => (logo = 'black')],
    [118, over],
  ];

  // Fewer things than in the trailer, each with the time to be seen.
  const chosen = ['notte', 'tramonto', 'nero', 'abisso'];
  const chosenTints = ['#0c2354', '#252d46', '#141414', '#16253a'];
  const picked = ['mosaic', 'front', 'shelves', 'grid'];
  const short: Cue[] = [
    [0.5, () => (logo = 'hull')],
    [1.2, () => (logo = 'sail')],
    [2.5, () => (logo = 'name')],
    [5, () => ((logo = 'open'), void iris(true))],
    [7.5, () => ((logo = 'away'), press('right'))], [8.5, () => press('right')], [9.5, () => press('right')],
    [10.5, () => ((cut = ''), (pose = 'right'), (tint = '#101b33'))],
    [12, () => (say = { at: 'left', big: 'All your games, together.', list: ['Steam', 'Epic Games', 'GOG', 'Xbox', 'Ubisoft Connect', 'EA app'] })],
    [12.5, () => press('right')], [14, () => press('right')], [15.5, () => press('right')],
    [17.5, () => ((say = null), (pose = 'stand'), (tint = '#10283a'), dress('notte'))],
    ...picked.map((id, i): Cue => [19 + i * 2, () => (look(id), (say = { at: 'under', big: nameOf(LAYOUTS, id) }))]),
    [27, () => ((say = { at: 'under', big: 'And six themes to go with it' }), (theme = 0), (tint = chosenTints[0]))],
    ...[1, 2, 3].map((i): Cue => [27.5 + i * 2.5, () => ((theme = i), (tint = chosenTints[i]), (say = { at: 'under', big: nameOf(THEMES, chosen[i]) }))]),
    [37.5, () => ((theme = -1), (worn = true), (say = null), dress('notte'), look('grand', 'none'), (pose = 'full'), (tint = '#0c1c3c'))],
    [38, () => home()],
    [39.5, () => press('x')],
    [41, () => (pose = 'left')],
    [42.4, () => (say = { at: 'right', big: 'Every game gets its own page.' })],
    [43, () => press('down')], [44.5, () => press('down')], [46, () => press('down')],
    [47.5, () => ((say = null), (pose = 'above'), (pad = true), (tint = '#161e31'), press('b'))],
    [48.5, () => (say = { at: 'over', big: 'All from the controller.' })],
    [49.5, () => press('right')], [50.5, () => press('right')],
    [51.5, () => ((lit = 'guide'), menu())],
    [52, () => (lit = '')],
    [52.7, () => press('down')], [53.7, () => press('down')],
    [55, () => ((pad = false), (pose = 'gone'), (tint = '#0b0c10'), (say = null))],
    [56, () => (logo = 'end')],
    [61.5, () => (logo = 'black')],
    [63.5, over],
  ];

  onMount(() => roll(() => demo, id === 'short' ? short : trailer, () => (ready = true)));
</script>

<div class="film" style:--tint={tint} aria-hidden="true">
  <div class="sea"></div>

  <Boat bind:this={boat} step={logo} first={said('Your PC, from the sofa.')} last={said(id === 'short' ? 'Free and open source, for Windows' : 'Free for Windows 10 and 11')} />

  <div class={['screen', pose]}>
    <div class={['cut', { shut: logo !== 'open' && logo !== 'away' }]} style:clip-path={cut || 'none'} style:transition="clip-path {glide}ms cubic-bezier(0.7, 0, 0.35, 1)">
      <iframe bind:this={demo} title="Vela"></iframe>
    </div>
  </div>

  {#if ready}
    {#if id === 'short'}
      <div class={['themes', 'soft', { on: theme >= 0, done: worn }]}>
        {#each chosen as id, i (id)}<div class={['coat', { in: i <= theme }]}><HomeView theme={id} layout="grid" /></div>{/each}
      </div>
    {:else}
    <div class={['themes', { on: theme >= 0, done: worn }]}>
      {#each dressed as [id, layout], i (id)}
        <div class={['sheet', { in: i <= theme }]}><HomeView theme={id} {layout} /></div>
      {/each}
    </div>
    <div class={['wall', wall]}>
      {#each wallOrder as id (id)}<div class="cell"><div><HomeView theme="notte" layout={id} /></div></div>{/each}
    </div>
    {/if}
  {/if}

  {#if id === 'short'}<div class={['solid', { on: pad }]}><Pad3D {lit} /></div>
  {:else}<div class={['hands', { on: pad }]}><PadPicture {lit} pulse={lit === 'guide'} /></div>{/if}

  {#key say?.big}
    {#if say}
      <div class={['say', say.at]}>
        <h1>{#each said(say.big).split(' ') as word, i}<span><i style:--i={i}>{word}</i></span>{' '}{/each}</h1>
        {#if say.list}<p>{#each say.list as name, i}<span style:--i={i}>{said(name)}</span>{/each}</p>{/if}
      </div>
    {/if}
  {/key}
  <div class={['black', { on: !ready || logo === 'black' }]}></div>
</div>

<style>
  .film { --u: 1rem; --out: cubic-bezier(0.16, 1, 0.3, 1); --move: cubic-bezier(0.65, 0, 0.15, 1); position: fixed; inset: 0; overflow: hidden; background: #000; color: #f5f0e6; perspective: 130rem; cursor: none; font-family: 'Bricolage Grotesque Variable'; }
  .film * { cursor: none !important; pointer-events: none; }
  .sea, .black { position: absolute; inset: 0; }
  .sea { background-color: var(--tint); background-image: radial-gradient(90rem 60rem at 50% 118%, rgb(255 255 255 / 0.09), transparent 70%), linear-gradient(rgb(0 0 0 / 0.55), rgb(0 0 0 / 0.1) 60%, rgb(0 0 0 / 0.45)); transition: background-color 1.1s ease; }
  .black { z-index: 20; background: #000; opacity: 0; transition: opacity 1.1s ease; }
  .black.on { opacity: 1; }

  /* The screen, and where it stands. */
  .screen { position: absolute; inset: 0; border-radius: 2rem; overflow: hidden; will-change: transform; box-shadow: 0 4rem 9rem rgb(0 0 0 / 0.55); transition: transform 1.25s var(--move), border-radius 1.25s, opacity 0.5s; }
  .screen iframe { width: 100%; height: 100%; border: 0; display: block; }
  .cut { position: absolute; inset: 0; }
  .shut { visibility: hidden; }
  .screen.full { border-radius: 0; }
  .screen:has(.shut) { box-shadow: none; }
  .right { transform: translate3d(23rem, 0, 0) rotateY(-17deg) scale(0.68); }
  .left { transform: translate3d(-23rem, 0, 0) rotateY(17deg) scale(0.68); }
  .stand { transform: translate3d(0, -4.6rem, 0) scale(0.76); }
  .back { transform: translate3d(17rem, 5.5rem, 0) rotateY(-13deg) scale(0.6); }
  .above { transform: translate3d(0, -4rem, 0) scale(0.6); }
  .screen.gone { transform: translate3d(0, -4.6rem, 0) scale(0.76); opacity: 0; }

  /* Every theme lies on top of the one before and is pulled over it like a sheet. */
  .themes { position: absolute; inset: 0; border-radius: 2rem; overflow: hidden; transform: translate3d(0, -4.6rem, 0) scale(0.76); box-shadow: 0 4rem 9rem rgb(0 0 0 / 0.55); opacity: 0; transition: opacity 0.45s; }
  .themes.on { opacity: 1; }
  .sheet { position: absolute; inset: 0; clip-path: polygon(115% 0, 115% 0, 100% 100%, 100% 100%); transition: clip-path 0.7s var(--move); }
  .sheet.in, .sheet:first-child { clip-path: polygon(-15% 0, 115% 0, 100% 100%, -30% 100%); }

  /* In the short film the next colours simply come through the ones before. */
  .coat { position: absolute; inset: 0; opacity: 0; transform: scale(1.035); transition: opacity 1.1s ease-in-out, transform 1.8s var(--out); }
  .coat.in, .coat:first-child { opacity: 1; transform: none; }

  /* All nine, starting so close that only the one in the middle is seen. */
  .wall { position: absolute; inset: 0; display: grid; grid-template-columns: repeat(3, 1fr); gap: 2.4rem; will-change: transform; opacity: 0; transform: translate3d(0, -4.6rem, 0) scale(2.32); transform-style: preserve-3d; }
  .cell { position: relative; aspect-ratio: 16 / 9; border-radius: 0.7rem; overflow: hidden; box-shadow: 0 1.5rem 3rem rgb(0 0 0 / 0.45); }
  .cell > div { position: absolute; left: 0; top: 0; width: 100vw; height: 100vh; transform: scale(0.3174); transform-origin: 0 0; }
  .wall.near { opacity: 1; transition: opacity 0.2s; }
  .wall.far { opacity: 1; transform: translate3d(0, 5.4rem, 0) rotateX(12deg) scale(0.79); transition: transform 1.7s var(--move); }
  .wall.gone { opacity: 0; visibility: hidden; transform: translate3d(0, 5.4rem, 0) rotateX(12deg) scale(0.7); transition: opacity 0.4s, visibility 0s 0.6s, transform 0.6s; }
  /* Too faint to be seen, but drawn: when their moment comes they are ready. */
  .wall.none, .themes:not(.on, .done) { opacity: 0.003; }
  .themes.done:not(.on) { visibility: hidden; transition: opacity 0.45s, visibility 0s 0.5s; }

  .hands { position: absolute; left: 5rem; bottom: 5rem; width: 45rem; --panel-up: #1d2a2d; --line: rgb(255 255 255 / 0.25); --ink: #f5f0e6; --accent: #ff5b35; transform: translate3d(-16rem, 26rem, 0) rotate(-18deg); opacity: 0; transition: transform 1.2s var(--move), opacity 0.6s; filter: drop-shadow(0 3rem 4rem rgb(0 0 0 / 0.55)); }
  .hands.on { transform: rotate(-5deg); opacity: 1; }

  /* The picture is wider than the pad: turning, it never leaves the frame. */
  .solid { position: absolute; left: 50%; bottom: 0; width: 52rem; margin-left: -26rem; transform: translateY(2rem) scale(0.94); opacity: 0; transition: transform 1.3s var(--out), opacity 0.4s; }
  .solid.on { transform: none; opacity: 1; }

  /* Words come up from behind a line, one after the other. */
  .say { position: absolute; z-index: 5; }
  .say h1 { font: 750 5.4rem / 1.08 'Bricolage Grotesque Variable'; letter-spacing: -0.03em; text-transform: none; margin: 0; }
  .say h1 span { display: inline-block; overflow: clip; padding-bottom: 0.14em; margin-bottom: -0.14em; }
  .say h1 i { display: inline-block; font-style: normal; animation: up 0.75s calc(var(--i) * 60ms) var(--out) backwards; }
  @keyframes up { from { transform: translateY(115%); } }
  .say p { display: flex; flex-wrap: wrap; gap: 0.7rem 1.8rem; margin: 2.4rem 0 0; font: 600 1.9rem 'Figtree Variable'; color: rgb(245 240 230 / 0.72); }
  .say p span { animation: up-soft 0.6s calc(var(--i) * 125ms + 500ms) var(--out) backwards; }
  @keyframes up-soft { from { opacity: 0; transform: translateY(1.2rem); } }
  .say.left { left: 6rem; top: 50%; width: 29rem; transform: translateY(-50%); }
  .say.right { right: 5rem; top: 50%; width: 30rem; transform: translateY(-50%); }
  .say.under { left: 0; right: 0; bottom: 3.6rem; text-align: center; }
  .say.under h1 { font-size: 4.6rem; }
  .say.over { left: 0; right: 0; top: 4rem; text-align: center; }
  .say.over h1 { font-size: 4.8rem; }
  .say.big { inset: 0; display: grid; place-items: center; text-align: center; padding: 0 10rem; }
  .say.big h1 { font-size: 10rem; }
</style>
