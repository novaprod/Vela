# Publishing a version

1. Change the version in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` and `src-tauri/tauri.conf.json`, and write what is new in `CHANGELOG.md`.
2. Run `./Prepare-Release.ps1` with the [GitHub CLI](https://cli.github.com) signed in. It builds, signs and checks the installer, then uploads it with `latest.json` to a draft release.
3. Try the installer from the draft, then publish it as the latest release. Every copy of Vela finds it the next time it starts.

The signing key stays on the computer that makes the releases and never goes in the repository.
