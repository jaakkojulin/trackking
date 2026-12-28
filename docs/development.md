# Development

## Building

You need a Rust toolchain (stable, edition 2024). On Linux, also the ALSA headers:

```sh
sudo apt install libasound2-dev pkg-config      # Debian/Ubuntu
sudo dnf install alsa-lib-devel                 # Fedora
```

```sh
cargo build --release          # binary in target/release/trackking
cargo install --path .         # or install it into ~/.cargo/bin
cargo test                     # unit tests, including UI, mouse and render checks
cargo clippy --all-targets -- -D warnings
```

CI (`.github/workflows/ci.yml`) runs tests and clippy on macOS and Linux, and renders an example
song headless. It runs only when started by hand: Actions → CI → Run workflow, or
`gh workflow run ci.yml`. Releases are checked by `scripts/release.sh` locally and by the release
workflow.

## Source layout

```
src/
  engine/      sequencer (ticks, rows, effects), voice DSP, delay/reverb, mixer; no allocation in render
  instrument/  sample / analog / FM / MIDI-out definitions, envelopes, factory presets,
               user preset library, editor parameter table
  song/        data model, .tkk I/O, and test-only generators for the example songs
  ui/          ratatui screens, mouse hit zones, colour themes
  app.rs       application state, key and mouse handling, undo
  audio.rs     cpal output stream
  midi.rs      midir input/output and virtual ports
  export.rs    offline render to WAV / FLAC (shares the engine with playback)
  csound.rs    export to a Csound .csd, and the tests comparing it with the engine
  config.rs    config folder and saved settings
  main.rs      command line: open, render, convert, themes
build.rs       stamps the git-describe version
```

## Versions and releases

Releases are git tags named `vX.Y.Z`. Builds are stamped with `git describe`, shown by
`trackking --version` and in the title bar:

- `0.2.0` on a release tag
- `0.2.0-12-g1b09cb1` twelve commits after it
- `-dirty` added when there are uncommitted changes

Builds without git history fall back to the version in `Cargo.toml`.

Notable changes go in [CHANGELOG.md](../CHANGELOG.md) (in the
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) style) under **Unreleased** as they
land. To release, from a clean working tree:

```sh
scripts/release.sh patch       # 0.2.0 -> 0.2.1   (or minor, major, or an explicit 0.3.0)
scripts/release.sh -n minor    # dry run: show what would happen
git push --follow-tags
```

The script refuses to run if the changelog's Unreleased section is empty. It bumps `Cargo.toml`
and `Cargo.lock`, turns Unreleased into `## [X.Y.Z] - date` (with a new empty Unreleased above it
and updated compare links), builds, runs the tests and clippy, then commits "Release X.Y.Z" and
tags `vX.Y.Z`. If any step fails it restores all three files and creates nothing. It never
pushes. `scripts/changelog-notes.sh X.Y.Z` prints a version's section.

Pushing the tag starts `.github/workflows/release.yml`, which:

1. generates `THIRD-PARTY-LICENSES.md` with [cargo-about](https://github.com/EmbarkStudios/cargo-about)
   (`about.toml`, `about.hbs`);
2. builds `trackking-X.Y.Z-<target>.tar.gz` (binary, licences, README, example songs) and its
   `.sha256` for `aarch64-apple-darwin`, `x86_64-unknown-linux-gnu` and
   `aarch64-unknown-linux-gnu`, checking that the tag matches `Cargo.toml` and that the binary
   reports exactly `X.Y.Z`;
3. publishes them as the GitHub release `vX.Y.Z`, with the changelog's section for that version as
   the notes (GitHub's generated notes if there is none);
4. writes `Formula/trackking.rb` with `scripts/homebrew-formula.sh` and pushes it to the tap,
   [jaakkojulin/homebrew-jaakkojulin](https://github.com/jaakkojulin/homebrew-jaakkojulin).

Linux binaries are built on Ubuntu 24.04, so they need glibc 2.39 or newer (Ubuntu 24.04+,
Debian 13+, Fedora 40+, current Arch and openSUSE Tumbleweed). On older systems, build from source.
macOS builds are Apple Silicon only.

### One-time setup

- Create the GitHub repositories `jaakkojulin/trackking` and `jaakkojulin/homebrew-jaakkojulin`
  (the tap must be named `homebrew-…`), and push both.
- Create a fine-grained personal access token with **Contents: read and write** on the tap
  repository only, and save it in `trackking` as the repository secret `HOMEBREW_TAP_TOKEN`
  (Settings → Secrets and variables → Actions). Without it, releases still publish and the tap
  step is skipped with a warning.

To generate third-party notices locally: `cargo install cargo-about --features cli`, then
`cargo about generate about.hbs -o THIRD-PARTY-LICENSES.md`.
