//! "Notte Infinita": Italo dance at 140 BPM in the style of the turn-of-the-millennium
//! Italian records, on the Italo Dance presets. Four to the floor under offbeat open hats
//! and a sixteenth-note shaker, a bass bouncing between root and octave on every eighth, a
//! hollow lead riff with octave leaps and long dotted-eighth echoes, a dreamy formant voice
//! for the verses, a pluck arpeggio and a soft pad.
//!
//! Arrangement (64-row patterns of four bars, E minor, i–VI–III–VII throughout):
//! intro (drums and bass) · the riff over the pad · verse (voice and pluck) · the riff with
//! the full groove · breakdown (riff and voice over the pad, no drums) · the riff in octaves
//! with the pluck · outro

use super::demo::{n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::italo;

// instruments (1-based)
const KICK: u8 = 1;
const CLAP: u8 = 2;
const HAT: u8 = 3;
const SHAKER: u8 = 4;
const BASS: u8 = 5;
const LEAD: u8 = 6;
const PLUCK: u8 = 7;
const PAD: u8 = 8;
const VOX: u8 = 9;
const SWEEP: u8 = 10;

const CH_KICK: usize = 0;
const CH_CLAP: usize = 1;
const CH_HAT: usize = 2;
const CH_SHAKER: usize = 3;
const CH_BASS: usize = 4;
const CH_LEAD: usize = 5;
const CH_LEAD2: usize = 6;
const CH_VOX: usize = 7;
const CH_PLUCK: usize = 8;
const CH_PAD: usize = 9; // 9, 10, 11
const CH_FX: usize = 12;
const CHANNELS: usize = 13;

const BAR: usize = 16;
const ROWS: usize = 4 * BAR;

const C: u8 = 0;
const D: u8 = 2;
const E: u8 = 4;
const FS: u8 = 6;
const G: u8 = 7;
const A: u8 = 9;
const B: u8 = 11;

/// A bar's chord: the bass's pitch class, the pad's voicing and the arpeggio's four notes.
#[derive(Clone, Copy)]
struct Chord {
    root: u8,
    pad: [(u8, u8); 3],
    arp: [(u8, u8); 4],
}

/// Em – C – G – D
const PROG: [Chord; 4] = [
    Chord {
        root: E,
        pad: [(E, 4), (G, 4), (B, 4)],
        arp: [(E, 5), (G, 5), (B, 5), (E, 6)],
    },
    Chord {
        root: C,
        pad: [(E, 4), (G, 4), (C, 5)],
        arp: [(C, 5), (E, 5), (G, 5), (C, 6)],
    },
    Chord {
        root: G,
        pad: [(D, 4), (G, 4), (B, 4)],
        arp: [(G, 4), (B, 4), (D, 5), (G, 5)],
    },
    Chord {
        root: D,
        pad: [(D, 4), (FS, 4), (A, 4)],
        arp: [(D, 5), (FS, 5), (A, 5), (D, 6)],
    },
];

/// A melody bar: (row, length in rows, pitch class, octave).
type Bar = &'static [(usize, usize, u8, u8)];

/// The riff, eight bars: dotted rhythms and leaps of an octave, made to be echoed.
const RIFF: [Bar; 8] = [
    &[
        (0, 3, E, 5),
        (3, 3, B, 5),
        (6, 2, G, 5),
        (8, 3, E, 6),
        (11, 3, D, 6),
        (14, 2, B, 5),
    ],
    &[
        (0, 3, C, 6),
        (3, 3, G, 5),
        (6, 2, E, 5),
        (8, 2, G, 5),
        (10, 4, C, 6),
        (14, 2, B, 5),
    ],
    &[
        (0, 3, D, 6),
        (3, 3, B, 5),
        (6, 2, G, 5),
        (8, 3, D, 6),
        (11, 3, E, 6),
        (14, 2, D, 6),
    ],
    &[
        (0, 3, FS, 5),
        (3, 3, A, 5),
        (6, 4, D, 6),
        (10, 2, C, 6),
        (12, 2, B, 5),
        (14, 2, A, 5),
    ],
    &[
        (0, 3, E, 5),
        (3, 3, B, 5),
        (6, 2, G, 5),
        (8, 3, E, 6),
        (11, 3, D, 6),
        (14, 2, B, 5),
    ],
    &[
        (0, 3, C, 6),
        (3, 3, G, 5),
        (6, 2, E, 5),
        (8, 2, G, 5),
        (10, 4, C, 6),
        (14, 2, B, 5),
    ],
    &[
        (0, 3, D, 6),
        (3, 3, B, 5),
        (6, 2, G, 5),
        (8, 3, D, 6),
        (11, 3, G, 6),
        (14, 2, FS, 6),
    ],
    &[(0, 4, FS, 6), (4, 4, E, 6), (8, 4, D, 6), (12, 4, A, 5)],
];

/// The voice: long, falling phrases in the singer's range.
const VERSE: [Bar; 8] = [
    &[(0, 6, B, 4), (6, 2, A, 4), (8, 4, G, 4), (12, 4, E, 4)],
    &[(0, 6, G, 4), (6, 2, A, 4), (8, 8, B, 4)],
    &[(0, 4, D, 5), (4, 4, B, 4), (8, 6, G, 4), (14, 2, A, 4)],
    &[(0, 8, FS, 4), (8, 6, A, 4)],
    &[(0, 6, B, 4), (6, 2, A, 4), (8, 4, G, 4), (12, 4, E, 4)],
    &[(0, 6, G, 4), (6, 2, A, 4), (8, 8, B, 4)],
    &[(0, 4, D, 5), (4, 4, B, 4), (8, 6, G, 4), (14, 2, FS, 4)],
    &[(0, 12, E, 4)],
];

#[derive(Clone, Copy)]
struct Parts {
    kick: bool,
    clap: bool,
    hats: bool,
    bass: bool,
    pad: bool,
    riff: bool,
    /// the riff an octave up as well
    riff2: bool,
    vox: bool,
    pluck: bool,
    /// a falling sweep at the start
    sweep: bool,
    /// a clap fill over the last beat
    fill: bool,
    /// which half of the eight-bar melodies: bars 0–3 or 4–7
    half: usize,
    /// the last pattern: the music stops after two bars
    end: bool,
}

const NONE: Parts = Parts {
    kick: false,
    clap: false,
    hats: false,
    bass: false,
    pad: false,
    riff: false,
    riff2: false,
    vox: false,
    pluck: false,
    sweep: false,
    fill: false,
    half: 0,
    end: false,
};

/// Lay a melody bar on a channel, gating each note at its end unless another follows.
fn melody(p: &mut Pattern, at: usize, (ch, inst, vol): (usize, u8, u8), bar: Bar, shift: u8) {
    for &(row, len, pc, oct) in bar {
        let r = at + row;
        put(p, r, ch, n(pc, oct) + shift, inst, vol);
        let end = r + len;
        if end < p.rows && p.cell(end, ch).note == NOTE_NONE {
            put(p, end, ch, NOTE_OFF, 0, VOL_NONE);
        }
        if len >= 6 {
            for k in r + 3..end.min(p.rows) {
                put_fx(p, k, ch, b'H', 0x52);
            }
        }
    }
}

fn pattern(x: Parts) -> Pattern {
    let mut p = Pattern::new(ROWS, CHANNELS);
    let c5 = n(C, 5);
    let bars = if x.end { 2 } else { 4 };
    for (bar, &chord) in PROG.iter().enumerate().take(bars) {
        let at = bar * BAR;
        let mel = x.half * 4 + bar;
        let fill_bar = x.fill && bar == 3;
        if x.kick {
            for beat in 0..4 {
                put(&mut p, at + beat * 4, CH_KICK, c5, KICK, 60);
            }
        }
        if x.clap && !fill_bar {
            put(&mut p, at + 4, CH_CLAP, c5, CLAP, 60);
            put(&mut p, at + 12, CH_CLAP, c5, CLAP, 60);
        }
        if x.hats {
            for beat in 0..4 {
                put(&mut p, at + beat * 4 + 2, CH_HAT, c5, HAT, 44);
            }
            for r in 0..BAR {
                let vol = [30, 18, 24, 18][r % 4];
                put(&mut p, at + r, CH_SHAKER, c5, SHAKER, vol);
            }
        }
        if x.bass {
            // root and octave on alternate eighths, the offbeat octave pushed
            for e in 0..8 {
                let (oct, vol) = if e % 2 == 0 { (3, 44) } else { (4, 54) };
                put(&mut p, at + e * 2, CH_BASS, n(chord.root, oct), BASS, vol);
            }
        }
        if x.pad {
            for (i, (pc, oct)) in chord.pad.iter().enumerate() {
                put(&mut p, at, CH_PAD + i, n(*pc, *oct), PAD, 32);
            }
        }
        if x.pluck {
            for r in 0..BAR {
                let (pc, oct) = chord.arp[[0, 1, 2, 3, 2, 1, 2, 3][r % 8]];
                let vol = if r % 4 == 0 { 56 } else { 42 };
                put(&mut p, at + r, CH_PLUCK, n(pc, oct), PLUCK, vol);
            }
        }
        if x.riff {
            melody(&mut p, at, (CH_LEAD, LEAD, 52), RIFF[mel], 0);
        }
        if x.riff2 {
            melody(&mut p, at, (CH_LEAD2, LEAD, 30), RIFF[mel], 12);
        }
        if x.vox {
            melody(&mut p, at, (CH_VOX, VOX, 50), VERSE[mel], 0);
        }
        if fill_bar {
            for (i, r) in (8..BAR).enumerate() {
                put(&mut p, at + r, CH_CLAP, c5, CLAP, 24 + i as u8 * 4);
            }
        }
    }
    if x.sweep {
        put(&mut p, 0, CH_FX, n(C, 5), SWEEP, 40);
    }
    if x.end {
        // one more kick and the E minor chord, left to ring out in the echoes
        let at = 2 * BAR;
        put(&mut p, at, CH_KICK, c5, KICK, 60);
        put(&mut p, at, CH_BASS, n(E, 2), BASS, 50);
        put(&mut p, at, CH_LEAD, n(E, 5), LEAD, 50);
        put(&mut p, at, CH_FX, n(C, 5), SWEEP, 36);
        for (i, (pc, oct)) in PROG[0].pad.iter().enumerate() {
            put(&mut p, at, CH_PAD + i, n(*pc, *oct), PAD, 44);
        }
        for ch in [CH_CLAP, CH_HAT, CH_SHAKER, CH_VOX, CH_PLUCK, CH_LEAD2] {
            put(&mut p, at, ch, NOTE_OFF, 0, VOL_NONE);
        }
        for ch in [CH_BASS, CH_LEAD] {
            put(&mut p, at + 6, ch, NOTE_OFF, 0, VOL_NONE);
        }
        for ch in CH_PAD..CH_PAD + 3 {
            put(&mut p, at + 24, ch, NOTE_OFF, 0, VOL_NONE);
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Notte Infinita".into();
    s.tempo = 140;
    s.speed = 6;
    s.mix_volume = 1.0;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_CLAP, "Clap"),
            (CH_HAT, "Hat"),
            (CH_SHAKER, "Shaker"),
            (CH_BASS, "Bass"),
            (CH_LEAD, "Riff"),
            (CH_LEAD2, "Riff Hi"),
            (CH_VOX, "Vox"),
            (CH_PLUCK, "Pluck"),
            (CH_PAD, "Pad"),
            (CH_FX, "Sweep"),
        ],
    );
    s.instruments = vec![
        italo::kick(),
        italo::clap(),
        italo::open_hat(),
        italo::shaker(),
        italo::bass(),
        italo::lead(),
        italo::pluck(),
        italo::pad(),
        italo::vox(),
        italo::sweep(),
    ];
    for (i, d, r) in [
        (KICK, 0.0, 0.0),
        (CLAP, 0.1, 0.2),
        (HAT, 0.0, 0.05),
        (SHAKER, 0.0, 0.05),
        (BASS, 0.0, 0.0),
        (LEAD, 0.4, 0.3),
        (PLUCK, 0.3, 0.25),
        (PAD, 0.0, 0.45),
        (VOX, 0.3, 0.35),
        (SWEEP, 0.0, 0.45),
    ] {
        s.instruments[i as usize - 1].delay_send = d;
        s.instruments[i as usize - 1].reverb_send = r;
    }
    // a long dotted-eighth echo
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.5,
        delay_tone: 0.55,
        delay_level: 0.7,
        reverb_size: 0.7,
        reverb_damp: 0.45,
        reverb_level: 0.6,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_CLAP, 0.05),
        (CH_HAT, 0.25),
        (CH_SHAKER, -0.3),
        (CH_LEAD2, 0.25),
        (CH_PLUCK, -0.25),
        (CH_PAD, -0.5),
        (CH_PAD + 2, 0.5),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let groove = Parts {
        kick: true,
        clap: true,
        hats: true,
        bass: true,
        ..NONE
    };
    let riff = |half| Parts {
        riff: true,
        pad: true,
        half,
        ..groove
    };
    let verse = |half| Parts {
        vox: true,
        pluck: true,
        half,
        ..groove
    };

    s.patterns = vec![
        // intro: drums, then the bass
        Parts {
            kick: true,
            hats: true,
            ..NONE
        },
        Parts {
            fill: true,
            half: 1,
            ..groove
        },
        // the riff over pad and groove, without claps at first
        Parts {
            clap: false,
            sweep: true,
            ..riff(0)
        },
        Parts {
            fill: true,
            ..riff(1)
        },
        // verse
        Parts {
            sweep: true,
            ..verse(0)
        },
        verse(1),
        verse(0),
        Parts {
            fill: true,
            ..verse(1)
        },
        // the riff, full
        Parts {
            sweep: true,
            ..riff(0)
        },
        riff(1),
        riff(0),
        riff(1),
        // breakdown: no drums
        Parts {
            pad: true,
            riff: true,
            sweep: true,
            ..NONE
        },
        Parts {
            pad: true,
            riff: true,
            half: 1,
            ..NONE
        },
        Parts {
            pad: true,
            vox: true,
            pluck: true,
            ..NONE
        },
        Parts {
            pad: true,
            vox: true,
            pluck: true,
            fill: true,
            half: 1,
            ..NONE
        },
        // the riff in octaves with the pluck
        Parts {
            riff2: true,
            pluck: true,
            sweep: true,
            ..riff(0)
        },
        Parts {
            riff2: true,
            pluck: true,
            ..riff(1)
        },
        Parts {
            riff2: true,
            pluck: true,
            ..riff(0)
        },
        Parts {
            riff2: true,
            pluck: true,
            fill: true,
            ..riff(1)
        },
        // outro
        Parts {
            sweep: true,
            ..groove
        },
        Parts {
            end: true,
            ..groove
        },
    ]
    .into_iter()
    .map(pattern)
    .collect();
    put_fx(&mut s.patterns[0], 0, CH_FX, b'T', 140);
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
            "Notte Infinita: {secs:.1}s peak {peak:.2} rms per 10s: {}",
            rms.join(" ")
        );
        assert!(secs > 130.0 && secs < 180.0, "length {secs}");
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
