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
song headless.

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
  config.rs    config folder and saved settings
build.rs       stamps the git-describe version
```

## Versions and releases

Releases are git tags named `vX.Y.Z`. Builds are stamped with `git describe`, shown by
`trackking --version` and in the title bar:

- `0.2.0` on a release tag
- `0.2.0-12-g1b09cb1` twelve commits after it
- `-dirty` added when there are uncommitted changes

Builds without git history fall back to the version in `Cargo.toml`.

To release, from a clean working tree:

```sh
scripts/release.sh patch       # 0.2.0 -> 0.2.1   (or minor, major, or an explicit 0.3.0)
scripts/release.sh -n minor    # dry run: show what would happen
git push --follow-tags
```

The script bumps `Cargo.toml` and `Cargo.lock`, builds, runs the tests and clippy, then commits
"Release X.Y.Z" and tags `vX.Y.Z`. If any step fails it restores both files and creates nothing.
It never pushes.
