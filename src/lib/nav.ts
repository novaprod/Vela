// Moving around with a controller, a keyboard or a mouse.
//
// Anything with `data-nav` can be reached. The focused item is the browser's
// own focused element, so there is one single truth and nothing to keep in sync.
//   data-scope      only the last one on the page can be reached (menus, dialogs)
//   data-row        left and right stay inside; coming back finds the same item
//   data-scroll     moves to keep the focused item in view ("x" or "y")
//   data-first      gets focus when a scope opens
import { sounds } from './sound';
import type { Button } from './types';

type Handler = (button: Button, repeat: boolean) => boolean | void;

const handlers: Handler[] = [];
let smooth = true;
export const setSmooth = (on: boolean) => (smooth = on);

// Which hand is on the controls: the pad, the keys or the mouse.
export type Hand = 'pad' | 'key' | 'mouse';
const hands: ((hand: Hand) => void)[] = [];

/** The state listens here, so the button glyphs can follow the last device used. */
export function onInput(hand: (h: Hand) => void): () => void {
  hands.push(hand);
  return () => {
    const at = hands.lastIndexOf(hand);
    if (at >= 0) hands.splice(at, 1);
  };
}

/** Keys hide the cursor like the pad does; only the mouse brings it back. */
export function used(hand: Hand): void {
  document.documentElement.dataset.input = hand;
  for (const h of hands) h(hand);
}

/** Screens listen here. The last one added goes first; return true to stop. */
export function onPad(handler: Handler): () => void {
  handlers.push(handler);
  return () => {
    const at = handlers.lastIndexOf(handler);
    if (at >= 0) handlers.splice(at, 1);
  };
}

// Only buttons that can be held down tell when they are let go: today that is X.
const ups: ((button: Button) => void)[] = [];
export function onRelease(handler: (button: Button) => void): () => void {
  ups.push(handler);
  return () => {
    const at = ups.lastIndexOf(handler);
    if (at >= 0) ups.splice(at, 1);
  };
}
export function release(button: Button): void {
  for (const up of [...ups]) up(button);
}

/** For menus and dialogs: while `root` is open nothing behind it hears the pad. */
export function trap(root: HTMLElement, handler: Handler): () => void {
  return onPad((button, repeat) => {
    if (!root.isConnected || root.closest('[inert]')) return false;
    return handler(button, repeat) || !['up', 'down', 'left', 'right', 'a'].includes(button);
  });
}

export function scope(): HTMLElement {
  const all = [...document.querySelectorAll<HTMLElement>('[data-scope]')].filter((s) => !s.closest('[inert]'));
  return all.at(-1) ?? document.body;
}

const usable = (el: HTMLElement) => !el.closest('[inert]') && el.offsetParent !== null && !(el as HTMLButtonElement).disabled;

function items(root: HTMLElement): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>('[data-nav]')].filter(usable);
}

export function current(): HTMLElement | null {
  const el = document.activeElement as HTMLElement | null;
  return el?.matches?.('[data-nav]') && scope().contains(el) && usable(el) ? el : null;
}

export function focus(el: HTMLElement | null | undefined, instant = false): void {
  if (!el) return;
  land(el);
  reveal(el, instant);
}
const lastIn = new WeakMap<HTMLElement, HTMLElement>();
// Column kept while crossing a short key row, so going back lands where it left.
const keyColumn = new WeakMap<HTMLElement, number>();

/** Index of the centre nearest to `at`; ties keep the left one. */
export function nearestCentre(centres: number[], at: number): number {
  let best = 0;
  for (let i = 1; i < centres.length; i++) {
    if (Math.abs(centres[i] - at) < Math.abs(centres[best] - at)) best = i;
  }
  return best;
}

// A click with the mouse counts as "I was here" too.
document.addEventListener('pointerdown', (e) => {
  used('mouse');
  const el = (e.target as HTMLElement).closest?.<HTMLElement>('[data-nav]');
  const root = el?.closest<HTMLElement>('[data-scope]');
  if (el && root) lastIn.set(root, el);
}, true);

function land(el: HTMLElement): void {
  el.focus({ preventScroll: true });
  const row = el.closest<HTMLElement>('[data-row]');
  if (row) lastIn.set(row, el);
  lastIn.set(scope(), el);
  // Unlike `focus`, this also fires while another window is in front.
  el.dispatchEvent(new CustomEvent('pick'));
}

