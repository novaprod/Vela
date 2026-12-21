<script lang="ts">
  import { tick } from 'svelte';
  import { quiet } from '../lib/api';
  import { current, focusFirst } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { t, vela } from '../lib/state.svelte';
  import type { Button } from '../lib/types';
  import Glyph from './Glyph.svelte';

  // A whole PC keyboard for the couch: letters, signs and function keys, with
  // Ctrl, Alt, Shift and Windows that stay down for the next key.
  type Mod = 'ctrl' | 'alt' | 'shift' | 'win';
  /** `key` a named key, `mod` one that waits for the next, `run` a shortcut; otherwise `label` is typed. */
  interface Key { label: string; wide?: number; key?: string; mod?: Mod; run?: string; pad?: Button; first?: boolean; act?: () => void }

  let page = $state<'abc' | 'signs' | 'fn'>('abc');
  // 0 up, 1 down for one key, 2 locked (only Shift).
  let mods = $state<Record<Mod, 0 | 1 | 2>>({ ctrl: 0, alt: 0, shift: 0, win: 0 });
  const it = $derived(vela.lang === 'it');
  const PAGES = ['abc', 'signs', 'fn'] as const;
  const NAMES = { abc: 'abc', signs: '#@!', fn: 'F1' };
  const next = $derived(PAGES[(PAGES.indexOf(page) + 1) % 3]);

  const chars = (text: string): Key[] => [...text].map((label) => ({ label, first: label === 'g' || label === '/' && page === 'signs' }));
  const named = (list: [string, string][]): Key[] => list.map(([label, key]) => ({ label, key }));
  const TAB: Key = { label: 'Tab', key: 'tab', wide: 1.5 };
  const ENTER = $derived<Key>({ label: '↵', key: 'enter', wide: 1.7, pad: 'menu' });
  const BACK: Key = { label: '⌫', key: 'backspace', wide: 1.7, pad: 'x' };
  const SHIFT: Key = { label: '⇧', mod: 'shift', wide: 1.9, pad: 'l1' };
  const UP: Key = { label: '↑', key: 'up' };
  const DEL = $derived<Key>({ label: it ? 'Canc' : 'Del', key: 'delete', wide: 1.2 });

  const rows = $derived<Key[][]>([
    [
      { label: 'Esc', key: 'escape' },
      { label: t('kUndo'), run: 'z', wide: 1.4 },
      { label: t('kCut'), run: 'x', wide: 1.4 },
      { label: t('kCopy'), run: 'c', wide: 1.4 },
      { label: t('kPaste'), run: 'v', wide: 1.4 },
      { label: t('kAll'), run: 'a', wide: 1.9 },
    ],
    ...(page === 'abc'
      ? [
          [...chars(it ? "1234567890'" : '1234567890-'), BACK],
          [TAB, ...chars(it ? 'qwertyuiopè' : 'qwertyuiop'), DEL],
          [...chars(it ? 'asdfghjklòà' : "asdfghjkl;'"), ENTER],
          [SHIFT, ...chars(it ? 'zxcvbnm,.-ù' : 'zxcvbnm,./'), UP],
        ]
      : page === 'signs'
        ? [
            [...chars('1234567890='), BACK],
            [TAB, ...chars('@#€&_-+*%()'), DEL],
            [...chars('"\':;/!?\\|~^'), ENTER],
            [SHIFT, ...chars('[]{}<>$£°`,'), UP],
          ]
        : [
            [...[1, 2, 3, 4, 5, 6].map((n) => ({ label: `F${n}`, key: `f${n}`, first: n === 3 })), BACK],
            [...[7, 8, 9, 10, 11, 12].map((n) => ({ label: `F${n}`, key: `f${n}` })), DEL],
            [...named(it ? [['Inizio', 'home'], ['Fine', 'end'], ['Pag ↑', 'pageup'], ['Pag ↓', 'pagedown'], ['Ins', 'insert']] : [['Home', 'home'], ['End', 'end'], ['PgUp', 'pageup'], ['PgDn', 'pagedown'], ['Ins', 'insert']]), ENTER],
            [SHIFT, TAB, ...named([[it ? 'Stamp' : 'PrtSc', 'print'], ['Menu', 'context']]), UP],
          ]),
    [
      { label: 'Ctrl', mod: 'ctrl', wide: 1.5, pad: 'l3' },
      { label: 'Win', mod: 'win', wide: 1.2 },
      { label: 'Alt', mod: 'alt', wide: 1.2 },
      { label: NAMES[next], wide: 1.6, pad: 'r1', act: turn },
      { label: ' ', wide: 4, pad: 'y' },
      { label: '←', key: 'left', pad: 'l2', wide: 1.4 },
      { label: '↓', key: 'down' },
      { label: '→', key: 'right', pad: 'r2', wide: 1.4 },
    ],
  ]);

  const big = $derived(mods.shift > 0);
  const show = (k: Key) => (k.label === ' ' ? t('space') : k.key || k.mod || k.run || k.act || !big ? k.label : k.label.toUpperCase());

  export function turn() {
    page = next;
    // The function page has fewer keys: the one with the focus may be gone.
    void tick().then(() => current() || focusFirst());
  }
  /** Shift goes down for one key, then locks, then comes up. Windows pressed twice is Windows alone. */
  export function hold(mod: Mod) {
    if (mod === 'win' && mods.win) {
      mods.win = 0;
      void quiet('type_key', { name: 'win' });
    } else mods[mod] = mod === 'shift' ? (((mods.shift + 1) % 3) as 0 | 1 | 2) : mods[mod] ? 0 : 1;
  }
  export function send(k: { label?: string; key?: string }) {
    const down = (Object.keys(mods) as Mod[]).filter((m) => mods[m]);
    const alone = down.every((m) => m === 'shift');
    if (!k.key && alone) void quiet('type_text', { text: big ? k.label!.toUpperCase() : k.label });
    else void quiet('type_key', { name: k.key ?? (k.label === ' ' ? ' ' : k.label), mods: down });
    mods = { ctrl: 0, alt: 0, win: 0, shift: mods.shift === 2 ? 2 : 0 };
  }
  export function reset() {
    mods = { ctrl: 0, alt: 0, shift: 0, win: 0 };
    page = 'abc';
  }
  function press(k: Key) {
    sounds.key();
    if (k.act) k.act();
    else if (k.mod) hold(k.mod);
    else if (k.run) void quiet('type_key', { name: k.run, mods: ['ctrl'] });
    else send(k);
  }
