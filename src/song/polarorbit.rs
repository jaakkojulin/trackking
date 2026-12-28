//! "Polar Orbit": mid-80s Berlin-school synth music in A minor, played the way a modern
//! Finnish one-man synth orchestra would on stage. Two interlocking sequencer lines (a
//! resonant 16th-note ostinato whose filter is swept with Zxx, and a galloping octave bass),
//! big Jupiter-style PWM strings and brass stabs, a screaming sync lead and a fat unison lead
//! that glide into their notes, cross-modulated bells, a glassy arpeggio and a punchy
//! electronic kit with a gated snare and tom fills.
//!
//! Arrangement (64-row patterns, 4 bars each, 124 BPM):
//! intro · sequencer · groove · theme A ×2 · theme B ×2 · breakdown · build ·
//! finale A · finale B ×2 · outro

use super::demo::{gate, n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{factory as fac, presets};

const C: u8 = 0;
const D: u8 = 2;
const E: u8 = 4;
const F: u8 = 5;
const G: u8 = 7;
const GS: u8 = 8;
const A: u8 = 9;
const B: u8 = 11;

// instruments
const SEQ: u8 = 1;
const BASS: u8 = 2;
const STRINGS: u8 = 3;
const BRASS: u8 = 4;
const STAB: u8 = 5;
const PAD: u8 = 6;
const SYNC_LEAD: u8 = 7;
const UNI_LEAD: u8 = 8;
const BELL: u8 = 9;
const ARP: u8 = 10;
const KICK: u8 = 11;
const SNARE: u8 = 12;
const HAT: u8 = 13;
const TOM: u8 = 14;
const CRASH: u8 = 15;

// channels
const CH_KICK: usize = 0;
const CH_SNARE: usize = 1;
const CH_HAT: usize = 2;
const CH_TOM: usize = 3;
const CH_CRASH: usize = 4;
const CH_BASS: usize = 5;
const CH_SEQ: usize = 6;
const CH_ARP: usize = 7;
const CH_CHORD: usize = 8; // 8..=10
const CH_PAD: usize = 11; // 11..=12
const CH_STAB: usize = 13; // 13..=15
const CH_SYNC: usize = 16;
const CH_UNI: usize = 17;
const CH_BELL: usize = 18;
const CHANNELS: usize = 19;

type N = (u8, u8);

/// A bar's harmony: chord voicing (low to high) and the four sequencer tones.
struct Bar {
    chord: [N; 3],
    seq: [N; 4],
}

/// Section A: Am – F – C – G.
const A_BARS: [Bar; 4] = [
    Bar {
        chord: [(A, 3), (C, 4), (E, 4)],
        seq: [(A, 2), (E, 3), (A, 3), (C, 4)],
    },
    Bar {
        chord: [(A, 3), (C, 4), (F, 4)],
        seq: [(F, 2), (C, 3), (F, 3), (A, 3)],
    },
    Bar {
        chord: [(G, 3), (C, 4), (E, 4)],
        seq: [(C, 3), (G, 3), (C, 4), (E, 4)],
    },
    Bar {
        chord: [(G, 3), (B, 3), (D, 4)],
        seq: [(G, 2), (D, 3), (G, 3), (B, 3)],
    },
];

/// Section B: Dm – Am – F – E, the E major pulling back home.
const B_BARS: [Bar; 4] = [
    Bar {
        chord: [(A, 3), (D, 4), (F, 4)],
        seq: [(D, 3), (A, 3), (D, 4), (F, 4)],
    },
    Bar {
        chord: [(A, 3), (C, 4), (E, 4)],
        seq: [(A, 2), (E, 3), (A, 3), (C, 4)],
    },
    Bar {
        chord: [(A, 3), (C, 4), (F, 4)],
        seq: [(F, 2), (C, 3), (F, 3), (A, 3)],
    },
    Bar {
        chord: [(GS, 3), (B, 3), (E, 4)],
        seq: [(E, 2), (B, 2), (E, 3), (GS, 3)],
    },
];

/// Lead lines: (row, note, glide into it).
type Line = &'static [(usize, N, bool)];

const THEME_A1: Line = &[
    (0, (A, 5), false),
    (8, (G, 5), false),
    (12, (E, 5), false),
    (16, (F, 5), true),
    (24, (E, 5), false),
    (28, (C, 5), false),
    (32, (E, 5), false),
    (36, (G, 5), false),
    (40, (C, 6), true),
    (48, (B, 5), false),
    (52, (D, 6), false),
    (56, (B, 5), false),
    (60, (G, 5), false),
];
const THEME_A2: Line = &[
    (0, (C, 6), false),
    (4, (B, 5), false),
    (8, (A, 5), false),
    (12, (E, 5), false),
    (16, (F, 5), false),
    (20, (A, 5), false),
    (24, (C, 6), false),
    (28, (A, 5), false),
    (32, (G, 5), false),
    (40, (E, 5), false),
    (44, (G, 5), false),
    (48, (D, 6), true),
    (56, (B, 5), false),
];
const THEME_B1: Line = &[
    (0, (F, 5), false),
    (4, (E, 5), false),
    (8, (D, 5), false),
    (12, (A, 5), false),
    (16, (C, 6), true),
    (24, (B, 5), false),
    (28, (A, 5), false),
    (32, (A, 5), false),
    (36, (C, 6), false),
    (40, (F, 6), true),
    (48, (E, 6), false),
    (52, (D, 6), false),
    (56, (B, 5), false),
    (60, (GS, 5), false),
];
const THEME_B2: Line = &[
    (0, (D, 6), false),
    (6, (C, 6), false),
    (8, (A, 5), false),
    (12, (F, 5), false),
    (16, (E, 5), false),
    (20, (A, 5), false),
    (24, (C, 6), false),
    (28, (E, 6), true),
    (32, (F, 6), false),
    (36, (E, 6), false),
    (40, (C, 6), false),
    (44, (A, 5), false),
    (48, (B, 5), true),
    (56, (GS, 5), false),
    (60, (B, 5), false),
];

#[derive(Clone, Copy, Default)]
struct Layers {
    /// 16th sequencer with a Zxx sweep from .0 to .1
    seq: Option<(u8, u8)>,
    /// galloping octave bass
    bass: bool,
    /// 16th hats only
    hats: bool,
    /// full kit
    drums: bool,
    /// sustained chords: instrument and volume
    chords: Option<(u8, u8)>,
    /// sweep pad on root + fifth for the whole pattern
    pad: bool,
    /// cross-mod bell accents
    bells: bool,
    /// glassy 8th-note arpeggio two octaves up
    arp: bool,
    /// syncopated brass stabs
    stabs: bool,
    crash: bool,
    /// tom fill over the last bar
    fill: bool,
    /// snare roll building over the last bar
    roll: bool,
}

fn put_line(p: &mut Pattern, ch: usize, inst: u8, line: Line, vol: u8, transpose_oct: i8) {
    for &(row, (pc, oct), glide) in line {
        let note = n(pc, (oct as i8 + transpose_oct) as u8);
        if glide {
            // slide into the note from the previous one
            put(p, row, ch, note, 0, VOL_NONE);
            put_fx(p, row, ch, b'G', 0x10);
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
    for (b, bar) in bars.iter().enumerate() {
        let r0 = b * 16;
        let (root, root_oct) = bar.seq[0];
        if l.drums || l.hats {
            for step in 0..16 {
                put(
                    &mut p,
                    r0 + step,
                    CH_HAT,
                    n(C, 5),
                    HAT,
                    match step % 4 {
                        0 => 46,
                        2 => 56,
                        _ => 34,
                    },
                );
            }
        }
        if l.drums {
            for step in 0..16 {
                let row = r0 + step;
                // four on the floor, plus a pushed kick before beat 3 every other bar
                if step % 4 == 0 || (b % 2 == 1 && step == 7) {
                    put(
                        &mut p,
                        row,
                        CH_KICK,
                        n(C, 3),
                        KICK,
                        if step == 7 { 40 } else { 50 },
                    );
                }
                if matches!(step, 4 | 12) {
                    put(&mut p, row, CH_SNARE, n(C, 4), SNARE, 50);
                    gate(&mut p, row, CH_SNARE, 2);
                }
            }
        }
        if l.bass {
            // the gallop: low, low, octave up — on every beat
            for beat in 0..4 {
                let row = r0 + beat * 4;
                let low = n(root, root_oct.saturating_sub(1).max(1));
                put(&mut p, row, CH_BASS, low, BASS, 56);
                put(&mut p, row + 2, CH_BASS, low, BASS, 44);
                put(&mut p, row + 3, CH_BASS, low + 12, BASS, 40);
            }
        }
        if let Some((inst, vol)) = l.chords {
            let prev = (b > 0).then(|| &bars[b - 1].chord);
            if prev != Some(&bar.chord) {
                for (k, &(pc, oct)) in bar.chord.iter().enumerate() {
                    put(&mut p, r0, CH_CHORD + k, n(pc, oct), inst, vol);
                }
            }
        }
        if l.stabs {
            // "ba - ba-ba" on 1, the and of 2, and 4
            for (step, vol) in [(0, 46), (6, 40), (12, 42)] {
                for (k, &(pc, oct)) in bar.chord.iter().enumerate() {
                    put(&mut p, r0 + step, CH_STAB + k, n(pc, oct + 1), STAB, vol);
                    gate(&mut p, r0 + step, CH_STAB + k, 2);
                }
            }
        }
        if l.arp {
            const UP_DOWN: [usize; 8] = [0, 1, 2, 3, 2, 1, 2, 3];
            for (k, &i) in UP_DOWN.iter().enumerate() {
                let (pc, oct) = bar.seq[i];
                put(&mut p, r0 + k * 2, CH_ARP, n(pc, oct + 2), ARP, 36);
            }
        }
        if l.bells {
            let (pc, oct) = bar.chord[2];
            put(&mut p, r0, CH_BELL, n(pc, oct + 2), BELL, 36);
            if b % 2 == 1 {
                let (pc, oct) = bar.chord[1];
                put(&mut p, r0 + 10, CH_BELL, n(pc, oct + 2), BELL, 28);
            }
        }
    }
    if let Some((z0, z1)) = l.seq {
        // a Berlin-school ostinato: the four tones in a pattern that never quite repeats
        const ORDER: [usize; 16] = [0, 2, 1, 3, 0, 2, 1, 2, 0, 3, 1, 2, 0, 2, 3, 1];
        for row in 0..64 {
            let bar = &bars[row / 16];
            let (pc, oct) = bar.seq[ORDER[row % 16]];
            put(
                &mut p,
                row,
                CH_SEQ,
                n(pc, oct + 1),
                SEQ,
                if row % 4 == 0 { 56 } else { 44 },
            );
            let z = z0 as i32 + (z1 as i32 - z0 as i32) * row as i32 / 63;
            put_fx(&mut p, row, CH_SEQ, b'Z', z as u8);
        }
    }
    if l.pad {
        let (pc, oct) = bars[0].seq[0];
        put(&mut p, 0, CH_PAD, n(pc, oct + 1), PAD, 44);
        put(&mut p, 0, CH_PAD + 1, n(pc + 7, oct + 1), PAD, 40);
    }
    if l.crash {
        put(&mut p, 0, CH_CRASH, n(C, 5), CRASH, 40);
    }
    if l.fill || l.roll {
        // clear the kit over the last bar
        for ch in [CH_KICK, CH_SNARE, CH_HAT] {
            for r in 48..64 {
                if let Some(c) = p.cell_mut(r, ch) {
                    *c = Cell::default();
                }
            }
        }
    }
    if l.fill {
        let toms = [
            (A, 4),
            (F, 4),
            (D, 4),
            (A, 3),
            (F, 3),
            (D, 3),
            (A, 2),
            (A, 2),
        ];
        for (k, row) in (48..64).step_by(2).enumerate() {
            let (pc, oct) = toms[k];
            put(&mut p, row, CH_TOM, n(pc, oct), TOM, 42 + k as u8 * 2);
        }
        put(&mut p, 48, CH_KICK, n(C, 3), KICK, 56);
    }
    if l.roll {
        // 8ths then 16ths, getting louder
        for r in 48..64 {
            if r < 56 && r % 2 == 1 {
                continue;
            }
            put(&mut p, r, CH_SNARE, n(C, 4), SNARE, 24 + (r - 48) as u8 * 2);
        }
        for r in (48..64).step_by(4) {
            put(&mut p, r, CH_KICK, n(C, 3), KICK, 54);
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Polar Orbit".into();
    s.tempo = 124;
    s.speed = 6;
    s.mix_volume = 0.9;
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
            (CH_SEQ, "Sequence"),
            (CH_ARP, "Arp"),
            (CH_CHORD, "Chord"),
            (CH_PAD, "Pad"),
            (CH_STAB, "Stab"),
            (CH_SYNC, "Sync Lead"),
            (CH_UNI, "Unison"),
            (CH_BELL, "Bell"),
        ],
    );
    s.instruments = {
        let mut v = vec![
            fac::jp_sequencer(),
            fac::jp_seq_bass(),
            fac::jp_strings(),
            fac::jp_brass(),
            fac::jp_poly_stab(),
            fac::jp_sweep_pad(),
            fac::jp_sync_lead(),
            fac::jp_unison_lead(),
            fac::jp_cross_bell(),
            fac::jp_glass_arp(),
            fac::punch_kick(),
            presets::gated_snare(),
            fac::hat_909_closed(),
            fac::simmons_tom(),
            fac::crash_909(),
        ];
        let sends: [(u8, f32, f32); 11] = [
            (SEQ, 0.2, 0.12),
            (STRINGS, 0.0, 0.4),
            (BRASS, 0.05, 0.35),
            (STAB, 0.15, 0.3),
            (PAD, 0.0, 0.5),
            (SYNC_LEAD, 0.3, 0.35),
            (UNI_LEAD, 0.3, 0.35),
            (BELL, 0.25, 0.45),
            (ARP, 0.4, 0.3),
            (SNARE, 0.0, 0.3),
            (TOM, 0.0, 0.3),
        ];
        for (i, d, r) in sends {
            v[i as usize - 1].delay_send = d;
            v[i as usize - 1].reverb_send = r;
        }
        v
    };
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.38,
        delay_tone: 0.55,
        delay_level: 0.7,
        reverb_size: 0.82,
        reverb_damp: 0.35,
        reverb_level: 0.85,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_HAT, 0.25),
        (CH_TOM, -0.2),
        (CH_SEQ, -0.15),
        (CH_ARP, 0.35),
        (CH_CHORD, -0.3),
        (CH_CHORD + 2, 0.3),
        (CH_PAD, -0.4),
        (CH_PAD + 1, 0.4),
        (CH_STAB, -0.2),
        (CH_STAB + 2, 0.2),
        (CH_SYNC, -0.05),
        (CH_UNI, 0.05),
        (CH_BELL, 0.2),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let groove = Layers {
        seq: Some((0x38, 0x40)),
        bass: true,
        drums: true,
        chords: Some((STRINGS, 38)),
        ..Default::default()
    };
    let theme_b = Layers {
        seq: Some((0x44, 0x50)),
        bass: true,
        drums: true,
        chords: Some((BRASS, 34)),
        stabs: true,
        ..Default::default()
    };
    let lead = |mut p: Pattern, ch: usize, inst: u8, line: Line, vol: u8, oct: i8| {
        put_line(&mut p, ch, inst, line, vol, oct);
        p
    };

    s.patterns = vec![
        // 0 intro: the sweep pad and bells; the sequencer creeps in, filter almost shut
        pattern(
            &A_BARS,
            Layers {
                seq: Some((0x08, 0x28)),
                pad: true,
                bells: true,
                ..Default::default()
            },
        ),
        // 1 the sequencer opens, the bass gallops in under hats
        pattern(
            &A_BARS,
            Layers {
                seq: Some((0x28, 0x38)),
                bass: true,
                hats: true,
                bells: true,
                ..Default::default()
            },
        ),
        // 2 groove: kit, strings, the glassy arpeggio
        pattern(
            &A_BARS,
            Layers {
                arp: true,
                crash: true,
                ..groove
            },
        ),
        // 3, 4 theme A on the sync lead
        lead(
            pattern(&A_BARS, groove),
            CH_SYNC,
            SYNC_LEAD,
            THEME_A1,
            48,
            0,
        ),
        lead(
            pattern(
                &A_BARS,
                Layers {
                    arp: true,
                    fill: true,
                    ..groove
                },
            ),
            CH_SYNC,
            SYNC_LEAD,
            THEME_A2,
            48,
            0,
        ),
        // 5, 6 theme B: brass and stabs, the unison lead takes over
        lead(
            pattern(
                &B_BARS,
                Layers {
                    crash: true,
                    ..theme_b
                },
            ),
            CH_UNI,
            UNI_LEAD,
            THEME_B1,
            60,
            0,
        ),
        lead(
            pattern(
                &B_BARS,
                Layers {
                    fill: true,
                    ..theme_b
                },
            ),
            CH_UNI,
            UNI_LEAD,
            THEME_B2,
            60,
            0,
        ),
        // 7 breakdown: only the sequencer, its filter closing, over pad and bells
        pattern(
            &A_BARS,
            Layers {
                seq: Some((0x48, 0x14)),
                pad: true,
                bells: true,
                ..Default::default()
            },
        ),
        // 8 build: the filter reopens over kick and bass, snare roll into the finale
        pattern(
            &A_BARS,
            Layers {
                seq: Some((0x14, 0x50)),
                bass: true,
                hats: true,
                chords: Some((STRINGS, 34)),
                roll: true,
                ..Default::default()
            },
        ),
        // 9 finale A: everything, theme A an octave up with the arpeggio sparkling
        lead(
            pattern(
                &A_BARS,
                Layers {
                    seq: Some((0x50, 0x58)),
                    arp: true,
                    bells: true,
                    crash: true,
                    ..groove
                },
            ),
            CH_SYNC,
            SYNC_LEAD,
            THEME_A1,
            46,
            1,
        ),
        // 10, 11 finale B: both leads, the sync lead shadowing an octave below
        {
            let p = lead(
                pattern(
                    &B_BARS,
                    Layers {
                        seq: Some((0x58, 0x60)),
                        crash: true,
                        arp: true,
                        ..theme_b
                    },
                ),
                CH_UNI,
                UNI_LEAD,
                THEME_B1,
                60,
                0,
            );
            lead(p, CH_SYNC, SYNC_LEAD, THEME_B1, 34, -1)
        },
        {
            let p = lead(
                pattern(
                    &B_BARS,
                    Layers {
                        seq: Some((0x60, 0x58)),
                        arp: true,
                        fill: true,
                        ..theme_b
                    },
                ),
                CH_UNI,
                UNI_LEAD,
                THEME_B2,
                60,
                0,
            );
            lead(p, CH_SYNC, SYNC_LEAD, THEME_B2, 34, -1)
        },
        // 12 outro: the sequencer winds down into pad, strings and bells
        {
            let mut p = pattern(
                &A_BARS,
                Layers {
                    seq: Some((0x40, 0x04)),
                    pad: true,
                    bells: true,
                    chords: Some((STRINGS, 34)),
                    crash: true,
                    ..Default::default()
                },
            );
            // let the last chord and the pad ring out, then release everything
            for ch in [CH_PAD, CH_PAD + 1, CH_CHORD, CH_CHORD + 1, CH_CHORD + 2] {
                put(&mut p, 60, ch, NOTE_OFF, 0, VOL_NONE);
            }
            for r in 48..64 {
                if let Some(c) = p.cell_mut(r, CH_SEQ) {
                    *c = Cell::default();
                }
            }
            put(&mut p, 48, CH_SEQ, NOTE_OFF, 0, VOL_NONE);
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
        // 13 patterns × 64 rows × 6 ticks at 124 BPM ≈ 100.6 s, plus the tail
        assert!(secs > 100.0 && secs < 108.0, "length {secs}");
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
            "Polar Orbit: {secs:.1}s peak {peak:.2} rms per 8s: {}",
            sec_rms.join(" ")
        );
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
