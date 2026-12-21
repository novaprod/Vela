# Contributing

Thank you for helping. Small pull requests are the easiest to review.

## Run it

You need Windows 10 or 11, [Node.js 22](https://nodejs.org), [Rust](https://rustup.rs) and the Visual Studio C++ build tools.

```powershell
npm install
npm run dev          # the interface alone, in a browser, with made-up games
npm run tauri dev    # the real app
```

Set `VELA_DATA_DIR` to an empty folder to try things without touching your own library. With it, Vela never registers itself at Windows startup.

Useful addresses for the browser version: `/?theme=arcade`, `/?layout=mosaic`, `/?pack=retro`, `/?first` (welcome guide), `/?empty` (no games), `/?pad=playstation`.

Before opening a pull request:

```powershell
npm run check
cd src-tauri; cargo test
```

## Where things are

| Path | What it does |
| --- | --- |
| `src/screens` | One file for each screen |
| `src/layouts` | The five Home layouts |
| `src/styles/themes.css` | Theme colours and typography |
| `src/lib/nav.ts` | Moving around with a controller |
| `src/lib/i18n.ts` | Every text, in every language |
| `src-tauri/src/library` | One file for each store, finds games and art |
| `src-tauri/src/session.rs` | Starts games and counts the time |
| `src-tauri/src/pad.rs` | Reads controllers |

## Easy first contributions

- **A theme**: copy a block in `themes.css`, change the values, add the name to `src/lib/catalog.ts`.
- **A language**: copy `en` in `i18n.ts`, translate the values, list it in `languages` and `languageNames`.
- **A store**: add a file in `src-tauri/src/library` that returns a list of `Game`, and call it from `mod.rs`.

## House rules

- Someone who has only ever used a console must understand every screen without help.
- Everything must work with a controller alone.
- No accounts, no tracking, no ads.
