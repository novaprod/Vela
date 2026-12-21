<p align="center"><img src="docs/logo.svg" width="112" alt=""></p>

<h1 align="center">Vela</h1>

<p align="center"><b>Your PC, as easy as a console.</b><br>
A free, open source, controller-friendly game launcher for Windows.<br>
All your games from Steam, Epic, GOG, Xbox, Ubisoft, EA and more on one home screen.</p>

<p align="center"><a href="https://github.com/ProddNova/Vela/releases/latest/download/Vela-Setup.exe"><b>Download for Windows</b></a> · <a href="README.it.md">Italiano</a> · <a href="CONTRIBUTING.md">Contribute</a></p>

![Vela home screen with a row of games, opened with a controller](docs/screenshots/home.png)

Coming to PC from a PlayStation, an Xbox or a Switch? Vela gives you back the part you miss: press a button, pick a game, play. No windows to hunt for, no mouse on the sofa, no setup to study.

## What you get

- **All your games together.** Vela finds what is installed by itself, with covers and play time. No passwords, no accounts.
- **See what you could install next.** Games you own but have not installed are in the Library, and one button opens their store page.
- **The Home button works like on a console.** Press it inside a game to resume, close the game, change volume or sound output, switch app or put the PC to sleep. Hold it to go straight home.
- **See what you have been playing.** Time for each game, your week day by day, your latest sessions.
- **YouTube, Netflix, Twitch and Spotify** in full screen, from the sofa.
- **Windows without a mouse.** In any other app the controller moves the pointer and an on-screen keyboard types for you.
- **Make it yours.** Pick from eight themes and five home layouts. Try Graphite or Night in a dark room.
- **Private.** Games, play time and settings stay on your PC. To find covers, backgrounds, screenshots and game information, Vela sends only the game title or store ID to Steam and GOG, and only the title to Wikipedia and Bing for missing artwork. You can turn this off.

| | |
| --- | --- |
| ![Menu opened over a game with volume, brightness and close game](docs/screenshots/menu.png) | ![Weekly play time and latest sessions](docs/screenshots/activity.png) |
| ![Mosaic layout with big and small tiles](docs/screenshots/mosaic.png) | ![Carousel layout in the Arcade theme](docs/screenshots/arcade.png) |
| ![Library with filters by store](docs/screenshots/library.png) | ![Theme picker with live previews](docs/screenshots/themes.png) |

<sub>The games in these pictures are made up.</sub>

## Install

1. [Download the installer](https://github.com/ProddNova/Vela/releases/latest/download/Vela-Setup.exe) and open it.
2. Windows may say it does not know the app, because it is new and not signed yet. Choose **More info**, then **Run anyway**.
3. Follow the welcome guide. It takes about a minute.

Needs Windows 10 or 11, 64-bit. Vela checks GitHub Releases at startup and installs newer signed versions automatically. Windows Gaming Input also supports additional controllers when Windows provides a standard gamepad mapping.

## What it works with

| Stores | Controllers |
| --- | --- |
| Steam, Epic Games, Xbox app, GOG Galaxy, Ubisoft Connect, EA app, Battle.net, Riot Games, Rockstar Games, Roblox, Minecraft, and any program you add by hand | Xbox and every controller that works as one (8BitDo, handhelds), DualSense and DualShock 4 over USB or Bluetooth\* |

\* PlayStation support is written from the known formats and still needs testing on real controllers. [Tell us](../../issues) how yours behaves.

## Questions

**Is it a replacement for Steam Big Picture?**
It does the same job for all your stores, not only Steam. Games still start through their own store, so achievements, cloud saves and friends keep working.

**How is it different from Playnite?**
Playnite is a great library manager with add-ons and endless options. Vela is for people who want a console: it works with no configuration, and a controller is all you need.

**Does it slow down my games?**
While you play, Vela is hidden and does nothing but count the time and wait for the Home button.

**The Home button also opens the Xbox Game Bar.**
Turn on *Settings, Controller, Home button opens only Vela*.

**No controller nearby?**
Arrow keys, Enter and Esc do everything. F1 opens the menu, and Ctrl + Alt + Home opens it inside a game.

**Can I use it on a TV, an HTPC or a handheld like the ROG Ally?**
Yes. The interface is made to be read from a sofa (a "10-foot UI") and scales with the screen.

## Build it yourself

```powershell
npm install
npm run tauri build
```

More in [CONTRIBUTING.md](CONTRIBUTING.md). Built with [Tauri](https://tauri.app), Rust and Svelte.

## License

[MIT](LICENSE). Vela is an independent project, not affiliated with the stores and services it opens. Names and trademarks belong to their owners.
