import '@fontsource-variable/bricolage-grotesque';
import '@fontsource-variable/figtree';
import '@fontsource-variable/gabarito';
import '@fontsource-variable/literata';
import '@fontsource-variable/outfit';
import '../styles/base.css';
import '../styles/themes.css';
import { mount } from 'svelte';
import Film from './Film.svelte';
import Reel from './Reel.svelte';

// Private: only the dev server serves this page, the app never holds it.
const id = new URLSearchParams(location.search).get('film') ?? 'trailer';
mount(id === 'trailer' || id === 'short' ? Film : Reel, { target: document.getElementById('app')!, props: { id } });
