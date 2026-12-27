# Trackking

A terminal music tracker in the spirit of Impulse Tracker, in a neon **Miami Night** colour scheme
(or one of five other built-in themes, or your own).

- **Instruments**: samples (WAV/FLAC/OGG/MP3/AIFF, loops, AHDSR envelope), a 2-oscillator **analog** synth
  (PolyBLEP saw/square/tri/sine/noise, up to 7-voice unison with stereo spread, hard sync,
  audio-rate cross-modulation, sub-osc, drive, 12/24 dB state-variable LP/HP/BP filter or a
  vowel-morphing formant filter, an extra non-resonant high-pass, filter and pitch envelopes, LFO,
  built-in stereo phaser), a **4-operator FM** synth (8 algorithms, feedback, per-operator ADSR), and **MIDI Out**
  instruments that drive external gear. Every instrument has delay and reverb sends.
  Amp envelopes have an optional hold stage (AHDSR) for self-gating sounds such as gated snares.
- **Presets**: `Ctrl-B` opens the preset picker for the current instrument slot. It holds 135+
  factory sounds: 80s keys, basses, leads, pads and strings, brass and winds, bells, drums,
  808/909-style rhythm-composer kits, rave and techno sounds, electro and vocoder-style robot
  voices, Jupiter-style analog poly sounds (PWM strings, brass, sync and unison leads,
  sequencer plucks, cross-mod bells), effects. Moving through the list
  auditions each preset in place: play notes to hear it, Enter keeps it, Esc puts the old one back.
  `Ctrl-W` saves the current instrument as a user preset (`.tki` files in
  `~/Library/Application Support/trackking/presets` on macOS, `~/.config/trackking/presets` on
  Linux, or `$TRACKKING_PRESETS`). New songs start with one simple synth.
- **Effects**: song-wide tempo-synced ping-pong delay and reverb (set in the order list screen, F11).
- **MIDI**: play and record from MIDI keyboards; virtual ports `trackking in` / `trackking out` on
  macOS and Linux.
- **Audio**: low-latency output through CoreAudio (macOS) or ALSA (Linux; works with PipeWire
  through its ALSA layer). Optional `--features jack` or `--features pipewire` for native backends.
