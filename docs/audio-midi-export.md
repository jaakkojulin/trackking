# Audio, MIDI and export

## Audio output

macOS uses CoreAudio. Linux uses ALSA, which also works with PipeWire through its ALSA layer.
Choose the output device in **F12 Setup**.

For native backends on Linux, build with `--features jack` or `--features pipewire`.

## MIDI

- **Input**: enable ports in F12 (Enter toggles each). Incoming notes play the current instrument,
  or with "MIDI channel N plays instrument N" turned on, the instrument matching the MIDI channel.
  In edit mode, with recording enabled, notes are written into the pattern.
- **Output**: choose one output port in F12, then use **MIDI Out** instruments to sequence
  external gear.
- **Virtual ports**: `trackking in` and `trackking out` are always available to other apps on
  macOS and Linux.

## Export

**Ctrl-E** exports the song from the UI. Choose WAV (16/24-bit, 32-bit float) or FLAC
(16/24-bit), and a sample rate of 44.1 to 96 kHz. Export uses the same engine as playback, so the
file sounds exactly like what you hear.

Headless export, without the UI:

```sh
trackking song.tkk --render out.flac --rate 48000 --bits 24
```

## Song files

`.tkk` files are zstd-compressed [RON](https://github.com/ron-rs/ron) text. Samples are embedded,
so a song file stands alone. Songs saved by older versions keep loading: new instrument settings
take their defaults.
