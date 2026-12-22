# Publishing a version

1. Change the version in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` and `src-tauri/tauri.conf.json`, and write what is new in `CHANGELOG.md`.
2. Run `./Prepare-Release.ps1` with the [GitHub CLI](https://cli.github.com) signed in. It builds, signs and checks the installer, then uploads it with `latest.json` to a draft release.
3. Try the installer from the draft, then publish it as the latest release. Every copy of Vela finds it the next time it starts.

## Microsoft Store

The Store takes an MSIX package, signs it with a certificate from Microsoft and updates it on every PC. No certificate has to be bought.

1. The first time, copy the values of *Product management, Product identity* in Partner Center to `src-tauri/store/identity.json`: `{ "Name": "", "Publisher": "", "PublisherDisplayName": "", "DisplayName": "" }`.
2. Run `./Prepare-Store.ps1`. Without `identity.json` it makes a package only for testing.
3. Check `src-tauri/target/store/Vela_<version>_x64.msix` with the Windows App Certification Kit, then upload it to a new submission in Partner Center.

The Store version is built from the same code with the `store` feature and without `updater`. What changes in it:

| | GitHub | Microsoft Store |
| --- | --- | --- |
| Updates | Vela, signed, from GitHub | The Store |
| Opening games and launchers | Directly | Through the desktop. A program started inside a package writes its saves in a private folder that is deleted with Vela |
| Starting with Windows | `Run` key in the registry | Startup app of the package |
| "Home button opens only Vela" | Vela changes it | Opens the page of Windows Settings, because a package cannot change it for the rest of Windows |

## Keys

The signing key stays on the computer that makes the releases and never goes in the repository.
