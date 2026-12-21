<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { on, quiet } from './lib/api';
  import { ensureFocus, focus, listenToKeys, onPad, press } from './lib/nav';
  import { sounds } from './lib/sound';
  import { goTo, leave, SCREENS, set, setAll, start, t, toggleMenu, vela } from './lib/state.svelte';
  import type { Button, SoundPack } from './lib/types';
  import Backdrop from './parts/Backdrop.svelte';
  import { fullArt } from './lib/layouts';
  import Dialog from './parts/Dialog.svelte';
  import FocusRing from './parts/FocusRing.svelte';
  import LookPicker from './parts/LookPicker.svelte';
  import PadTest from './parts/PadTest.svelte';
  import PickerList from './parts/PickerList.svelte';
  import Toast from './parts/Toast.svelte';
  import TopBar from './parts/TopBar.svelte';
  import Activity from './screens/Activity.svelte';
  import Apps from './screens/Apps.svelte';
  import Covers from './screens/Covers.svelte';
  import GamePage from './screens/GamePage.svelte';
  import Home from './screens/Home.svelte';
  import Launching from './screens/Launching.svelte';
  import Library from './screens/Library.svelte';
  import Opening from './screens/Opening.svelte';
  import QuickMenu from './screens/QuickMenu.svelte';
  import Settings from './screens/Settings.svelte';
  import Welcome from './screens/Welcome.svelte';

  onMount(() => {
    listenToKeys(toggleMenu);
    on<[Button, boolean]>('pad', ([button, repeat]) => {
      if (vela.mode !== 'away' && !document.getElementById('app')?.inert) press(button, repeat);
    });
    onPad((button) => {
      if (vela.mode !== 'shell' || !vela.settings.ready) return false;
      const at = SCREENS.indexOf(vela.screen);
      if (button === 'l1' || button === 'r1') {
        const next = SCREENS[at + (button === 'r1' ? 1 : -1)];
        if (next) goTo(next);
        else sounds.edge();
      } else if (button === 'menu') toggleMenu();
      else if (button === 'b') {
        if (vela.screen === 'home') void leave('hide');
        else goTo('home');
      } else return false;
      return true;
    });
    void start().then(() => requestAnimationFrame(ensureFocus));
  });

  // Back to the button it was opened from.
  function looked(id?: string) {
    const kind = vela.looking!;
    if (id && kind === 'sound') setAll({ sound: true, soundPack: id as SoundPack });
    else if (id && kind !== 'sound') set(kind, id);
    vela.looking = null;
    void tick().then(() => focus(document.querySelector<HTMLElement>(`[data-look="${kind}"]`)));
  }
  const changing = $derived(vela.covering ? vela.games.find((g) => g.id === vela.covering) : undefined);
  const level = $derived(vela.page ? 'full' : vela.screen !== 'home' ? 'none' : fullArt(vela.settings.layout, vela.settings.theme) ? 'full' : 'soft');
</script>

{#if vela.booted && vela.mode !== 'away'}
  {#if vela.mode === 'shell'}
    <div class="shell">
      {#if vela.settings.ready}
        <Backdrop {level} />
        <TopBar />
        <main data-scope>
          {#if vela.current}<GamePage game={vela.current} />
          {:else if vela.screen === 'home'}<Home />
          {:else if vela.screen === 'library'}<Library />
          {:else if vela.screen === 'apps'}<Apps />
          {:else if vela.screen === 'activity'}<Activity />
          {:else}<Settings />{/if}
        </main>
      {:else}
        <Welcome />
      {/if}
      {#if vela.run?.phase === 'launching' && vela.playing}<Launching game={vela.playing} />{/if}
    </div>
  {/if}
  <!-- Out here, above the real top bar: inside Settings the logo ended up over its title. -->
  {#if vela.looking}<LookPicker kind={vela.looking} alone title={t(({ theme: 'styleTitle', layout: 'arrangeTitle', sound: 'soundTitle' } as const)[vela.looking])} onchoose={looked} oncancel={looked} />{/if}
  {#if changing}<Covers game={changing} />{/if}
  {#if vela.menu}<QuickMenu />{/if}
  {#if vela.testing}<PadTest />{/if}
  {#if vela.opening && vela.mode === 'shell'}<Opening app={vela.opening} />{/if}
  {#if vela.picker}<PickerList picker={vela.picker} />{/if}
  {#if vela.question}{#key vela.question}<Dialog question={vela.question} />{/key}{/if}
  <Toast />
  <FocusRing />
{/if}

<style>
  .shell { position: absolute; inset: 0; background: var(--bg); overflow: hidden; }
  main { position: absolute; inset: 0; view-transition-name: screen; }
</style>
