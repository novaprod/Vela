import { midnight } from './format';
import { vela } from './state.svelte';

export interface Day {
  start: number;
  secs: number;
  /** Seconds for each game, most played first. */
  games: [string, number][];
}

/** Seven days ending today, or an earlier week with `back`. */
export function week(back = 0): Day[] {
  return Array.from({ length: 7 }, (_, i) => {
    const start = midnight(i - 6 - back * 7);
    const end = midnight(i - 5 - back * 7);
    const games = new Map<string, number>();
    for (const s of vela.sessions) if (s.start >= start && s.start < end) games.set(s.id, (games.get(s.id) ?? 0) + s.secs);
    return { start, secs: [...games.values()].reduce((a, b) => a + b, 0), games: [...games].sort((a, b) => b[1] - a[1]) };
  });
}

export const total = (days: Day[]) => days.reduce((sum, d) => sum + d.secs, 0);
