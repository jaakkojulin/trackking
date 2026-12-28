//! "Night Carriage": a hypnotic, slowly unfolding piece for the PPG Wave style presets, after
//! the early-80s film scores built on one endless sequencer figure. A 16th-note wavetable
//! pluck repeats a four-tone figure whose accents fall every three steps, so the accent
//! pattern drifts across the bar; its filter opens and closes with Zxx over whole sections.
//! A glass-wave layer doubles it in eighths, a sync-wave bass pulses underneath, a vocal pad
//! drifts through its formants, sparse glass bells carry the melody and a pulse-wave lead
//! takes it later. Only a shaker and a soft kick.
//!
//! Arrangement (64-row patterns, 4 bars each, 112 BPM):
//! sequence · bass · glass · bells A · B · B · bells A · lead A · lead B · thinning · all ·
//! fade

use super::demo::{n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{classic, factory as fac, presets};

const C: u8 = 0;
const D: u8 = 2;
const E: u8 = 4;
const F: u8 = 5;
const G: u8 = 7;
const A: u8 = 9;
const AS: u8 = 10;

// instruments
const SEQ: u8 = 1;
const GLASS: u8 = 2;
const BASS: u8 = 3;
const PAD: u8 = 4;
const BELL: u8 = 5;
const LEAD: u8 = 6;
const SHAKER: u8 = 7;
const KICK: u8 = 8;
const ORGAN: u8 = 9;

// channels
const CH_SEQ: usize = 0;
const CH_GLASS: usize = 1;
const CH_BASS: usize = 2;
const CH_PAD: usize = 3; // 3..=5
const CH_BELL: usize = 6;
const CH_LEAD: usize = 7;
const CH_SHAKER: usize = 8;
const CH_KICK: usize = 9;
const CH_ORGAN: usize = 10; // 10..=11
const CHANNELS: usize = 12;

type N = (u8, u8);

/// A bar: the sequencer's four tones (low to high) and the pad's three-note voicing.
struct Bar {
    seq: [N; 4],
    chord: [N; 3],
}

const DM: Bar = Bar {
    seq: [(D, 3), (A, 3), (D, 4), (F, 4)],
    chord: [(D, 4), (F, 4), (A, 4)],
};
const BB: Bar = Bar {
    seq: [(AS, 2), (F, 3), (AS, 3), (D, 4)],
    chord: [(D, 4), (F, 4), (AS, 4)],
};
const CMAJ: Bar = Bar {
    seq: [(C, 3), (G, 3), (C, 4), (E, 4)],
    chord: [(C, 4), (E, 4), (G, 4)],
};
const GM: Bar = Bar {
    seq: [(G, 2), (D, 3), (G, 3), (AS, 3)],
    chord: [(D, 4), (G, 4), (AS, 4)],
};
const AM: Bar = Bar {
    seq: [(A, 2), (E, 3), (A, 3), (C, 4)],
    chord: [(C, 4), (E, 4), (A, 4)],
};

const SECTION_A: [&Bar; 4] = [&DM, &DM, &BB, &CMAJ];
const SECTION_B: [&Bar; 4] = [&GM, &BB, &DM, &AM];

/// The figure, over 16 steps: tones by index into the bar's four.
const FIGURE: [usize; 16] = [0, 2, 1, 2, 3, 2, 1, 2, 0, 2, 1, 3, 2, 1, 2, 3];

/// Melody: (row, note).
type Line = &'static [(usize, N)];

const BELLS_A: Line = &[
    (0, (A, 5)),
    (12, (F, 5)),
    (24, (D, 5)),
    (32, (F, 5)),
    (40, (D, 6)),
    (48, (C, 6)),
    (56, (G, 5)),
];
const BELLS_B: Line = &[
    (0, (AS, 5)),
    (8, (D, 6)),
    (16, (F, 6)),
    (28, (D, 6)),
    (32, (A, 5)),
    (44, (F, 5)),
    (48, (E, 5)),
    (56, (C, 6)),
];
const LEAD_A: Line = &[
    (0, (D, 5)),
    (6, (E, 5)),
    (8, (F, 5)),
    (16, (A, 5)),
    (24, (G, 5)),
    (28, (F, 5)),
    (32, (D, 5)),
    (40, (F, 5)),
    (44, (G, 5)),
    (48, (E, 5)),
    (56, (C, 5)),
];
const LEAD_B: Line = &[
    (0, (G, 5)),
    (6, (A, 5)),
    (8, (AS, 5)),
    (16, (A, 5)),
    (20, (F, 5)),
    (24, (D, 5)),
    (32, (F, 5)),
    (36, (A, 5)),
    (40, (D, 6)),
    (48, (C, 6)),
    (52, (A, 5)),
    (56, (E, 5)),
];

#[derive(Clone, Copy, Default)]
struct Layers {
    /// the sequencer, its filter swept with Zxx from .0 to .1 across the pattern
    seq: Option<(u8, u8)>,
    /// the sequencer's volume scale, in percent (for the fade)
    seq_level: u8,
    /// glass waves in eighths, an octave up
    glass: bool,
    /// sync-wave bass on the eighths
    bass: bool,
    /// vocal pad chords
    pad: bool,
    /// organ wave on root and fifth, low
    organ: bool,
    shaker: bool,
    kick: bool,
}

fn put_melody(p: &mut Pattern, ch: usize, inst: u8, line: Line, vol: u8) {
    for &(row, (pc, oct)) in line {
        put(p, row, ch, n(pc, oct), inst, vol);
    }
}

fn pattern(bars: &[&Bar; 4], l: Layers) -> Pattern {
    let mut p = Pattern::new(64, CHANNELS);
    let level = |v: u8| (v as u32 * l.seq_level.max(1) as u32 / 100) as u8;
    for row in 0..64 {
        let bar = bars[row / 16];
        let step = row % 16;
        if let Some((z0, z1)) = l.seq {
            let (pc, oct) = bar.seq[FIGURE[step]];
            // accents every three 16ths, counted through the whole pattern
            let vol = if row % 3 == 0 { 50 } else { 34 };
            put(&mut p, row, CH_SEQ, n(pc, oct + 1), SEQ, level(vol));
            let z = z0 as i32 + (z1 as i32 - z0 as i32) * row as i32 / 63;
            put_fx(&mut p, row, CH_SEQ, b'Z', z as u8);
        }
        if l.glass && row % 2 == 0 {
            let (pc, oct) = bar.seq[FIGURE[(step + 4) % 16]];
            put(&mut p, row, CH_GLASS, n(pc, oct + 2), GLASS, 28);
        }
        if l.bass && row % 2 == 0 {
            let (pc, oct) = bar.seq[0];
            let vol = if step % 8 == 0 { 50 } else { 36 };
            put(&mut p, row, CH_BASS, n(pc, oct - 1), BASS, vol);
        }
        if l.shaker {
            let vol = if step % 4 == 2 { 34 } else { 22 };
            put(&mut p, row, CH_SHAKER, n(C, 5), SHAKER, vol);
        }
        if l.kick && step % 8 == 0 {
            put(
                &mut p,
                row,
                CH_KICK,
                n(C, 3),
                KICK,
                if step == 0 { 44 } else { 34 },
            );
        }
    }
    for (b, bar) in bars.iter().enumerate() {
        let r0 = b * 16;
        let changed = b == 0 || bars[b - 1].chord != bar.chord;
        if l.pad && changed {
            for (k, &(pc, oct)) in bar.chord.iter().enumerate() {
                put(&mut p, r0, CH_PAD + k, n(pc, oct), PAD, 34);
            }
        }
        if l.organ && (b == 0 || bars[b - 1].seq[0] != bar.seq[0]) {
            let (pc, oct) = bar.seq[0];
            put(&mut p, r0, CH_ORGAN, n(pc, oct + 1), ORGAN, 30);
            put(&mut p, r0, CH_ORGAN + 1, n(pc, oct + 1) + 7, ORGAN, 26);
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Night Carriage".into();
    s.tempo = 112;
    s.speed = 6;
    s.mix_volume = 1.25;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_SEQ, "Sequence"),
            (CH_GLASS, "Glass"),
            (CH_BASS, "Bass"),
            (CH_PAD, "Pad"),
            (CH_BELL, "Bell"),
            (CH_LEAD, "Lead"),
            (CH_SHAKER, "Shaker"),
            (CH_KICK, "Kick"),
            (CH_ORGAN, "Organ"),
        ],
    );
    s.instruments = {
        let mut v = vec![
            classic::ppg_harmonic_pluck(),
            classic::ppg_glass_sweep(),
            classic::ppg_sync_bass(),
            classic::ppg_vocal_pad(),
            classic::ppg_glass_bell(),
            classic::ppg_pulse_lead(),
            fac::shaker(),
            presets::kick(),
            classic::ppg_organ_wave(),
        ];
        // the glass layer is the sweep cut short: the song's own instrument
        v[GLASS as usize - 1].name = "Glass Pluck".into();
        if let crate::instrument::InstrumentKind::Analog(a) = &mut v[GLASS as usize - 1].kind {
            a.amp_env = crate::instrument::Adsr::new(0.002, 0.35, 0.0, 0.3);
        }
        let sends: [(u8, f32, f32); 7] = [
            (SEQ, 0.3, 0.2),
            (GLASS, 0.45, 0.3),
            (PAD, 0.0, 0.5),
            (BELL, 0.4, 0.55),
            (LEAD, 0.35, 0.4),
            (SHAKER, 0.0, 0.2),
            (ORGAN, 0.0, 0.4),
        ];
        for (i, d, r) in sends {
            v[i as usize - 1].delay_send = d;
            v[i as usize - 1].reverb_send = r;
        }
        v
    };
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.45,
        delay_tone: 0.5,
        delay_level: 0.7,
        reverb_size: 0.88,
        reverb_damp: 0.3,
        reverb_level: 0.9,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_SEQ, -0.15),
        (CH_GLASS, 0.4),
        (CH_PAD, -0.4),
        (CH_PAD + 2, 0.4),
        (CH_BELL, -0.3),
        (CH_LEAD, 0.05),
        (CH_SHAKER, 0.3),
        (CH_ORGAN, -0.2),
        (CH_ORGAN + 1, 0.2),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let full = Layers {
        seq: Some((0x40, 0x48)),
        seq_level: 100,
        glass: true,
        bass: true,
        pad: true,
        shaker: true,
        kick: true,
        ..Default::default()
    };
    let mel = |mut p: Pattern, ch: usize, inst: u8, line: Line, vol: u8| {
        put_melody(&mut p, ch, inst, line, vol);
        p
    };

    s.patterns = vec![
        // 0 the sequence alone, its filter opening
        pattern(
            &SECTION_A,
            Layers {
                seq: Some((0x10, 0x30)),
                seq_level: 100,
                organ: true,
                ..Default::default()
            },
        ),
        // 1 the bass pulse and the pad
        pattern(
            &SECTION_A,
            Layers {
                seq: Some((0x30, 0x3C)),
                seq_level: 100,
                bass: true,
                pad: true,
                ..Default::default()
            },
        ),
        // 2 the glass layer
        pattern(
            &SECTION_A,
            Layers {
                seq: Some((0x3C, 0x44)),
                seq_level: 100,
                glass: true,
                bass: true,
                pad: true,
                ..Default::default()
            },
        ),
        // 3 bells
        mel(
            pattern(
                &SECTION_A,
                Layers {
                    shaker: true,
                    ..full
                },
            ),
            CH_BELL,
            BELL,
            BELLS_A,
            40,
        ),
        // 4, 5 section B
        mel(pattern(&SECTION_B, full), CH_BELL, BELL, BELLS_B, 40),
        mel(
            pattern(
                &SECTION_B,
                Layers {
                    organ: true,
                    ..full
                },
            ),
            CH_BELL,
            BELL,
            BELLS_B,
            36,
        ),
        // 6 back home
        mel(pattern(&SECTION_A, full), CH_BELL, BELL, BELLS_A, 38),
        // 7, 8 the pulse lead
        mel(pattern(&SECTION_A, full), CH_LEAD, LEAD, LEAD_A, 42),
        mel(
            pattern(
                &SECTION_B,
                Layers {
                    organ: true,
                    ..full
                },
            ),
            CH_LEAD,
            LEAD,
            LEAD_B,
            44,
        ),
        // 9 thinning out: sequence, pad and organ, the filter closing
        pattern(
            &SECTION_A,
            Layers {
                seq: Some((0x48, 0x28)),
                seq_level: 100,
                pad: true,
                organ: true,
                ..Default::default()
            },
        ),
        // 10 everything, the lead and the bells together
        {
            let mut p = mel(pattern(&SECTION_B, full), CH_LEAD, LEAD, LEAD_B, 42);
            put_melody(&mut p, CH_BELL, BELL, BELLS_B, 34);
            p
        },
        // 11 the sequence alone again, fading as its filter shuts
        {
            let mut p = pattern(
                &SECTION_A,
                Layers {
                    seq: Some((0x30, 0x08)),
                    seq_level: 70,
                    pad: true,
                    ..Default::default()
                },
            );
            put(&mut p, 0, CH_BELL, n(D, 6), BELL, 34);
            for ch in [CH_PAD, CH_PAD + 1, CH_PAD + 2] {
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
        // 12 patterns × 64 rows at 112 BPM (7.47 rows a second) ≈ 102.9 s, plus the tail
        assert!(secs > 102.0 && secs < 112.0, "length {secs}");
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
            "Night Carriage: {secs:.1}s peak {peak:.2} rms per 8s: {}",
            sec_rms.join(" ")
        );
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
