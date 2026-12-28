# Trackking

A music tracker for the terminal, in the spirit of Impulse Tracker, for macOS and Linux.

- Sample, **analog** (with wavetables, subharmonics, ring mod, chorus and tempo-synced LFOs),
  **6-operator FM** (all 32 DX7 algorithms) and **drum** instruments, plus MIDI Out to drive
  external synths. Glide and legato, a bitcrusher on any instrument.
- Factory presets: keys, basses, leads, pads, brass, an orchestra and a marching band; drum
  machines from the 808 and LinnDrum to the CR-78 and Simmons; sets for house, techno, trance,
  drum & bass, jungle, dubstep, trap, synthwave, EBM, ambient and more; and banks in the style of
  classic synths, from the Jupiter-8, Juno, CS-80, Minimoog and TB-303 to the DX7, M1, the C64's
  SID and the NES. Audition them in place, and save your own.
- IT-style pattern effects, plus `Zxx` filter sweeps; song-wide delay and reverb sends, swing and
  a sidechain duck
- MIDI keyboard input and recording; virtual MIDI ports
- WAV and FLAC export, or the whole song as a [Csound](https://csound.com) score, from the UI or headless
- Keyboard and mouse; six colour themes (neon **Miami Night** by default) or your own

## Install

With [Homebrew](https://brew.sh) (macOS on Apple Silicon, or Linux):

```sh
brew install jaakkojulin/jaakkojulin/trackking
```

Or download an archive for macOS (Apple Silicon) or Linux (x86_64, ARM) from
[Releases](https://github.com/jaakkojulin/trackking/releases), unpack it and put `trackking` on
your PATH. If macOS refuses to open a binary downloaded in a browser, run
`xattr -d com.apple.quarantine trackking`. Linux binaries need glibc 2.39 or newer (Ubuntu 24.04,
Debian 13, Fedora 40 or later) and the ALSA library (`libasound2`), which desktop systems have.

To build from source, see [development](docs/development.md).

## Quick start

```sh
trackking examples/polarorbit.tkk     # press F5 to play, F8 to stop
trackking mysong.tkk                  # open or create a song
```

The release archives include the example songs; with Homebrew they are in
`$(brew --prefix)/share/trackking/examples`.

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
- [Changelog](CHANGELOG.md)

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
Unless you explicitly state otherwise, any contribution you submit for inclusion in Trackking is
dual-licensed as above, without any additional terms or conditions.
