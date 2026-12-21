<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { fade } from 'svelte/transition';
  import { on, quiet } from '../lib/api';
  import { ensureFocus, onPad } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { panel, t, vela } from '../lib/state.svelte';
  import type { Button, PadRaw } from '../lib/types';
  import Glyph from './Glyph.svelte';

  // The whole pad arrives here ~60 times a second, while this screen is open.
  // Only that is believed: the menus also turn the left stick into arrows.
  let raw = $state.raw<PadRaw>({ buttons: 0, left: [0, 0], right: [0, 0], l2: 0, r2: 0 });
  const BITS: [Button, number][] = [
    ['up', 1], ['down', 2], ['left', 4], ['right', 8], ['menu', 16], ['view', 32], ['l3', 64], ['r3', 128],
    ['l1', 256], ['r1', 512], ['a', 4096], ['b', 8192], ['x', 16384], ['y', 32768], ['l2', 65536], ['r2', 131072],
  ];
  const ALL = BITS.reduce((sum, [, bit]) => sum | bit, 0);
  const bit = Object.fromEntries(BITS) as Record<Button, number>;
  let tried = $state(0);
  const count = $derived(BITS.filter(([, b]) => tried & b).length);
  const look = (b: Button) => ({ key: true, lit: !!(raw.buttons & bit[b]), tried: !!(tried & bit[b]) });

  // How far each stick has reached, all round, and where it rests once let go.
  const SIDES = 48;
  class Stick {
    reach = $state.raw<number[]>(Array(SIDES).fill(0));
    rest = $state<number | null>(null);
    turned = $state(false);
    #from: [number, number] = [0, 0];
    #since = 0;
    feel([x, y]: [number, number], now: number) {
      const far = Math.min(1, Math.hypot(x, y));
      if (far > 0.35) {
        const at = Math.round((Math.atan2(y, x) / (2 * Math.PI)) * SIDES + SIDES) % SIDES;
        if (far > this.reach[at] + 0.01) this.reach = this.reach.map((v, i) => (i === at ? far : v));
        if (far > 0.9) this.turned = true;
        this.rest = null;
      }
      // Still for a moment and near the middle: that is where it rests.
      if (Math.hypot(x - this.#from[0], y - this.#from[1]) > 0.02) (this.#from = [x, y]), (this.#since = now);
      else if (far <= 0.35 && this.turned && now - this.#since > 450) this.rest = far;
    }
    get shape() {
      return this.reach.map((v, i) => { const a = (i / SIDES) * 2 * Math.PI; return `${(50 + Math.cos(a) * v * 44).toFixed(1)},${(50 - Math.sin(a) * v * 44).toFixed(1)}`; }).join(' ');
    }
    get word() {
      if (this.rest === null) return t('stickIdle');
      return this.rest < 0.1 ? t('stickGood') : this.rest < 0.18 ? t('stickLoose') : t('stickDrift', { n: Math.round(this.rest * 100) });
    }
  }
  const left = new Stick();
  const right = new Stick();

  // B is a button to try like the others: only holding it leaves.
  let leaving = $state(0);
  let since = 0;
  let open = true;
  function close() {
    if (!open) return;
    open = false;
    sounds.back();
    vela.testing = false;
    void tick().then(ensureFocus);
  }

  onMount(() => {
    // The stream stops by itself when this closes, and whenever Vela is not
    // the one in front anymore.
    void quiet('pad_stream', { on: true });
    let heard = 0;
    let shook = 0;
    // What was already down when the screen opened does not count as a try.
    let old = ALL;
    const offState = on<PadRaw>('pad-state', (state) => {
      if (!open) return;
      const now = performance.now();
      heard = now;
      const fresh = state.buttons & ~old & ALL;
      old = state.buttons;
      raw = state;
      if (fresh) {
        if (tried !== ALL && (tried | fresh) === ALL) sounds.launch();
        tried |= fresh;
        void quiet('rumble', { strength: 0.35, ms: 60 });
      }
      left.feel(state.left, now);
      right.feel(state.right, now);
      const pull = Math.max(state.l2, state.r2);
      if (pull > 0.08 && now - shook > 45) {
        shook = now;
        void quiet('rumble', { strength: pull * 0.7, ms: 90 });
      }
      if (!(state.buttons & bit.b)) (since = 0), (leaving = 0);
      else {
        since ||= fresh & bit.b ? now : 0;
        leaving = since ? Math.min(1, (now - since) / 1000) : 0;
        if (leaving === 1) close();
      }
    });
    // Everything stays here. Without a pad, Esc on the keyboard leaves at once.
    const off = onPad((button) => {
      if (!open) return false;
      if (button === 'b' && performance.now() - heard > 400) close();
      return true;
    });
    return () => {
      offState();
      off();
      void quiet('pad_stream', { on: false });
    };
  });

  // PlayStation pads have both sticks low; every other one keeps the left stick high.
  const ps = $derived(vela.glyphs === 'playstation');
  const spots = $derived({ ls: ps ? [252, 238] : [186, 172], pad: ps ? [186, 172] : [252, 238], rs: [388, 238], face: [454, 172] });
  const FACES: [Button, number, number][] = [['y', 0, -31], ['x', -31, 0], ['b', 31, 0], ['a', 0, 31]];
  const LETTERS = $derived<Record<string, string>>(ps ? { a: '✕', b: '○', x: '□', y: '△' } : vela.glyphs === 'nintendo' ? { a: 'B', b: 'A', x: 'Y', y: 'X' } : { a: 'A', b: 'B', x: 'X', y: 'Y' });
  const ARROWS: [Button, string][] = [
    ['up', 'M-10 -12V-29a5 5 0 0 1 5-5H5a5 5 0 0 1 5 5V-12L0-3Z'], ['down', 'M-10 12V29a5 5 0 0 0 5 5H5a5 5 0 0 0 5-5V12L0 3Z'],
    ['left', 'M-12-10H-29a5 5 0 0 0-5 5V5a5 5 0 0 0 5 5H-12L-3 0Z'], ['right', 'M12-10H29a5 5 0 0 1 5 5V5a5 5 0 0 1-5 5H12L3 0Z'],
  ];
  const TRIGGERS = $derived<[Button, string, number, number, string][]>([
    ['l2', 'M140 112C136 74 146 40 172 27C190 18 220 19 233 29C247 40 249 76 248 112Z', 194, raw.l2, vela.glyphs === 'nintendo' ? 'ZL' : ps ? 'L2' : 'LT'],
    ['r2', 'M500 112C504 74 494 40 468 27C450 18 420 19 407 29C393 40 391 76 392 112Z', 446, raw.r2, vela.glyphs === 'nintendo' ? 'ZR' : ps ? 'R2' : 'RT'],
  ]);
</script>

{#snippet stick(name: string, s: Stick, [x, y]: [number, number])}
  <div class="stick">
    <svg viewBox="0 0 100 100">
      <circle class="ring" cx="50" cy="50" r="44" /><path class="ring" d="M50 6v88M6 50h88" />
      <polygon class="reach" points={s.shape} />
      <circle class="dot" cx={50 + x * 44} cy={50 - y * 44} r="4.500" />
    </svg>
    <b>{name}</b>
    <p class={{ dim: s.rest === null || s.rest < 0.18, bad: s.rest !== null && s.rest >= 0.18 }}>{s.word}</p>
  </div>
{/snippet}

<div class="test" data-scope transition:fade={{ duration: panel() }}>
  <header><h1>{t('testPad')}</h1><p class="dim">{t(vela.pad.connected ? 'testPadText' : 'padMissing')}</p></header>
  <div class={['bench', { off: !vela.pad.connected }]}>
    {@render stick(t('leftStick'), left, raw.left)}
    <svg class="pad" viewBox="66 8 508 374" aria-hidden="true">
      {#each TRIGGERS as [id, d, x, pull, label]}
        <!-- It sinks behind the bumper as it is pulled, like the real one, and takes on colour. -->
        <g style:transform="translateY({pull * 20}px)">
          <path class={['key', { tried: tried & bit[id] }]} {d} /><path class="pull" style:opacity={pull} {d} />
          <text class={{ over: pull > 0.45 }} {x} y="50">{pull > 0.02 ? `${Math.round(pull * 100)}%` : label}</text>
        </g>
      {/each}
      <path {...{ class: look('l1') }} d="M112 132C120 100 148 80 190 80H246C260 80 266 90 267 104V126H112Z" /><path {...{ class: look('r1') }} d="M528 132C520 100 492 80 450 80H394C380 80 374 90 373 104V126H528Z" />
      <path class="body" d="M194 98C154 98 122 116 106 160C86 216 64 292 70 336C74 370 104 382 130 364C158 344 172 314 204 300C230 290 262 290 320 290C378 290 410 290 436 300C468 314 482 344 510 364C536 382 566 370 570 336C576 292 554 216 534 160C518 116 486 98 446 98C426 98 416 106 398 106H242C224 106 214 98 194 98Z" />
      {#each [['l3', spots.ls, raw.left], ['r3', spots.rs, raw.right]] as [id, [x, y], [dx, dy]] (id)}
        <circle class="well" cx={x} cy={y} r="37" />
        <g style:transform="translate({(x as number) + (dx as number) * 13}px, {(y as number) - (dy as number) * 13}px)"><circle class={look(id as Button)} r="25" /><circle class="grip" r="17" /></g>
      {/each}
      <g transform="translate({spots.pad.join(' ')})"><circle class="well" r="39" />{#each ARROWS as [id, d]}<path class={look(id)} {d} />{/each}</g>
      {#each FACES as [id, x, y]}
        <g transform="translate({spots.face[0] + x} {spots.face[1] + y})"><circle class={look(id)} r="16" /><text class={{ over: raw.buttons & bit[id] }} y="1">{LETTERS[id]}</text></g>
      {/each}
      <circle class={look('view')} cx="284" cy="160" r="10" /><circle class={look('menu')} cx="356" cy="160" r="10" />
      <circle class="well" cx="320" cy="134" r="15" /><path class="sail" d="M318 124v15h-9ZM321 121l10 18h-10ZM309 142h22l-4 4h-14Z" />
    </svg>
    {@render stick(t('rightStick'), right, raw.right)}
  </div>
  <div class="count"><i style:--v={count / BITS.length}></i><b>{count === BITS.length ? t('testAll') : t('testDone', { n: count, all: BITS.length })}</b></div>
  <button class="leave" tabindex="-1" style:--v={leaving} onclick={close}><Glyph button="b" size={2} />{t('testLeave')}</button>
</div>

<style>
  .test { position: fixed; inset: 0; z-index: 48; display: grid; grid-template-rows: auto 1fr auto auto; justify-items: center; gap: 1.6rem; padding: 3.6rem 5.5rem 2.6rem; background: radial-gradient(60% 60% at 50% 46%, color-mix(in srgb, var(--accent) 16%, var(--bg)), var(--bg)); }
  header { text-align: center; }
  header p { font-size: 1.35rem; margin-top: 0.5rem; }
  .bench { width: 100%; min-height: 0; display: grid; grid-template-columns: 1fr minmax(0, 54rem) 1fr; align-items: center; gap: 2.4rem; transition: opacity var(--slow); }
  .off { opacity: 0.3; }
  .pad { width: 100%; max-height: 100%; overflow: visible; filter: drop-shadow(0 2rem 2.6rem rgb(0 0 0 / 0.35)); }
  .body { fill: color-mix(in srgb, var(--ink) 15%, var(--bg)); stroke: color-mix(in srgb, var(--ink) 26%, var(--bg)); stroke-width: 2; }
  .well { fill: color-mix(in srgb, var(--ink) 6%, var(--bg)); }
  .key { fill: color-mix(in srgb, var(--ink) 30%, var(--bg)); stroke: var(--bg); stroke-width: 3; transition: fill 0.25s; }
  /* Tried once, it keeps a trace of the colour; held, it is all colour. */
  .tried { fill: color-mix(in srgb, var(--accent) 42%, color-mix(in srgb, var(--ink) 30%, var(--bg))); }
  .lit { fill: var(--accent); transition: none; }
  .grip { fill: none; stroke: rgb(0 0 0 / 0.22); stroke-width: 2.5; }
  .pull { fill: var(--accent); }
  .sail { fill: var(--dim); }
  text { fill: var(--ink); font: 700 15px 'Figtree Variable', sans-serif; text-anchor: middle; dominant-baseline: central; }
  .over { fill: var(--on-accent); }
  .stick { display: flex; flex-direction: column; align-items: center; text-align: center; gap: 0.5rem; }
  .stick svg { width: min(100%, 17rem); margin-bottom: 0.6rem; }
  .stick b { font-size: 1.3rem; }
  .stick p { font-size: 1.1rem; max-width: 17rem; min-height: 3.2rem; }
  .bad { color: var(--accent); font-weight: 650; }
  .ring { fill: var(--panel); stroke: var(--line); stroke-width: 0.7; }
  .reach { fill: color-mix(in srgb, var(--accent) 30%, transparent); stroke: var(--accent); stroke-width: 0.6; stroke-linejoin: round; }
  .dot { fill: var(--ink); }
  .count { display: grid; justify-items: center; gap: 0.9rem; font-size: 1.25rem; }
  .count i { width: 30rem; height: 0.5rem; border-radius: 1rem; background: var(--line); overflow: hidden; }
  .count i::after { content: ''; display: block; height: 100%; border-radius: 1rem; background: var(--accent); transform-origin: left; transform: scaleX(var(--v)); transition: transform var(--slow) var(--ease); }
  .leave { position: relative; display: flex; align-items: center; gap: 0.8rem; padding: 0.7rem 1.6rem; border-radius: 10rem; background: linear-gradient(90deg, var(--accent) calc(var(--v) * 100%), var(--panel) 0); font-weight: 600; font-size: 1.15rem; }
</style>
