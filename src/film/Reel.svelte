<script lang="ts">
  import { onMount } from 'svelte';
  import { vela } from '../lib/state.svelte';
  import type { Button, Game } from '../lib/types';
  import { FILMS, type FilmId } from './films';
  import Pad3D from './Pad3D.svelte';
  import { sound } from './sfx';
  import { actor, over, roll, type Cue } from './stage';
  import { lang, said } from './words';

  // Words, covers and the real interface, nothing drawn to look like something
  // else. A camera walks over the interface after whatever is chosen in it.
  let { id }: { id: string } = $props();
  const tall = $derived(!!FILMS.find((f) => f.id === id)?.tall);

  type Words = { text: string; how: 'fit' | 'top' | 'mid' | 'sub'; small?: string; light?: boolean };
  type View = 'none' | 'vela' | 'guide' | 'keys';
  let words = $state<Words | null>(null);
  let view = $state<View>('none');
  let step = $state(0);
  let size = $state(0);
  let pad = $state(false);
  let lit = $state<Button | 'guide' | ''>('');
  let hero = $state<Game | null>(null);
  let round = $state(-1);
  let told = $state(false);
  let pile = $state<'none' | 'on' | 'half' | 'dim'>('none');
  let last = $state('');
  let ready = $state(false);
  let main: HTMLIFrameElement, guide = $state<HTMLIFrameElement>(), keys = $state<HTMLIFrameElement>();
  const on = actor(() => main), first = actor(() => guide!), board = actor(() => keys!);

  /** Every copy of the interface wants the cursor for itself: only the one in the picture may have it. */
  function wake(what: View) {
    for (const [name, frame] of [['vela', main], ['guide', guide], ['keys', keys]] as const) {
      const inner = frame?.contentWindow as (Window & { HTMLElement: typeof HTMLElement; __focus?: HTMLElement['focus'] }) | null | undefined;
      if (!inner) continue;
      inner.__focus ??= inner.HTMLElement.prototype.focus;
      inner.HTMLElement.prototype.focus = name === what ? inner.__focus : () => {};
      if (name === what) (inner.document.querySelector<HTMLElement>('[data-first]') ?? inner.document.querySelector<HTMLElement>('main [data-nav]:has(.cover), [data-nav]'))?.focus();
    }
  }

  /** Where the camera looks: at the chosen thing, or at a point, this close. */
  let shot = { near: 1, x: 960, y: 540, follow: false, speed: 5 };
  const eye = { near: 1, x: 960, y: 540 };
  let world: HTMLDivElement;
  const aim = (near: number, to: 'follow' | [number, number] = 'follow', cut = true, speed = 5) => {
    shot = { near, follow: to === 'follow', x: to === 'follow' ? shot.x : to[0], y: to === 'follow' ? shot.y : to[1], speed };
    if (cut) { look(); Object.assign(eye, { near: shot.near, x: shot.x, y: shot.y }); }
  };
  function look() {
    if (!shot.follow) return;
    const frame = view === 'guide' ? guide : view === 'keys' ? keys : main;
    const at = frame?.contentDocument?.activeElement?.getBoundingClientRect();
    if (at?.width && at.width < 1700) (shot.x = at.x + at.width / 2), (shot.y = at.y + at.height / 2);
  }
  function walk(dt: number) {
    look();
    const pull = 1 - Math.exp(-dt * shot.speed), W = innerWidth, H = innerHeight * (id === 'page' ? 1 : !tall ? 0.89 : pad ? 0.37 : 0.62);
    // Never past the edge of the interface.
    const keep = (v: number, half: number, all: number) => (half * 2 >= all ? all / 2 : Math.min(all - half, Math.max(half, v)));
    const x = keep(shot.x, W / 2 / shot.near, 1920), y = keep(shot.y, H / 2 / shot.near, 1080);
    eye.near += (shot.near - eye.near) * pull;
    eye.x += (x - eye.x) * pull;
    eye.y += (y - eye.y) * pull;
    world.style.transform = `translate(${W / 2 - eye.x * eye.near}px, ${H / 2 - eye.y * eye.near}px) scale(${eye.near})`;
  }

  const say = (text: string, how: Words['how'] = 'top', more: Partial<Words> = {}) => (words = text ? { how, ...more, text: said(text), small: more.small && said(more.small) } : null);
  /** Only words on the screen, as large as they can be. */
  const big = (at: number, text: string, more: Partial<Words> = {}, hit: 'tick' | 'thump' | '' = 'tick'): Cue => [at, () => {
    view = 'none'; pad = false; hero = null; round = -1; step = 0;
    if (pile !== 'none') pile = 'dim';
    say(text, 'fit', more);
    if (hit) sound(hit);
  }];
  const press = (b: Button | 'guide') => {
    const who = view === 'guide' ? first : view === 'keys' ? board : on;
    if (b === 'guide') who.menu(); else who.press(b);
    lit = b;
    setTimeout(() => lit === b && (lit = ''), 230);
  };
  const tap = (at: number, every: number, ...b: (Button | 'guide')[]): Cue[] => b.map((k, i) => [at + i * every, () => press(k)]);
  const show = (at: number, what: View, text: string, near: number, to: 'follow' | [number, number] = 'follow'): Cue => [at, () => {
    hero = null; round = -1; pile = 'none'; step = 0; if (view !== what && (guide || keys)) wake(what);
    view = what;
    say(text, tall ? 'top' : 'sub'); aim(near, to); sound('thump');
  }];
  const play = (at: number, text = ''): Cue[] => [
    [at, () => press('a')],
    [at + 2, () => { hero = on.spot() ?? vela.recent[0]; say(text, 'fit'); sound('thump'); }],
    [at + 3, () => on.press('b')],
  ];
  const end = (at: number, line: string, long = 5.5): Cue[] => [
    [at, () => { view = 'none'; pad = false; hero = null; pile = 'none'; say(''); last = said(line); sound('thump'); }],
    [at + long, over],
  ];
  const close = 1.32;

  const scores: Record<Exclude<FilmId, 'trailer' | 'short'>, Cue[]> = {
    // The same evening, twice.
    switch: [
      big(0, 'turn it on.', { small: 'on console', light: true }, 'thump'),
      big(2, 'pick\na game.', { small: 'on console', light: true }, 'thump'),
      big(4, 'play.', { small: 'on console', light: true }, 'thump'),
      ...([[6.5, 'open\nSteam.'], [8, 'it’s not\non Steam.'], [9.6, 'open\nEpic.'], [10.8, 'updating…'], [11.8, 'log in.'], [12.6, 'wrong\npassword.'], [13.4, 'check your\nemail.'], [14.2, 'restart.'], [14.8, 'update.'], [15.2, 'update.'], [15.5, 'update.'], [15.8, 'update.']] as const).map(([at, text]) => big(at, text, { small: 'on PC' })),
      [16.3, () => say('I just wanted to play.', 'mid')],
      show(19.5, 'vela', 'so I put\na console menu\non my PC.', close), ...tap(21, 1, 'right', 'right', 'right'),
      [25, () => (say('every game I have\nis in here.'), press('r1'), aim(1.2, 'follow', false))], ...tap(26.5, 0.8, 'right', 'right', 'down', 'right'),
      [30.5, () => (press('l1'), aim(close, 'follow', false), say('now I pick\na game.'))], [31.2, () => on.home()], ...tap(32, 0.9, 'right', 'right'),
      ...play(34, 'play.'),
      ...end(39, 'a console menu for your PC.\nfree.'),
    ],
    // A game about games.
    quiz: [
      ...([[0, 4], [6, 8.4], [10, 11.8], [13, 14.3], [15.3, 16.3], [17, 17.8]] as const).flatMap(([ask, tell], i): Cue[] => [
        [ask, () => { round = i; told = false; say(['quick: where did\nI install this?', 'and this one?', 'this?', 'this?', 'this?', 'this?'][i]); sound('thump'); }],
        [tell, () => { told = true; sound('yes'); }],
      ]),
      [18.8, () => { round = -1; pile = 'on'; say(''); sound('thump'); }],
      [20.3, () => (say('and these?', 'fit'), (pile = 'half'), sound('thump'))],
      big(23, 'you shouldn’t\nhave to\nknow.', {}, 'thump'),
      [22.5, () => press('r1')],
      show(26.5, 'vela', 'Vela puts them all\nin one menu.', 1.12), ...tap(28, 0.8, 'right', 'right', 'down', 'right', 'down'),
      [32.5, () => say('it finds them\nby itself.')], ...tap(33.2, 0.8, 'left', 'left', 'up'),
      [36, () => (press('l1'), aim(close, 'follow', false), say('you just\npick one.'))], [36.7, () => on.home()], ...tap(37.5, 1, 'right', 'right'),
      ...play(40),
      ...end(44.5, 'all your games. one menu.\nfree, for Windows.'),
    ],
    steps: [
      show(0, 'vela', 'your PC can be\na console.', close), ...tap(0.8, 0.9, 'right', 'right', 'right'),
      big(4.5, '3 steps.', {}, 'thump'),
      [6, () => { say(''); step = 1; size = 0; sound('thump'); }],
      [6.6, () => (size = 2.7)],
      [11.5, () => { step = 2; sound('thump'); }],
      show(14, 'guide', 'it finds your games\nby itself.', 1.55, [350, 330]), [14.2, () => press('a')], [15.6, () => aim(1.55, 'follow', false, 3)], ...tap(16.4, 1.3, 'right', 'right', 'down'),
      [20.5, () => { view = 'none'; say(''); step = 3; sound('thump'); }],
      [23, () => { step = 0; wake('vela'); view = 'vela'; pad = true; say('that’s it.'); aim(0.78); sound('thump'); }], ...tap(24, 0.9, 'right', 'left', 'left', 'left'),
      [28, () => (say('make it yours.'), (pad = false), aim(0.95, [960, 540], false))],
      ...(['mosaic', 'shelves', 'front', 'grand'] as const).map((l, i): Cue => [28.5 + i * 1.5, () => on.look(l)]),
      [35, () => (on.home(), aim(close, 'follow', false), say('and play.'))], ...tap(35.8, 0.8, 'right'), ...play(37),
      ...end(41.5, 'free. open source.\nWindows 10 and 11.'),
    ],
    // One thing in your hands, everything it does.
    hands: [
      [0, () => { pad = true; say('this is\nmy mouse.'); sound('thump'); }], ...tap(0.8, 0.8, 'right', 'down'),
      show(3, 'keys', 'my keyboard.', 0.5625, [960, 540]), ...tap(3.8, 0.45, 'right', 'a', 'up', 'left', 'a', 'down', 'right', 'a', 'a'),
      show(9, 'vela', 'my TV remote.', 0.8), [8.4, () => (on.press('r1'), setTimeout(() => on.press('r1'), 60))], ...tap(10, 0.8, 'right', 'right', 'right', 'left'),
      [14, () => { on.press('l1'); setTimeout(() => on.press('l1'), 60); }],
      show(14.5, 'vela', 'my whole\ngame library.', 0.78), [14.7, () => on.home()], ...tap(15.5, 0.8, 'right', 'right', 'right', 'left'),
      [19.5, () => (say('the home button\nopens a menu.'), aim(0.8, 'follow', false), press('guide'))], ...tap(21, 0.8, 'down', 'down', 'down'), ...tap(24, 1, 'b'),
      big(24.8, 'no mouse.\nno keyboard.', {}, 'thump'),
      ...end(28, 'your PC, from a controller.\nfree and open source.'),
    ],
    free: [
      ...([[0, 'is it free?', 'yes.', 1.6], [3, 'like, free free?', 'yes.', 1.3], [5.5, 'ads?', 'no.', 0.9], [7.4, 'an account?', 'no.', 0.9], [9.3, 'my data?', 'stays on\nyour PC.', 1], [12, 'can I see\nthe code?', 'all of it.', 1.4]] as const).flatMap(([at, ask, answer, wait]) => [big(at, ask, { light: true }), big(at + wait, answer, {}, 'thump')]),
      big(15.5, 'ok so\nwhat is it?', { light: true }),
      show(17.5, 'vela', 'a console menu\nfor your PC.', close), ...tap(18.8, 0.9, 'right', 'right', 'right'),
      [22.5, () => (say('Steam, Epic, Xbox,\nGOG. all together.'), press('r1'), aim(1.15, 'follow', false))], ...tap(24, 0.8, 'right', 'down', 'right', 'right'),
      [28, () => (press('l1'), (pad = true), say('and just\na controller.'), aim(0.78))], [28.7, () => on.home()], ...tap(29.5, 0.8, 'right', 'right', 'left'),
      ...end(33, 'no catch.\nWindows 10 and 11.'),
    ],
    // No cuts.
    tour: [
      [0, () => { view = 'vela'; say('Vela,\nin one take.'); aim(1.5); sound('thump'); }], ...tap(1.5, 0.9, 'right', 'right', 'right', 'left', 'left', 'left'),
      [7.5, () => (say('open a game.'), press('x'), aim(1.15, 'follow', false, 3))], ...tap(9.5, 1.2, 'down', 'down', 'down'),
      [13.5, () => press('b')], [14.5, () => (say('all of them.'), press('r1'), aim(1.1, 'follow', false, 3))], ...tap(16, 0.7, 'right', 'right', 'right', 'down', 'left', 'down'),
      [21, () => (say('your apps too.'), press('r1'), aim(1.2, 'follow', false, 3))], ...tap(22.3, 0.8, 'right', 'right', 'down'),
      [25.5, () => (say('the home button.'), press('guide'), aim(1.25, 'follow', false, 3))], ...tap(27, 0.7, 'down', 'down', 'down'), [30, () => press('b')],
      [30.8, () => { on.press('l1'); setTimeout(() => on.press('l1'), 300); aim(1.4, 'follow', false, 3); say('and play.'); }], [31.8, () => on.home()], ...play(33),
      ...end(37.5, 'a console menu for your PC.\nfree and open source.'),
    ],
    // Someone showing what they are working on, and asking for help. Nothing is sold here.
    reddit: [
      [0, () => { view = 'vela'; aim(1.06); say('I’m making a console menu for Windows, as a personal project.', 'sub'); }], ...tap(2, 1.1, 'right', 'right', 'right'),
      [7, () => (say('it opens full screen and you use it with a controller.', 'sub'))], ...tap(8, 1.1, 'left', 'left'),
      [12.5, () => (say('it finds what you have installed from Steam, Epic, GOG, Xbox and a few others.', 'sub'), press('r1'), aim(1.15, 'follow', false, 3))], ...tap(14.5, 0.9, 'right', 'right', 'down', 'right'),
      [20, () => (press('l1'), aim(1.06, 'follow', false, 3))], [20.7, () => on.home()],
      [21.5, () => (say('each game has a page. it starts through its own launcher.', 'sub'), press('x'), aim(1.12, 'follow', false, 2.5))], ...tap(24, 1.3, 'down', 'down'), [27.5, () => press('b')],
      [28.5, () => (say('the home button opens this menu, also over a game.', 'sub'), press('guide'), aim(1.12, 'follow', false, 3))], ...tap(30.5, 0.9, 'down', 'down', 'down'), [34, () => press('b')],
      [35, () => { say('in other apps the controller moves the mouse, and this is the keyboard.', 'sub'); wake('keys'); view = 'keys'; aim(0.89, [960, 540]); }], ...tap(36.5, 0.6, 'right', 'a', 'up', 'left', 'a', 'down', 'a'),
      [42, () => { say('layouts and themes can be changed.', 'sub'); wake('vela'); view = 'vela'; aim(1, [960, 540]); }],
      ...(['mosaic', 'showcase', 'index'] as const).map((l, i): Cue => [42.8 + i * 2, () => on.look(l)]),
      [49, () => { view = 'none'; say('it’s early, and I can’t test everything alone.', 'mid'); }],
      [53.5, () => say('what I haven’t been able to try:\n\nDualSense and DualShock 4\nROG Ally, Legion Go and other handhelds\nvery large libraries', 'mid')],
      [62, () => say('if you try it, tell me what breaks\nand what you would do differently.', 'mid')],
      [67.5, () => say('Vela. free, MIT license, Rust and Svelte.\ngithub.com/novaprod/Vela', 'mid')],
      [74, over],
    ],
    // The moving picture at the top of the README: it ends where it starts.
    page: [
      [0, () => { view = 'vela'; aim(1, [960, 540]); }], ...tap(1.2, 0.9, 'right', 'right', 'right'),
      ...tap(5, 1.4, 'r1', 'right', 'down', 'right'), ...tap(10.4, 0.5, 'l1'), [11.2, () => on.home()],
      [12.2, () => press('guide')], ...tap(13.4, 0.7, 'down', 'down'), [15.4, () => press('b')],
      ...(['mosaic', 'showcase', 'grid', 'carousel'] as const).map((l, i): Cue => [16.6 + i * 1.7, () => on.look(l)]),
      [22.6, () => on.home()], [24, over],
    ],
    // One person explaining their thing.
    couch: [
      [0, () => say('if you came to PC from a console,', 'mid')],
      [3.5, () => say('you know. six launchers, a mouse, tiny text.', 'mid')],
      [8, () => say('so I made this.', 'mid')],
      show(10.5, 'vela', 'it’s called Vela. your PC opens like a console.', 1.06), ...tap(12, 1, 'right', 'right', 'right', 'right'),
      [17, () => (say('it finds your games by itself, from every launcher.', 'sub'), press('r1'), aim(1.25, 'follow', false, 3))], ...tap(18.8, 0.8, 'right', 'right', 'down', 'right', 'down'),
      [24, () => (press('l1'), aim(1.06, 'follow', false, 3))], [24.7, () => on.home()],
      [25.5, () => (say('every game has a page. screenshots, achievements, all of it.', 'sub'), press('x'), aim(1.2, 'follow', false, 2.5))], ...tap(28, 1.3, 'down', 'down', 'down'), [33, () => press('b')],
      [34, () => (say('don’t like how it looks? change it.', 'sub'), aim(1, [960, 540], false, 3))],
      ...(['mosaic', 'shelves', 'front', 'carousel'] as const).map((l, i): Cue => [35 + i * 2, () => on.look(l)]),
      [43, () => (on.home(), press('guide'), say('the home button opens this, like on a console.', 'sub'), aim(1.3, 'follow', false, 3))], ...tap(45, 0.9, 'down', 'down', 'down'), [48.5, () => press('b')],
      [49, () => (say('and you never need the mouse.', 'sub'), aim(1.15, 'follow', false, 3))], ...tap(50, 0.9, 'right', 'right'), ...play(52.5),
      ...end(57.5, 'it’s free, and open source. have fun.', 6),
    ],
  };

  const QUIZ = ['Grand Theft Auto V', 'Cyberpunk 2077', 'Forza Horizon 5', 'Marvel’s Spider-Man', 'EA SPORTS FC 25', 'Assassin’s Creed Valhalla'];
  const HOMES = [['steam', 'Steam'], ['epic', 'Epic Games'], ['rockstar', 'Rockstar'], ['gog', 'GOG'], ['xbox', 'Xbox'], ['ea', 'EA app'], ['ubisoft', 'Ubisoft']];
  const asked = $derived(vela.games.find((g) => g.title === QUIZ[round]));
  const quiz = $derived(QUIZ.map((name) => vela.games.find((g) => g.title === name)));

  /** The font size at which the longest line fills the frame. */
  const pen = document.createElement('canvas').getContext('2d')!;
  function fit(text: string): string {
    pen.font = "800 100px 'Figtree Variable'";
    pen.letterSpacing = '-4.5px';
    const long = Math.max(...text.split('\n').map((l) => pen.measureText(l).width)) / 100;
    return `${Math.min((tall ? 86 : 70) / long, tall ? 34 : 18)}vw`;
  }

  onMount(() => {
    let run = 0, before = performance.now();
    const loop = (now = performance.now()) => { walk(Math.min(0.05, Math.max(0, now - before) / 1000)); before = now; run = requestAnimationFrame(loop); };
    loop();
    const score = scores[id as keyof typeof scores];
    const stop = roll(() => main, score, () => {
      for (const [at, cue] of score) if (!at) cue();
      ready = true;
      if ((guide || keys) && view !== 'guide') wake('vela');
    }, { theme: id === 'couch' ? 'notte' : id === 'page' || id === 'reddit' ? 'maestrale' : 'nero', pack: 'creamy' });
    return () => (stop(), cancelAnimationFrame(run));
  });