- **Export**: WAV (16/24-bit, 32-bit float) and FLAC (16/24-bit), from the UI (`Ctrl-E`) or headless.
- IT-style effects: `A B C D E F G H J M O Q T V X` and `SCx SDx SEx S8x`, plus `Zxx` filter cutoff (Z00–Z80, Z40 neutral) for acid sweeps; on a formant filter each
  Z10 step moves one vowel (with the instrument's vowel at A: Z40 A, Z50 E, Z60 I, Z70 O, Z80 U).

## Build & run

```sh
cargo run --release -- examples/biscaynenights.tkk  # 80s TV crime-drama score: gated drums, bending lead (F5 to play)
cargo run --release -- examples/cinematic1986.tkk   # 1986 blockbuster: DX piano, gated drums, guitar-synth anthem
cargo run --release -- examples/warehouse303.tkk    # acid techno: 909s, Zxx filter sweeps, hoover drop
cargo run --release -- examples/neonrain.tkk        # slow polysynth brass and sweeping pads, film-score style
cargo run --release -- examples/magneticshore.tkk   # French electronic: phased strings, rhythm box, sequencer
cargo run --release -- examples/gridcity.tkk        # robotic electro-pop: vocoder choir, talking robot voice
cargo run --release -- examples/polarorbit.tkk      # Berlin-school sequencers, Jupiter-style strings and leads
cargo run --release -- mysong.tkk             # open or create a song
cargo run --release -- song.tkk --render out.flac --rate 48000 --bits 24   # headless export
```

Linux needs the ALSA headers: `sudo apt install libasound2-dev pkg-config` (Debian/Ubuntu) or
`sudo dnf install alsa-lib-devel` (Fedora).

A truecolor terminal (iTerm2, WezTerm, kitty, Ghostty, most Linux terminals) shows the theme
best; others get the nearest 256-colour approximation. In kitty, WezTerm and Ghostty, key-release
events give exact note lengths when you preview notes; other terminals auto-release after 0.7 s.
On macOS, turn on "Use Option as Meta key" to get the Alt shortcuts.

### Versions

Releases are git tags named `vX.Y.Z` (keep `version` in Cargo.toml in step). Builds are
stamped with `git describe`, shown by `trackking --version` and in the title bar: `0.1.0` on
a tag, `0.1.0-12-g1b09cb1` twelve commits after it, plus `-dirty` with uncommitted changes.
Builds without git history fall back to the Cargo.toml version.

```sh
git tag -a v0.2.0 -m "Trackking 0.2.0" && git push --follow-tags
```

## Keys

| Key | Action |
|---|---|
| F1 / F2 / F3 / F4 (F11) / F12 | Help · Pattern · Instruments · Order list & song · Setup |
| F5 / F6 / F7 / F8 | Play song · Play pattern · Play from cursor · Stop |
| Ctrl-P / Ctrl-L | Play/stop song · Loop pattern |
| `Z S X D C V G B H N J M , L` | Notes, lower octave |
| `Q 2 W 3 E R 5 T 6 Y 7 U I 9 O 0 P` | Notes, upper octave |
| `1` / `` ` `` / `.` | Note cut · Note off · Clear field |
| `*` `/` · `<` `>` · `+` `-` | Octave · Instrument · Pattern |
| Space | Toggle edit mode |
| Shift+arrows, Ctrl-C/X/V | Select, copy, cut, paste |
| Alt-Q / Alt-A | Transpose selection ±1 semitone (Shift = octave) |
| Ctrl-Z / Ctrl-Y | Undo / Redo |
| Ctrl-S / F10 / Ctrl-O / Ctrl-E | Save · Save as · Open · Export |
| Ctrl-B / Ctrl-W | Preset picker · Save instrument as user preset |

Press F1 in the app for the full list.

### Themes

Pick a theme in **F12 Setup** (Enter applies it; the choice is remembered). Built in: Miami Night,
DOS Blue, Amber CRT, Green Phosphor, Arctic and Paper (light). `trackking --theme Arctic` picks one
for a session, and `trackking --list-themes` lists them all.

To make your own, choose *Copy the current theme to a file…* in Setup. It writes an editable
`.theme` file listing every colour role with a comment saying what it paints. Edit it, then press
`r` in Setup to reload. Theme files live in `themes/` in the config folder (`~/Library/Application
Support/trackking` on macOS, `~/.config/trackking` on Linux, or `$TRACKKING_CONFIG`):

```text
name = Midnight Mint
base = Arctic          # start from a built-in theme; roles left out keep its colours
accent = #3dffb0
cursor_bg = #3dffb0
note = #a0fff0
```

A file using a built-in theme's name replaces that theme.

### Mouse

Everything works from the keyboard, and the mouse works too:

- **Footer**: click F1–F12 to switch screens; click F5 Play, F6 Pat, F8 Stop, ^S Save, ^E Export or ^Q Quit.
- **Pattern**: click a cell to move the cursor (to that exact column); drag, or Shift-click, to select a
  block. The wheel scrolls rows; Shift+wheel or a horizontal scroll moves between channels. Right-click a
  channel to mute it (Shift+right-click solos); double-clicking a channel header also mutes it.
- **Instruments**: click an instrument to select it; double-click opens the preset picker. Click or drag a
  slider to set it, click `◂`/`▸` to step a choice, and use the wheel over a value to nudge it
  (Shift = coarse). A click-and-drag or a quick run of wheel ticks is a single undo step.
- **Song & setup**: click an order (double-click edits that pattern) or a song setting (click `◂`/`▸`
  or use the wheel to change it); double-click a setup item to apply it.
- **Dialogs**: click a preset to audition it and double-click to use it; double-click files in the browser;
  the hint lines (Enter / Esc / Y …) are buttons, and clicking outside a dialog cancels it.

In terminals that capture the mouse, hold Shift (iTerm2/most Linux terminals) or Option
(Terminal.app) while dragging to select text the usual way.

## Song format

`.tkk` files are zstd-compressed [RON](https://github.com/ron-rs/ron) text. Samples are embedded,
so a song file stands alone.

## Layout

```
src/
  engine/      sequencer (ticks, rows, effects), voice DSP, delay/reverb, mixer — no allocation in render
  instrument/  sample / analog / FM / MIDI-out definitions, ADSR, factory presets, user preset
               library, editor parameter table
  song/        data model, .tkk I/O (+ test-only generators for the example songs)
  audio.rs     cpal output stream
  midi.rs      midir input/output + virtual ports
  export.rs    offline render → WAV / FLAC (shares the engine with playback)
  ui/          ratatui screens + colour themes
```
