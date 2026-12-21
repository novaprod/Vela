import { call } from '../lib/api';
import { drawArt, real } from '../lib/mock';
import { applyLook, vela, type change } from '../lib/state.svelte';
import type { Boot, Button } from '../lib/types';
import { lang } from './words';

// What every film shares. The screen in the picture is the real interface with
// made-up games, in a frame of its own. A film is a list of cues, counted in
// beats of half a second: any song at 120 beats a minute falls on the cuts.
export type Cue = [number, () => void];

interface Inside extends Window {
  __vela: (event: string, value?: unknown) => void;
  __stage: { vela: typeof vela; change: typeof change };
}

/** The interface in the picture, and how to play it. */
export function actor(frame: () => HTMLIFrameElement) {
  const inside = () => frame().contentWindow as unknown as Inside;
  return {
    press: (button: Button) => inside().__vela('pad', [button, false]),
    menu: () => inside().__vela('guide'),
    look: (layout: string, way: 'page' | 'none' = 'page') => inside().__stage.change(() => (inside().__stage.vela.settings.layout = layout), way),
    dress(theme: string) {
      inside().__stage.vela.settings.theme = theme;
      inside().document.documentElement.dataset.theme = theme;
    },
    /** Back on the first game, whatever was chosen before. */
    home: () => (inside().document.querySelector<HTMLElement>('main [data-nav]:has(.cover)') ?? inside().document.querySelector<HTMLElement>('main [data-nav]'))?.focus(),
    spot: () => inside()?.__stage?.vela.spot ?? null,
  };
}

export function over(): void {
  (window as unknown as { __over: boolean }).__over = true;
}
function key(e: KeyboardEvent) {
  e.stopImmediatePropagation();
  e.preventDefault();
  if (e.key === 'Escape' || e.key === 'Backspace') over();
}

/** Gets everything drawn behind the black, then plays the cues. Returns how to stop. */
export function roll(frame: () => HTMLIFrameElement, cues: Cue[], onready: () => void, look = { theme: 'maestrale', pack: 'marimba' }): () => void {
  let id = 0;
  let gone = false;
  const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
  void (async () => {
    const boot = await call<Boot>('boot');
    Object.assign(vela, { settings: { ...boot.settings, sound: false }, locale: boot.locale, launchers: boot.launchers, pad: boot.pad });
    await drawArt();
    vela.games = boot.games;
    vela.spot = vela.recent[0];
    applyLook({ theme: look.theme });
    frame().src = `/?demo&theme=${look.theme}&layout=carousel&pack=${look.pack}&many=30&lang=${lang}${real ? '&real' : ''}`;
    const until = performance.now() + 9000;
    while (!gone && performance.now() < until && !frame().contentDocument?.querySelector('main [data-nav] .cover img')) await wait(100);
    if (gone) return;
    frame().contentWindow!.addEventListener('keydown', key, true);
    await document.fonts.ready;
    onready();
    await wait(50);
    await Promise.race([wait(4000), Promise.all([...document.images].map((img) => ((img.loading = 'eager'), img.decode().catch(() => {}))))]);
    await wait(1500);
    if (gone) return;
    // Whoever records the film says when it may start.
    await (window as unknown as { __rolling?: () => Promise<void> }).__rolling?.();
    const start = performance.now();
    const score = [...cues].sort((a, b) => a[0] - b[0]);
    const step = () => {
      const beat = (performance.now() - start) / 500;
      (window as unknown as { __beat: number }).__beat = beat;
      while (score.length && score[0][0] <= beat) score.shift()![1]();
      if (score.length) id = requestAnimationFrame(step);
    };
    step();
  })();
  addEventListener('keydown', key, true);
  return () => {
    gone = true;
    cancelAnimationFrame(id);
    removeEventListener('keydown', key, true);
  };
}
