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

### Csound

Choose **Csound (.csd)** as the format, or give `--render` a `.csd` file name, to export the
song as a single [Csound](https://csound.com) file: orchestra, score and any samples in one.
Render it with `csound song.csd`; it writes `song.wav` at the chosen sample rate and bit depth.

- Every Trackking instrument becomes the Csound instrument with the same number, generated from
  its settings: oscillators, unison, filters, envelopes, LFO, FM algorithms and feedback, sample
  loops. The delay and reverb are instruments 900 and 901; 999 is the master output.
- The score is what the engine played. Each note carries its pitch, volume and pan over time
  (slides, vibrato, arpeggio, volume and pan effects, Zxx), its note-off and note-cut times, so
  timing, effects and voice handling match playback exactly.
- The result sounds the same as Trackking's own export, but it isn't bit-identical: Csound's
  band-limited oscillators and its state-variable filter are close relatives of the engine's.
  The factory presets and example songs measure within about 0.7 dB of the engine, with the
  same spectral balance; sounds driven by random sample & hold differ a little more.
- Hard sync and audio-rate cross-modulation use simple (aliasing) oscillators, and MIDI Out
  instruments are left out.
- Needs Csound 6.18 or newer (developed with Csound 7).

## Song files

`.tkk` files are zstd-compressed [RON](https://github.com/ron-rs/ron) text. Samples are embedded,
so a song file stands alone.

To read or edit one by hand, convert it to plain RON and back:

```sh
trackking song.tkk --convert song.ron    # plain text
trackking song.tkk --convert - | less    # or just look at it
trackking song.ron --convert song.tkk    # pack it again
```

The text is kept as written, comments included, but it must parse as a song, so a broken edit is
refused rather than packed. Trackking also opens `.ron` songs directly, and saves them back as
plain text. Songs saved by older versions keep loading: new instrument settings
take their defaults.
