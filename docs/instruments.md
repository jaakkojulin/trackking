# Instruments and presets

Each song has up to 99 instrument slots. Edit them in **F3**; play the piano keys to hear the
current one. Every instrument has a volume, panning, transpose, new-note action, and **delay** and
**reverb** sends (see [effects](effects.md)).

## Instrument types

### Sample

WAV, FLAC, OGG, MP3 or AIFF, loaded with Ctrl-L. Forward or ping-pong loops, base note and
finetune, and an amp envelope. The sample data is stored inside the song file.

### Analog

A two-oscillator subtractive synth:

- **Oscillators**: PolyBLEP saw, square (with pulse width and PWM), triangle, sine, noise. Osc 2
  has its own transpose and detune, plus a sub-oscillator.
- **Hard sync** of osc 2 to osc 1, with the filter envelope sweeping osc 2's pitch ("Osc2 env").
- **Cross-mod**: osc 2 frequency-modulates osc 1 at audio rate, for bells and growls.
- **Unison**: up to 7 stacked voices with detune and stereo spread.
- **Drive** before the filter.
- **Filter**: 12 or 24 dB low-pass, high-pass, band-pass, or a formant filter that morphs through
  the vowels A E I O U. Cutoff, resonance, envelope amount and key tracking. A separate
  non-resonant **high-pass** after it thins pads and strings.
- **Envelopes**: amp (AHDSR: the optional hold stage keeps full level before the decay, for
  self-gating sounds like gated snares), filter ADSR and a pitch envelope.
- **LFO** to pitch, cutoff and pulse width, and a built-in stereo **phaser**.

### FM

Four operators, 8 algorithms, feedback on operator 1, and per-operator ratio, detune, level,
envelope and velocity sensitivity. Good for DX-style pianos, basses, bells and brass.

### MIDI Out

Sends the channel's notes to the MIDI output chosen in F12, on a MIDI channel, with an optional
program change. Use it to sequence external synths.

## Presets

**Ctrl-B** opens the preset picker for the current slot. Moving through the list loads each
preset into the slot so you can hear it: play notes to audition, **Enter** keeps it, **Esc** puts
the old instrument back.

The 135+ factory presets are in these categories: Keys, Bass, Leads, Pads & Strings,
Brass & Winds, Bells & Mallets, Drums, Percussion, Rhythm Composer (808/909-style kits),
Techno & Rave, Electro (robot voices, vocoder-style choir), Jupiter Style (PWM strings, brass,
sync and unison leads, sequencer plucks, cross-mod bells), Hits & FX, and Init.

**Ctrl-W** saves the current instrument as a user preset. User presets appear in the picker's
**User** category. They are `.tki` files in the config folder's `presets/` directory:

- macOS: `~/Library/Application Support/trackking/presets`
- Linux: `~/.config/trackking/presets` (or `$XDG_CONFIG_HOME/trackking/presets`)
- anywhere: `$TRACKKING_PRESETS` overrides the folder.

New songs start with one simple synth in slot 01.
