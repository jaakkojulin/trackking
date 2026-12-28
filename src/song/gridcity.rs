//! "Grid City": precise, robotic electro-pop in G minor in the spirit of late-70s/early-80s
//! German electronic music. A 16th-note octave bass, tight electro drums with metallic hits,
//! a staccato sequence, pocket-calculator blips, a pure square-wave hook, a vocoder choir and a
//! robot voice whose syllables are spelled with Zxx vowel changes on the formant filter.
//!
//! Arrangement (64-row patterns, 4 bars each):
//! intro · beat · sequence · verse ×2 · chorus ×2 · bridge · verse · chorus ×2 · finale · outro

use super::demo::{n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::factory as fac;

const C: u8 = 0;
const D: u8 = 2;
const EB: u8 = 3;
const F: u8 = 5;
const G: u8 = 7;
const A: u8 = 9;
const BB: u8 = 10;

// instruments
const KICK: u8 = 1;
const SNARE: u8 = 2;
const HAT: u8 = 3;
const METAL: u8 = 4;
const CLAP: u8 = 5;
const BASS: u8 = 6;
const SEQ: u8 = 7;
const LEAD: u8 = 8;
const CHOIR: u8 = 9;
const VOICE: u8 = 10;
const BLIP: u8 = 11;
const TOM: u8 = 12;

// channels
const CH_KICK: usize = 0;
const CH_SNARE: usize = 1;
const CH_HAT: usize = 2;
const CH_METAL: usize = 3;
const CH_CLAP: usize = 4;
const CH_TOM: usize = 5;
const CH_BASS: usize = 6;
const CH_SEQ: usize = 7;
const CH_CHOIR: usize = 8; // 8..=10
const CH_LEAD: usize = 11;
const CH_VOICE: usize = 12;
const CH_BLIP: usize = 13; // 13..=14
const CHANNELS: usize = 15;

type N = (u8, u8);

struct Bar {
    root: u8,
    choir: [N; 3],
    seq: [N; 4],
}

/// Verse: Gm – Gm – E♭ – F.
const VERSE: [Bar; 4] = [
    Bar {
        root: G,
        choir: [(D, 4), (G, 4), (BB, 4)],
        seq: [(G, 4), (BB, 4), (D, 5), (G, 5)],
    },
    Bar {
        root: G,
        choir: [(D, 4), (G, 4), (BB, 4)],
        seq: [(G, 4), (BB, 4), (D, 5), (F, 5)],
    },
    Bar {
        root: EB,
        choir: [(EB, 4), (G, 4), (BB, 4)],
        seq: [(EB, 4), (G, 4), (BB, 4), (EB, 5)],
    },
    Bar {
        root: F,
        choir: [(F, 4), (A, 4), (C, 5)],
        seq: [(F, 4), (A, 4), (C, 5), (F, 5)],
    },
];

/// Chorus: E♭ – F – Gm – Gm.
const CHORUS: [Bar; 4] = [
    Bar {
        root: EB,
        choir: [(EB, 4), (G, 4), (BB, 4)],
        seq: [(EB, 4), (G, 4), (BB, 4), (EB, 5)],
    },
    Bar {
        root: F,
        choir: [(F, 4), (A, 4), (C, 5)],
        seq: [(F, 4), (A, 4), (C, 5), (F, 5)],
    },
    Bar {
        root: G,
        choir: [(D, 4), (G, 4), (BB, 4)],
        seq: [(G, 4), (BB, 4), (D, 5), (G, 5)],
    },
    Bar {
        root: G,
        choir: [(D, 4), (G, 4), (BB, 4)],
        seq: [(G, 4), (BB, 4), (D, 5), (G, 5)],
    },
];

/// Melody notes: (row, note, length in rows).
type Line = &'static [(usize, N, usize)];
const HOOK_A: Line = &[
    (0, (G, 5), 1),
    (2, (G, 5), 1),
    (4, (BB, 5), 1),
    (6, (G, 5), 1),
    (8, (F, 5), 1),
    (10, (EB, 5), 1),
    (12, (F, 5), 4),
    (16, (F, 5), 1),
    (18, (F, 5), 1),
    (20, (A, 5), 1),
    (22, (F, 5), 1),
    (24, (EB, 5), 1),
    (26, (D, 5), 1),
    (28, (C, 5), 4),
    (32, (D, 5), 8),
    (40, (BB, 4), 2),
    (42, (C, 5), 2),
    (44, (D, 5), 2),
    (46, (F, 5), 2),
    (48, (G, 5), 12),
];
const HOOK_B: Line = &[
    (0, (G, 5), 1),
    (2, (G, 5), 1),
    (4, (BB, 5), 1),
    (6, (G, 5), 1),
    (8, (F, 5), 1),
    (10, (EB, 5), 1),
    (12, (F, 5), 4),
    (16, (F, 5), 1),
    (18, (F, 5), 1),
    (20, (A, 5), 1),
    (22, (C, 6), 1),
    (24, (A, 5), 1),
    (26, (F, 5), 1),
    (28, (A, 5), 4),
    (32, (G, 5), 8),
    (40, (F, 5), 2),
    (42, (D, 5), 2),
    (44, (BB, 4), 2),
    (46, (C, 5), 2),
    (48, (D, 5), 4),
    (52, (G, 5), 8),
];

/// Robot-voice syllables per bar: (row, vowel 0..4 = A E I O U, length, higher pitch).
const SPEECH: [&[(usize, u8, usize, bool)]; 4] = [
    &[
        (0, 0, 2, false),
        (2, 2, 2, false),
        (4, 3, 3, false),
        (8, 4, 4, true),
    ],
    &[
        (0, 1, 2, false),
        (2, 0, 2, false),
        (6, 3, 2, false),
        (8, 2, 2, true),
        (10, 4, 4, false),
    ],
    &[
        (0, 0, 2, false),
        (2, 2, 2, false),
        (4, 3, 3, false),
        (8, 4, 4, true),
    ],
    &[
        (0, 3, 2, false),
        (4, 1, 2, true),
        (6, 0, 2, false),
        (8, 4, 6, false),
    ],
];

#[derive(Clone, Copy, Default)]
struct Layers {
    kick: bool,
    snare: bool,
    hats: bool,
    metal: bool,
    clap: bool,
    bass: bool,
    /// staccato 16th sequence with a Zxx sweep
    seq: Option<(u8, u8)>,
    choir: Option<u8>,
    voice: bool,
    blips: bool,
    fill: bool,
}

fn put_line(p: &mut Pattern, ch: usize, inst: u8, line: Line, vol: u8) {
    for &(row, (pc, oct), len) in line {
        put(p, row, ch, n(pc, oct), inst, vol);
        let end = row + len;
        if end < p.rows && p.cell(end, ch).note == NOTE_NONE {
            put(p, end, ch, NOTE_OFF, 0, VOL_NONE);
        }
    }
}

fn pattern(bars: &[Bar; 4], l: Layers) -> Pattern {
    let mut p = Pattern::new(64, CHANNELS);
    for (b, bar) in bars.iter().enumerate() {
        let r0 = b * 16;
        for step in 0..16 {
            let row = r0 + step;
            if l.kick && matches!(step, 0 | 6 | 8) {
                put(
                    &mut p,
                    row,
                    CH_KICK,
                    n(C, 3),
                    KICK,
                    if step == 6 { 48 } else { 60 },
                );
            }
            if l.snare && matches!(step, 4 | 12) {
                put(&mut p, row, CH_SNARE, n(C, 4), SNARE, 52);
            }
            if l.clap && matches!(step, 4 | 12) {
                put(&mut p, row, CH_CLAP, n(C, 5), CLAP, 34);
            }
            if l.hats && step % 2 == 0 {
                put(
                    &mut p,
                    row,
                    CH_HAT,
                    n(C, 5),
                    HAT,
                    if step % 4 == 2 { 36 } else { 24 },
                );
            }
            if l.metal && matches!(step, 7 | 14) {
                // anvil-like clang, two different pitches
                put(
                    &mut p,
                    row,
                    CH_METAL,
                    n(if step == 7 { G } else { D }, 4),
                    METAL,
                    40,
                );
            }
        }
        if l.bass {
            // machine-like octave pattern: low root, then octave pops
            const STEPS: [Option<bool>; 16] = [
                Some(false),
                None,
                Some(true),
                Some(false),
                None,
                Some(false),
                Some(true),
                None,
                Some(false),
                None,
                Some(true),
                Some(false),
                None,
                Some(false),
                Some(true),
                Some(true),
            ];
            for (step, s) in STEPS.iter().enumerate() {
                if let Some(high) = s {
                    let oct = if *high { 3 } else { 2 };
                    put(
                        &mut p,
                        r0 + step,
                        CH_BASS,
                        n(bar.root, oct),
                        BASS,
                        if *high { 42 } else { 58 },
                    );
                }
            }
        }
        if let Some(v) = l.choir {
            let prev = if b == 0 {
                None
            } else {
                Some(&bars[b - 1].choir)
            };
            if prev != Some(&bar.choir) {
                for (k, &(pc, oct)) in bar.choir.iter().enumerate() {
                    put(&mut p, r0, CH_CHOIR + k, n(pc, oct), CHOIR, v);
                }
            }
        }
        if l.voice {
            // a monotone robot voice; Zxx picks the vowel of each syllable (Z40 + 16 per vowel)
            for &(row, vowel, len, high) in SPEECH[b] {
                let pitch = if high { n(D, 4) } else { n(G, 3) };
                put(&mut p, r0 + row, CH_VOICE, pitch, VOICE, 50);
                put_fx(&mut p, r0 + row, CH_VOICE, b'Z', 0x40 + vowel * 0x10);
                let end = r0 + row + len;
                if end < 64 && p.cell(end, CH_VOICE).note == NOTE_NONE {
                    put(&mut p, end, CH_VOICE, NOTE_OFF, 0, VOL_NONE);
                }
            }
        }
    }
    if let Some((z0, z1)) = l.seq {
        const ORDER: [usize; 8] = [0, 1, 2, 3, 2, 1, 2, 3];
        for row in 0..64 {
            let bar = &bars[row / 16];
            let (pc, oct) = bar.seq[ORDER[row % 8]];
            put(
                &mut p,
                row,
                CH_SEQ,
                n(pc, oct - 1),
                SEQ,
                if row % 4 == 0 { 46 } else { 34 },
            );
            let z = z0 as i32 + (z1 as i32 - z0 as i32) * row as i32 / 63;
            put_fx(&mut p, row, CH_SEQ, b'Z', z as u8);
        }
    }
    if l.blips {
        const ROWS: [usize; 12] = [3, 7, 10, 19, 23, 27, 35, 38, 43, 51, 55, 62];
        const NOTES: [N; 5] = [(G, 6), (BB, 6), (D, 7), (F, 6), (C, 7)];
        for (k, &row) in ROWS.iter().enumerate() {
            let (pc, oct) = NOTES[(k * 3) % NOTES.len()];
            put(&mut p, row, CH_BLIP + k % 2, n(pc, oct), BLIP, 30);
        }
    }
    if l.fill {
        let toms = [(D, 4), (BB, 3), (G, 3), (EB, 3), (C, 3), (G, 2)];
        for (k, row) in (52..64).step_by(2).enumerate() {
            put(
                &mut p,
                row,
                CH_TOM,
                n(toms[k].0, toms[k].1),
                TOM,
                44 + 2 * k as u8,
            );
            for ch in [CH_KICK, CH_SNARE, CH_HAT, CH_METAL, CH_CLAP] {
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
    s.name = "Grid City".into();
    s.tempo = 118;
    s.speed = 6;
    s.mix_volume = 0.95;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_SNARE, "Snare"),
            (CH_HAT, "Hat"),
            (CH_METAL, "Metal"),
            (CH_CLAP, "Clap"),
            (CH_TOM, "Tom"),
            (CH_BASS, "Bass"),
            (CH_SEQ, "Sequence"),
            (CH_CHOIR, "Choir"),
            (CH_LEAD, "Lead"),
            (CH_VOICE, "Voice"),
            (CH_BLIP, "Blip"),
        ],
    );
    s.instruments = {
        let mut v = vec![
            fac::electro_kick(),
            fac::electro_snare(),
            fac::hat_808_closed(),
            fac::metal_hit(),
            fac::clap_909(),
            fac::electro_bass(),
            fac::seq_pluck(),
            fac::pure_square(),
            fac::robot_choir(),
            fac::robot_voice(),
            fac::calculator(),
            fac::simmons_tom(),
        ];
        let sends: [(u8, f32, f32); 8] = [
            (SNARE, 0.0, 0.2),
            (METAL, 0.25, 0.3),
            (CLAP, 0.0, 0.2),
            (SEQ, 0.1, 0.05),
            (LEAD, 0.25, 0.2),
            (CHOIR, 0.05, 0.35),
            (VOICE, 0.15, 0.2),
            (BLIP, 0.4, 0.25),
        ];
        for (i, d, r) in sends {
            v[i as usize - 1].delay_send = d;
            v[i as usize - 1].reverb_send = r;
        }
        v
    };
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.35,
        delay_tone: 0.6,
        delay_level: 0.7,
        reverb_size: 0.55,
        reverb_damp: 0.5,
        reverb_level: 0.7,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_HAT, 0.3),
        (CH_METAL, -0.35),
        (CH_SEQ, 0.2),
        (CH_CHOIR, -0.4),
        (CH_CHOIR + 2, 0.4),
        (CH_BLIP, -0.6),
        (CH_BLIP + 1, 0.6),
        (CH_TOM, -0.15),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let beat = Layers {
        kick: true,
        snare: true,
        hats: true,
        bass: true,
        ..Default::default()
    };
    let verse = Layers {
        metal: true,
        seq: Some((0x30, 0x40)),
        voice: true,
        ..beat
    };
    let chorus = Layers {
        metal: true,
        clap: true,
        seq: Some((0x40, 0x50)),
        choir: Some(42),
        blips: true,
        ..beat
    };
    let with_line = |mut p: Pattern, line: Line| {
        put_line(&mut p, CH_LEAD, LEAD, line, 50);
        p
    };

    s.patterns = vec![
        // 0 intro: calculator blips and the choir fading in, a lone metal clang
        {
            let mut p = pattern(
                &VERSE,
                Layers {
                    blips: true,
                    choir: Some(36),
                    ..Default::default()
                },
            );
            put(&mut p, 56, CH_METAL, n(G, 4), METAL, 44);
            p
        },
        // 1 the machine starts: drums and bass
        pattern(
            &VERSE,
            Layers {
                metal: true,
                ..beat
            },
        ),
        // 2 the sequence joins, filter opening
        pattern(
            &VERSE,
            Layers {
                metal: true,
                seq: Some((0x18, 0x38)),
                fill: true,
                ..beat
            },
        ),
        // 3, 4 verse: the robot voice speaks, choir underneath in the second half
        pattern(&VERSE, verse),
        pattern(
            &VERSE,
            Layers {
                choir: Some(34),
                fill: true,
                ..verse
            },
        ),
        // 5, 6 chorus: square-wave hook
        with_line(pattern(&CHORUS, chorus), HOOK_A),
        with_line(
            pattern(
                &CHORUS,
                Layers {
                    fill: true,
                    ..chorus
                },
            ),
            HOOK_B,
        ),
        // 7 bridge: drums out, the choir swells through the vowels over bass and blips
        {
            let mut p = pattern(
                &VERSE,
                Layers {
                    bass: true,
                    metal: true,
                    blips: true,
                    choir: Some(46),
                    ..Default::default()
                },
            );
            for row in 0..64 {
                // vowel sweep O → A → I → O → U across the pattern
                let z = [0x70u8, 0x40, 0x60, 0x70, 0x80][row * 5 / 64];
                for k in 0..3 {
                    put_fx(&mut p, row, CH_CHOIR + k, b'Z', z);
                }
            }
            p
        },
        // 8 verse again, sequence brighter
        pattern(
            &VERSE,
            Layers {
                seq: Some((0x40, 0x50)),
                choir: Some(34),
                ..verse
            },
        ),
        // 9 finale: hook + robot voice together
        with_line(
            pattern(
                &CHORUS,
                Layers {
                    voice: true,
                    ..chorus
                },
            ),
            HOOK_A,
        ),
        // 10 finale 2 with tom fill
        with_line(
            pattern(
                &CHORUS,
                Layers {
                    voice: true,
                    fill: true,
                    seq: Some((0x50, 0x58)),
                    ..chorus
                },
            ),
            HOOK_B,
        ),
        // 11 outro: the machine winds down — sequence closing, drums drop out after two bars
        {
            let mut p = pattern(
                &VERSE,
                Layers {
                    seq: Some((0x40, 0x10)),
                    choir: Some(40),
                    blips: true,
                    ..beat
                },
            );
            for ch in [CH_KICK, CH_SNARE, CH_HAT, CH_BASS] {
                for r in 32..64 {
                    if let Some(c) = p.cell_mut(r, ch) {
                        *c = Cell::default();
                    }
                }
            }
            for k in 0..3 {
                put(&mut p, 48, CH_CHOIR + k, NOTE_OFF, 0, VOL_NONE);
            }
            put(&mut p, 32, CH_METAL, n(G, 4), METAL, 48);
            p
        },
    ];
    s.orders = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 5, 6, 9, 10, 11, ORDER_END];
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
        // 14 patterns × 64 rows × 6 ticks at 118 BPM ≈ 114 s, plus tail
        assert!(secs > 114.0 && secs < 122.0, "length {secs}");
        assert!(peak < 0.98 && peak > 0.3, "peak {peak}");
    }
}
