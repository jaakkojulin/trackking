# Trackking

A music tracker for the terminal, in the spirit of Impulse Tracker, for macOS and Linux.

- Sample, **analog** and **4-operator FM** instruments, plus MIDI Out to drive external synths
- 135+ factory presets (80s keys, brass and pads, drum machines, techno, electro, Jupiter-style
  poly sounds) with in-place auditioning, and your own user presets
- IT-style pattern effects, plus `Zxx` filter sweeps; song-wide delay and reverb sends
- MIDI keyboard input and recording; virtual MIDI ports
- WAV and FLAC export, from the UI or headless
- Keyboard and mouse; six colour themes (neon **Miami Night** by default) or your own

## Quick start

```sh
cargo build --release
target/release/trackking examples/polarorbit.tkk     # press F5 to play, F8 to stop
target/release/trackking mysong.tkk                  # open or create a song
```

On Linux, install the ALSA headers first: `sudo apt install libasound2-dev pkg-config`.

Press **F1** in the app for help. **F2** is the pattern editor, **F3** the instruments, **F4** the
order list and song settings, and **F12** setup. **Ctrl-B** browses presets.

## Documentation

- [Keys and mouse](docs/keys.md)
- [Instruments and presets](docs/instruments.md)
- [Effects](docs/effects.md)
- [Themes](docs/themes.md)
- [Audio, MIDI and export](docs/audio-midi-export.md)
- [Example songs](docs/examples.md)
- [Development, versions and releasing](docs/development.md)
