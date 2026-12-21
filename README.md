<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/logo-dark.svg">
  <img src="docs/logo-light.svg" width="92" alt="Vela logo, a sailing boat">
</picture>

# Vela

### Turn your Windows PC into a console.

A free, open source game launcher for the couch: your Steam, Epic, GOG, Xbox, EA, Ubisoft<br>and Battle.net games on one home screen. Pick up your controller, choose a game, play.

<a href="https://github.com/novaprod/Vela/releases/latest/download/Vela-Setup.exe"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/download-dark.png"><img src="docs/images/download-light.png" width="300" alt="Download Vela for Windows"></picture></a>

Windows 10 and 11 · 3 MB · No account · [MIT](LICENSE)

[![Latest version](https://img.shields.io/github/v/release/novaprod/Vela?label=version&color=ff5b35)](https://github.com/novaprod/Vela/releases/latest)

**English** · [Italiano](docs/README.it.md) · [Español](docs/README.es.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Português](docs/README.pt-BR.md)

<img src="docs/images/vela.webp" width="100%" alt="Vela, a console-style game launcher for Windows, used with a controller: the home screen, the library, the Home menu and four layouts">

</div>

On a console you press a button, pick a game and play. On a PC you get six launchers, a mouse and tiny text on the TV. Vela is for people who moved to PC and miss the first way.

## Your games, one home screen

Vela finds the games already installed on your PC and shows them with their covers and play time. You do not sign in to anything. Games you own but have not installed are in the library too, one button away from their store page.

<table>
  <tr>
    <td width="50%"><img src="docs/images/library.webp" alt="Game library with Steam, Epic, GOG, Xbox, EA and Ubisoft games together"></td>
    <td width="50%"><img src="docs/images/game.webp" alt="Page of a game with screenshots, achievements and a Play button"></td>
  </tr>
  <tr>
    <td>One library for every store, with filters and search.</td>
    <td>A page for each game: pictures, achievements, reviews and news when the store has them.</td>
  </tr>
</table>

## Made for a controller and a couch

The Home button works like on a console. Press it during a game to go back, close the game, change the volume, switch to another app or put the PC to sleep. Hold it to go straight home.

<table>
  <tr>
    <td width="50%"><img src="docs/images/menu.webp" alt="Home button menu over a game, with resume, close game, volume and power"></td>
    <td width="50%"><img src="docs/images/apps.webp" alt="Apps screen with YouTube, Netflix, Twitch, Spotify, GeForce NOW and Windows apps"></td>
  </tr>
  <tr>
    <td>The Home menu, over any game.</td>
    <td>YouTube, Netflix, Twitch, Spotify and your Windows apps.</td>
  </tr>
</table>

In other Windows apps the controller moves the mouse pointer, and there is an on-screen keyboard to type with. The text is large enough to read from the sofa on a TV, and it scales down to handhelds.

## Make it look like yours

Nine home screen layouts and six themes, in any combination. You can change them from the settings with live previews.

<img src="docs/images/layouts.webp" width="100%" alt="The nine Vela home screen layouts: carousel, showcase, mosaic, grid, shelves, index and more">

## Install

1. [Download Vela](https://github.com/novaprod/Vela/releases/latest/download/Vela-Setup.exe) and open the file.
2. Windows may show a blue "Windows protected your PC" window, because the installer has no paid certificate yet. If you downloaded it from this page, choose **More info**, then **Run anyway**. The [release page](https://github.com/novaprod/Vela/releases/latest) lists the SHA-256 of the file if you want to check it.
3. Follow the welcome guide with your controller.

Vela looks for a new version each time it starts and installs it by itself. Updates are signed, and they wait until you have finished playing.

> [!NOTE]
> Vela is young. If something does not work on your PC, [open an issue](https://github.com/novaprod/Vela/issues/new/choose): it really helps.

## Supported stores and controllers

| | |
| --- | --- |
| **Stores** | Steam, Epic Games Store, GOG Galaxy, Xbox app and Game Pass, EA app, Ubisoft Connect, Battle.net, Riot Games, Rockstar Games, Roblox, Minecraft, and any program you add by hand |
| **Controllers** | Xbox controllers and those that work like one, such as 8BitDo. Other pads work when Windows knows their buttons |
| **PlayStation** | DualSense and DualShock 4, by USB or Bluetooth. Support is experimental: [tell us how yours behaves](https://github.com/novaprod/Vela/issues) |
| **Languages** | The app is in English and Italian |

## FAQ

<details>
<summary><b>How is it different from Steam Big Picture Mode?</b></summary>
<br>

Big Picture is made around your Steam library, and you add other games to it by hand. Vela starts from all your stores. Games still open through their own launcher, so achievements, cloud saves and friends keep working.
</details>

<details>
<summary><b>Is it a Playnite alternative?</b></summary>
<br>

It depends on what you want. Playnite is an excellent library manager, with add-ons and a lot to configure. Vela does less and needs no setup: it is a console home screen, and the controller is enough for all of it.
</details>

<details>
<summary><b>Does it work on a TV, an HTPC, or a handheld like the ROG Ally or Legion Go?</b></summary>
<br>

The interface is a "10-foot UI", made to be read from a distance, and it follows the size of the screen. It can start with Windows or when you turn on the controller. We would love to hear from people who use it on a handheld.
</details>

<details>
<summary><b>Is it really free?</b></summary>
<br>

Yes. Vela is free and open source, with no subscription, no ads and no account.
</details>

<details>
<summary><b>Does it work with emulators?</b></summary>
<br>

You can add an emulator by hand, like any other program, and Vela shows it and opens it. It does not look for ROMs or list the games inside an emulator.
</details>

<details>
<summary><b>Does it work on the Steam Deck?</b></summary>
<br>

Not on SteamOS, which already has its own Gaming Mode. Vela is for Windows 10 and 11.
</details>

<details>
<summary><b>Does it collect my data?</b></summary>
<br>

No. Your games, play time and settings stay on your PC, and there is no tracking. To show covers and information Vela asks Steam and GOG, and sometimes Wikipedia and Bing for a missing picture, sending only the title of the game or its store ID. You can turn this off in the settings. At startup it also asks GitHub if there is a new version.
</details>

<details>
<summary><b>The Home button also opens the Xbox Game Bar. How do I stop it?</b></summary>
<br>

Turn on *Settings, Controller, Home button opens only Vela*.
</details>

<details>
<summary><b>Can I use it without a controller?</b></summary>
<br>

Yes. Arrow keys, Enter and Esc do everything. F1 opens the menu, and Ctrl + Alt + Home opens it during a game.
</details>

## Contribute

Vela is written in Rust and Svelte, with [Tauri](https://tauri.app). A theme or a translation is a good first pull request: [CONTRIBUTING.md](CONTRIBUTING.md) shows where to start. You can also [suggest an idea](https://github.com/novaprod/Vela/issues/new/choose).

If Vela is what you were looking for, a ⭐ helps other people find it.

## License

[MIT](LICENSE). Vela is an independent project and is not affiliated with the stores and services it opens. Game covers in the pictures belong to their publishers.