</script>

<div class="keys" data-keys>
  {#each rows as row, y (y)}
    <div class={{ strip: !y }} data-row>
      {#each row as k, x (x)}
        <button class={{ word: !!(k.key || k.mod || k.act), on: k.mod && mods[k.mod], lock: k.mod && mods[k.mod] === 2 }} style:flex-grow={k.wide ?? 1} data-nav data-first={k.first || undefined} aria-pressed={k.mod ? !!mods[k.mod] : undefined} onclick={() => press(k)}>
          {#if k.pad}<span class="pad"><Glyph button={k.pad} size={1.25} /></span>{/if}<span>{show(k)}</span>
        </button>
      {/each}
    </div>
  {/each}
</div>

<style>
  .keys { display: grid; gap: 0.5rem; }
  .keys > div { display: flex; gap: 0.5rem; }
  button { position: relative; flex: 1 1 0; min-width: 0; display: flex; align-items: center; justify-content: center; gap: 0.6rem; height: 3.5rem; padding: 0 0.4rem; border-radius: 0.75rem; background: color-mix(in srgb, var(--ink) 13%, var(--bg)); box-shadow: inset 0 -0.18rem 0 rgb(0 0 0 / 0.22); font-size: 1.6rem; font-weight: 600; white-space: nowrap; transition: background var(--quick), transform var(--quick); }
  .word { background: color-mix(in srgb, var(--ink) 7%, var(--bg)); font-size: 1.2rem; }
  .strip button { height: 2.7rem; background: none; box-shadow: inset 0 0 0 0.1rem var(--line); font-size: 1.1rem; color: var(--dim); }
  .pad { display: flex; opacity: 0.75; }
  button:focus, .strip button:focus { background: var(--ink); color: var(--bg); }
  button:active { transform: translateY(0.12rem) scale(0.97); }
  .on, .on:focus { background: var(--accent); color: var(--on-accent); }
  .lock::after { content: ''; position: absolute; left: 30%; right: 30%; bottom: 0.4rem; height: 0.2rem; border-radius: 1rem; background: currentColor; }
</style>
