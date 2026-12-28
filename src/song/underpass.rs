//! "Underpass": 1994 jungle at 165 BPM, on the Jungle presets. A funk break cut into one-bar
//! chops and re-sequenced every bar (rolls, stutters, pitched-up snares, half-time drops,
//! late hits), a melodic dub sub-bass that slides between its notes, reggae skanks on the
//! half-time offbeats, ragga horn stabs into the echo, a dub siren and reverse cymbals.
//!
//! Arrangement (64-row patterns of four bars, about 5.8 s each, E minor, Em – C – Am – B7):
//! intro (pads, siren, the break muffled and opening) · first run · half-time section with
//! the siren · second run with stabs · breakdown (no drums: bass, pads, echoes) · last run,
//! the busiest · outro (the break closes up again).

use super::demo::{n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{dnb, jungle};

// instruments (1-based)
const KICK: u8 = 1;
const SNARE: u8 = 2;
const HAT: u8 = 3;
const RIDE: u8 = 4;
const SUB: u8 = 5;
const PAD: u8 = 6;
const SKANK: u8 = 7;
const STAB: u8 = 8;
const SIREN: u8 = 9;
const REVERSE: u8 = 10;

const CH_KICK: usize = 0;
const CH_SNARE: usize = 1;
const CH_GHOST: usize = 2;
const CH_HAT: usize = 3;
const CH_RIDE: usize = 4;
const CH_SUB: usize = 5;
const CH_PAD: usize = 6; // 6..9
const CH_SKANK: usize = 9; // 9..12
const CH_STAB: usize = 12; // 12, 13: root and fifth
const CH_SIREN: usize = 14;
const CH_REVERSE: usize = 15;
const CHANNELS: usize = 16;
const DRUM_CHANNELS: [usize; 4] = [CH_KICK, CH_SNARE, CH_GHOST, CH_HAT];

const BAR: usize = 16;
const ROWS: usize = 4 * BAR;

const C: u8 = 0;
const D: u8 = 2;
const DS: u8 = 3;
const E: u8 = 4;
const FS: u8 = 6;
const G: u8 = 7;
const A: u8 = 9;
const B: u8 = 11;

/// A bar's chord: the pad's (and skank's) triad, the stab's root and fifth, and the dub
/// bass phrase (row, length, pitch class, octave).
#[derive(Clone, Copy)]
struct Chord {
    triad: [(u8, u8); 3],
    stab: [(u8, u8); 2],
    bass: &'static [(usize, usize, u8, u8)],
}

const PROG: [Chord; 4] = [
    // Em
    Chord {
        triad: [(E, 4), (G, 4), (B, 4)],
        stab: [(E, 4), (B, 4)],
        bass: &[(0, 6, E, 3), (6, 2, G, 3), (8, 6, E, 3), (14, 2, D, 3)],
    },
    // C
    Chord {
        triad: [(E, 4), (G, 4), (C, 5)],
        stab: [(C, 4), (G, 4)],
        bass: &[(0, 6, C, 3), (6, 2, E, 3), (8, 4, G, 3), (12, 4, C, 3)],
    },
    // Am
    Chord {
        triad: [(E, 4), (A, 4), (C, 5)],
        stab: [(A, 3), (E, 4)],
        bass: &[(0, 6, A, 2), (6, 2, C, 3), (8, 6, A, 2), (14, 2, B, 2)],
    },
    // B7
    Chord {
        triad: [(DS, 4), (FS, 4), (A, 4)],
        stab: [(B, 3), (FS, 4)],
        bass: &[(0, 8, B, 2), (8, 4, FS, 3), (12, 4, DS, 3)],
    },
];

#[derive(Clone, Copy)]
enum Fx {
    None,
    /// Qxx: retrigger every x ticks
    Roll(u8),
    /// SDx: delay the hit x ticks
    Late(u8),
    /// a sixteenth-note triplet over this row and the next (Q04, then SD2 on the next row)
    Triplet,
}

const K: u8 = 0;
const S: u8 = 1;
const GH: u8 = 2;

/// A chop: one bar of hits (row, drum, volume, semitones up, effect).
type Chop = &'static [(usize, u8, u8, u8, Fx)];

const CHOPS: [Chop; 9] = [
    // 0: the main roll
    &[
        (0, K, 60, 0, Fx::None),
        (2, K, 50, 0, Fx::None),
        (4, S, 56, 0, Fx::None),
        (7, GH, 18, 0, Fx::None),
        (9, GH, 16, 0, Fx::None),
        (10, K, 54, 0, Fx::None),
        (12, S, 56, 0, Fx::None),
        (15, GH, 18, 0, Fx::None),
    ],
    // 1: the roll, answered
    &[
        (0, K, 60, 0, Fx::None),
        (2, K, 50, 0, Fx::None),
        (4, S, 56, 0, Fx::None),
        (7, GH, 18, 0, Fx::None),
        (9, GH, 16, 0, Fx::None),
        (10, K, 54, 0, Fx::None),
        (12, S, 56, 0, Fx::None),
        (14, GH, 20, 0, Fx::None),
        (15, S, 32, 0, Fx::None),
    ],
    // 2: half-time
    &[
        (0, K, 60, 0, Fx::None),
        (8, S, 58, 0, Fx::None),
        (11, GH, 16, 0, Fx::None),
        (14, GH, 18, 0, Fx::None),
    ],
    // 3: stutter
    &[
        (0, K, 60, 0, Fx::None),
        (4, S, 56, 0, Fx::None),
        (5, S, 36, 0, Fx::None),
        (6, S, 30, 0, Fx::None),
        (8, K, 54, 0, Fx::None),
        (10, K, 50, 0, Fx::None),
        (12, S, 54, 0, Fx::Roll(3)),
        (14, S, 40, 0, Fx::None),
    ],
    // 4: pitched-up run
    &[
        (0, K, 60, 0, Fx::None),
        (4, S, 56, 0, Fx::None),
        (6, GH, 18, 0, Fx::None),
        (8, K, 54, 0, Fx::None),
        (10, S, 44, 3, Fx::None),
        (12, S, 50, 5, Fx::None),
        (14, S, 56, 7, Fx::None),
    ],
    // 5: a gap, and a late snare
    &[
        (0, K, 60, 0, Fx::None),
        (4, S, 56, 0, Fx::None),
        (7, GH, 18, 0, Fx::None),
        (12, S, 56, 0, Fx::Late(3)),
        (15, GH, 18, 0, Fx::None),
    ],
    // 6: kicks
    &[
        (0, K, 60, 0, Fx::None),
        (2, K, 50, 0, Fx::None),
        (4, S, 56, 0, Fx::None),
        (6, K, 44, 0, Fx::None),
        (8, K, 54, 0, Fx::None),
        (10, K, 50, 0, Fx::None),
        (12, S, 56, 0, Fx::None),
        (14, K, 44, 0, Fx::None),
    ],
    // 7: fill
    &[
        (0, S, 50, 0, Fx::None),
        (2, S, 40, 0, Fx::None),
        (4, S, 54, 0, Fx::None),
        (5, GH, 20, 0, Fx::None),
        (6, S, 44, 0, Fx::None),
        (8, S, 40, 2, Fx::Triplet),
        (10, S, 46, 4, Fx::Triplet),
        (12, S, 52, 7, Fx::Triplet),
        (14, S, 58, 12, Fx::Roll(3)),
    ],
    // 8: doubled snare, one an octave up
    &[
        (0, K, 60, 0, Fx::None),
        (4, S, 56, 0, Fx::None),
        (6, GH, 18, 0, Fx::None),
        (7, S, 40, 0, Fx::None),
        (10, K, 54, 0, Fx::None),
        (12, S, 56, 0, Fx::None),
        (13, S, 36, 12, Fx::None),
        (15, GH, 18, 0, Fx::None),
    ],
];

#[derive(Clone, Copy)]
struct Parts {
    /// the chop for each bar, or none
    chops: Option<[usize; 4]>,
    ride: bool,
    hats: bool,
    sub: bool,
    pad: bool,
    skank: bool,
    /// ragga stabs: on the first beat, and answered in the third bar
    stabs: bool,
    /// the siren over the first two bars
    siren: bool,
    /// a reverse cymbal swelling over the last bar
    reverse: bool,
    /// the break through a filter: Zxx at the start and end of the pattern
    muffle: Option<(u8, u8)>,
    /// the last pattern: the Em rings out after one bar
    end: bool,
}

const NONE: Parts = Parts {
    chops: None,
    ride: false,
    hats: false,
    sub: false,
    pad: false,
    skank: false,
    stabs: false,
    siren: false,
    reverse: false,
    muffle: None,
    end: false,
};

/// A note with a note-off at its end, unless something already sits there.
fn note(p: &mut Pattern, row: usize, ch: usize, len: usize, (note, inst, vol): (u8, u8, u8)) {
    put(p, row, ch, note, inst, vol);
    let end = row + len;
    if end < p.rows && p.cell(end, ch).note == NOTE_NONE {
        put(p, end, ch, NOTE_OFF, 0, VOL_NONE);
    }
}

fn chop(p: &mut Pattern, at: usize, c: Chop) {
    for &(r, drum, vol, up, fx) in c {
        let (ch, inst) = match drum {
            K => (CH_KICK, KICK),
            S => (CH_SNARE, SNARE),
            _ => (CH_GHOST, SNARE),
        };
        let note = n(C, 5) + up;
        put(p, at + r, ch, note, inst, vol);
        match fx {
            Fx::Roll(x) => put_fx(p, at + r, ch, b'Q', x),
            Fx::Late(x) => put_fx(p, at + r, ch, b'S', 0xD0 | x),
            Fx::Triplet => {
                put_fx(p, at + r, ch, b'Q', 4);
                put(p, at + r + 1, ch, note, inst, vol);
                put_fx(p, at + r + 1, ch, b'S', 0xD2);
            }
            Fx::None => {}
        }
    }
}

fn pattern(x: Parts) -> Pattern {
    let mut p = Pattern::new(ROWS, CHANNELS);
    let c5 = n(C, 5);
    let bars = if x.end { 1 } else { 4 };
    for (bar, chord) in PROG.iter().enumerate().take(bars) {
        let at = bar * BAR;
        if let Some(chops) = x.chops {
            chop(&mut p, at, CHOPS[chops[bar]]);
        }
        if x.ride {
            for r in (0..BAR).step_by(2) {
                let vol = if r % 4 == 0 { 28 } else { 18 };
                put(&mut p, at + r, CH_RIDE, c5, RIDE, vol);
            }
        }
        if x.hats {
            for r in [1, 3, 6, 9, 11, 13] {
                put(&mut p, at + r, CH_HAT, c5, HAT, 14 + (r % 3) as u8 * 4);
            }
        }
        if x.sub {
            for &(r, len, pc, oct) in chord.bass {
                note(&mut p, at + r, CH_SUB, len, (n(pc, oct), SUB, 54));
            }
        }
        if x.pad {
            for (i, (pc, oct)) in chord.triad.iter().enumerate() {
                put(&mut p, at, CH_PAD + i, n(*pc, *oct), PAD, 26);
            }
        }
        if x.skank {
            for r in [4, 12] {
                for (i, (pc, oct)) in chord.triad.iter().enumerate() {
                    note(
                        &mut p,
                        at + r,
                        CH_SKANK + i,
                        2,
                        (n(*pc, oct + 1), SKANK, 32),
                    );
                }
            }
        }
        if x.stabs && (bar == 0 || bar == 2) {
            let r = if bar == 0 { 0 } else { 10 };
            for (i, (pc, oct)) in chord.stab.iter().enumerate() {
                put(&mut p, at + r, CH_STAB + i, n(*pc, *oct), STAB, 44);
            }
        }
    }
    if x.siren {
        note(&mut p, 0, CH_SIREN, 2 * BAR, (n(B, 5), SIREN, 30));
    }
    if x.reverse {
        put(&mut p, 3 * BAR, CH_REVERSE, c5, REVERSE, 40);
        put(&mut p, ROWS - 1, CH_REVERSE, NOTE_OFF, 0, VOL_NONE);
    }
    if let Some((z0, z1)) = x.muffle {
        // the filter moves one step a beat; cells with an effect of their own keep it, and
        // the last value lands on the last free row
        for beat in 0..bars * 4 {
            let z =
                z0 as i32 + (z1 as i32 - z0 as i32) * beat as i32 / (bars * 4 - 1).max(1) as i32;
            for ch in DRUM_CHANNELS {
                if p.cell(beat * 4, ch).effect == 0 {
                    put_fx(&mut p, beat * 4, ch, b'Z', z as u8);
                }
            }
        }
        for ch in DRUM_CHANNELS {
            if let Some(r) = (0..ROWS).rev().find(|&r| p.cell(r, ch).effect == 0) {
                put_fx(&mut p, r, ch, b'Z', z1);
            }
        }
    }
    if x.end {
        // one more kick, the bass and the Em chord left to ring out in the echoes
        let at = BAR;
        put(&mut p, at, CH_KICK, c5, KICK, 60);
        put_fx(&mut p, at, CH_KICK, b'Z', 0x40);
        put(&mut p, at, CH_SUB, n(E, 3), SUB, 56);
        for (i, (pc, oct)) in PROG[0].triad.iter().enumerate() {
            put(&mut p, at, CH_PAD + i, n(*pc, *oct), PAD, 32);
        }
        for (i, (pc, oct)) in PROG[0].stab.iter().enumerate() {
            put(&mut p, at, CH_STAB + i, n(*pc, *oct), STAB, 44);
        }
        for ch in [CH_SNARE, CH_GHOST, CH_HAT, CH_RIDE, CH_SIREN] {
            put(&mut p, at, ch, NOTE_OFF, 0, VOL_NONE);
        }
        put(&mut p, at + 12, CH_SUB, NOTE_OFF, 0, VOL_NONE);
        for ch in CH_PAD..CH_PAD + 3 {
            put(&mut p, at + 32, ch, NOTE_OFF, 0, VOL_NONE);
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Underpass".into();
    s.tempo = 165;
    s.speed = 6;
    s.mix_volume = 1.0;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_SNARE, "Snare"),
            (CH_GHOST, "Ghost"),
            (CH_HAT, "Hat"),
            (CH_RIDE, "Ride"),
            (CH_SUB, "Sub"),
            (CH_PAD, "Pad"),
            (CH_SKANK, "Skank"),
            (CH_STAB, "Stab"),
            (CH_SIREN, "Siren"),
            (CH_REVERSE, "Reverse"),
        ],
    );
    s.instruments = vec![
        jungle::kick(),
        jungle::snare(),
        jungle::hat(),
        jungle::ride(),
        dnb::sub(),
        dnb::atmos_pad(),
        jungle::skank(),
        jungle::ragga_stab(),
        jungle::siren(),
        jungle::reverse_cymbal(),
    ];
    for (i, d, r) in [
        (SNARE, 0.08, 0.2),
        (RIDE, 0.05, 0.25),
        (PAD, 0.0, 0.6),
        (SKANK, 0.45, 0.3),
        (STAB, 0.55, 0.35),
        (SIREN, 0.5, 0.35),
        (REVERSE, 0.0, 0.3),
    ] {
        s.instruments[i as usize - 1].delay_send = d;
        s.instruments[i as usize - 1].reverb_send = r;
    }
    // dub echo on the dotted eighth, a dark room
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.55,
        delay_tone: 0.35,
        delay_level: 0.65,
        reverb_size: 0.7,
        reverb_damp: 0.6,
        reverb_level: 0.55,
        duck_source: KICK,
        duck_release: 0.12,
    };
    // the kick cuts a little room in the pad and the bass
    for (i, duck) in [(PAD, 0.3), (SUB, 0.2)] {
        s.instruments[i as usize - 1].duck = duck;
    }
    for (ch, pan) in [
        (CH_GHOST, 0.1),
        (CH_HAT, 0.3),
        (CH_RIDE, -0.25),
        (CH_PAD, -0.4),
        (CH_PAD + 2, 0.4),
        (CH_SKANK, 0.3),
        (CH_SKANK + 1, 0.35),
        (CH_SKANK + 2, 0.4),
        (CH_STAB, -0.2),
        (CH_STAB + 1, -0.3),
        (CH_SIREN, 0.15),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let run = |chops| Parts {
        chops: Some(chops),
        ride: true,
        sub: true,
        skank: true,
        ..NONE
    };

    s.patterns = vec![
        // intro: the pad and the siren, then the break, muffled and opening
        Parts {
            pad: true,
            siren: true,
            ..NONE
        },
        Parts {
            pad: true,
            skank: true,
            reverse: true,
            ..NONE
        },
        Parts {
            chops: Some([0, 1, 0, 1]),
            muffle: Some((0x08, 0x24)),
            pad: true,
            skank: true,
            ..NONE
        },
        Parts {
            chops: Some([0, 1, 0, 7]),
            muffle: Some((0x26, 0x40)),
            pad: true,
            skank: true,
            reverse: true,
            ..NONE
        },
        // first run
        Parts {
            stabs: true,
            ..run([0, 1, 0, 3])
        },
        run([0, 4, 1, 6]),
        run([0, 1, 8, 5]),
        Parts {
            hats: true,
            ..run([6, 0, 4, 7])
        },
        Parts {
            hats: true,
            ..run([0, 1, 0, 3])
        },
        Parts {
            hats: true,
            ..run([5, 1, 8, 4])
        },
        Parts {
            hats: true,
            ..run([0, 6, 1, 3])
        },
        Parts {
            hats: true,
            reverse: true,
            ..run([0, 1, 4, 7])
        },
        // half-time, the siren wailing
        Parts {
            siren: true,
            pad: true,
            ..run([2, 2, 2, 5])
        },
        Parts {
            pad: true,
            ..run([2, 2, 2, 3])
        },
        Parts {
            siren: true,
            pad: true,
            ..run([2, 2, 2, 5])
        },
        Parts {
            pad: true,
            reverse: true,
            ..run([2, 2, 3, 7])
        },
        // second run, with the stabs
        Parts {
            stabs: true,
            pad: true,
            ..run([0, 1, 0, 3])
        },
        Parts {
            pad: true,
            hats: true,
            ..run([0, 4, 8, 6])
        },
        Parts {
            stabs: true,
            pad: true,
            hats: true,
            ..run([5, 1, 0, 4])
        },
        Parts {
            pad: true,
            hats: true,
            ..run([6, 0, 8, 7])
        },
        Parts {
            stabs: true,
            hats: true,
            ..run([0, 1, 3, 1])
        },
        Parts {
            hats: true,
            ..run([0, 4, 5, 3])
        },
        Parts {
            stabs: true,
            hats: true,
            ..run([8, 1, 6, 4])
        },
        Parts {
            hats: true,
            reverse: true,
            ..run([0, 3, 1, 7])
        },
        // breakdown: the bass and the pad, echoes, the siren
        Parts {
            sub: true,
            pad: true,
            stabs: true,
            ..NONE
        },
        Parts {
            sub: true,
            pad: true,
            siren: true,
            ..NONE
        },
        Parts {
            sub: true,
            pad: true,
            skank: true,
            stabs: true,
            ride: true,
            ..NONE
        },
        Parts {
            sub: true,
            pad: true,
            skank: true,
            ride: true,
            reverse: true,
            ..NONE
        },
        // last run, the busiest
        Parts {
            stabs: true,
            pad: true,
            hats: true,
            ..run([0, 4, 1, 3])
        },
        Parts {
            pad: true,
            hats: true,
            ..run([6, 8, 5, 4])
        },
        Parts {
            stabs: true,
            pad: true,
            hats: true,
            ..run([0, 3, 8, 7])
        },
        Parts {
            siren: true,
            hats: true,
            ..run([2, 2, 4, 3])
        },
        Parts {
            stabs: true,
            hats: true,
            ..run([0, 1, 6, 4])
        },
        Parts {
            hats: true,
            ..run([5, 8, 3, 7])
        },
        Parts {
            stabs: true,
            pad: true,
            hats: true,
            ..run([0, 4, 0, 3])
        },
        Parts {
            pad: true,
            hats: true,
            ..run([6, 1, 8, 4])
        },
        Parts {
            stabs: true,
            pad: true,
            hats: true,
            ..run([0, 3, 5, 6])
        },
        Parts {
            pad: true,
            hats: true,
            reverse: true,
            ..run([8, 4, 3, 7])
        },
        // outro: the break closes up again, the pad and the siren stay
        Parts {
            pad: true,
            muffle: Some((0x40, 0x24)),
            ..run([0, 1, 0, 1])
        },
        Parts {
            chops: Some([0, 1, 2, 2]),
            muffle: Some((0x22, 0x08)),
            pad: true,
            siren: true,
            ..NONE
        },
        Parts { end: true, ..NONE },
    ]
    .into_iter()
    .map(pattern)
    .collect();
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
        let song = demo_song();
        let hanging = super::super::demo::notes_left_hanging(&song);
        assert!(hanging.is_empty(), "{hanging:?}");
        let samples = render_song(Arc::new(song), 44100, 6.0, &Progress::default()).unwrap();
        let secs = samples.len() as f32 / 2.0 / 44100.0;
        let peak = samples.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        let rms: Vec<String> = samples
            .chunks(44100 * 2 * 10)
            .map(|c| {
                format!(
                    "{:.3}",
                    (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()
                )
            })
            .collect();
        println!(
            "Underpass: {secs:.1}s peak {peak:.2} rms per 10s: {}",
            rms.join(" ")
        );
        assert!(secs > 220.0 && secs < 260.0, "length {secs}");
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
