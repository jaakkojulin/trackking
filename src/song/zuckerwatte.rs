//! "Zuckerwatte": happy hardcore at 197 BPM, in the style of the mid-90s German and UK
//! records, on the Happy Hardcore presets. A pounding kick on every beat with the bass and
//! hats bouncing on the offbeats, rave piano riffs, a chipmunk-high "vocal" line from the
//! formant filter, a supersaw hook, snare rolls that climb into each drop, and the
//! obligatory key change for the last eight bars.
//!
//! Arrangement (64-row patterns of four bars, A major, I–V–vi–IV throughout):
//! intro · verse (helium vox) · build · drop (hook) · verse · breakdown (pad, piano, vox,
//! then the hook on piano) · build · drop with the hook in octaves · the same up a semitone ·
//! outro

use super::demo::{n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{drum, hardcore as hc};

// instruments (1-based)
const KICK: u8 = 1;
const CLAP: u8 = 2;
const SNARE: u8 = 3;
const HAT: u8 = 4;
const BASS: u8 = 5;
const PIANO: u8 = 6;
const SAW: u8 = 7;
const VOX: u8 = 8;
const PAD: u8 = 9;
const RISER: u8 = 10;
const CRASH: u8 = 11;

const CH_KICK: usize = 0;
const CH_CLAP: usize = 1;
const CH_HAT: usize = 2;
const CH_BASS: usize = 3;
const CH_HOOK: usize = 4;
const CH_HOOK2: usize = 5;
const CH_VOX: usize = 6;
const CH_PNO: usize = 7; // 7, 8, 9
const CH_PAD: usize = 10; // 10, 11, 12
const CH_FX: usize = 13;
const CHANNELS: usize = 14;

const BAR: usize = 16;
const ROWS: usize = 4 * BAR;

const A: u8 = 9;
const B: u8 = 11;
const CS: u8 = 1;
const D: u8 = 2;
const E: u8 = 4;
const FS: u8 = 6;
const GS: u8 = 8;

/// A bar's chord: the bass's pitch class and the piano's three notes, (pc, octave).
#[derive(Clone, Copy)]
struct Chord {
    root: u8,
    triad: [(u8, u8); 3],
}

/// A – E – F#m – D
const PROG: [Chord; 4] = [
    Chord {
        root: A,
        triad: [(E, 5), (A, 5), (CS, 6)],
    },
    Chord {
        root: E,
        triad: [(E, 5), (GS, 5), (B, 5)],
    },
    Chord {
        root: FS,
        triad: [(FS, 5), (A, 5), (CS, 6)],
    },
    Chord {
        root: D,
        triad: [(FS, 5), (A, 5), (D, 6)],
    },
];

/// A melody bar: (row, length in rows, pitch class, octave).
type Bar = &'static [(usize, usize, u8, u8)];

/// The hook, eight bars, a 3+3+2 bounce against the four-to-the-floor.
const HOOK: [Bar; 8] = [
    &[
        (0, 2, E, 6),
        (2, 1, E, 6),
        (3, 3, CS, 6),
        (6, 2, E, 6),
        (8, 3, FS, 6),
        (11, 3, E, 6),
        (14, 2, CS, 6),
    ],
    &[
        (0, 3, B, 5),
        (3, 3, GS, 5),
        (6, 2, B, 5),
        (8, 4, E, 6),
        (12, 2, GS, 5),
        (14, 2, B, 5),
    ],
    &[
        (0, 3, CS, 6),
        (3, 3, A, 5),
        (6, 2, CS, 6),
        (8, 3, FS, 6),
        (11, 3, E, 6),
        (14, 2, CS, 6),
    ],
    &[
        (0, 3, D, 6),
        (3, 3, FS, 6),
        (6, 4, A, 6),
        (10, 2, GS, 6),
        (12, 2, FS, 6),
        (14, 2, E, 6),
    ],
    &[
        (0, 2, E, 6),
        (2, 1, E, 6),
        (3, 3, CS, 6),
        (6, 2, E, 6),
        (8, 3, FS, 6),
        (11, 3, E, 6),
        (14, 2, CS, 6),
    ],
    &[
        (0, 3, B, 5),
        (3, 3, GS, 5),
        (6, 2, B, 5),
        (8, 4, E, 6),
        (12, 2, GS, 5),
        (14, 2, B, 5),
    ],
    &[
        (0, 3, CS, 6),
        (3, 3, A, 5),
        (6, 2, CS, 6),
        (8, 3, FS, 6),
        (11, 3, A, 6),
        (14, 2, GS, 6),
    ],
    &[
        (0, 2, FS, 6),
        (2, 2, GS, 6),
        (4, 2, A, 6),
        (6, 2, B, 6),
        (8, 8, A, 6),
    ],
];

/// The "sung" verse, played an octave higher than written: longer notes, sliding a little.
const VERSE: [Bar; 8] = [
    &[
        (0, 4, E, 5),
        (4, 2, E, 5),
        (6, 2, FS, 5),
        (8, 4, E, 5),
        (12, 4, CS, 5),
    ],
    &[(0, 6, B, 4), (6, 2, CS, 5), (8, 8, E, 5)],
    &[
        (0, 4, FS, 5),
        (4, 2, E, 5),
        (6, 2, CS, 5),
        (8, 6, A, 5),
        (14, 2, GS, 5),
    ],
    &[(0, 8, FS, 5), (8, 6, E, 5)],
    &[
        (0, 4, E, 5),
        (4, 2, E, 5),
        (6, 2, FS, 5),
        (8, 4, E, 5),
        (12, 4, CS, 5),
    ],
    &[(0, 6, B, 4), (6, 2, CS, 5), (8, 8, E, 5)],
    &[
        (0, 4, FS, 5),
        (4, 2, E, 5),
        (6, 2, CS, 5),
        (8, 6, A, 5),
        (14, 2, B, 5),
    ],
    &[(0, 8, CS, 6), (8, 4, B, 5), (12, 4, A, 5)],
];

#[derive(Clone, Copy, PartialEq)]
enum Piano {
    None,
    /// the main riff: 3+3+2, 3+3+2
    Riff,
    /// short chords on the offbeats
    Offbeat,
    /// one chord a beat
    Quarters,
    /// broken chords in eighths, one note at a time
    Arpeggio,
    /// the hook, one voice
    Hook,
}

#[derive(Clone, Copy, PartialEq)]
enum Roll {
    None,
    /// a snare fill on the last beat of the last bar
    Fill,
    /// the first or second half of an eight-bar build roll
    Build(usize),
}

#[derive(Clone, Copy)]
struct Parts {
    kick: bool,
    clap: bool,
    hat: bool,
    bass: bool,
    piano: Piano,
    pad: bool,
    hook: bool,
    /// the hook again an octave up
    hook2: bool,
    vox: bool,
    roll: Roll,
    /// the riser: struck (Some(true)) or held from the last pattern (Some(false))
    riser: Option<bool>,
    crash: bool,
    /// which half of the eight-bar melodies: bars 0–3 or 4–7
    half: usize,
    /// semitones
    key: u8,
    /// the last pattern: everything stops on the final chord
    end: bool,
}

const NONE: Parts = Parts {
    kick: false,
    clap: false,
    hat: false,
    bass: false,
    piano: Piano::None,
    pad: false,
    hook: false,
    hook2: false,
    vox: false,
    roll: Roll::None,
    riser: None,
    crash: false,
    half: 0,
    key: 0,
    end: false,
};

/// Lay a melody bar on a channel, gating each note at its end unless another follows.
fn melody(
    p: &mut Pattern,
    at: usize,
    (ch, inst, vol): (usize, u8, u8),
    bar: Bar,
    shift: u8,
    vib: bool,
) {
    for &(row, len, pc, oct) in bar {
        let r = at + row;
        put(p, r, ch, n(pc, oct) + shift, inst, vol);
        let end = r + len;
        if end < p.rows && p.cell(end, ch).note == NOTE_NONE {
            put(p, end, ch, NOTE_OFF, 0, VOL_NONE);
        }
        if vib && len >= 4 {
            for k in r + 2..end.min(p.rows) {
                put_fx(p, k, ch, b'H', 0x63);
            }
        }
    }
}

fn pattern(x: Parts) -> Pattern {
    let mut p = Pattern::new(ROWS, CHANNELS);
    let k = x.key;
    for (bar, &chord) in PROG.iter().enumerate() {
        let at = bar * BAR;
        let last_bar = bar == 3;
        let mel = x.half * 4 + bar;
        if x.kick {
            for beat in 0..4 {
                put(&mut p, at + beat * 4, CH_KICK, n(C_, 5), KICK, 64);
            }
        }
        if x.clap && !(last_bar && x.roll == Roll::Fill) {
            put(&mut p, at + 4, CH_CLAP, n(C_, 5), CLAP, 60);
            put(&mut p, at + 12, CH_CLAP, n(C_, 5), CLAP, 60);
        }
        if x.hat {
            for beat in 0..4 {
                put(&mut p, at + beat * 4 + 2, CH_HAT, n(C_, 5), HAT, 52);
            }
        }
        if x.bass {
            for beat in 0..4 {
                let oct = if beat == 3 { 4 } else { 3 };
                put(
                    &mut p,
                    at + beat * 4 + 2,
                    CH_BASS,
                    n(chord.root, oct) + k,
                    BASS,
                    52,
                );
            }
        }
        let triad = chord.triad.map(|(pc, oct)| n(pc, oct) + k);
        let stabs: &[(usize, u8)] = match x.piano {
            Piano::Riff => &[(0, 46), (3, 40), (6, 42), (8, 46), (11, 40), (14, 42)],
            Piano::Offbeat => &[(2, 38), (6, 38), (10, 38), (14, 38)],
            Piano::Quarters => &[(0, 40), (4, 34), (8, 38), (12, 34)],
            _ => &[],
        };
        // under the hook the riff steps back
        let under = if x.hook { 0.8 } else { 1.0 };
        for &(row, vol) in stabs {
            for (i, nt) in triad.iter().enumerate() {
                put(
                    &mut p,
                    at + row,
                    CH_PNO + i,
                    *nt,
                    PIANO,
                    (vol as f32 * under) as u8,
                );
            }
        }
        if x.piano == Piano::Arpeggio {
            for step in 0..8 {
                let nt = triad[[0, 1, 2, 1][step % 4]] + if step >= 4 { 12 } else { 0 };
                put(&mut p, at + step * 2, CH_PNO, nt, PIANO, 34);
            }
        }
        if x.piano == Piano::Hook {
            melody(&mut p, at, (CH_PNO, PIANO, 42), HOOK[mel], k, false);
        }
        if x.pad {
            for (i, nt) in triad.iter().enumerate() {
                put(&mut p, at, CH_PAD + i, nt - 12, PAD, 44);
            }
        }
        if x.hook {
            melody(&mut p, at, (CH_HOOK, SAW, 60), HOOK[mel], k, false);
        }
        if x.hook2 {
            melody(&mut p, at, (CH_HOOK2, SAW, 36), HOOK[mel], k + 12, false);
        }
        if x.vox {
            melody(&mut p, at, (CH_VOX, VOX, 46), VERSE[mel], k + 12, true);
        }
    }

    match x.roll {
        Roll::None => {}
        Roll::Fill => {
            for (i, r) in (3 * BAR + 12..4 * BAR).enumerate() {
                put(
                    &mut p,
                    r,
                    CH_CLAP,
                    n(C_, 5) + i as u8,
                    SNARE,
                    30 + i as u8 * 6,
                );
            }
        }
        // bars of quarters, eighths, sixteenths, then thirty-seconds (Q03), the pitch
        // climbing a semitone a bar and a beat of silence before the drop
        Roll::Build(half) => {
            for bar in 0..4 {
                let b = half * 4 + bar;
                let (step, q) = match b {
                    0 | 1 => (4, 0),
                    2 | 3 => (2, 0),
                    4 | 5 => (1, 0),
                    _ => (1, 0x03),
                };
                let stop = if b == 7 { 12 } else { BAR };
                for r in (0..stop).step_by(step) {
                    let vol = 20 + (b * BAR + r) as u8 / 3;
                    put(
                        &mut p,
                        bar * BAR + r,
                        CH_CLAP,
                        n(C_, 5) + b as u8,
                        SNARE,
                        vol.min(60),
                    );
                    if q != 0 {
                        put_fx(&mut p, bar * BAR + r, CH_CLAP, b'Q', q);
                    }
                }
                if b == 7 {
                    put(&mut p, bar * BAR + 12, CH_CLAP, NOTE_OFF, 0, VOL_NONE);
                    for ch in [
                        CH_KICK,
                        CH_PAD,
                        CH_PAD + 1,
                        CH_PAD + 2,
                        CH_PNO,
                        CH_PNO + 1,
                        CH_PNO + 2,
                    ] {
                        put(&mut p, bar * BAR + 12, ch, NOTE_OFF, 0, VOL_NONE);
                    }
                }
            }
        }
    }

    match x.riser {
        Some(true) => put(&mut p, 0, CH_FX, n(A, 5), RISER, 40),
        Some(false) => {
            put(&mut p, 0, CH_FX, n(A, 5), 0, VOL_NONE);
            put_fx(&mut p, 0, CH_FX, b'G', 0x10);
            put(&mut p, 3 * BAR + 12, CH_FX, NOTE_OFF, 0, VOL_NONE);
        }
        None => {}
    }
    if x.crash {
        put(&mut p, 0, CH_FX, n(C_, 5), CRASH, 50);
    }

    if x.end {
        // the last bar: one chord with a crash, left to ring
        let at = 3 * BAR;
        for ch in 0..CHANNELS {
            for r in at..ROWS {
                *p.cell_mut(r, ch).unwrap() = Cell::default();
            }
        }
        let chord = PROG[0].triad.map(|(pc, oct)| n(pc, oct) + k);
        put(&mut p, at, CH_KICK, n(C_, 5), KICK, 64);
        put(&mut p, at, CH_FX, n(C_, 5), CRASH, 50);
        put(&mut p, at, CH_BASS, n(A, 2) + k, BASS, 56);
        for (i, nt) in chord.iter().enumerate() {
            put(&mut p, at, CH_PNO + i, *nt, PIANO, 48);
            put(&mut p, at, CH_PAD + i, nt - 12, PAD, 34);
        }
        put(&mut p, at, CH_HOOK, n(A, 6) + k, SAW, 40);
        for ch in [CH_BASS, CH_HOOK, CH_PAD, CH_PAD + 1, CH_PAD + 2] {
            put(&mut p, at + 8, ch, NOTE_OFF, 0, VOL_NONE);
        }
    }
    p
}

const C_: u8 = 0;

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Zuckerwatte".into();
    s.tempo = 197;
    s.speed = 6;
    s.mix_volume = 1.0;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_CLAP, "Clap"),
            (CH_HAT, "Hat"),
            (CH_BASS, "Bass"),
            (CH_HOOK, "Hook"),
            (CH_HOOK2, "Hook 2"),
            (CH_VOX, "Vox"),
            (CH_PNO, "Piano"),
            (CH_PAD, "Pad"),
            (CH_FX, "FX"),
        ],
    );
    s.instruments = vec![
        hc::kick(),
        hc::clap(),
        hc::roll_snare(),
        hc::offbeat_hat(),
        hc::offbeat_bass(),
        hc::rave_piano(),
        hc::hook_saw(),
        hc::helium_vox(),
        hc::euphoria_pad(),
        hc::rave_riser(),
        drum::rock_crash(),
    ];
    for (i, d, r) in [
        (KICK, 0.0, 0.0),
        (CLAP, 0.1, 0.25),
        (SNARE, 0.1, 0.25),
        (HAT, 0.0, 0.05),
        (BASS, 0.0, 0.0),
        (PIANO, 0.15, 0.25),
        (SAW, 0.2, 0.25),
        (VOX, 0.25, 0.3),
        (PAD, 0.0, 0.45),
        (RISER, 0.0, 0.4),
        (CRASH, 0.0, 0.25),
    ] {
        s.instruments[i as usize - 1].delay_send = d;
        s.instruments[i as usize - 1].reverb_send = r;
    }
    // a dotted-eighth echo
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.35,
        delay_tone: 0.6,
        delay_level: 0.6,
        reverb_size: 0.6,
        reverb_damp: 0.4,
        reverb_level: 0.6,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_CLAP, 0.05),
        (CH_HAT, 0.3),
        (CH_HOOK2, 0.2),
        (CH_VOX, -0.1),
        (CH_PNO, -0.35),
        (CH_PNO + 1, -0.2),
        (CH_PNO + 2, -0.05),
        (CH_PAD, -0.5),
        (CH_PAD + 2, 0.5),
        (CH_FX, 0.1),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let groove = Parts {
        kick: true,
        clap: true,
        hat: true,
        bass: true,
        ..NONE
    };
    let verse = |half| Parts {
        piano: Piano::Offbeat,
        vox: true,
        half,
        ..groove
    };
    let drop = |half, key| Parts {
        piano: Piano::Riff,
        hook: true,
        crash: half == 0,
        half,
        key,
        ..groove
    };
    let build = |half| Parts {
        kick: half == 0,
        piano: Piano::Quarters,
        pad: true,
        roll: Roll::Build(half),
        riser: Some(half == 0),
        half,
        ..NONE
    };

    s.patterns = vec![
        // intro: kick and hats, the riff on the piano, then the groove
        Parts {
            kick: true,
            hat: true,
            piano: Piano::Riff,
            ..NONE
        },
        Parts {
            piano: Piano::Riff,
            roll: Roll::Fill,
            half: 1,
            ..groove
        },
        // verse
        verse(0),
        verse(1),
        verse(0),
        Parts {
            roll: Roll::Fill,
            ..verse(1)
        },
        build(0),
        build(1),
        // drop
        drop(0, 0),
        drop(1, 0),
        drop(0, 0),
        drop(1, 0),
        // verse
        Parts {
            crash: true,
            ..verse(0)
        },
        Parts {
            roll: Roll::Fill,
            ..verse(1)
        },
        // breakdown: pad and broken piano chords under the voice, then the hook on piano
        Parts {
            pad: true,
            piano: Piano::Arpeggio,
            vox: true,
            crash: true,
            ..NONE
        },
        Parts {
            pad: true,
            piano: Piano::Arpeggio,
            vox: true,
            half: 1,
            ..NONE
        },
        Parts {
            pad: true,
            piano: Piano::Hook,
            ..NONE
        },
        Parts {
            pad: true,
            piano: Piano::Hook,
            half: 1,
            ..NONE
        },
        build(0),
        build(1),
        // the last drop, the hook in octaves, then up a semitone
        Parts {
            hook2: true,
            ..drop(0, 0)
        },
        Parts {
            hook2: true,
            ..drop(1, 0)
        },
        Parts {
            hook2: true,
            ..drop(0, 0)
        },
        Parts {
            hook2: true,
            roll: Roll::Fill,
            ..drop(1, 0)
        },
        Parts {
            hook2: true,
            ..drop(0, 1)
        },
        Parts {
            hook2: true,
            ..drop(1, 1)
        },
        // outro
        Parts {
            piano: Piano::Riff,
            crash: true,
            key: 1,
            ..groove
        },
        Parts {
            piano: Piano::Riff,
            key: 1,
            half: 1,
            end: true,
            ..groove
        },
    ]
    .into_iter()
    .map(pattern)
    .collect();
    put_fx(&mut s.patterns[0], 0, CH_FX, b'T', 197);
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
            "Zuckerwatte: {secs:.1}s peak {peak:.2} rms per 10s: {}",
            rms.join(" ")
        );
        assert!(secs > 120.0 && secs < 160.0, "length {secs}");
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