</script>

<div class={['reel', { page: id === 'page', tall, light: words?.light, held: pad }]} aria-hidden="true">
  <div class={['view', { shown: view !== 'none' }]}>
    <div class="world" bind:this={world}>
      <iframe class={{ off: view !== 'vela' }} bind:this={main} title="Vela"></iframe>
      {#if id === 'steps'}<iframe class={{ off: view !== 'guide' }} bind:this={guide} title="Guide" src="/?demo&real&first&many=30&lang={lang}&theme=nero&pack=creamy"></iframe>{/if}
      {#if id === 'hands' || id === 'reddit'}<iframe class={{ off: view !== 'keys' }} bind:this={keys} title="Keyboard" src="/?demo&real&view=keyboard&lang={lang}&theme={id === 'reddit' ? 'maestrale' : 'nero'}&pack=creamy"></iframe>{/if}
    </div>
  </div>

  {#if ready && id === 'quiz'}
    <!-- Drawn from the start, so every cover is ready when its turn comes. -->
    <div class={['pile', pile]}>{#each vela.games.slice(0, 28) as g}<img src={g.cover} alt="" />{/each}</div>
    <div class={['ask', { off: round < 0 }]}>
      {#each quiz as g, i}<img class={{ off: i !== round }} src={g?.cover} alt="" />{/each}
      <ul>{#each HOMES as [key, name]}<li class={{ told, right: told && asked?.source === key }}>{name}</li>{/each}</ul>
    </div>
  {/if}
  {#if ready}
    {#each vela.recent.slice(0, 8) as g}<div class={['hero', { off: hero?.title !== g.title }]}><img src={g.hero} alt="" /></div>{/each}
  {/if}

  {#if id === 'hands' || id === 'steps' || id === 'free'}<div class={['pad', { off: !pad, alone: view === 'none' }]}><Pad3D {lit} pitch={-0.42} /></div>{/if}

  {#if step}
    <div class="step">
      <b>{step}</b>
      <p>{said(['', 'download it.', 'open it.', 'grab your\ncontroller.'][step])}</p>
      {#if step === 1}<small><i class={{ go: size > 0 }}></i>{said('3 MB. about the size of a photo.')}</small>{/if}
    </div>
  {/if}

  {#if words}
    <h1 class={words.how} style:font-size={words.how === 'fit' ? fit(words.text) : null}>
      {#if words.small}<small>{words.small}</small>{/if}{words.text}
    </h1>
  {/if}

  {#if last}
    <div class="last">
      <svg viewBox="84 84 344 356"><path d="M214 92C330 150 400 226 424 322C352 306 282 306 214 322Z" /><path d="M186 168C150 214 118 266 98 322C128 314 158 312 186 316Z" /><path d="M92 362C196 340 316 340 420 362C388 412 332 432 256 432C180 432 124 412 92 362Z" /></svg>
      <b>Vela</b>
      <p>{last}</p>
    </div>
  {/if}
</div>

<style>
  .reel { position: fixed; inset: 0; overflow: hidden; background: #000; color: #fff; font-family: 'Figtree Variable'; letter-spacing: -0.045em; }
  .reel, .reel :global(*) { cursor: none !important; pointer-events: none; }
  .light { background: #fff; color: #000; }
  .off { visibility: hidden !important; }

  /* The interface has no frame: it comes out of the black it lies on. */
  .view { position: absolute; inset: 0; overflow: hidden; opacity: 0; }
  .view.shown { opacity: 1; }
  .tall .view { top: 30%; height: 62%; mask-image: linear-gradient(transparent, #000 9%, #000 88%, transparent); }
  .held .view { top: 26%; height: 37%; }
  /* Films lying down keep a strip under the picture for the words. */
  .reel:not(.tall, .page) .view { bottom: 11%; }
  .world { position: absolute; left: 0; top: 0; width: 1920px; height: 1080px; transform-origin: 0 0; }
  iframe.off { visibility: visible !important; opacity: 0; }
  iframe { position: absolute; left: 0; top: 0; width: 1920px; height: 1080px; border: 0; }

  h1 { position: absolute; z-index: 5; margin: 0; white-space: pre-line; text-transform: none; letter-spacing: -0.045em; font-weight: 800; line-height: 0.98; }
  .fit { left: 7vw; right: 0; top: 50%; translate: 0 -50%; }
  .top { left: 7vw; right: 7vw; top: 12%; font-size: 10.4vw; }
  .mid { left: 7vw; right: 7vw; top: 50%; translate: 0 -50%; font-size: 7vw; font-weight: 650; }
  h1 small { display: block; position: absolute; bottom: calc(100% + 3vw); font-size: 5.6vw; font-weight: 650; letter-spacing: -0.03em; opacity: 0.55; }
  .reel:not(.tall) .mid { font-size: 3.2vw; line-height: 1.28; text-align: center; }
  .sub { left: 0; right: 0; bottom: 3.2%; text-align: center; font-size: 2.5vw; font-weight: 650; letter-spacing: -0.025em; }
  .reel:not(.tall) .fit { left: 0; text-align: center; }

  .hero { position: absolute; inset: 0; background: #000; }
  .hero img { width: 100%; height: 100%; object-fit: cover; object-position: 60% 50%; animation: push 4s linear both; }
  .hero.off img { animation: none; }
  .hero::after { content: ""; position: absolute; inset: 0; background: rgb(0 0 0 / 0.3); }
  @keyframes push { to { transform: scale(1.08); } }

  .pad { position: absolute; left: 3%; width: 94%; top: 60%; }
  .pad.alone { left: -4%; width: 108%; top: 34%; }

  .ask img { position: absolute; left: 7vw; top: 27%; width: 50vw; aspect-ratio: 2 / 3; object-fit: cover; border-radius: 2vw; }
  .ask ul { position: absolute; left: 62vw; top: 27%; height: 75vw; margin: 0; padding: 0; list-style: none; display: flex; flex-direction: column; justify-content: space-between; font-size: 6.2vw; font-weight: 750; line-height: 1; }
  .ask .told { opacity: 0.22; }
  .ask .right { opacity: 1; }
  .pile { position: absolute; left: -9vw; right: -9vw; top: 50%; translate: 0 -50%; display: grid; grid-template-columns: repeat(4, 1fr); gap: 2.4vw; opacity: 0.002; }
  .pile img { width: 100%; aspect-ratio: 2 / 3; object-fit: cover; border-radius: 1.4vw; display: block; }
  .pile.on, .pile.dim { opacity: 1; animation: rise 9s linear both; }
  .pile.half { opacity: 0.4; animation: rise 9s linear both; }
  .pile.dim { opacity: 0.16; }
  @keyframes rise { from { transform: translateY(9vw); } to { transform: translateY(-22vw); } }

  .step { position: absolute; left: 7vw; right: 7vw; top: 15%; }
  .step b { display: block; font-size: 88vw; line-height: 0.8; font-weight: 800; margin-left: -4vw; letter-spacing: -0.06em; }
  .step p { margin: 9vw 0 0; font-size: 14.5vw; font-weight: 800; line-height: 0.98; white-space: pre-line; }
  .step small { display: block; margin-top: 6vw; font-size: 5.2vw; font-weight: 600; letter-spacing: -0.03em; }
  .step small i { display: block; height: 1.2vw; margin-bottom: 4vw; background: #fff; transform: scaleX(0); transform-origin: 0 0; transition: transform 1.5s cubic-bezier(0.3, 0, 0.2, 1); }
  .step small .go { transform: none; }

  .last { --s: 1vw; position: absolute; left: 7vw; right: 7vw; top: 50%; translate: 0 -54%; }
  .last svg { width: calc(var(--s) * 22); fill: #fff; display: block; }
  .last b { display: block; font: 750 calc(var(--s) * 40) / 1 'Bricolage Grotesque Variable'; letter-spacing: -0.05em; margin-left: -0.03em; }
  .last p { margin: calc(var(--s) * 4) 0 0; font-size: calc(var(--s) * 6.2); font-weight: 650; line-height: 1.15; letter-spacing: -0.03em; white-space: pre-line; }
  .reel:not(.tall) .last { --s: 0.42vw; text-align: center; }
  .reel:not(.tall) .last svg { margin: 0 auto; }
</style>
