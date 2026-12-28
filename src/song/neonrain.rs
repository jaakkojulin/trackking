//! "Neon Rain": a slow, sweeping early-80s film-score piece in E minor. Polysynth brass swells,
//! a filter-sweeping nebula pad, a gliding lead with long delays, crystal arpeggios, timpani
//! and gong, all bathed in the reverb send.
//!
//! Arrangement (128-row patterns, 8 bars each, one chord per 2 bars):
//! intro · intro 2 · verse · theme · theme reprise · interlude · climax · outro

use super::demo::{n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{factory as fac, presets};

const C: u8 = 0;
const D: u8 = 2;
const DS: u8 = 3;
const E: u8 = 4;
const FS: u8 = 6;
const G: u8 = 7;
const A: u8 = 9;
const B: u8 = 11;

// instruments
const PAD: u8 = 1;
const BRASS: u8 = 2;
const BASS: u8 = 3;
const LEAD: u8 = 4;
const BELLS: u8 = 5;
const TIMP: u8 = 6;
const GONG: u8 = 7;
const OCEAN: u8 = 8;

// channels
const CH_PAD: usize = 0; // 0..=2
const CH_BRASS: usize = 3; // 3..=5
const CH_BASS: usize = 6;
const CH_LEAD: usize = 7;
const CH_BELLS: usize = 8;
const CH_TIMP: usize = 9;
const CH_GONG: usize = 10;
const CH_OCEAN: usize = 11;
const CHANNELS: usize = 12;

const ROWS: usize = 128;
const CHORD_ROWS: usize = 32;

type N = (u8, u8);

struct Chord {
    bass: N,
    pad: [N; 3],
    brass: [N; 3],
    arp: [N; 4],
}

/// Em – Cmaj7 – Am7 – B: the main progression. The pad keeps common tones between chords.
const MAIN: [Chord; 4] = [
    Chord {
        bass: (E, 2),
        pad: [(G, 3), (B, 3), (E, 4)],
        brass: [(B, 3), (E, 4), (G, 4)],
        arp: [(E, 5), (G, 5), (B, 5), (FS, 5)],
    },
    Chord {
        bass: (C, 2),
        pad: [(G, 3), (B, 3), (E, 4)],
        brass: [(E, 4), (G, 4), (B, 4)],
        arp: [(C, 5), (E, 5), (G, 5), (B, 5)],
    },
    Chord {
        bass: (A, 1),
        pad: [(G, 3), (C, 4), (E, 4)],
        brass: [(C, 4), (E, 4), (A, 4)],
        arp: [(A, 4), (C, 5), (E, 5), (G, 5)],
    },
    Chord {
        bass: (B, 1),
        pad: [(FS, 3), (B, 3), (DS, 4)],
        brass: [(B, 3), (DS, 4), (FS, 4)],
        arp: [(B, 4), (DS, 5), (FS, 5), (A, 5)],
    },
];

/// Cmaj7 – D – G – B7: the brighter interlude.
const INTERLUDE: [Chord; 4] = [
    Chord {
        bass: (C, 2),
        pad: [(G, 3), (B, 3), (E, 4)],
        brass: [(E, 4), (G, 4), (B, 4)],
        arp: [(C, 5), (E, 5), (G, 5), (B, 5)],
    },
    Chord {
        bass: (D, 2),
        pad: [(FS, 3), (A, 3), (D, 4)],
        brass: [(D, 4), (FS, 4), (A, 4)],
        arp: [(D, 5), (FS, 5), (A, 5), (E, 5)],
    },
    Chord {
        bass: (G, 1),
        pad: [(G, 3), (B, 3), (D, 4)],
        brass: [(D, 4), (G, 4), (B, 4)],
        arp: [(G, 4), (B, 4), (D, 5), (FS, 5)],
    },
    Chord {
        bass: (B, 1),
        pad: [(FS, 3), (A, 3), (DS, 4)],
        brass: [(DS, 4), (FS, 4), (A, 4)],
        arp: [(B, 4), (DS, 5), (FS, 5), (A, 5)],
    },
];

/// Lead lines: (row, note, glide into it).
const THEME_A: [(usize, N, bool); 12] = [
    (0, (B, 4), false),
    (12, (E, 5), true),
    (24, (D, 5), false),
    (32, (E, 5), false),
    (44, (G, 5), true),
    (56, (FS, 5), false),
    (64, (E, 5), false),
    (76, (C, 5), false),
    (88, (B, 4), false),
    (96, (DS, 5), false),
    (108, (FS, 5), true),
    (120, (B, 4), false),
];
const THEME_B: [(usize, N, bool); 14] = [
    (0, (G, 5), false),
    (8, (FS, 5), false),
    (16, (E, 5), false),
    (24, (B, 5), true),
    (40, (A, 5), false),
    (48, (G, 5), false),
    (56, (E, 5), true),
    (64, (C, 6), false),
    (72, (B, 5), false),
    (80, (A, 5), false),
    (88, (E, 5), false),
    (96, (DS, 5), false),
    (104, (FS, 5), true),
    (112, (B, 5), true),
];
const INTERLUDE_LEAD: [(usize, N, bool); 8] = [
    (0, (E, 5), false),
    (16, (G, 5), true),
    (32, (FS, 5), false),
    (48, (A, 5), true),
    (64, (G, 5), false),
    (80, (D, 5), false),
    (96, (DS, 5), false),
    (112, (FS, 5), true),
];

#[derive(Clone, Copy, Default)]
struct Layers {
    pad: Option<u8>,
    brass: Option<(u8, u8)>, // (volume, octave shift)
    bass: bool,
    bells: bool,
    timpani: bool,
    timp_roll: bool,
    gong: bool,
    ocean: bool,
}

fn pattern(chords: &[Chord; 4], l: Layers, lead: &[(usize, N, bool)]) -> Pattern {
    let mut p = Pattern::new(ROWS, CHANNELS);
    for (i, ch) in chords.iter().enumerate() {
        let row = i * CHORD_ROWS;
        if let Some(v) = l.pad {
            for (k, &(pc, oct)) in ch.pad.iter().enumerate() {
                put(&mut p, row, CH_PAD + k, n(pc, oct), PAD, v);
            }
        }
        if let Some((v, up)) = l.brass {
            for (k, &(pc, oct)) in ch.brass.iter().enumerate() {
                put(&mut p, row, CH_BRASS + k, n(pc, oct + up), BRASS, v);
                put(&mut p, row + 26, CH_BRASS + k, NOTE_OFF, 0, VOL_NONE);
            }
        }
        if l.bass {
            put(&mut p, row, CH_BASS, n(ch.bass.0, ch.bass.1), BASS, 52);
        }
        if l.bells {
            for step in 0..CHORD_ROWS / 4 {
                let (pc, oct) = ch.arp[step % 4];
                let v = if step % 2 == 0 { 26 } else { 18 };
                put(&mut p, row + step * 4 + 2, CH_BELLS, n(pc, oct), BELLS, v);
            }
        }
        if l.timpani {
            put(&mut p, row, CH_TIMP, n(ch.bass.0, 2), TIMP, 50);
        }
    }
    if l.timp_roll {
        for r in ROWS - 16..ROWS {
            put(
                &mut p,
                r,
                CH_TIMP,
                n(B, 1),
                TIMP,
                (20 + (r - (ROWS - 16)) * 3) as u8,
            );
        }
    }
    if l.gong {
        put(&mut p, 0, CH_GONG, n(E, 3), GONG, 56);
    }
    if l.ocean {
        put(&mut p, 0, CH_OCEAN, n(C, 4), OCEAN, 48);
        put(&mut p, 96, CH_OCEAN, NOTE_OFF, 0, VOL_NONE);
    }
    for &(row, (pc, oct), glide) in lead {
        if glide {
            put(&mut p, row, CH_LEAD, n(pc, oct), 0, VOL_NONE);
            put_fx(&mut p, row, CH_LEAD, b'G', 0x06);
            for r in row + 1..(row + 4).min(ROWS) {
                put_fx(&mut p, r, CH_LEAD, b'G', 0x00);
            }
        } else {
            put(&mut p, row, CH_LEAD, n(pc, oct), LEAD, 48);
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Neon Rain".into();
    s.tempo = 80;
    s.speed = 6;
    s.mix_volume = 1.0;
    s.highlight_major = 32;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_PAD, "Pad"),
            (CH_BRASS, "Brass"),
            (CH_BASS, "Bass"),
            (CH_LEAD, "Lead"),
            (CH_BELLS, "Bells"),
            (CH_TIMP, "Timpani"),
            (CH_GONG, "Gong"),
            (CH_OCEAN, "Ocean"),
        ],
    );
    s.instruments = {
        let mut v = vec![
            fac::nebula_pad(),
            fac::poly_brass(),
            presets::sub_bass(),
            fac::space_lead(),
            fac::crystal(),
            fac::timpani(),
            fac::gong(),
            fac::ocean_swell(),
        ];
        let sends: [(u8, f32, f32); 8] = [
            (PAD, 0.0, 0.5),
            (BRASS, 0.08, 0.45),
            (BASS, 0.0, 0.05),
            (LEAD, 0.35, 0.5),
            (BELLS, 0.45, 0.55),
            (TIMP, 0.0, 0.45),
            (GONG, 0.0, 0.5),
            (OCEAN, 0.0, 0.3),
        ];
        for (i, d, r) in sends {
            v[i as usize - 1].delay_send = d;
            v[i as usize - 1].reverb_send = r;
        }
        v
    };
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 6.0,
        delay_feedback: 0.45,
        delay_tone: 0.4,
        delay_level: 0.7,
        reverb_size: 0.92,
        reverb_damp: 0.35,
        reverb_level: 1.0,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_PAD, -0.4),
        (CH_PAD + 2, 0.4),
        (CH_BRASS, -0.25),
        (CH_BRASS + 2, 0.25),
        (CH_BELLS, 0.3),
        (CH_TIMP, -0.1),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let full = Layers {
        pad: Some(44),
        brass: Some((46, 0)),
        bass: true,
        bells: true,
        timpani: true,
        ..Default::default()
    };
    let intro = Layers {
        pad: Some(40),
        gong: true,
        ocean: true,
        ..Default::default()
    };
    let mut outro = pattern(
        &MAIN,
        Layers {
            gong: true,
            ..Default::default()
        },
        &[(0, (E, 5), false), (16, (B, 4), true), (48, (E, 5), true)],
    );
    // final Em chord held across the outro, then released
    for (k, &(pc, oct)) in MAIN[0].pad.iter().enumerate() {
        put(&mut outro, 0, CH_PAD + k, n(pc, oct), PAD, 46);
        put(&mut outro, 0, CH_BRASS + k, n(pc, oct + 1), BRASS, 40);
        put(&mut outro, 72, CH_BRASS + k, NOTE_OFF, 0, VOL_NONE);
        put(&mut outro, 88, CH_PAD + k, NOTE_OFF, 0, VOL_NONE);
    }
    put(&mut outro, 0, CH_BASS, n(E, 2), BASS, 50);
    put(&mut outro, 0, CH_TIMP, n(E, 2), TIMP, 56);
    put(&mut outro, 80, CH_BASS, NOTE_OFF, 0, VOL_NONE);
    put(&mut outro, 88, CH_LEAD, NOTE_OFF, 0, VOL_NONE);
    // the pattern stops early so the reverb tail is the ending
    put_fx(&mut outro, 96, CH_GONG, b'C', 0);

    s.patterns = vec![
        // 0 intro: ocean swell, gong, nebula pad drifting in
        pattern(&MAIN, intro, &[]),
        // 1 intro 2: crystal arpeggios join
        pattern(
            &MAIN,
            Layers {
                bells: true,
                ..intro
            },
            &[],
        ),
        // 2 verse: bass and brass swells
        pattern(
            &MAIN,
            Layers {
                timpani: false,
                timp_roll: true,
                ..full
            },
            &[],
        ),
        // 3 theme
        pattern(&MAIN, full, &THEME_A),
        // 4 theme reprise, higher
        pattern(
            &MAIN,
            Layers {
                timp_roll: true,
                ..full
            },
            &THEME_B,
        ),
        // 5 interlude: brighter chords, no brass, ocean returns
        pattern(
            &INTERLUDE,
            Layers {
                pad: Some(44),
                bass: true,
                bells: true,
                ocean: true,
                timp_roll: true,
                ..Default::default()
            },
            &INTERLUDE_LEAD,
        ),
        // 6 climax: brass an octave up, gong
        pattern(
            &MAIN,
            Layers {
                brass: Some((50, 1)),
                gong: true,
                ..full
            },
            &THEME_B,
        ),
        // 7 outro
        outro,
    ];
    s.orders = vec![0, 1, 2, 3, 4, 5, 6, 7, ORDER_END];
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
        let samples =
            render_song(Arc::new(demo_song()), 44100, 10.0, &Progress::default()).unwrap();
        let secs = samples.len() as f32 / 2.0 / 44100.0;
        // 7 × 128 rows + 97 outro rows, 0.1875 s each ≈ 186 s, plus a long reverb tail
        assert!(secs > 186.0 && secs < 198.0, "length {secs}");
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
            "{} s, peak {peak:.2}, rms per 8 s: {}",
            secs,
            sec_rms.join(" ")
        );
        assert!(peak < 0.98 && peak > 0.3, "peak {peak}");
    }
}
