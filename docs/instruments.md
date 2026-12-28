# Instruments and presets

Each song has up to 99 instrument slots. Edit them in **F3**; play the piano keys to hear the
current one. Every instrument has a volume, panning, transpose, new-note action, and **delay** and
**reverb** sends (see [effects](effects.md)).

**Glide** and **Legato** make an instrument play like a monophonic synth. With Glide set, each
new note on a channel slides from the channel's previous note, taking that many seconds. With
Legato on, a new note that arrives while the previous one still sounds only changes the pitch
(sliding if Glide is set) and the envelopes carry on: TB-303 slides, or 808 bass glides. A note
after a note-off starts afresh. `Gxx` portamento works as before.

**Duck** sets how far the song's sidechain duck lowers the instrument (see
[effects](effects.md#sidechain-duck)).

The **bitcrusher** gives any instrument, samples included, the grit of early samplers and
game consoles: **Crush bits** lowers the resolution (16 = off, 8 is a classic sampler, 4 is
harsh), and **Crush rate** resamples it by holding each sample (44100 Hz = off; a few
thousand Hz gives the metallic aliasing of lo-fi drums and keys).

## Instrument types

### Sample

WAV, FLAC, OGG, MP3 or AIFF, loaded with Ctrl-L. Forward or ping-pong loops, base note and
finetune, and an amp envelope. The sample data is stored inside the song file.

### Analog

A two-oscillator subtractive synth:

- **Oscillators**: PolyBLEP saw, square (with pulse width and PWM), triangle, sine, noise, or
  **wavetable**. Osc 2 has its own transpose and detune, plus a sub-oscillator.
- **Wavetables**, in the spirit of the PPG Wave: six banks (Harmonic, Pulse, Vocal, Sync, Organ,
  Glass) of 64 waves each. "Wave position" picks a point in the bank; the filter envelope
  ("Env > wave") and the LFO ("LFO > wave") move it, and the oscillator blends between
  neighbouring waves.
- **Hard sync** of osc 2 to osc 1, with the filter envelope sweeping osc 2's pitch ("Osc2 env").
- **Cross-mod**: osc 2 frequency-modulates osc 1 at audio rate, for bells and growls.
- **Subharmonics**: up to four extra tones at osc 1's frequency divided by a whole number
  ("Subharm 1 div" to "Subharm 4 div", 1–16) in osc 1's waveform, each with a level. They
  are locked to osc 1, as on the Trautonium and the Subharchord: divisors 2, 3, 4, 5 add the
  undertone series (an octave, a twelfth, two octaves, and two octaves and a third below),
  which sounds like a minor chord under the note.
- **Ring mod**: osc 1 flips sign with osc 2's square, as on the C64's SID chip. With osc 1 on
  triangle and osc 2 at an odd interval it gives metallic bells and gongs.
- **Noise**, steady or as a burst: "Noise decay" is the time for it to fade 60 dB after the
  note starts (0 keeps it steady), for drums that start with noise and fall to a tone.
- **Unison**: up to 7 stacked voices with detune and stereo spread.
- **Drive** before the filter.
- **Filter**: 12 or 24 dB low-pass, high-pass, band-pass, or a formant filter that morphs through
  the vowels A E I O U. Cutoff, resonance, envelope amount and key tracking. A separate
  non-resonant **high-pass** after it thins pads and strings.
- **Envelopes**: amp (AHDSR: the optional hold stage keeps full level before the decay, for
  self-gating sounds like gated snares), filter ADSR and a pitch envelope.
- **LFO** to pitch, cutoff, pulse width, wave position and amplitude. Shapes: sine,
  triangle, saw up, saw down, square, and sample & hold (a new random level each cycle).
  "LFO delay" fades it in after the note starts, for vibrato that arrives late.
  - **LFO sync** sets the LFO's length as a note value at the song's tempo (1/32 to 4 bars,
    with dotted and triplet values; four rows make a beat), in place of "LFO rate": wobble
    basses, filter sweeps that follow the tempo.
  - **LFO retrig** On (the default) restarts the LFO with each note. Off, it follows the song
    position, so a synced LFO stays on the beat grid and every voice moves together.
  - **LFO > amp** is tremolo; with a synced square it chops a pad into a trance gate.
- A built-in stereo **phaser**, and a Juno-style stereo **chorus** (rate 0.5 Hz is like chorus I,
  0.83 Hz like chorus II).

### FM

Six operators with per-operator ratio, detune, level, envelope and velocity sensitivity, and
feedback. There are 40 algorithms:

- **1–8** use operators 1–4, with modulation flowing from op 1 down to op 4 and feedback on
  op 1. Ops 5 and 6 are unused.
- **DX7 1–32** are the DX7's own, with its numbering: op 1 is a carrier, modulation flows down
  from op 6, and feedback is on the operator the DX7 puts it on. In algorithms 4 and 6 the
  feedback runs through two or three operators. The name shows the routing, for example
  `DX7 5: 2>1 4>3 6>5 fb6` is three modulator/carrier pairs with feedback on op 6.

Songs from before six operators (four-operator instruments) load unchanged.

### Drum

Acoustic-style percussion from a few ingredients, each with its own level and decay (the time to
fall 60 dB):

- a **body** of up to four sine partials ("modes") at ratios of the drum's tone, with a pitch
  **bend** that falls away as the head settles. "Key track" makes the pitch follow the note,
  for toms;
- **noise** through a band-pass with its own centre and width: snare wires, the breath of a
  cymbal;
- a **metal** bank of six square waves at inharmonic ratios, high-passed: hats and cymbals;
- a stick or beater **click**, and **drive**;
- **choke**: a note-off damps the drum over that time, like a hand on a cymbal. With 0 the drum
  ignores note-offs.

### MIDI Out

Sends the channel's notes to the MIDI output chosen in F12, on a MIDI channel, with an optional
program change. Use it to sequence external synths.

## Presets

**Ctrl-B** opens the preset picker for the current slot. Moving through the list loads each
preset into the slot so you can hear it: play notes to audition, **Enter** keeps it, **Esc** puts
the old instrument back.

The left column lists the preset groups, with the current group opened to show its categories.
**◂ ▸** step through the categories (on into the next group), **PgUp**/**PgDn** jump to the
previous or next group, and **▴ ▾** move through the presets. Clicking a group opens it.

Some presets appear in more than one category: the **Sounds** categories also list the best of
the synth styles and genre sets by instrument type, so DX Grand is under Keys as well as
DX7 Style, and Moog Bass under Bass as well as Minimoog Style.

The 300 or so factory presets are in these groups:

- **Sounds**: Keys, Bass, Leads, Pads & Strings, Brass & Winds, Bells & Mallets, Orchestral
  (violins, cellos, contrabasses, pizzicato, harpsichord, French horns, trumpets, and concert
  timpani that sound at the pitch of the note played), and Hits & FX.
- **Drum Machines**: Drums, Rock Kit (acoustic-style, made with the Drum type), Percussion,
  Rhythm Composer (808/909-style kits), LinnDrum Style (punchy early-80s kit with a gated
  snare and tuned toms), CR-78 Style (soft rhythm box: snap snare, guiro, bongos, metal beat)
  and Simmons Style (the hexagonal-pad electronic kit: a swept kick, a synthetic snare, the
  Simmons Tom and a deeper Bend Tom, all sounding at the note played; like the SDS-V, no
  hats).
- **Genres**:
  - **Ambient**: late-70s and 80s generative ambient: a soft FM Tape Bell made for loops, a
    Glass Shimmer, a Drift Pad whose filter breathes on its own, a Deep Drone, Wind and a
    Felt Pluck; the WS Vector Pad, WS Ambient Drone, WS Choir Sweep, D50 Fantasia, D50 Breath
    Pad and 2600 S&H Chatter are listed here too.
  - **Drum & Bass**: late-90s liquid: a tight kick and crisp snare for a rolling break (ghost
    notes on the same snare, softly), hat, ride, a clean Liquid Sub that glides, the Reese
    Bass, an Atmosphere Pad and Rain.
  - **Electro**: robot voices, a vocoder-style choir, electro kit and bass.
  - **Dubstep**: 2008–10 UK dubstep: a deep, tight kick, a big snare for beat three, a crisp
    hat and a rim for the shuffle, three wobble basses whose filter LFO is synced to the tempo
    (Wobble 1/4, 1/8 and 1/8T: switch between them to write the rhythm; they glide between
    notes), a gliding Dubstep Sub and a Dark Pad; the Dub Siren, Dub Chord and 2600 Laser
    Sweep are listed here too.
  - **EBM & Industrial**: late-80s body music: a stomping EBM Kick, an EBM Snare and EBM Hat
    and an Anvil (tuned by the note) through the bitcrusher, a crushed Noise Burst, a Barked
    Voice (Zxx picks the vowel: Z40 A, Z50 E, Z60 I, Z70 O, Z80 U), a Steel Stab for the
    chords, an Industrial Drone and a Machine Hiss; the MS EBM Bass, MS Scream Lead, MS Metal
    Noise and MS Sync Sweep are listed here too.
  - **Happy Hardcore**: a short overdriven kick, clap, a snare that follows the note for
    climbing rolls, offbeat hat and bass, rave piano, a supersaw hook, the "Helium Vox"
    formant lead, a euphoric pad and a ten-second noise riser.
  - **House**: late-80s deep house: a soft round kick, clap, rimshot, hats, open hat, shaker,
    congas tuned by the note, a warm syncopated Deep Bass, a mellow Deep E.Piano for
    minor-ninth stabs, Deep Pad strings, a formant Vocal Chop, and the House Organ.
  - **Italo Dance**: a round kick, clap, offbeat open hat and shaker, an octave-bouncing bass,
    a hollow chorused lead made for long echoes, a pluck for arpeggios, a soft pad, the
    "Italo Vox" formant voice, and a falling noise sweep.
  - **Jungle**: 1994 jungle: the hits of a funk break to chop (Break Kick, a Break Snare tuned
    by the note for pitched-up chops, Break Hat, Break Ride), a reggae Skank, a Ragga Stab, a
    Dub Siren and a Reverse Cymbal; the Liquid Sub, Atmosphere Pad and Reese Bass are listed
    here too.
  - **Marching Band**: a 19th-century military band: Piccolo, Clarinets, Trombones, Tuba, a
    tight Field Snare for Qxx rolls, Bass Drum, Clash Cymbals and the Schellenbaum (the Turkish
    crescent, a pole of little bells shaken on the beat), with the Trumpets, French Horns and
    Glockenspiel listed here too.
  - **Rave**: hoover, rave stab, reese bass, Eurodance lead, gabber kick.
  - **Synthwave**: 2010s outrun: a bright, wide Outrun Lead that glides between notes and an
    Electronic Tom for fills, with the 80s sounds the genre is made of listed here too (the
    LinnDrum Style kit, 101 Sub Bass, Juno Arp and Strings, Polysynth Brass, Night Lead,
    Anthem Guitar, D-50 Fantasia and Breath Pad).
  - **Techno**: acid lines, dub chord, bleep, sine sub, Detroit strings, minimal click.
  - **Trance**: late-90s uplifting trance: punchy kick, clap, a snare for Qxx rolls, hats,
    offbeat open hat, crash, a rolling offbeat bass, a Trance Gate pad chopped on the beat
    grid, breakdown strings, the Trance Pluck, and a riser and downlifter.
  - **Trap**: mid-2010s melodic trap: a short Trap Kick, the Trap 808 (a long, driven sine
    that glides between notes; play the next note before the last one ends and the thump is
    not repeated), Trap Clap, Trap Snap, a Trap Hat short enough for 32nd rolls, an open hat,
    a glassy Trap Bell for hooks, Crushed Keys (the M1 House Piano through the bitcrusher) and
    a Night Pad; the Dark Pad and M1 House Piano are listed here too.
- **Classic Synths**: Alpha Juno, ARP 2600 (sample & hold chatter, ring-mod bell, laser
  sweeps), CS-80, D-50 (bell-over-pad "Fantasia", digital stabs), DX7 (six-operator FM),
  JP-8000 (supersaw lead, pad, pluck and a trance-gated pad), Juno-6, Jupiter, JX-8P, M1 (house
  piano, organ bass, slap bass), Minimoog, Mono/Poly, MS-20 (screaming lead, EBM bass), NES
  (the 2A03: pulse leads at 12.5, 25 and 50% duty, a 4-bit stepped triangle at full volume, and
  a noise kit; give the snare and hat one channel, as on the chip), OB-X,
  Odyssey, Polysix, PPG Wave (wavetables), Prophet-5, SH-101 (sub bass, sequencer pluck), SID
  (the Commodore 64: pulse leads, filter basses, a chord voice for Jxy arpeggios, ring-mod bells
  and drums), Solina, Subharchord (the East German radio studios' subharmonic synthesizer:
  undertone mixtures, a formant choir, bells, drones and sci-fi sweeps), TB-303 (acid basslines
  that slide between overlapping notes: put a note-off before a note to retrigger it) and
  Wavestation (moving wavetable pads, glass arpeggios, drones) styles.
- **Init & User**: plain starting points, and your own presets.

**Ctrl-W** saves the current instrument as a user preset. User presets appear in the picker's
**User** category. They are `.tki` files in the config folder's `presets/` directory:

- macOS: `~/Library/Application Support/trackking/presets`
- Linux: `~/.config/trackking/presets` (or `$XDG_CONFIG_HOME/trackking/presets`)
- anywhere: `$TRACKKING_PRESETS` overrides the folder.

New songs start with one simple synth in slot 01.
