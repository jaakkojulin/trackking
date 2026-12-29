# Changelog

All notable changes to Trackking are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Add entries under **Unreleased** as changes land; `scripts/release.sh` turns that section into
the new version's, and the GitHub release takes its notes from it.

## [Unreleased]

### Added

- P in the order list plays the song from the order under the cursor (P again stops), for
  terminals where Shift-F5 doesn't get through.

### Changed

- Ctrl-P pauses the song instead of stopping it, and resumes from the same order and row with
  the tempo and speed it had. After F8, or with nothing paused, it plays from the top.
- Song playback stops after the last order instead of starting over; the last notes fade out.
  Pattern jumps (Bxx) still loop as written.

## [0.2.6] - 2026-12-29

### Added

- NES Style presets: 12.5%, 25% and 50% pulses, a vibrato lead, the 4-bit stepped triangle,
  and a noise kit (kick, snare, hat, crash).
- Marching Band presets: piccolo, clarinets, trombones, tuba, field snare, bass drum, clash
  cymbals and a Schellenbaum (Turkish crescent).
- "Preußens Gloria": Piefke's march, from the NES chip to a full marching band.
- A Keytar Lead preset (Leads): a bright, overdriven saw and square that glides between
  connected notes, with delayed vibrato.
- "Sarabande '87": Handel's Sarabande as 80s stadium rock on the Keytar Lead, with
  neoclassical runs, trills, twin leads, a shred variation and a section in 7/8.

## [0.2.5] - 2026-12-29

### Added

- A Simmons Style drum kit: a swept Simmons Kick, a Simmons Snare, the Simmons Tom (moved
  here, still listed under Drums) and a deeper Simmons Bend Tom for long fills.
- Trap presets after mid-2010s melodic trap (a short kick, a long Trap 808 that glides between
  notes, clap, snap, hats for rolls, a bell for hooks, bitcrushed Crushed Keys made from the
  M1 piano, a night pad), and a new example song, "Concrete Bloom": half-time trap at 140 BPM
  in C minor with a gliding 808, hat rolls in 32nds and triplets, and a bell hook over crushed
  keys.
- Dubstep presets after 2008–10 UK dubstep (a deep kick, a big snare, hat and rim, three wobble
  basses synced to quarters, eighths and eighth triplets, a gliding sub and a dark pad; the dub
  siren, dub chord and 2600 laser sweep are listed there too), and a new example song,
  "Undertow": half-time dubstep at 140 BPM in G minor, a wobble riff written by switching
  between the three wobbles, a sub ducked by the kick, and a half-step breakdown.
- Ambient presets after late-70s and 80s generative ambient (a soft Tape Bell for loops, a Glass
  Shimmer, a self-moving Drift Pad, a Deep Drone, Wind, a Felt Pluck; the Wavestation Style
  pads, D-50 bells and ARP 2600 chatter are listed there too), and a new example song,
  "Driftglass": D Lydian at 70 BPM, bell and pluck loops of different lengths drifting in and
  out of phase over a drone, with a soft CR-78 pulse in the middle.

### Changed

- "Warehouse 303" plays its acid line on the TB-303 Style presets (303 Squelch, the 303
  Distorted in the drops), sliding the way a 303 does, and the kick now ducks the chords,
  stabs, hoover and sub.
- "Cinematic 1986" plays its drums on the LinnDrum Style kit (gated snare, tuned toms).
- "Harbour Lights" plays its kick and snare on the Simmons Style kit, with the Linn hat.

## [0.2.4] - 2026-12-28

### Added

- LFO shapes for analog instruments: sine, triangle, saw up, saw down, square and sample &
  hold. "LFO sync" sets the LFO's length as a note value at the song tempo (1/32 to 4 bars,
  dotted and triplet too); "LFO retrig" Off makes the LFO follow the song position instead of
  restarting with each note; "LFO > amp" gives tremolo and trance gates. All export to Csound.
- "Glide" and "Legato" for every instrument: new notes slide from the channel's previous note,
  and with legato a note that overlaps the previous one changes pitch without restarting the
  envelopes, for TB-303 slides and 808 glides.
- Sidechain duck: in the song settings, "Duck trigger" picks an instrument (usually the kick)
  whose notes briefly lower every instrument with a "Duck" amount, which recover over "Duck
  release". Exports to Csound.
- A bitcrusher for every instrument, samples included: "Crush bits" (16 = off) and "Crush
  rate" (resampling by holding, 44100 Hz = off). Exports to Csound.
