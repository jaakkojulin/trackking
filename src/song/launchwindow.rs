//! "Launch Window": a mid-80s stadium-rock anthem in F# minor, built on the JX-8P style
//! presets. A fanfare on chorused JX brass doubled in octaves, a Solina string intro, a
//! driving eighth-note bass, horn stabs on the off-beats of the verse, Polysix brass chords
//! in the chorus, an Odyssey lead solo, gated drums, and a key change up a whole tone for
//! the last fanfare and choruses.
//!
//! Arrangement (64-row patterns, 4 bars each, 118 BPM):
//! intro · fanfare · verse ×2 · pre-chorus · chorus ×2 · fanfare · solo ×2 ·
//! (up a tone) fanfare · chorus ×2 · ending

use super::demo::{gate, n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{classic, drum, factory as fac, presets};

const C: u8 = 0;
const CS: u8 = 1;
const D: u8 = 2;
const E: u8 = 4;
const F: u8 = 5; // E# in C# major
const FS: u8 = 6;
const GS: u8 = 8;
const A: u8 = 9;
const B: u8 = 11;

// instruments
const FAN: u8 = 1;
const STRINGS: u8 = 2;
const BASS: u8 = 3;
const STAB: u8 = 4;
const VLEAD: u8 = 5;
const SOLO: u8 = 6;
const PAD: u8 = 7;
const BELL: u8 = 8;
const KICK: u8 = 9;
const SNARE: u8 = 10;
const HAT: u8 = 11;
const OPEN_HAT: u8 = 12;
const TOM: u8 = 13;
const CRASH: u8 = 14;
const POLY: u8 = 15;
const RISER: u8 = 16;
const HIT: u8 = 17;
/// the anthem brass, for held chords under the fanfare
const BRASS: u8 = 18;

// channels
const CH_KICK: usize = 0;
const CH_SNARE: usize = 1;
const CH_HAT: usize = 2;
const CH_TOM: usize = 3;
const CH_CRASH: usize = 4;
const CH_BASS: usize = 5;
const CH_FAN: usize = 6; // 6..=7: the fanfare and its octave below
const CH_CHORD: usize = 8; // 8..=10
const CH_STAB: usize = 11; // 11..=13
const CH_LEAD: usize = 14;
const CH_PAD: usize = 15; // 15..=16
const CH_BELL: usize = 17;
const CH_RISER: usize = 18;
const CH_HIT: usize = 19;
const CHANNELS: usize = 20;

type N = (u8, u8);

#[derive(Clone, Copy, PartialEq)]
struct Bar {
    chord: [N; 3],
    root: N,
}

const fn bar(chord: [N; 3], root: N) -> Bar {
    Bar { chord, root }
}

const FSM: Bar = bar([(FS, 3), (A, 3), (CS, 4)], (FS, 1));
const DMAJ: Bar = bar([(FS, 3), (A, 3), (D, 4)], (D, 2));
const BM: Bar = bar([(FS, 3), (B, 3), (D, 4)], (B, 1));
const CSMAJ: Bar = bar([(F, 3), (GS, 3), (CS, 4)], (CS, 2));
const EMAJ: Bar = bar([(GS, 3), (B, 3), (E, 4)], (E, 2));
const AMAJ: Bar = bar([(A, 3), (CS, 4), (E, 4)], (A, 1));

const FANFARE: [Bar; 4] = [FSM, DMAJ, BM, CSMAJ];
const VERSE: [Bar; 4] = [FSM, EMAJ, DMAJ, EMAJ];
const PRE: [Bar; 4] = [BM, BM, CSMAJ, CSMAJ];
const CHORUS: [Bar; 4] = [AMAJ, EMAJ, FSM, DMAJ];

/// Lines: (row, note, glide into it).
type Line = &'static [(usize, N, bool)];

/// The fanfare hook, two call-and-answer phrases: a 16th-note run up the chord that lands on
/// a long high note, a few eighths falling away, and an answer that settles. The second
/// phrase climbs a third higher and ends on the leading tone (E#) over C# major.
const FANFARE_LINE: Line = &[
    // F#m: C#–F#–A up to a held C#6
    (0, (CS, 5), false),
    (1, (FS, 5), false),
    (2, (A, 5), false),
    (3, (CS, 6), false),
    (10, (B, 5), false),
    (12, (A, 5), false),
    (14, (B, 5), false),
    // D: the answer, settling on F#
    (16, (A, 5), false),
    (22, (FS, 5), false),
    (24, (E, 5), false),
    (26, (FS, 5), false),
    // Bm: the same run, a third higher, to a held D6
    (32, (D, 5), false),
    (33, (FS, 5), false),
    (34, (B, 5), false),
    (35, (D, 6), false),
    (42, (CS, 6), false),
    (44, (B, 5), false),
    (46, (CS, 6), false),
    // C#: down to the leading tone, a 16th pickup back to the top
    (48, (CS, 6), false),
    (54, (B, 5), false),
    (55, (A, 5), false),
    (56, (GS, 5), false),
    (60, (F, 5), false),
    (62, (GS, 5), false),
];
const VERSE_LINE: Line = &[
    (0, (CS, 5), false),
    (4, (CS, 5), false),
    (6, (B, 4), false),
    (8, (A, 4), false),
    (12, (B, 4), false),
    (16, (B, 4), false),
    (20, (GS, 4), false),
    (24, (E, 4), false),
    (28, (GS, 4), false),
    (32, (A, 4), false),
    (36, (FS, 4), false),
    (40, (D, 5), false),
    (44, (CS, 5), false),
    (48, (B, 4), false),
    (52, (GS, 4), false),
    (56, (B, 4), false),
    (60, (CS, 5), false),
];
const PRE_LINE: Line = &[
    (0, (D, 5), false),
    (4, (CS, 5), false),
    (8, (B, 4), false),
    (12, (D, 5), false),
    (16, (FS, 5), false),
    (24, (E, 5), false),
    (28, (D, 5), false),
    (32, (F, 5), false),
    (40, (GS, 5), false),
    (44, (F, 5), false),
    (48, (CS, 6), true),
];
const CHORUS_LINE: Line = &[
    (0, (E, 5), false),
    (4, (CS, 5), false),
    (8, (E, 5), false),
    (12, (A, 5), false),
    (16, (GS, 5), false),
    (20, (E, 5), false),
    (24, (B, 4), false),
    (28, (E, 5), false),
    (32, (FS, 5), false),
    (36, (CS, 5), false),
    (40, (A, 5), false),
    (44, (FS, 5), false),
    (48, (A, 5), false),
    (52, (GS, 5), false),
    (56, (FS, 5), false),
    (60, (E, 5), false),
];
const SOLO_1: Line = &[
    (0, (FS, 5), false),
    (2, (GS, 5), false),
    (4, (A, 5), false),
    (6, (CS, 6), true),
    (12, (B, 5), false),
    (14, (A, 5), false),
    (16, (A, 5), false),
    (18, (FS, 5), false),
    (20, (D, 5), false),
    (22, (FS, 5), false),
    (24, (A, 5), false),
    (28, (D, 6), true),
    (32, (D, 6), false),
    (34, (CS, 6), false),
    (36, (B, 5), false),
    (38, (A, 5), false),
    (40, (B, 5), false),
    (42, (D, 6), false),
    (44, (FS, 6), true),
    (48, (F, 6), false),
    (50, (CS, 6), false),
    (52, (GS, 5), false),
    (54, (F, 5), false),
    (56, (GS, 5), false),
    (58, (CS, 6), false),
    (60, (F, 6), false),
    (62, (GS, 6), false),
];
const SOLO_2: Line = &[
    (0, (FS, 6), false),
    (6, (E, 6), false),
    (8, (CS, 6), false),
    (10, (A, 5), false),
    (12, (CS, 6), false),
    (14, (E, 6), false),
    (16, (D, 6), false),
    (20, (A, 5), false),
    (22, (FS, 5), false),
    (24, (A, 5), false),
    (26, (D, 6), false),
    (28, (FS, 6), true),
    (32, (FS, 6), false),
    (34, (D, 6), false),
    (36, (B, 5), false),
    (38, (FS, 5), false),
    (40, (B, 5), false),
    (42, (D, 6), false),
    (44, (B, 5), false),
    (46, (D, 6), false),
    (48, (CS, 6), false),
    (50, (F, 6), false),
    (52, (GS, 6), true),
    (60, (F, 6), false),
];

#[derive(Clone, Copy, Default)]
struct Layers {
    /// the fanfare, doubled an octave down
    fanfare: bool,
    /// held chords: instrument and volume
    chords: Option<(u8, u8)>,
    /// horn stabs on the off-beats
    stabs: bool,
    bass: bool,
    /// soft pad on root and fifth for the whole pattern
    pad: bool,
    /// metal bell on the top chord note each bar
    bells: bool,
    drums: bool,
    /// snare and toms over the last bar
    fill: bool,
    crash: bool,
    /// semitones up (the key change)
    up: u8,
}

fn put_line(p: &mut Pattern, ch: usize, inst: u8, line: &[(usize, N, bool)], vol: u8, up: u8) {
    for &(row, (pc, oct), glide) in line {
        let note = n(pc, oct) + up;
        if glide {
            put(p, row, ch, note, 0, VOL_NONE);
            put_fx(p, row, ch, b'G', 0x14);
            for r in row + 1..(row + 3).min(p.rows) {
                put_fx(p, r, ch, b'G', 0x00);
            }
        } else {
            put(p, row, ch, note, inst, vol);
        }
    }
}

fn pattern(bars: &[Bar; 4], l: Layers) -> Pattern {
    let mut p = Pattern::new(64, CHANNELS);
    let up = l.up;
    let nt = |(pc, oct): N, octs: u8| n(pc, oct + octs) + up;
    for (b, bar) in bars.iter().enumerate() {
        let r0 = b * 16;
        if let Some((inst, vol)) = l.chords {
            let prev = (b > 0).then(|| bars[b - 1].chord);
            if prev != Some(bar.chord) {
                for (k, &x) in bar.chord.iter().enumerate() {
                    put(&mut p, r0, CH_CHORD + k, nt(x, 0), inst, vol);
                }
            }
        }
        if l.stabs {
            for step in [2, 6, 10, 14] {
                for (k, &x) in bar.chord.iter().enumerate() {
                    put(&mut p, r0 + step, CH_STAB + k, nt(x, 1), STAB, 30);
                }
            }
        }
        if l.bass {
            for e in 0..8 {
                let step = e * 2;
                let note = nt(bar.root, 0) + if e == 7 { 12 } else { 0 };
                let vol = if e % 4 == 0 { 54 } else { 44 };
                put(&mut p, r0 + step, CH_BASS, note, BASS, vol);
                gate(&mut p, r0 + step, CH_BASS, 1);
            }
        }
        if l.bells {
            put(&mut p, r0, CH_BELL, nt(bar.chord[2], 2), BELL, 32);
        }
        if l.drums {
            for e in 0..8 {
                let (inst, vol) = if e == 7 {
                    (OPEN_HAT, 32)
                } else {
                    (HAT, if e % 2 == 0 { 42 } else { 32 })
                };
                put(&mut p, r0 + e * 2, CH_HAT, n(C, 5), inst, vol);
            }
            for k in [0, 8, 10] {
                if k == 10 && b % 2 == 0 {
                    continue;
                }
                put(
                    &mut p,
                    r0 + k,
                    CH_KICK,
                    n(C, 3),
                    KICK,
                    if k == 0 { 56 } else { 48 },
                );
            }
            for k in [4, 12] {
                put(&mut p, r0 + k, CH_SNARE, n(C, 4), SNARE, 50);
                gate(&mut p, r0 + k, CH_SNARE, 3);
            }
        }
    }
    if l.fanfare {
        put_line(&mut p, CH_FAN, FAN, FANFARE_LINE, 54, up);
        let low: Vec<(usize, N, bool)> = FANFARE_LINE
            .iter()
            .map(|&(r, (pc, oct), g)| (r, (pc, oct - 1), g))
            .collect();
        put_line(&mut p, CH_FAN + 1, FAN, &low, 40, up);
    }
    if l.pad {
        let (pc, oct) = bars[0].root;
        put(&mut p, 0, CH_PAD, nt((pc, oct), 2), PAD, 38);
        put(&mut p, 0, CH_PAD + 1, nt((pc, oct), 2) + 7, PAD, 34);
    }
    if l.crash {
        put(&mut p, 0, CH_CRASH, n(C, 5), CRASH, 46);
        put(&mut p, 0, CH_KICK, n(C, 3), KICK, 60);
    }
    if l.fill {
        for ch in [CH_KICK, CH_SNARE, CH_HAT] {
            for r in 48..64 {
                if let Some(c) = p.cell_mut(r, ch) {
                    *c = Cell::default();
                }
            }
        }
        for r in 48..56 {
            put(&mut p, r, CH_SNARE, n(C, 4), SNARE, 26 + (r - 48) as u8 * 3);
        }
        let toms = [(A, 3), (FS, 3), (D, 3), (A, 2)];
        for (k, r) in (56..64).step_by(2).enumerate() {
            let (pc, oct) = toms[k];
            put(&mut p, r, CH_TOM, n(pc, oct), TOM, 46 + k as u8 * 3);
        }
        put(&mut p, 48, CH_KICK, n(C, 3), KICK, 56);
    }
    p
}

/// Four bars of F# minor building to the first downbeat of the fanfare.
fn build_up() -> Pattern {
    let mut p = Pattern::new(64, CHANNELS);
    // the pad's filter opens from nearly shut to wide over the whole pattern
    for (k, &(pc, oct)) in FSM.chord.iter().enumerate() {
        put(&mut p, 0, CH_CHORD + k, n(pc, oct + 1), PAD, 36);
    }
    for r in 0..64 {
        let z = 0x08 + (0x58 - 0x08) * r / 63;
        for k in 0..3 {
            put_fx(&mut p, r, CH_CHORD + k, b'Z', z as u8);
        }
    }
    // Solina strings come in at bar 2, an octave up
    for (k, &(pc, oct)) in FSM.chord.iter().enumerate() {
        put(&mut p, 16, CH_STAB + k, n(pc, oct + 1), STRINGS, 30);
    }
    // the riser over the last two bars
    put(&mut p, 32, CH_RISER, n(C, 5), RISER, 34);
    // a low F# pedal in eighths from bar 3, getting louder
    for r in (32..64).step_by(2) {
        put(&mut p, r, CH_BASS, n(FS, 1), BASS, 22 + (r - 32) as u8);
        gate(&mut p, r, CH_BASS, 1);
    }
    // timpani-like toms on the beats of bars 3, then a snare roll: eighths, then 16ths,
    // crescendo, with the toms tumbling down in the last half bar
    for r in (32..48).step_by(4) {
        put(&mut p, r, CH_TOM, n(FS, 2), TOM, 30 + (r - 32) as u8);
    }
    for r in 48..64 {
        if r < 56 && r % 2 == 1 {
            continue;
        }
        put(&mut p, r, CH_SNARE, n(C, 4), SNARE, 14 + (r - 48) as u8 * 2);
    }
    for (k, r) in (56..64).step_by(2).enumerate() {
        let (pc, oct) = [(A, 3), (FS, 3), (D, 3), (A, 2)][k];
        put(&mut p, r, CH_TOM, n(pc, oct), TOM, 32 + k as u8 * 4);
    }
    // the hi-hat counting it in on the last bar
    for r in (48..64).step_by(4) {
        put(&mut p, r, CH_HAT, n(C, 5), HAT, 36);
    }
    p
}

/// The hit on the downbeat: crash, kick and an orchestra hit an octave above the brass.
fn with_hit(mut p: Pattern) -> Pattern {
    put(&mut p, 0, CH_HIT, n(FS, 4), HIT, 62);
    put(&mut p, 0, CH_CRASH, n(C, 5), CRASH, 58);
    put(&mut p, 0, CH_KICK, n(C, 3), KICK, 64);
    put(&mut p, 0, CH_RISER, NOTE_CUT, 0, VOL_NONE);
    // the build-up's filter sweep ends here: back to neutral for the strings
    for k in 0..3 {
        put_fx(&mut p, 0, CH_CHORD + k, b'Z', 0x40);
    }
    // held brass chords under the fanfare for the first two bars
    for (k, &(pc, oct)) in FSM.chord.iter().enumerate() {
        put(&mut p, 0, CH_STAB + k, n(pc, oct + 1), BRASS, 40);
        put(&mut p, 16, CH_STAB + k, NOTE_OFF, 0, VOL_NONE);
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Launch Window".into();
    s.tempo = 118;
    s.speed = 6;
    s.mix_volume = 1.2;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_SNARE, "Snare"),
            (CH_HAT, "Hat"),
            (CH_TOM, "Tom"),
            (CH_CRASH, "Crash"),
            (CH_BASS, "Bass"),
            (CH_FAN, "Fanfare"),
            (CH_CHORD, "Chord"),
            (CH_STAB, "Stab"),
            (CH_LEAD, "Lead"),
            (CH_PAD, "Pad"),
            (CH_BELL, "Bell"),
            (CH_RISER, "Riser"),
            (CH_HIT, "Hit"),
        ],
    );
    s.instruments = {
        let mut v = vec![
            classic::jx_fanfare(),
            classic::solina_strings(),
            classic::jx_bass(),
            classic::jx_horn_stab(),
            classic::jx_sync_lead(),
            classic::odyssey_lead(),
            classic::jx_soft_pad(),
            classic::jx_metal_bell(),
            drum::rock_kick(),
            presets::gated_snare(),
            drum::rock_hat(),
            drum::rock_open_hat(),
            drum::rock_tom(),
            drum::rock_crash(),
            classic::polysix_brass(),
            fac::noise_riser(),
            fac::orchestra_hit(),
            classic::jx_anthem_brass(),
        ];
        let sends: [(u8, f32, f32); 14] = [
            (RISER, 0.2, 0.5),
            (HIT, 0.1, 0.45),
            (BRASS, 0.05, 0.35),
            (FAN, 0.1, 0.35),
            (STRINGS, 0.0, 0.45),
            (STAB, 0.1, 0.25),
            (VLEAD, 0.25, 0.3),
            (SOLO, 0.3, 0.3),
            (PAD, 0.0, 0.5),
            (BELL, 0.3, 0.4),
            (SNARE, 0.0, 0.3),
            (TOM, 0.0, 0.3),
            (CRASH, 0.0, 0.2),
            (POLY, 0.05, 0.3),
        ];
        for (i, d, r) in sends {
            v[i as usize - 1].delay_send = d;
            v[i as usize - 1].reverb_send = r;
        }
        v
    };
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.3,
        delay_tone: 0.5,
        delay_level: 0.6,
        reverb_size: 0.85,
        reverb_damp: 0.35,
        reverb_level: 0.85,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_HAT, 0.3),
        (CH_TOM, -0.25),
        (CH_FAN, 0.1),
        (CH_FAN + 1, -0.1),
        (CH_CHORD, -0.35),
        (CH_CHORD + 2, 0.35),
        (CH_STAB, -0.2),
        (CH_STAB + 2, 0.2),
        (CH_PAD, -0.5),
        (CH_PAD + 1, 0.5),
        (CH_BELL, 0.3),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let fanfare = Layers {
        fanfare: true,
        chords: Some((STRINGS, 32)),
        bass: true,
        drums: true,
        crash: true,
        ..Default::default()
    };
    let verse = Layers {
        stabs: true,
        bass: true,
        drums: true,
        pad: true,
        ..Default::default()
    };
    let chorus = Layers {
        chords: Some((POLY, 36)),
        bass: true,
        drums: true,
        ..Default::default()
    };
    let lead = |mut p: Pattern, inst: u8, line: Line, vol: u8, up: u8| {
        put_line(&mut p, CH_LEAD, inst, line, vol, up);
        p
    };

    s.patterns = vec![
        // 0 the build-up: an F#m pad opening over four bars, strings swelling in, a riser,
        // the bass pedal growing, and a snare and tom roll into...
        build_up(),
        // 1 ...the hit: the fanfare and the whole band at once
        with_hit(pattern(
            &FANFARE,
            Layers {
                fill: true,
                ..fanfare
            },
        )),
        // 2, 3 verse
        lead(pattern(&VERSE, verse), VLEAD, VERSE_LINE, 42, 0),
        lead(
            pattern(
                &VERSE,
                Layers {
                    fill: true,
                    ..verse
                },
            ),
            VLEAD,
            VERSE_LINE,
            44,
            0,
        ),
        // 4 pre-chorus, building on the C# major
        lead(
            pattern(
                &PRE,
                Layers {
                    chords: Some((STRINGS, 34)),
                    fill: true,
                    ..verse
                },
            ),
            VLEAD,
            PRE_LINE,
            44,
            0,
        ),
        // 5, 6 chorus
        lead(
            pattern(
                &CHORUS,
                Layers {
                    crash: true,
                    ..chorus
                },
            ),
            VLEAD,
            CHORUS_LINE,
            46,
            0,
        ),
        lead(
            pattern(
                &CHORUS,
                Layers {
                    fill: true,
                    ..chorus
                },
            ),
            VLEAD,
            CHORUS_LINE,
            46,
            0,
        ),
        // 7 fanfare
        pattern(&FANFARE, fanfare),
        // 8, 9 the Odyssey solo over the fanfare chords
        lead(
            pattern(
                &FANFARE,
                Layers {
                    chords: Some((POLY, 32)),
                    bass: true,
                    drums: true,
                    ..Default::default()
                },
            ),
            SOLO,
            SOLO_1,
            46,
            0,
        ),
        lead(
            pattern(
                &FANFARE,
                Layers {
                    chords: Some((POLY, 32)),
                    bass: true,
                    drums: true,
                    fill: true,
                    ..Default::default()
                },
            ),
            SOLO,
            SOLO_2,
            48,
            0,
        ),
        // 10 up a tone: fanfare
        pattern(&FANFARE, Layers { up: 2, ..fanfare }),
        // 11, 12 chorus, up a tone, the fanfare brass joining the chords
        lead(
            pattern(
                &CHORUS,
                Layers {
                    crash: true,
                    up: 2,
                    ..chorus
                },
            ),
            VLEAD,
            CHORUS_LINE,
            48,
            2,
        ),
        lead(
            pattern(
                &CHORUS,
                Layers {
                    chords: Some((FAN, 40)),
                    fill: true,
                    up: 2,
                    ..chorus
                },
            ),
            VLEAD,
            CHORUS_LINE,
            48,
            2,
        ),
        // 13 ending: the fanfare's first bar, then a held G# minor chord
        {
            let mut p = pattern(&FANFARE, Layers { up: 2, ..fanfare });
            for r in 16..64 {
                for ch in 0..CHANNELS {
                    if let Some(c) = p.cell_mut(r, ch) {
                        *c = Cell::default();
                    }
                }
            }
            let last = FSM;
            for (k, &(pc, oct)) in last.chord.iter().enumerate() {
                put(&mut p, 16, CH_CHORD + k, n(pc, oct) + 2, FAN, 48);
            }
            put(&mut p, 16, CH_FAN, n(FS, 5) + 2, FAN, 48);
            put(&mut p, 16, CH_FAN + 1, n(FS, 4) + 2, FAN, 42);
            put(&mut p, 16, CH_BASS, n(FS, 1) + 2, BASS, 56);
            put(&mut p, 16, CH_KICK, n(C, 3), KICK, 60);
            put(&mut p, 16, CH_CRASH, n(C, 5), CRASH, 50);
            for ch in [
                CH_CHORD,
                CH_CHORD + 1,
                CH_CHORD + 2,
                CH_FAN,
                CH_FAN + 1,
                CH_BASS,
            ] {
                put(&mut p, 48, ch, NOTE_OFF, 0, VOL_NONE);
            }
            p
        },
    ];
    s.orders = (0..s.patterns.len() as u16).collect();
    s.orders.push(ORDER_END);
    release_idle_channels(&mut s);
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::{Progress, render_song};
    use std::sync::Arc;

    #[test]
    fn renders_cleanly() {
        let samples = render_song(Arc::new(demo_song()), 44100, 6.0, &Progress::default()).unwrap();
        let secs = samples.len() as f32 / 2.0 / 44100.0;
        // 14 patterns × 64 rows at 118 BPM (7.87 rows a second) ≈ 113.9 s, plus the tail
        assert!(secs > 113.0 && secs < 121.0, "length {secs}");
        let peak = samples.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        let sec_rms: Vec<String> = samples
            .chunks(44100 * 2 * 8)
            .map(|c| {
                format!(
                    "{:.3}",
                    (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()
                )
            })
            .collect();
        println!(
            "Launch Window: {secs:.1}s peak {peak:.2} rms per 8s: {}",
            sec_rms.join(" ")
        );
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
