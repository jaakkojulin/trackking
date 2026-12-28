//! "Basement Hours": deep house at 124 BPM in the style of the late-80s records, on the House
//! presets with an M1-style piano and a TB-303-style acid line as guests. Four to the floor
//! under swung hats, shaker and congas, a warm syncopated bass, minor-ninth chords stabbed on
//! a mellow electric piano on the offbeats, a string pad that breathes with
//! the kick, and a small two-bar piano hook.
//!
//! Arrangement (64-row patterns of four bars, F minor, Fm9 – E♭maj9 – D♭maj9 – Cm9, the
//! eighth bar turning on C7♭9): intro (drums build up) · the groove (bass and piano stabs) ·
//! the groove with strings · breakdown (held chords, the acid line creeping in) · build ·
//! main section (piano hook and acid) · outro, stripped back to the drums.
//!
//! Feel: song swing 56% on sixteenths, shared by every part; the piano stabs on the eighth
//! offbeats, which swing leaves in place.
//! The kick ducks the strings, piano and bass a little.

use super::demo::{n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{classic2, house};

// instruments (1-based)
const KICK: u8 = 1;
const CLAP: u8 = 2;
const RIM: u8 = 3;
const HAT: u8 = 4;
const OPEN_HAT: u8 = 5;
const SHAKER: u8 = 6;
const CONGA: u8 = 7;
const BASS: u8 = 8;
const EPIANO: u8 = 9;
const PAD: u8 = 10;
const PIANO: u8 = 11;
const ACID: u8 = 12;

const CH_KICK: usize = 0;
const CH_CLAP: usize = 1;
const CH_RIM: usize = 2;
const CH_HAT: usize = 3;
const CH_OPEN: usize = 4;
const CH_SHAKER: usize = 5;
const CH_CONGA: usize = 6;
const CH_BASS: usize = 7;
const CH_EP: usize = 8; // 8..12
const CH_PAD: usize = 12; // 12..15
const CH_HOOK: usize = 15; // 15, 16: the hook and its lower octave
const CH_ACID: usize = 17;
const CHANNELS: usize = 18;

const BAR: usize = 16;
const ROWS: usize = 4 * BAR;

const C: u8 = 0;
const DB: u8 = 1;
const D: u8 = 2;
const EB: u8 = 3;
const E: u8 = 4;
const F: u8 = 5;
const G: u8 = 7;
const AB: u8 = 8;
const BB: u8 = 10;

/// A bar's harmony: the bass's root and fifth, and a four-note rootless voicing for the
/// electric piano (the strings take its lower three notes).
#[derive(Clone, Copy)]
struct Chord {
    root: u8,
    fifth: u8,
    voicing: [(u8, u8); 4],
}

/// Fm9 – E♭maj9 – D♭maj9 – Cm9 · Fm9 – E♭maj9 – D♭maj9 – C7♭9
const PROG: [Chord; 8] = [
    Chord {
        root: F,
        fifth: C,
        voicing: [(AB, 4), (C, 5), (EB, 5), (G, 5)],
    },
    Chord {
        root: EB,
        fifth: BB,
        voicing: [(G, 4), (BB, 4), (D, 5), (F, 5)],
    },
    Chord {
        root: DB,
        fifth: AB,
        voicing: [(F, 4), (AB, 4), (C, 5), (EB, 5)],
    },
    Chord {
        root: C,
        fifth: G,
        voicing: [(EB, 4), (G, 4), (BB, 4), (D, 5)],
    },
    Chord {
        root: F,
        fifth: C,
        voicing: [(AB, 4), (C, 5), (EB, 5), (G, 5)],
    },
    Chord {
        root: EB,
        fifth: BB,
        voicing: [(G, 4), (BB, 4), (D, 5), (F, 5)],
    },
    Chord {
        root: DB,
        fifth: AB,
        voicing: [(F, 4), (AB, 4), (C, 5), (EB, 5)],
    },
    Chord {
        root: C,
        fifth: G,
        voicing: [(E, 4), (G, 4), (BB, 4), (DB, 5)],
    },
];

/// (row, length in rows, pitch class, octave)
type Notes = &'static [(usize, usize, u8, u8)];

/// The hook: two bars that answer each other, returning every two bars.
const HOOK: [Notes; 2] = [
    &[
        (0, 2, AB, 5),
        (3, 2, C, 6),
        (6, 3, EB, 6),
        (10, 2, C, 6),
        (13, 3, BB, 5),
    ],
    &[(2, 2, G, 5), (5, 3, BB, 5), (10, 2, AB, 5), (13, 3, F, 5)],
];

/// The acid line, two bars of sixteenths: (row, pitch class, octave, slides into the next).
const ACID_LINE: [&[(usize, u8, u8, bool)]; 2] = [
    &[
        (0, F, 3, false),
        (2, F, 4, false),
        (3, F, 3, true),
        (4, AB, 3, false),
        (6, C, 4, true),
        (7, EB, 4, false),
        (8, F, 3, false),
        (9, F, 3, false),
        (11, BB, 3, true),
        (12, C, 4, true),
        (13, AB, 3, false),
        (14, F, 3, false),
    ],
    &[
        (0, F, 3, false),
        (1, F, 3, true),
        (2, F, 4, false),
        (4, EB, 4, true),
        (5, C, 4, false),
        (6, AB, 3, false),
        (8, F, 3, true),
        (9, G, 3, true),
        (10, AB, 3, false),
        (12, C, 4, false),
        (13, F, 4, true),
        (14, EB, 4, false),
    ],
];

#[derive(Clone, Copy)]
struct Parts {
    kick: bool,
    clap: bool,
    hats: bool,
    open_hat: bool,
    shaker: bool,
    conga: bool,
    rim: bool,
    bass: bool,
    /// electric piano stabs
    stabs: bool,
    /// electric piano holding each chord (breakdown)
    held: bool,
    pad: bool,
    hook: bool,
    /// the hook an octave lower as well
    hook_low: bool,
    acid: bool,
    /// acid filter, Zxx at the start and end of the pattern (0x40 = as the preset)
    acid_z: (u8, u8),
    /// which half of the eight-bar progression: bars 0–3 or 4–7
    half: usize,
    /// a rimshot and conga fill over the last bar
    fill: bool,
    /// the last pattern: the music stops after two bars, a last chord rings out
    end: bool,
}

const NONE: Parts = Parts {
    kick: false,
    clap: false,
    hats: false,
    open_hat: false,
    shaker: false,
    conga: false,
    rim: false,
    bass: false,
    stabs: false,
    held: false,
    pad: false,
    hook: false,
    hook_low: false,
    acid: false,
    acid_z: (0x40, 0x40),
    half: 0,
    fill: false,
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

/// Stab rhythms on the eighth offbeats, alternating bar by bar: (row, length, volume).
const STABS: [&[(usize, usize, u8)]; 2] = [
    &[(2, 2, 44), (6, 2, 40), (10, 2, 42), (14, 2, 38)],
    &[(2, 2, 44), (6, 2, 40), (10, 4, 42)],
];

/// The bass: syncopated around the kick. (row, length, which note, volume): 0 = root,
/// 1 = fifth, 2 = root an octave up.
const BASS_LINE: [&[(usize, usize, u8, u8)]; 2] = [
    &[
        (0, 2, 0, 50),
        (3, 2, 0, 56),
        (6, 2, 1, 46),
        (10, 2, 0, 54),
        (13, 2, 2, 44),
    ],
    &[
        (0, 2, 0, 50),
        (3, 3, 0, 56),
        (7, 2, 2, 42),
        (10, 2, 1, 50),
        (14, 2, 0, 46),
    ],
];

/// Congas, two bars: (row, pitch class, octave, volume): G-4 low, C-5 mid, D-5 slap.
const CONGAS: [&[(usize, u8, u8, u8)]; 2] = [
    &[
        (3, G, 4, 40),
        (6, C, 5, 34),
        (10, G, 4, 36),
        (11, C, 5, 26),
        (14, D, 5, 38),
    ],
    &[
        (2, C, 5, 30),
        (6, G, 4, 40),
        (7, C, 5, 28),
        (10, D, 5, 36),
        (13, G, 4, 34),
    ],
];

fn pattern(x: Parts) -> Pattern {
    let mut p = Pattern::new(ROWS, CHANNELS);
    let c5 = n(C, 5);
    let bars = if x.end { 2 } else { 4 };
    for bar in 0..bars {
        let at = bar * BAR;
        let chord = PROG[x.half * 4 + bar];
        let fill_bar = x.fill && bar == 3;
        if x.kick {
            for beat in 0..4 {
                put(&mut p, at + beat * 4, CH_KICK, c5, KICK, 60);
            }
        }
        if x.clap {
            put(&mut p, at + 4, CH_CLAP, c5, CLAP, 44);
            put(&mut p, at + 12, CH_CLAP, c5, CLAP, 46);
        }
        if x.hats {
            for r in 0..BAR {
                // the offbeat open hat takes the eighth's own step
                if x.open_hat && r % 4 == 2 {
                    continue;
                }
                let vol = [28, 14, 22, 18][r % 4];
                put(&mut p, at + r, CH_HAT, c5, HAT, vol);
            }
        }
        if x.open_hat {
            for beat in 0..4 {
                put(&mut p, at + beat * 4 + 2, CH_OPEN, c5, OPEN_HAT, 34);
            }
        }
        if x.shaker {
            for r in 0..BAR {
                let vol = [22, 12, 17, 13][r % 4];
                put(&mut p, at + r, CH_SHAKER, c5, SHAKER, vol);
            }
        }
        if x.conga && !fill_bar {
            for &(r, pc, oct, vol) in CONGAS[bar % 2] {
                put(&mut p, at + r, CH_CONGA, n(pc, oct), CONGA, vol);
            }
        }
        if x.rim && !fill_bar && bar % 2 == 1 {
            put(&mut p, at + 7, CH_RIM, c5, RIM, 30);
            put(&mut p, at + 14, CH_RIM, c5, RIM, 26);
        }
        if fill_bar {
            for (i, r) in [8, 10, 11, 13, 14, 15].into_iter().enumerate() {
                put(&mut p, at + r, CH_RIM, c5, RIM, 24 + 4 * i as u8);
            }
            for (r, pc) in [(9, D), (12, C), (15, G)] {
                put(
                    &mut p,
                    at + r,
                    CH_CONGA,
                    n(pc, if pc == G { 4 } else { 5 }),
                    CONGA,
                    40,
                );
            }
        }
        if x.bass {
            for &(r, len, which, vol) in BASS_LINE[bar % 2] {
                let pitch = match which {
                    0 => n(chord.root, 3),
                    1 => n(chord.fifth, if chord.fifth < chord.root { 4 } else { 3 }),
                    _ => n(chord.root, 4),
                };
                note(&mut p, at + r, CH_BASS, len, (pitch, BASS, vol));
            }
        }
        if x.stabs {
            for &(r, len, vol) in STABS[bar % 2] {
                for (i, (pc, oct)) in chord.voicing.iter().enumerate() {
                    // the top note a little softer, the lowest a little firmer
                    let v = vol + [2, 0, 0, 0][i] - [0, 0, 0, 4][i];
                    note(&mut p, at + r, CH_EP + i, len, (n(*pc, *oct), EPIANO, v));
                }
            }
        }
        if x.held {
            for (i, (pc, oct)) in chord.voicing.iter().enumerate() {
                note(&mut p, at, CH_EP + i, 14, (n(*pc, *oct), EPIANO, 36));
            }
        }
        if x.pad {
            for (i, (pc, oct)) in chord.voicing.iter().take(3).enumerate() {
                put(&mut p, at, CH_PAD + i, n(*pc, *oct), PAD, 34);
            }
        }
        if x.hook {
            for &(r, len, pc, oct) in HOOK[bar % 2] {
                note(&mut p, at + r, CH_HOOK, len, (n(pc, oct), PIANO, 44));
                if x.hook_low {
                    note(
                        &mut p,
                        at + r,
                        CH_HOOK + 1,
                        len,
                        (n(pc, oct - 1), PIANO, 30),
                    );
                }
            }
        }
        if x.acid {
            let line = ACID_LINE[bar % 2];
            for (k, &(r, pc, oct, slide)) in line.iter().enumerate() {
                let accent = r % 4 == 0 || r == 14;
                put(
                    &mut p,
                    at + r,
                    CH_ACID,
                    n(pc, oct),
                    ACID,
                    if accent { 44 } else { 32 },
                );
                // a note that doesn't slide is cut just before the next, so the next restarts
                let next = line.get(k + 1).map_or(BAR, |l| l.0);
                if !slide {
                    let last = at + next - 1;
                    if next - r == 1 {
                        put_fx(&mut p, last, CH_ACID, b'S', 0xC4);
                    } else {
                        put(&mut p, last, CH_ACID, NOTE_OFF, 0, VOL_NONE);
                    }
                }
            }
        }
    }
    if x.acid {
        // the filter moves smoothly across the pattern, one step a beat
        let (z0, z1) = (x.acid_z.0 as i32, x.acid_z.1 as i32);
        for beat in 0..bars * 4 {
            let r = beat * 4;
            if p.cell(r, CH_ACID).effect == 0 {
                let z = z0 + (z1 - z0) * beat as i32 / (bars * 4 - 1).max(1) as i32;
                put_fx(&mut p, r, CH_ACID, b'Z', z as u8);
            }
        }
    }
    if x.end {
        // one more kick, and the Fm9 chord left to ring out in the echoes
        let at = 2 * BAR;
        put(&mut p, at, CH_KICK, c5, KICK, 60);
        put(&mut p, at, CH_BASS, n(F, 3), BASS, 50);
        for (i, (pc, oct)) in PROG[0].voicing.iter().enumerate() {
            put(&mut p, at, CH_EP + i, n(*pc, *oct), EPIANO, 42);
        }
        for (i, (pc, oct)) in PROG[0].voicing.iter().take(3).enumerate() {
            put(&mut p, at, CH_PAD + i, n(*pc, *oct), PAD, 40);
        }
        for ch in [
            CH_CLAP, CH_HAT, CH_OPEN, CH_SHAKER, CH_CONGA, CH_RIM, CH_HOOK, CH_ACID,
        ] {
            put(&mut p, at, ch, NOTE_OFF, 0, VOL_NONE);
        }
        put(&mut p, at + 6, CH_BASS, NOTE_OFF, 0, VOL_NONE);
        for ch in (CH_EP..CH_EP + 4).chain(CH_PAD..CH_PAD + 3) {
            put(&mut p, at + 24, ch, NOTE_OFF, 0, VOL_NONE);
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Basement Hours".into();
    s.tempo = 124;
    s.speed = 6;
    s.mix_volume = 1.0;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_CLAP, "Clap"),
            (CH_RIM, "Rim"),
            (CH_HAT, "Hat"),
            (CH_OPEN, "Open Hat"),
            (CH_SHAKER, "Shaker"),
            (CH_CONGA, "Conga"),
            (CH_BASS, "Bass"),
            (CH_EP, "E.Piano"),
            (CH_PAD, "Strings"),
            (CH_HOOK, "Hook"),
            (CH_ACID, "Acid"),
        ],
    );
    s.instruments = vec![
        house::kick(),
        house::clap(),
        house::rim(),
        house::hat(),
        house::open_hat(),
        house::shaker(),
        house::conga(),
        house::deep_bass(),
        house::deep_epiano(),
        house::deep_pad(),
        classic2::m1_house_piano(),
        classic2::tb_squelch(),
    ];
    for (i, d, r) in [
        (CLAP, 0.05, 0.22),
        (RIM, 0.2, 0.2),
        (CONGA, 0.05, 0.18),
        (EPIANO, 0.22, 0.3),
        (PAD, 0.0, 0.45),
        (PIANO, 0.3, 0.3),
        (ACID, 0.25, 0.12),
    ] {
        s.instruments[i as usize - 1].delay_send = d;
        s.instruments[i as usize - 1].reverb_send = r;
    }
    // the kick breathes through the strings, piano and bass
    for (i, duck) in [(PAD, 0.35), (EPIANO, 0.3), (BASS, 0.25), (PIANO, 0.15)] {
        s.instruments[i as usize - 1].duck = duck;
    }
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.35,
        delay_tone: 0.45,
        delay_level: 0.55,
        reverb_size: 0.75,
        reverb_damp: 0.5,
        reverb_level: 0.6,
        duck_source: KICK,
        duck_release: 0.18,
    };
    // the groove: a light shuffle on the sixteenths that every part shares; the stabs sit
    // on the eighths, where swing moves nothing, so the shuffle comes from the percussion
    s.swing = 0.56;
    for (ch, pan) in [
        (CH_RIM, 0.25),
        (CH_HAT, 0.15),
        (CH_OPEN, -0.15),
        (CH_SHAKER, -0.35),
        (CH_CONGA, 0.35),
        (CH_EP, -0.25),
        (CH_EP + 1, -0.1),
        (CH_EP + 2, 0.1),
        (CH_EP + 3, 0.25),
        (CH_PAD, -0.4),
        (CH_PAD + 2, 0.4),
        (CH_HOOK, 0.2),
        (CH_HOOK + 1, -0.2),
        (CH_ACID, -0.1),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let drums = Parts {
        kick: true,
        clap: true,
        hats: true,
        open_hat: true,
        shaker: true,
        conga: true,
        rim: true,
        ..NONE
    };
    let groove = |half| Parts {
        bass: true,
        stabs: true,
        half,
        ..drums
    };
    let strings = |half| Parts {
        pad: true,
        ..groove(half)
    };
    let main = |half, z: (u8, u8)| Parts {
        hook: true,
        acid: true,
        acid_z: z,
        ..strings(half)
    };

    s.patterns = vec![
        // intro: the drums arrive one by one
        Parts {
            kick: true,
            hats: true,
            ..NONE
        },
        Parts {
            kick: true,
            hats: true,
            open_hat: true,
            clap: true,
            half: 1,
            ..NONE
        },
        Parts {
            rim: false,
            ..drums
        },
        Parts {
            fill: true,
            half: 1,
            ..drums
        },
        // the groove: bass and piano stabs
        groove(0),
        groove(1),
        groove(0),
        Parts {
            fill: true,
            ..groove(1)
        },
        // with strings
        strings(0),
        strings(1),
        strings(0),
        Parts {
            fill: true,
            ..strings(1)
        },
        // breakdown: held chords over the strings, the acid line creeping in
        Parts {
            held: true,
            pad: true,
            shaker: true,
            ..NONE
        },
        Parts {
            held: true,
            pad: true,
            shaker: true,
            acid: true,
            acid_z: (0x14, 0x20),
            half: 1,
            ..NONE
        },
        Parts {
            held: true,
            pad: true,
            conga: true,
            shaker: true,
            acid: true,
            acid_z: (0x20, 0x2C),
            ..NONE
        },
        Parts {
            held: true,
            pad: true,
            conga: true,
            shaker: true,
            acid: true,
            acid_z: (0x2C, 0x34),
            fill: true,
            half: 1,
            ..NONE
        },
        // build: the kick returns under the stabs, the acid still opening
        Parts {
            kick: true,
            hats: true,
            stabs: true,
            pad: true,
            acid: true,
            acid_z: (0x34, 0x3A),
            ..NONE
        },
        Parts {
            kick: true,
            hats: true,
            open_hat: true,
            clap: true,
            stabs: true,
            pad: true,
            acid: true,
            acid_z: (0x3A, 0x40),
            fill: true,
            half: 1,
            ..NONE
        },
        // main: the piano hook and the acid line over everything
        main(0, (0x40, 0x48)),
        main(1, (0x48, 0x44)),
        main(0, (0x44, 0x50)),
        Parts {
            fill: true,
            ..main(1, (0x50, 0x40))
        },
        // the hook in octaves, the acid resting
        Parts {
            hook_low: true,
            acid: false,
            ..main(0, (0x40, 0x40))
        },
        Parts {
            hook_low: true,
            acid: false,
            fill: true,
            ..main(1, (0x40, 0x40))
        },
        // everything, the acid at its brightest
        Parts {
            hook_low: true,
            ..main(0, (0x48, 0x58))
        },
        Parts {
            hook_low: true,
            fill: true,
            ..main(1, (0x58, 0x38))
        },
        // outro: back down to the drums
        groove(0),
        Parts {
            stabs: false,
            half: 1,
            ..groove(1)
        },
        Parts {
            conga: false,
            rim: false,
            clap: false,
            ..drums
        },
        Parts {
            kick: true,
            hats: true,
            end: true,
            ..NONE
        },
    ]
    .into_iter()
    .map(pattern)
    .collect();
    put_fx(&mut s.patterns[0], 0, CH_KICK, b'T', 124);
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
        assert!(
            super::super::demo::notes_left_hanging(&song).is_empty(),
            "{:?}",
            super::super::demo::notes_left_hanging(&song)
        );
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
            "Basement Hours: {secs:.1}s peak {peak:.2} rms per 10s: {}",
            rms.join(" ")
        );
        assert!(secs > 210.0 && secs < 250.0, "length {secs}");
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