/** Puts focus somewhere sensible when the screen changes. */
export function focusFirst(root = scope()): void {
  const all = items(root);
  focus(all.find((el) => el.hasAttribute('data-first')) ?? all[0], true);
}

/** Brings focus back to where it was before a menu or a dialog opened. */
export function ensureFocus(): void {
  if (current()) return;
  const root = scope();
  const old = lastIn.get(root);
  if (old && root.contains(old) && usable(old)) focus(old);
  else focusFirst(root);
}

export function reveal(el: HTMLElement, instant: boolean): void {
  const behavior = instant || !smooth ? 'instant' : 'smooth';
  for (let box = el.parentElement; box; box = box.parentElement) {
    const axis = box.dataset.scroll;
    if (!axis) continue;
    const b = box.getBoundingClientRect();
    const r = (axis === 'y' ? (el.closest<HTMLElement>('[data-block]') ?? el) : el).getBoundingClientRect();
    // Inside a preview drawn smaller, a step on screen is a longer one within.
    const k = b.width ? box.offsetWidth / b.width : 1;
    if (axis === 'x') {
      const edge = b.width * 0.16;
      if (r.left < b.left + edge || r.right > b.right - edge) box.scrollTo({ left: box.scrollLeft + ((r.left + r.width / 2) - (b.left + b.width / 2)) * k, behavior });
    } else {
      const edge = b.height * 0.14;
      if (r.height > b.height * 0.8) box.scrollTo({ top: box.scrollTop + (r.top - b.top) * k, behavior });
      else if (r.top < b.top + edge || r.bottom > b.bottom - edge) box.scrollTo({ top: box.scrollTop + ((r.top + r.height / 2) - (b.top + b.height / 2)) * k, behavior });
    }
  }
}

function nearestIn(
  root: HTMLElement,
  from: HTMLElement,
  dir: 'up' | 'down' | 'left' | 'right',
  skip: (el: HTMLElement) => boolean = () => false,
): HTMLElement | undefined {
  const row = from.closest<HTMLElement>('[data-row]');
  const sideways = dir === 'left' || dir === 'right';
  const sign = dir === 'right' || dir === 'down' ? 1 : -1;
  const a = from.getBoundingClientRect();
  const center = (r: DOMRect) => [r.left + r.width / 2, r.top + r.height / 2] as const;
  const [ax, ay] = center(a);
  let best: HTMLElement | undefined;
  let bestScore = Infinity;
  for (const el of items(root)) {
    if (el === from || (row && row.contains(el)) || skip(el)) continue;
    const r = el.getBoundingClientRect();
    const [x, y] = center(r);
    const ahead = sideways ? (x - ax) * sign : (y - ay) * sign;
    // It has to be really ahead, not just slightly misaligned on the same line.
    const clear = sideways ? (sign > 0 ? r.left - a.right : a.left - r.right) : sign > 0 ? r.top - a.bottom : a.top - r.bottom;
    if (ahead <= 1 || clear < -Math.min(a.height, r.height) * 0.45) continue;
    const overlap = sideways ? Math.min(a.bottom, r.bottom) - Math.max(a.top, r.top) : Math.min(a.right, r.right) - Math.max(a.left, r.left);
    const aside = overlap > 0 ? 0 : -overlap;
    const score = Math.max(clear, 0) + aside * 2.5 + (sideways ? Math.abs(y - ay) : Math.abs(x - ax)) * 0.2;
    if (sideways && overlap <= 0) continue;
    if (score < bestScore) [best, bestScore] = [el, score];
  }
  return best;
}

// Keys go to the next row only, then out to the page above or below.
function keyMove(root: HTMLElement, board: HTMLElement, from: HTMLElement, dir: 'up' | 'down'): boolean {
  const rows = [...board.querySelectorAll<HTMLElement>('[data-row]')].map(items).filter((r) => r.length);
  const y = rows.findIndex((r) => r.includes(from));
  const next = y >= 0 ? rows[y + (dir === 'down' ? 1 : -1)] : undefined;
  if (next) {
    const a = from.getBoundingClientRect();
    let at = a.left + a.width / 2;
    const back = keyColumn.get(board);
    const last = rows.length - 1;
    if (dir === 'up' && y === last) {
      if (back !== undefined) at = back;
      keyColumn.delete(board);
    } else if (dir === 'down' && y + 1 === last) {
      keyColumn.set(board, at);
    }
    const centres = next.map((el) => {
      const r = el.getBoundingClientRect();
      return r.left + r.width / 2;
    });
    focus(next[nearestCentre(centres, at)]);
    return true;
  }
  const best = nearestIn(root, from, dir, (el) => !!el.closest('[data-keys]'));
  if (!best) return false;
  keyColumn.delete(board);
  focus(best);
  return true;
}

