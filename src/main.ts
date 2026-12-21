import '@fontsource-variable/bricolage-grotesque';
import '@fontsource-variable/figtree';
import '@fontsource-variable/gabarito';
import '@fontsource-variable/literata';
import '@fontsource-variable/outfit';
import './styles/base.css';
import './styles/themes.css';
import { mount } from 'svelte';
import App from './App.svelte';
import KeyboardWindow from './KeyboardWindow.svelte';
import { change, vela } from './lib/state.svelte';

const params = new URLSearchParams(location.search);
// Inside the film, the real interface is told what to do from outside.
if (params.has('demo')) Object.assign(window, { __stage: { vela, change } });
const target = document.getElementById('app')!;
mount(params.get('view') === 'keyboard' ? KeyboardWindow : App, { target });
