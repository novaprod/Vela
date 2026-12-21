import { t, vela } from './state.svelte';
import type { Game } from './types';

/** 95 -> "1 h 35 min". Long times drop the minutes: nobody reads "37 h 39 min". */
export function time(minutes: number): string {
  const m = Math.round(minutes);
  if (!minutes) return `0\u00a0${t('minutesShort')}`;
  if (m < 1) return t('lessThanMinute');
  if (m < 60) return `${m}\u00a0${t('minutesShort')}`;
  const h = Math.floor(m / 60);
  return h >= 10 || m % 60 === 0 ? `${h}\u00a0${t('hoursShort')}` : `${h}\u00a0${t('hoursShort')} ${m % 60}\u00a0${t('minutesShort')}`;
}

export function midnight(offset = 0): number {
  const d = new Date();
  d.setHours(0, 0, 0, 0);
  d.setDate(d.getDate() + offset);
  return d.getTime() / 1000;
}

export function when(unix: number): string {
  if (!unix) return t('never');
  if (unix >= midnight()) return t('today');
  if (unix >= midnight(-1)) return t('yesterday');
  const days = Math.ceil((midnight() - unix) / 86400);
  if (days < 14) return t('daysAgo', { n: days });
  if (days < 60) return t('weeksAgo', { n: Math.round(days / 7) });
  return t('longAgo');
}

export function summary(game: Game): string {
  if (vela.run?.id === game.id && vela.run.phase === 'running') return t('running');
  if (game.app?.startsWith('web:')) return t('webApp');
  if (game.installed === false) return [t('notInstalled'), game.minutes && t('played', { time: time(game.minutes) })].filter(Boolean).join(', ');
  if (!game.last && !game.minutes) return t('neverPlayed');
  return [game.minutes && t('played', { time: time(game.minutes) }), game.last && t('lastPlayed', { when: when(game.last) })].filter(Boolean).join(', ');
}

export const capital = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

/** "#e4122b" -> "228 18 43", so an app colour can drive `--glow`. */
export const rgbOf = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)).join(' ');

export function bytes(n: number): string {
  if (!n) return t('unknown');
  return new Intl.NumberFormat(vela.lang, { maximumFractionDigits: n >= 1e10 ? 0 : 1 }).format(n >= 1e9 ? n / 1e9 : n / 1e6) + (n >= 1e9 ? ' GB' : ' MB');
}

export const SOURCES: Record<string, string> = {
  steam: 'Steam', epic: 'Epic Games', xbox: 'Xbox', gog: 'GOG', ubisoft: 'Ubisoft', ea: 'EA', battlenet: 'Battle.net', riot: 'Riot', rockstar: 'Rockstar', roblox: 'Roblox', minecraft: 'Minecraft',
};
export const sourceName = (id: string) => SOURCES[id] ?? t('custom');
