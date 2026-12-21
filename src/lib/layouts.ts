import type { Component } from 'svelte';
import Carousel from '../layouts/Carousel.svelte';
import Dock from '../layouts/Dock.svelte';
import Front from '../layouts/Front.svelte';
import Grand from '../layouts/Grand.svelte';
import Grid from '../layouts/Grid.svelte';
import Index from '../layouts/Index.svelte';
import Mosaic from '../layouts/Mosaic.svelte';
import Shelves from '../layouts/Shelves.svelte';
import Showcase from '../layouts/Showcase.svelte';
import type { Game } from './types';

// Every Home layout in one place, so Home and the pickers can never disagree.
// eslint-disable-next-line @typescript-eslint/no-explicit-any
export const VIEWS: Record<string, Component<any>> = { carousel: Carousel, grand: Grand, dock: Dock, front: Front, grid: Grid, showcase: Showcase, shelves: Shelves, mosaic: Mosaic, index: Index };

export const viewOf = (layout: string) => VIEWS[layout] ?? Carousel;

/** The game's picture fills the room: layouts built around it, and the theme made of it. */
export const fullArt = (layout: string, theme: string) => theme === 'arte' || ['showcase', 'grand', 'dock'].includes(layout);

/** Made-up games, for previews on a PC where none was found yet. */
export const SAMPLES: Game[] = [['Faro Nord', '232 138 74'], ['Alta Marea', '58 150 196'], ['Vento Largo', '108 176 128'], ['Rotta Nove', '200 92 110'], ['Isola Quieta', '214 178 88'], ['Luna Bassa', '134 118 206'], ['Dune Blu', '84 128 220']].map(([title, color], i) => ({
  id: `sample:${i}`, title, color, source: 'custom', cover: '', hero: '', logo: '', wide: '', icon: '', favorite: i === 2, hidden: false, minutes: 0, last: Date.now() / 1000 - i * 86400, sessions: 0,
}));