export function move(dir: 'up' | 'down' | 'left' | 'right'): boolean {
  const root = scope();
  const from = current();
  if (!from) {
    focusFirst(root);
    return true;
  }
  const row = from.closest<HTMLElement>('[data-row]');
  const sideways = dir === 'left' || dir === 'right';
  const sign = dir === 'right' || dir === 'down' ? 1 : -1;
  if (row && sideways) {
    const list = items(row);
    const next = list[list.indexOf(from) + sign];
    if (next) focus(next);
    return !!next;
  }
  const board = from.closest<HTMLElement>('[data-keys]');
  if (board && !sideways) return keyMove(root, board, from, dir);
  const best = nearestIn(root, from, dir);
  if (!best) return false;
  const target = best.closest<HTMLElement>('[data-row]');
  const remembered = target && target !== row && !sideways ? lastIn.get(target) : undefined;
  focus(remembered && target!.contains(remembered) && usable(remembered) ? remembered : best);
  return true;
}

export function press(button: Button, repeat = false, from: Hand = 'pad'): void {
  used(from);
  for (let i = handlers.length - 1; i >= 0; i--) if (handlers[i](button, repeat)) return;
  if (button === 'up' || button === 'down' || button === 'left' || button === 'right') {
    const el = current();
    // Sliders and similar controls use left and right for themselves.
    if (el && !el.dispatchEvent(new CustomEvent('steer', { detail: { dir: button, repeat }, cancelable: true }))) return;
    if (move(button)) sounds.move();
    else if (!repeat) sounds.edge();
  } else if (button === 'a' && !repeat) {
    const el = current();
    if (el) el.click();
    else focusFirst();
  }
}

const KEYS: Record<string, Button> = {
  ArrowUp: 'up', ArrowDown: 'down', ArrowLeft: 'left', ArrowRight: 'right',
  Enter: 'a', ' ': 'a', Escape: 'b', Backspace: 'b',
  x: 'x', y: 'y', q: 'l1', e: 'r1', PageUp: 'l2', PageDown: 'r2', m: 'menu',
};

export function listenToKeys(guide: () => void): void {
  addEventListener('keydown', (event) => {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    if (event.key === 'F1') {
      event.preventDefault();
      used('key');
      guide();
      return;
    }
    if ((event.target as HTMLElement).matches?.('input[type=text]')) return;
    const button = KEYS[event.key.length === 1 ? event.key.toLowerCase() : event.key];
    if (!button) return;
    event.preventDefault();
    const arrow = button === 'up' || button === 'down' || button === 'left' || button === 'right';
    if (arrow || !event.repeat) press(button, event.repeat, 'key');
  });
  addEventListener('keyup', (event) => event.key.toLowerCase() === 'x' && release('x'));
  addEventListener('blur', () => release('x'));
  // The mouse points by hovering: the same highlight follows it.
  let seen = { x: -1, y: -1 };
  addEventListener('mousemove', (event) => {
    const moved = seen.x >= 0 && Math.abs(event.screenX - seen.x) + Math.abs(event.screenY - seen.y) > 2;
    seen = { x: event.screenX, y: event.screenY };
    // Vela parks the cursor here after a pad button; it is not a mouse handover.
    if (event.clientX >= innerWidth - 2) return;
    if (!moved) return;
    used('mouse');
    const el = (event.target as HTMLElement).closest?.<HTMLElement>('[data-nav]');
    if (el && el !== document.activeElement && scope().contains(el) && usable(el)) {
      land(el);
    }
  });
  addEventListener('wheel', (event) => {
    const box = (event.target as HTMLElement).closest?.<HTMLElement>('[data-scroll="x"]');
    if (box && !event.shiftKey && !document.elementsFromPoint(event.clientX, event.clientY).some((e) => (e as HTMLElement).dataset?.scroll === 'y')) box.scrollBy({ left: event.deltaY });
  }, { passive: true });
}