- Swing and lag: in the song settings, "Swing" (50% straight to 75%) and "Swing unit" (16ths
  or 8ths) set the groove, and each channel, a player, uses its own share of it ("Channel
  swing") and can sit behind the beat ("Channel lag", up to 30 ms). Exports to Csound.
- Ctrl-→ and Ctrl-← (or } and {) skip to the next or previous order while the song plays, without
  stopping: tempo and sounding notes carry on.
- Channels can be named ("Kick", "Lead"): Channel name in the song settings (F4), shown over
  the channel in the pattern editor.
- EBM & Industrial presets after late-80s body music (a stomping kick, a snare, hat, anvil and
  noise burst run through the bitcrusher, a barked formant voice whose vowel Zxx picks, a steel
  stab, a drone and a machine hiss; the MS-20 Style bass and lead are listed there too), and a
  new example song, "Stahlwerk": EBM at 122 BPM with a Phrygian sequencer riff, steel stabs
  over an E pedal, barked shouts, a scream lead and a hard stop.
- Synthwave presets: a bright, gliding Outrun Lead and an Electronic Tom, with the 80s sounds
  the genre is built on listed there too (LinnDrum Style kit, SH-101 bass, Juno arp and
  strings, D-50 bells, the Anthem Guitar), and a new example song, "Chrome Horizon": outrun
  at 100 BPM with a pulsing octave bass, gated snare, tom fills and a guitar solo with bends.
- Jungle presets after 1994 jungle (break kick, a pitchable break snare, hat, ride, skank, ragga
  stab, dub siren, reverse cymbal), and a new example song, "Underpass": jungle at 165 BPM with
  the break re-edited every bar, a dub sub-bass and a break that opens through the drum filter.
- Zxx filters drum instruments: below Z40 a low-pass closes over the whole drum (Z00 is about
  280 Hz), for muffled breaks that open up. Exports to Csound. A song that already put Zxx below
  Z40 on a drum channel, where it used to do nothing, now hears the filter.
- Drum & Bass presets after late-90s liquid drum & bass (kick, snare, hat, ride, Liquid Sub,
  Atmosphere Pad, Rain; Reese Bass moves here from Rave and is still listed there), and a new
  example song, "Tidal Lock": liquid drum & bass at 174 BPM with a rolling break, D-50 Style
  bells, a Wavestation Style pad and a section of jungle edits.
- Trance presets after late-90s uplifting trance (kick, clap, roll snare, hats, crash, rolling
  bass, Trance Gate pad, strings, riser, downlifter; Trance Pluck moves here from Techno), and a
  new example song, "Lucent": trance at 138 BPM with JP-8000 Style supersaws, an anthem melody,
  a snare-roll build and a key-change drop.
- PPG Glass Bell preset (PPG Wave Style, also under Bells & Mallets): the glass wavetable
  struck and left to ring.
- A test checks that every instrument in the example songs that carries a preset's name
  sounds exactly like that preset, so the examples always show the presets as they are.
- The preset sanity check holds each preset until its fade-in is complete, so slow risers and
  pads are measured at full level.
- House presets after late-80s deep house (kick, clap, rimshot, hats, shaker, tuned congas,
  Deep Bass, Deep E.Piano, Deep Pad, Vocal Chop; House Organ moves here from Techno), and a new
  example song, "Basement Hours": deep house at 124 BPM with swung percussion, piano stabs
  on the offbeats, a subtle sidechain pump, an M1-style piano hook and a TB-303-style acid line.
- Drum machine presets: LinnDrum Style (punchy kick, snares including a gated one, clap, hats,
  tambourine, tuned toms) and CR-78 Style (soft kick, snap snare, hat, guiro, bongos, metal
  beat).
- Synth style presets: TB-303 (acid lines that slide between overlapping notes), SH-101,
  MS-20, ARP 2600, JP-8000 (supersaw and a trance-gated pad), D-50, M1 and Wavestation. The
  Sounds categories list the best of them too.

### Changed

- The preset picker groups its categories: Sounds, Drum Machines, Genres, Classic Synths, and
  Init & User. ◂ ▸ step through categories, PgUp/PgDn jump between groups, and clicking a
  group opens it.
- A preset can be listed in more than one category: Keys, Bass, Leads, Pads & Strings,
  Brass & Winds, Bells & Mallets and Percussion now also list the best of the synth styles and
  genre sets (DX Grand under Keys, Moog Bass under Bass, …).
- "Techno & Rave" is split into Techno and Rave.

## [0.2.3] - 2026-12-28

### Added

- SID Style presets after the Commodore 64's sound chip: pulse-width leads, sync and saw
  leads, filter basses, a chord voice for Jxy arpeggios, ring-mod bells, and drums.
- Ring modulation for analog instruments ("Ring mod"): osc 1 flips sign with osc 2's square,
  as on the SID.
- "Noise decay" for analog instruments: the noise dies away after the note starts, for
  drums that open with a burst of noise.
- Example song Zero Page: a C64 game tune on three voices, bass and drums sharing one.
- Subharmonics for analog instruments: up to four tones at osc 1's frequency divided by a whole
  number (1–16), locked to it, each with its own level, as on the Trautonium and the
  Subharchord.
- Subharchord Style presets, after the East German radio studios' subharmonic synthesizer:
  undertone mixtures, a formant choir, a space bell, a drone, a sci-fi sweep, a bass and an
  interval-signal blip.
- Example song Funkstille: a slow 60s radio-play piece on the Subharchord presets.
- Example song Sarabande: Handel's Sarabande from the Suite in D minor (HWV 437), theme and
  both variations from the 1733 first edition, as a tour of synthesizer styles.
- Orchestral presets: violins, cellos, contrabasses, pizzicato strings, harpsichord, French
  horns, trumpets, and concert timpani tuned to the note played.
- Example song Sarabande (Grave): the same Sarabande again, slow and grand in the manner of
  1970s period-film scores, over a timpani pulse on every beat.
- Happy Hardcore presets: kick, clap, pitched roll snare, offbeat hat and bass, rave piano,
  supersaw hook, Helium Vox, Euphoria Pad and a riser.
- Example song Zuckerwatte: happy hardcore at 197 BPM.
- Italo Dance presets: kick, clap, open hat, shaker, octave bass, hollow lead, pluck, pad,
  Italo Vox and a falling sweep.
- Example song Notte Infinita: Italo dance at 140 BPM.

Songs that use the new ring mod, noise decay or subharmonics open in 0.2.2, which plays them
without those settings.

## [0.2.2] - 2026-12-28

### Added

- Classic-synth preset banks in the style of the Juno-6, Alpha Juno, CS-80, Mono/Poly, OB-X,
  Prophet-5, Minimoog, Polysix, JX-8P, ARP Odyssey, Solina, PPG Wave and DX7.
- Six-operator FM with all 32 DX7 algorithms, next to the eight four-operator ones.
- A wavetable oscillator for analog instruments: six banks of 64 waves, scanned by a position
  that the filter envelope and LFO can move.
- A Drum instrument type that builds acoustic-style drums from decaying partials, filtered
  noise, a metallic oscillator bank and a stick click, with a choke on note-off; and a Rock
  Kit made with it.
- Juno-style stereo chorus and a delayed LFO (vibrato that fades in) for analog instruments.
- Example songs: Fault Lines (odd-meter prog rock), Harbour Lights (late-80s synth-pop),
  Launch Window (stadium-rock anthem) and Night Carriage (hypnotic sequencer piece).
- Csound export of the new chorus, LFO delay, wavetables, six-operator FM and drums.
- This changelog.

### Changed

- Song format version 2. Trackking 0.2.1 and earlier cannot open songs saved by this
  version (this version opens theirs). A song from a newer version than the one running now
  says so instead of failing with a parse error.
- Cinematic 1986 and Biscayne Nights play the DX7 presets.
- The instrument list tags FM instruments FM6 (was FM4).

## [0.2.1] - 2026-12-27

### Added

- Csound export: a self-contained `.csd` from the export dialog or `--render song.csd`.
- `--convert` turns a `.tkk` song into plain RON text and back.

### Changed

- The layout fits terminals down to 80×24, dropping the audio, MIDI and VU panels when space
  is tight. The help screen scrolls.
- CI runs only when started by hand.

## [0.2.0] - 2026-12-27

### Added

- Release binaries for macOS (Apple silicon) and Linux (x86_64 and ARM) on GitHub Releases,
  and a Homebrew tap.
- Dual MIT / Apache-2.0 licence.
- Jupiter-style presets and the Polar Orbit example song.
- Elapsed play time in the header.
- Colour themes: six built in, user theme files, and a picker in Setup.
- Mouse support across the UI.
- A release script, and a short README with topic docs in `docs/`.

### Changed

- Builds report a version from `git describe`.

## [0.1.0] - 2026-12-27

### Added

- First release: an Impulse Tracker style terminal tracker with sample, analog, FM and MIDI
  out instruments, an effects send bus, its own `.tkk` song format, and WAV and FLAC export.

[Unreleased]: https://github.com/jaakkojulin/trackking/compare/v0.2.6...HEAD
[0.2.6]: https://github.com/jaakkojulin/trackking/compare/v0.2.5...v0.2.6
[0.2.5]: https://github.com/jaakkojulin/trackking/compare/v0.2.4...v0.2.5
[0.2.4]: https://github.com/jaakkojulin/trackking/compare/v0.2.3...v0.2.4
[0.2.3]: https://github.com/jaakkojulin/trackking/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/jaakkojulin/trackking/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/jaakkojulin/trackking/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/jaakkojulin/trackking/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/jaakkojulin/trackking/releases/tag/v0.1.0
