//! "Magnetic Shore": late-70s/80s French electronic in C minor. Section A is the hazy one:
//! a dotted bouncing bass, a soft preset rhythm box, phased string-machine chords and a breathy
//! vibrato lead. Section B is the heroic one: a driving straight-16th sequence whose filter
//! opens with Zxx, punchy drums with Simmons-style fills, and a laser-harp theme with echoes.
//! The finale stacks both.
//!
//! Arrangement (64-row patterns, 4 bars each):
//! wind intro · rhythm box · theme A ×2 · fill · theme B ×2 · break · finale · outro

use super::demo::{gate, n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{factory as fac, presets};

const C: u8 = 0;
const D: u8 = 2;
const EB: u8 = 3;
const F: u8 = 5;
const G: u8 = 7;
const AB: u8 = 8;
const BB: u8 = 10;

// instruments
const STRINGS: u8 = 1;
const BASS: u8 = 2;
const LEAD_A: u8 = 3;
const LEAD_B: u8 = 4;
const SEQ: u8 = 5;
const BKICK: u8 = 6;
const TICK: u8 = 7;
const WOOD: u8 = 8;
const BSNARE: u8 = 9;
const KICK: u8 = 10;
const SNARE: u8 = 11;
const HAT: u8 = 12;
const TOM: u8 = 13;
const WIND: u8 = 14;
const CRASH: u8 = 15;

// channels
const CH_BKICK: usize = 0;
const CH_TICK: usize = 1;
const CH_WOOD: usize = 2;
const CH_BSNARE: usize = 3;
const CH_KICK: usize = 4;
const CH_SNARE: usize = 5;
const CH_HAT: usize = 6;
const CH_TOM: usize = 7;
const CH_BASS: usize = 8;
const CH_SEQ: usize = 9;
const CH_STR: usize = 10; // 10..=12
const CH_LEAD_A: usize = 13;
const CH_LEAD_B: usize = 14;
const CH_WIND: usize = 15;
const CH_CRASH: usize = 16;
const CHANNELS: usize = 17;

type N = (u8, u8);

/// A bar's harmony: root pitch class, string voicing, sequence tones (low to high).
struct Bar {
    root: u8,
    strings: [N; 3],
    seq: [N; 4],
}

/// Section A: Cm – Cm – A♭ – B♭.
const A_BARS: [Bar; 4] = [
    Bar {
        root: C,
        strings: [(G, 3), (C, 4), (EB, 4)],
        seq: [(C, 3), (G, 3), (C, 4), (EB, 4)],
    },
    Bar {
        root: C,
        strings: [(G, 3), (C, 4), (EB, 4)],
        seq: [(C, 3), (G, 3), (C, 4), (EB, 4)],
    },
    Bar {
        root: AB,
        strings: [(AB, 3), (C, 4), (EB, 4)],
        seq: [(AB, 2), (EB, 3), (AB, 3), (C, 4)],
    },
    Bar {
        root: BB,
        strings: [(F, 3), (BB, 3), (D, 4)],
        seq: [(BB, 2), (F, 3), (BB, 3), (D, 4)],
    },
];

/// Section B: A♭ – B♭ – Cm – Cm, rising.
const B_BARS: [Bar; 4] = [
    Bar {
        root: AB,
        strings: [(AB, 3), (C, 4), (EB, 4)],
        seq: [(AB, 2), (EB, 3), (AB, 3), (C, 4)],
    },
    Bar {
        root: BB,
        strings: [(BB, 3), (D, 4), (F, 4)],
        seq: [(BB, 2), (F, 3), (BB, 3), (D, 4)],
    },
    Bar {
        root: C,
        strings: [(C, 4), (EB, 4), (G, 4)],
        seq: [(C, 3), (G, 3), (C, 4), (EB, 4)],
    },
    Bar {
        root: C,
        strings: [(C, 4), (EB, 4), (G, 4)],
        seq: [(C, 3), (G, 3), (C, 4), (EB, 4)],
    },
];

/// Lead lines: (row, note, glide into it). A rest is written as note 0.
type Line = &'static [(usize, N, bool)];
const THEME_A1: Line = &[
    (0, (G, 5), false),
    (12, (F, 5), false),
    (16, (EB, 5), false),
    (24, (D, 5), false),
    (28, (C, 5), false),
    (32, (EB, 5), false),
    (40, (C, 5), true),
    (44, (AB, 4), false),
    (48, (D, 5), false),
    (52, (F, 5), false),
    (56, (BB, 5), true),
];
const THEME_A2: Line = &[
    (0, (C, 6), false),
    (10, (BB, 5), false),
    (12, (G, 5), false),
    (16, (EB, 5), true),
    (28, (D, 5), false),
    (32, (C, 5), false),
    (36, (EB, 5), false),
    (40, (G, 5), false),
    (44, (AB, 5), false),
    (48, (BB, 5), false),
    (56, (G, 5), true),
];
const THEME_B1: Line = &[
    (0, (EB, 5), false),
    (6, (C, 5), false),
    (8, (EB, 5), false),
    (12, (AB, 5), false),
    (16, (F, 5), false),
    (22, (D, 5), false),
    (24, (F, 5), false),
    (28, (BB, 5), false),
    (32, (G, 5), false),
    (44, (BB, 5), false),
    (48, (C, 6), true),
    (56, (BB, 5), false),
    (60, (G, 5), false),
];
const THEME_B2: Line = &[
    (0, (AB, 5), false),
    (4, (G, 5), false),
    (8, (EB, 5), false),
    (12, (C, 5), false),
    (16, (D, 5), false),
    (20, (F, 5), false),
    (24, (BB, 5), false),
    (28, (D, 6), false),
    (32, (C, 6), false),
    (40, (G, 5), false),
    (48, (EB, 6), true),
    (56, (D, 6), false),
    (60, (C, 6), false),
];

#[derive(Clone, Copy, Default)]
struct Layers {
    /// Preset rhythm box (A feel)
    rhythm_box: bool,
    /// Punchy kit (B feel)
    drums: bool,
    /// dotted A-style bass bounce
    bounce: bool,
    /// straight 8th bass (B feel)
    drive_bass: bool,
    /// 16th sequence with a Zxx cutoff sweep
    seq: Option<(u8, u8)>,
    strings: Option<u8>,
    wind: bool,
    crash: bool,
    fill: bool,
}

fn put_line(p: &mut Pattern, ch: usize, inst: u8, line: Line, vol: u8) {
    for &(row, (pc, oct), glide) in line {
        if glide {
            put(p, row, ch, n(pc, oct), 0, VOL_NONE);
            put_fx(p, row, ch, b'G', 0x0C);
            for r in row + 1..(row + 3).min(p.rows) {
                put_fx(p, r, ch, b'G', 0x00);
            }
        } else {
            put(p, row, ch, n(pc, oct), inst, vol);
        }
    }
}

fn pattern(bars: &[Bar; 4], l: Layers) -> Pattern {
    let mut p = Pattern::new(64, CHANNELS);
    for (b, bar) in bars.iter().enumerate() {
        let r0 = b * 16;
        if l.rhythm_box {
            for step in 0..16 {
                let row = r0 + step;
                if matches!(step, 0 | 6 | 8) {
                    put(
                        &mut p,
                        row,
                        CH_BKICK,
                        n(C, 3),
                        BKICK,
                        if step == 6 { 40 } else { 56 },
                    );
                }
                if step % 2 == 0 {
                    put(
                        &mut p,
                        row,
                        CH_TICK,
                        n(C, 5),
                        TICK,
                        if step % 4 == 0 { 30 } else { 22 },
                    );
                }
                if matches!(step, 4 | 12) {
                    put(&mut p, row, CH_BSNARE, n(C, 4), BSNARE, 44);
                }
                if matches!(step, 3 | 10 | 14) {
                    put(
                        &mut p,
                        row,
                        CH_WOOD,
                        n(if step == 10 { G } else { C }, 4),
                        WOOD,
                        30,
                    );
                }
            }
        }
        if l.drums {
            for step in 0..16 {
                let row = r0 + step;
                if step % 4 == 0 {
                    put(&mut p, row, CH_KICK, n(C, 3), KICK, 58);
                }
                if matches!(step, 4 | 12) {
                    put(&mut p, row, CH_SNARE, n(C, 4), SNARE, 52);
                    gate(&mut p, row, CH_SNARE, 2);
                }
                put(
                    &mut p,
                    row,
                    CH_HAT,
                    n(C, 5),
                    HAT,
                    if step % 4 == 2 { 34 } else { 20 },
                );
            }
        }
        if l.bounce {
            // the dotted "boom - ba" of a sequenced bass: root, octave up a 16th before the beat
            for beat in 0..4 {
                let row = r0 + beat * 4;
                let (low, high) = if beat == 3 {
                    (n(bar.root + 7, 1).min(n(bar.root, 2) + 7), n(bar.root, 3))
                } else {
                    (n(bar.root, 2), n(bar.root, 3))
                };
                put(&mut p, row, CH_BASS, low, BASS, 56);
                put(&mut p, row + 3, CH_BASS, high, BASS, 38);
            }
        }
        if l.drive_bass {
            for e in 0..8 {
                put(
                    &mut p,
                    r0 + e * 2,
                    CH_BASS,
                    n(bar.root, 2),
                    BASS,
                    if e % 2 == 0 { 58 } else { 44 },
                );
            }
        }
        if let Some(v) = l.strings {
            let prev = if b == 0 {
                None
            } else {
                Some(&bars[b - 1].strings)
            };
            if prev != Some(&bar.strings) {
                for (k, &(pc, oct)) in bar.strings.iter().enumerate() {
                    put(&mut p, r0, CH_STR + k, n(pc, oct), STRINGS, v);
                }
            }
        }
    }
    if let Some((z0, z1)) = l.seq {
        const ORDER: [usize; 16] = [0, 2, 1, 2, 3, 2, 1, 2, 0, 2, 1, 3, 2, 3, 1, 2];
        for row in 0..64 {
            let bar = &bars[row / 16];
            let (pc, oct) = bar.seq[ORDER[row % 16]];
            let accent = row % 4 == 0;
            put(
                &mut p,
                row,
                CH_SEQ,
                n(pc, oct + 1),
                SEQ,
                if accent { 50 } else { 36 },
            );
            let z = z0 as i32 + (z1 as i32 - z0 as i32) * row as i32 / 63;
            put_fx(&mut p, row, CH_SEQ, b'Z', z as u8);
        }
    }
    if l.wind {
        put(&mut p, 0, CH_WIND, n(C, 4), WIND, 50);
        put(&mut p, 56, CH_WIND, NOTE_OFF, 0, VOL_NONE);
    }
    if l.crash {
        put(&mut p, 0, CH_CRASH, n(C, 5), CRASH, 40);
    }
    if l.fill {
        // Simmons-style tom run over the last bar, high to low
        let toms = [(G, 4), (EB, 4), (C, 4), (AB, 3), (F, 3), (C, 3)];
        for (k, row) in (48..64).step_by(2).enumerate() {
            let (pc, oct) = toms[(k * toms.len() / 8).min(toms.len() - 1)];
            put(&mut p, row, CH_TOM, n(pc, oct), TOM, 44 + k as u8 * 2);
            for ch in [
                CH_KICK, CH_SNARE, CH_HAT, CH_BKICK, CH_BSNARE, CH_TICK, CH_WOOD,
            ] {
                for r in [row, row + 1] {
                    if let Some(c) = p.cell_mut(r, ch) {
                        *c = Cell::default();
                    }
                }
            }
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Magnetic Shore".into();
    s.tempo = 120;
    s.speed = 6;
    s.mix_volume = 0.95;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_BKICK, "Box Kick"),
            (CH_TICK, "Box Tick"),
            (CH_WOOD, "Wood"),
            (CH_BSNARE, "Box Snare"),
            (CH_KICK, "Kick"),
            (CH_SNARE, "Snare"),
            (CH_HAT, "Hat"),
            (CH_TOM, "Tom"),
            (CH_BASS, "Bass"),
            (CH_SEQ, "Sequence"),
            (CH_STR, "Strings"),
            (CH_LEAD_A, "Lead A"),
            (CH_LEAD_B, "Lead B"),
            (CH_WIND, "Wind"),
            (CH_CRASH, "Crash"),
        ],
    );
    s.instruments = {
        let mut v = vec![
            fac::phased_strings(),
            fac::bounce_bass(),
            fac::ether_lead(),
            fac::laser_harp(),
            fac::seq_pluck(),
            fac::box_kick(),
            fac::box_tick(),
            fac::wood_block(),
            fac::box_snare(),
            fac::punch_kick(),
            presets::gated_snare(),
            fac::hat_909_closed(),
            fac::simmons_tom(),
            fac::wind_sweep(),
            fac::crash_909(),
        ];
        let sends: [(u8, f32, f32); 9] = [
            (STRINGS, 0.0, 0.35),
            (LEAD_A, 0.3, 0.45),
            (LEAD_B, 0.4, 0.4),
            (SEQ, 0.15, 0.1),
            (BSNARE, 0.0, 0.25),
            (WOOD, 0.2, 0.2),
            (SNARE, 0.0, 0.3),
            (TOM, 0.0, 0.3),
            (WIND, 0.0, 0.4),
        ];
        for (i, d, r) in sends {
            v[i as usize - 1].delay_send = d;
            v[i as usize - 1].reverb_send = r;
        }
        v
    };
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.42,
        delay_tone: 0.5,
        delay_level: 0.75,
        reverb_size: 0.8,
        reverb_damp: 0.4,
        reverb_level: 0.9,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_TICK, 0.3),
        (CH_WOOD, -0.35),
        (CH_HAT, 0.25),
        (CH_TOM, -0.15),
        (CH_SEQ, 0.15),
        (CH_STR, -0.35),
        (CH_STR + 2, 0.35),
        (CH_LEAD_A, -0.1),
        (CH_LEAD_B, 0.1),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let a = Layers {
        rhythm_box: true,
        bounce: true,
        strings: Some(40),
        ..Default::default()
    };
    let b = Layers {
        drums: true,
        drive_bass: true,
        strings: Some(36),
        ..Default::default()
    };
    let with_line = |mut p: Pattern, ch: usize, inst: u8, line: Line, vol: u8| {
        put_line(&mut p, ch, inst, line, vol);
        p
    };

    s.patterns = vec![
        // 0 intro: wind and phased strings alone
        pattern(
            &A_BARS,
            Layers {
                wind: true,
                strings: Some(36),
                ..Default::default()
            },
        ),
        // 1 rhythm box and bounce bass
        pattern(&A_BARS, a),
        // 2, 3 theme A on the breathy lead
        with_line(pattern(&A_BARS, a), CH_LEAD_A, LEAD_A, THEME_A1, 48),
        with_line(pattern(&A_BARS, a), CH_LEAD_A, LEAD_A, THEME_A2, 48),
        // 4 transition: the sequence fades in under the bounce, tom fill
        pattern(
            &A_BARS,
            Layers {
                seq: Some((0x14, 0x34)),
                fill: true,
                ..a
            },
        ),
        // 5, 6 theme B: driving sequence, punchy kit, laser harp
        with_line(
            pattern(
                &B_BARS,
                Layers {
                    seq: Some((0x34, 0x48)),
                    crash: true,
                    ..b
                },
            ),
            CH_LEAD_B,
            LEAD_B,
            THEME_B1,
            50,
        ),
        with_line(
            pattern(
                &B_BARS,
                Layers {
                    seq: Some((0x48, 0x58)),
                    fill: true,
                    ..b
                },
            ),
            CH_LEAD_B,
            LEAD_B,
            THEME_B2,
            50,
        ),
        // 7 break: strings, wind, the sequence closing down, the rhythm box ticking on
        pattern(
            &A_BARS,
            Layers {
                seq: Some((0x40, 0x10)),
                wind: true,
                strings: Some(42),
                rhythm_box: true,
                ..Default::default()
            },
        ),
        // 8 finale part 1: everything, theme A over the sequence
        with_line(
            pattern(
                &A_BARS,
                Layers {
                    seq: Some((0x30, 0x50)),
                    drums: true,
                    crash: true,
                    ..a
                },
            ),
            CH_LEAD_A,
            LEAD_A,
            THEME_A1,
            50,
        ),
        // 9 finale part 2: theme B and its echo on the breathy lead an octave down
        {
            let mut p = pattern(
                &B_BARS,
                Layers {
                    seq: Some((0x50, 0x60)),
                    crash: true,
                    fill: true,
                    ..b
                },
            );
            put_line(&mut p, CH_LEAD_B, LEAD_B, THEME_B2, 52);
            put_line(&mut p, CH_LEAD_A, LEAD_A, THEME_B1, 34);
            p
        },
        // 10 outro: Cm strings ringing out over the rhythm box and wind
        {
            let mut p = pattern(
                &A_BARS,
                Layers {
                    rhythm_box: true,
                    wind: true,
                    ..Default::default()
                },
            );
            for (k, &(pc, oct)) in A_BARS[0].strings.iter().enumerate() {
                put(&mut p, 0, CH_STR + k, n(pc, oct), STRINGS, 44);
                put(&mut p, 40, CH_STR + k, NOTE_OFF, 0, VOL_NONE);
            }
            put(&mut p, 0, CH_LEAD_A, n(G, 5), LEAD_A, 44);
            put(&mut p, 24, CH_LEAD_A, n(C, 5), 0, VOL_NONE);
            put_fx(&mut p, 24, CH_LEAD_A, b'G', 0x04);
            for r in 25..32 {
                put_fx(&mut p, r, CH_LEAD_A, b'G', 0x00);
            }
            put(&mut p, 40, CH_LEAD_A, NOTE_OFF, 0, VOL_NONE);
            // the box stops after two bars
            for ch in [CH_BKICK, CH_TICK, CH_WOOD, CH_BSNARE] {
                for r in 32..64 {
                    if let Some(c) = p.cell_mut(r, ch) {
                        *c = Cell::default();
                    }
                }
            }
            put_fx(&mut p, 48, CH_CRASH, b'C', 0);
            p
        },
    ];
    s.orders = vec![
        0, 1, 2, 3, 2, 3, 4, 5, 6, 5, 6, 7, 8, 9, 8, 9, 10, ORDER_END,
    ];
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
        let samples = render_song(Arc::new(demo_song()), 44100, 8.0, &Progress::default()).unwrap();
        let secs = samples.len() as f32 / 2.0 / 44100.0;
        // 16 × 64 rows + 49 outro rows at 0.125 s ≈ 134 s, plus tail
        assert!(secs > 134.0 && secs < 143.0, "length {secs}");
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
