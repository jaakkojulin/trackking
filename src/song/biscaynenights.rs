//! "Biscayne Nights": a mid-80s TV-crime-drama synth score in A minor. Gated LinnDrum-style
//! kit with tambourine and Simmons fills, a syncopated FM bass, shimmering chorus pad, DX
//! e-piano stabs, synth brass, FM bells and a singing lead that bends into its notes like a
//! guitar.
//!
//! Arrangement (64-row patterns, 4 bars each):
//! night intro · intro · verse · verse with answers · pre-chorus · chorus ×2 · breakdown · solo ·
//! pre-chorus · chorus ×2 · outro

use super::demo::{gate, n, put, put_fx, release_idle_channels};
use super::*;

const C: u8 = 0;
const D: u8 = 2;
const E: u8 = 4;
const F: u8 = 5;
const G: u8 = 7;
const A: u8 = 9;
const B: u8 = 11;

const FS: u8 = 6;

// instruments
const LEAD: u8 = 1;
const BASS: u8 = 2;
const PAD: u8 = 3;
const EP: u8 = 4;
const BRASS: u8 = 5;
const BELL: u8 = 6;
const KICK: u8 = 7;
const SNARE: u8 = 8;
const HAT: u8 = 9;
const TAMB: u8 = 10;
const CLAP: u8 = 11;
const TOM: u8 = 12;
const NIGHT: u8 = 13;

// channels
const CH_KICK: usize = 0;
const CH_SNARE: usize = 1;
const CH_HAT: usize = 2;
const CH_TAMB: usize = 3;
const CH_CLAP: usize = 4;
const CH_TOM: usize = 5;
const CH_BASS: usize = 6;
const CH_PAD: usize = 7; // 7..=10
const CH_EP: usize = 11; // 11..=13
const CH_BRASS: usize = 14; // 14..=16
const CH_BELL: usize = 17;
const CH_LEAD: usize = 18;
const CH_NIGHT: usize = 19;
const CHANNELS: usize = 20;

type N = (u8, u8);

// The gated snare sustains until it is cut: `gate` chops it two rows later, the classic
// gated-reverb thump, instead of letting its noise ring on until the next hit.

/// One bar: bass root, a four-note pad voicing (lush maj7/add9 colours) and an optional
/// mid-bar change (row, voicing) for suspensions resolving.
struct Bar {
    root: N,
    pad: [N; 4],
    resolve: Option<[N; 4]>,
}

const fn bar(root: N, pad: [N; 4]) -> Bar {
    Bar {
        root,
        pad,
        resolve: None,
    }
}

/// Verse: Am9 – Fmaj9 – Cadd9 – G6.
const VERSE: [Bar; 4] = [
    bar((A, 1), [(C, 4), (E, 4), (G, 4), (B, 4)]),
    bar((F, 1), [(A, 3), (C, 4), (E, 4), (G, 4)]),
    bar((C, 2), [(G, 3), (C, 4), (D, 4), (E, 4)]),
    bar((G, 1), [(G, 3), (B, 3), (D, 4), (E, 4)]),
];

/// Pre-chorus: Dm7 – Em7 – Fmaj7 – Gsus4 → G.
const PRE: [Bar; 4] = [
    bar((D, 2), [(F, 3), (A, 3), (C, 4), (D, 4)]),
    bar((E, 2), [(G, 3), (B, 3), (D, 4), (E, 4)]),
    bar((F, 1), [(A, 3), (C, 4), (E, 4), (F, 4)]),
    Bar {
        root: (G, 1),
        pad: [(G, 3), (C, 4), (D, 4), (G, 4)],
        resolve: Some([(G, 3), (B, 3), (D, 4), (G, 4)]),
    },
];

/// Chorus: Fmaj7 – G – Em7 – Am.
const CHORUS: [Bar; 4] = [
    bar((F, 1), [(F, 3), (A, 3), (C, 4), (E, 4)]),
    bar((G, 1), [(G, 3), (B, 3), (D, 4), (G, 4)]),
    bar((E, 2), [(G, 3), (B, 3), (D, 4), (E, 4)]),
    bar((A, 1), [(A, 3), (C, 4), (E, 4), (A, 4)]),
];

/// Lead phrases: (row, note, length in rows, bend up a whole tone into the note).
type Line = &'static [(usize, N, usize, bool)];

const CHORUS_A: Line = &[
    (0, (E, 5), 8, true),
    (8, (D, 5), 2, false),
    (10, (C, 5), 2, false),
    (12, (D, 5), 4, false),
    (16, (D, 5), 6, true),
    (22, (B, 4), 2, false),
    (24, (G, 4), 4, false),
    (28, (A, 4), 2, false),
    (30, (B, 4), 2, false),
    (32, (B, 4), 8, true),
    (40, (G, 4), 2, false),
    (42, (A, 4), 2, false),
    (44, (B, 4), 2, false),
    (46, (D, 5), 2, false),
    (48, (C, 5), 6, false),
    (54, (B, 4), 2, false),
    (56, (A, 4), 8, false),
];
const CHORUS_B: Line = &[
    (0, (A, 5), 8, true),
    (8, (G, 5), 2, false),
    (10, (E, 5), 2, false),
    (12, (F, 5), 4, false),
    (16, (G, 5), 6, true),
    (22, (F, 5), 2, false),
    (24, (D, 5), 4, false),
    (28, (E, 5), 2, false),
    (30, (D, 5), 2, false),
    (32, (E, 5), 8, true),
    (40, (D, 5), 2, false),
    (42, (B, 4), 2, false),
    (44, (G, 4), 2, false),
    (46, (B, 4), 2, false),
    (48, (A, 4), 16, true),
];
/// Short answers between the verse chords.
const ANSWERS: Line = &[
    (10, (E, 5), 2, true),
    (12, (G, 5), 2, false),
    (14, (E, 5), 2, false),
    (26, (C, 5), 2, false),
    (28, (D, 5), 2, false),
    (30, (E, 5), 2, false),
    (42, (G, 5), 4, true),
    (46, (E, 5), 2, false),
    (58, (D, 5), 2, false),
    (60, (B, 4), 2, false),
    (62, (D, 5), 2, false),
];
const SOLO: Line = &[
    (0, (A, 5), 4, true),
    (4, (G, 5), 2, false),
    (6, (E, 5), 2, false),
    (8, (D, 5), 2, false),
    (10, (E, 5), 6, true),
    (16, (C, 6), 6, true),
    (22, (A, 5), 2, false),
    (24, (G, 5), 2, false),
    (26, (E, 5), 2, false),
    (28, (G, 5), 4, false),
    (32, (E, 5), 2, false),
    (34, (G, 5), 2, false),
    (36, (C, 6), 2, false),
    (38, (D, 6), 6, true),
    (44, (C, 6), 2, false),
    (46, (G, 5), 2, false),
    (48, (B, 5), 8, true),
    (56, (A, 5), 2, false),
    (58, (G, 5), 2, false),
    (60, (E, 5), 4, false),
];

fn put_line(p: &mut Pattern, line: Line, vol: u8) {
    for &(row, (pc, oct), len, bend) in line {
        let note = n(pc, oct);
        if bend && row + 2 < p.rows {
            // start a whole tone flat, then glide up — the classic expressive bend
            put(p, row, CH_LEAD, note - 2, LEAD, vol);
            put(p, row + 1, CH_LEAD, note, 0, VOL_NONE);
            put_fx(p, row + 1, CH_LEAD, b'G', 0x18);
            put_fx(p, row + 2, CH_LEAD, b'G', 0x00);
        } else {
            put(p, row, CH_LEAD, note, LEAD, vol);
        }
        let end = row + len;
        if end < p.rows && p.cell(end, CH_LEAD).note == NOTE_NONE {
            put(p, end, CH_LEAD, NOTE_OFF, 0, VOL_NONE);
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Layers {
    /// 0 = none, 1 = half-time, 2 = verse groove, 3 = chorus groove
    drums: u8,
    bass: bool,
    pad: Option<u8>,
    ep: bool,
    brass: bool,
    bells: bool,
    night: bool,
    fill: bool,
}

fn pattern(bars: &[Bar; 4], l: Layers) -> Pattern {
    let mut p = Pattern::new(64, CHANNELS);
    for (b, bar) in bars.iter().enumerate() {
        let r0 = b * 16;
        for step in 0..16 {
            let row = r0 + step;
            match l.drums {
                1 => {
                    if step == 0 {
                        put(&mut p, row, CH_KICK, n(C, 3), KICK, 56);
                    }
                    if step == 8 {
                        put(&mut p, row, CH_SNARE, n(D, 4), SNARE, 50);
                        gate(&mut p, row, CH_SNARE, 2);
                    }
                    if step % 4 == 2 {
                        put(&mut p, row, CH_HAT, n(C, 6), HAT, 28);
                    }
                }
                2 | 3 => {
                    let chorus = l.drums == 3;
                    if matches!(step, 0 | 8 | 10) || (chorus && step == 6) {
                        put(&mut p, row, CH_KICK, n(C, 3), KICK, 60);
                    }
                    if matches!(step, 4 | 12) {
                        put(&mut p, row, CH_SNARE, n(D, 4), SNARE, 54);
                        gate(&mut p, row, CH_SNARE, 2);
                        if chorus {
                            put(&mut p, row, CH_CLAP, n(C, 5), CLAP, 34);
                        }
                    }
                    put(
                        &mut p,
                        row,
                        CH_HAT,
                        n(C, 6),
                        HAT,
                        if step % 4 == 2 {
                            40
                        } else if step % 2 == 0 {
                            28
                        } else {
                            18
                        },
                    );
                    if chorus && step % 4 == 2 {
                        put(&mut p, row, CH_TAMB, n(C, 5), TAMB, 30);
                    } else if !chorus && matches!(step, 4 | 12) {
                        put(&mut p, row, CH_TAMB, n(C, 5), TAMB, 26);
                    }
                }
                _ => {}
            }
        }
        if l.bass {
            // syncopated 16th FM bass: root, octave pop, fifth pickup
            let (pc, oct) = bar.root;
            let root = n(pc, oct + 1);
            let pattern: [(usize, u8, u8); 7] = [
                (0, root, 58),
                (3, root, 44),
                (6, root + 12, 46),
                (8, root, 54),
                (10, root, 42),
                (11, root + 7, 40),
                (14, root + 12, 44),
            ];
            for (step, note, vol) in pattern {
                put(&mut p, r0 + step, CH_BASS, note, BASS, vol);
            }
        }
        if let Some(v) = l.pad {
            for (k, &(pc, oct)) in bar.pad.iter().enumerate() {
                put(&mut p, r0, CH_PAD + k, n(pc, oct), PAD, v);
            }
            if let Some(res) = bar.resolve {
                for (k, (&(pc, oct), &(old_pc, _))) in res.iter().zip(bar.pad.iter()).enumerate() {
                    if pc != old_pc {
                        put(&mut p, r0 + 8, CH_PAD + k, n(pc, oct), PAD, v);
                    }
                }
            }
        }
        if l.ep {
            // DX e-piano: upper three pad notes an octave up, on the offbeats
            for (step, vol) in [(2usize, 40u8), (6, 30), (10, 36), (13, 26)] {
                for k in 0..3 {
                    let (pc, oct) = bar.pad[k + 1];
                    put(&mut p, r0 + step, CH_EP + k, n(pc, oct + 1), EP, vol);
                }
            }
        }
        if l.brass {
            // "bwah — ba-bwah" stabs
            for (step, len, vol) in [(0usize, 3usize, 46u8), (6, 2, 38), (10, 4, 44)] {
                for k in 0..3 {
                    let (pc, oct) = bar.pad[k + 1];
                    put(&mut p, r0 + step, CH_BRASS + k, n(pc, oct), BRASS, vol);
                    put(&mut p, r0 + step + len, CH_BRASS + k, NOTE_OFF, 0, VOL_NONE);
                }
            }
        }
        if l.bells {
            for (i, step) in (0..16).step_by(2).enumerate() {
                let (pc, oct) = bar.pad[[0, 2, 3, 1, 3, 2, 1, 2][i]];
                put(
                    &mut p,
                    r0 + step,
                    CH_BELL,
                    n(pc, oct + 1),
                    BELL,
                    if i % 2 == 0 { 30 } else { 20 },
                );
            }
        }
    }
    if l.night {
        put(&mut p, 0, CH_NIGHT, n(C, 4), NIGHT, 26);
        put(&mut p, 48, CH_NIGHT, NOTE_OFF, 0, VOL_NONE);
    }
    if l.fill {
        // Simmons tom run across the last bar
        let toms = [
            (A, 4),
            (A, 4),
            (E, 4),
            (E, 4),
            (C, 4),
            (A, 3),
            (FS, 3),
            (E, 3),
        ];
        for (k, row) in (48..64).step_by(2).enumerate() {
            put(
                &mut p,
                row,
                CH_TOM,
                n(toms[k].0, toms[k].1),
                TOM,
                40 + 3 * k as u8,
            );
            for ch in [CH_KICK, CH_SNARE, CH_HAT, CH_TAMB, CH_CLAP] {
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
    use crate::instrument::{classic, factory as fac, presets};
    let mut s = Song::new();
    s.name = "Biscayne Nights".into();
    s.tempo = 112;
    s.speed = 6;
    s.mix_volume = 0.9;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_SNARE, "Snare"),
            (CH_HAT, "Hat"),
            (CH_TAMB, "Tambourine"),
            (CH_CLAP, "Clap"),
            (CH_TOM, "Tom"),
            (CH_BASS, "Bass"),
            (CH_PAD, "Pad"),
            (CH_EP, "E.Piano"),
            (CH_BRASS, "Brass"),
            (CH_BELL, "Bell"),
            (CH_LEAD, "Lead"),
            (CH_NIGHT, "Night"),
        ],
    );
    s.instruments = {
        let mut v = vec![
            fac::night_lead(),
            classic::dx_bass(),
            fac::juno_pad(),
            classic::dx_tine_piano(),
            fac::jump_brass(),
            classic::dx_harp(),
            presets::kick(),
            presets::gated_snare(),
            presets::hihat(),
            fac::tambourine(),
            fac::clap(),
            fac::simmons_tom(),
            fac::ocean_swell(),
        ];
        let sends: [(u8, f32, f32); 10] = [
            (LEAD, 0.3, 0.35),
            (PAD, 0.0, 0.4),
            (EP, 0.2, 0.2),
            (BRASS, 0.05, 0.25),
            (BELL, 0.4, 0.4),
            (SNARE, 0.0, 0.18),
            (TAMB, 0.0, 0.15),
            (CLAP, 0.0, 0.2),
            (TOM, 0.0, 0.3),
            (NIGHT, 0.0, 0.3),
        ];
        for (i, d, r) in sends {
            v[i as usize - 1].delay_send = d;
            v[i as usize - 1].reverb_send = r;
        }
        v
    };
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.4,
        delay_tone: 0.5,
        delay_level: 0.7,
        reverb_size: 0.75,
        reverb_damp: 0.4,
        reverb_level: 0.85,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_HAT, 0.3),
        (CH_TAMB, -0.35),
        (CH_TOM, -0.1),
        (CH_PAD, -0.45),
        (CH_PAD + 3, 0.45),
        (CH_EP, -0.25),
        (CH_EP + 2, 0.25),
        (CH_BRASS, -0.2),
        (CH_BRASS + 2, 0.2),
        (CH_BELL, 0.35),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let verse = Layers {
        drums: 2,
        bass: true,
        pad: Some(36),
        ep: true,
        ..Default::default()
    };
    let chorus = Layers {
        drums: 3,
        bass: true,
        pad: Some(42),
        brass: true,
        ..Default::default()
    };
    let with_line = |mut p: Pattern, line: Line| {
        put_line(&mut p, line, 50);
        p
    };

    s.patterns = vec![
        // 0 night intro: the city at night, pad and bells
        pattern(
            &VERSE,
            Layers {
                pad: Some(34),
                bells: true,
                night: true,
                ..Default::default()
            },
        ),
        // 1 intro: e-piano and bass arrive, Simmons fill into the groove
        pattern(
            &VERSE,
            Layers {
                bass: true,
                pad: Some(36),
                ep: true,
                drums: 1,
                fill: true,
                ..Default::default()
            },
        ),
        // 2 verse
        pattern(&VERSE, verse),
        // 3 verse with lead answers
        with_line(pattern(&VERSE, verse), ANSWERS),
        // 4 pre-chorus: brass and bells build, tom fill
        pattern(
            &PRE,
            Layers {
                brass: true,
                bells: true,
                fill: true,
                ep: false,
                ..verse
            },
        ),
        // 5, 6 chorus
        with_line(pattern(&CHORUS, chorus), CHORUS_A),
        with_line(
            pattern(
                &CHORUS,
                Layers {
                    ep: true,
                    fill: true,
                    ..chorus
                },
            ),
            CHORUS_B,
        ),
        // 7 breakdown: half-time, pad and bells, the lead echoes the last chorus line
        {
            let mut p = pattern(
                &VERSE,
                Layers {
                    drums: 1,
                    pad: Some(40),
                    bells: true,
                    night: true,
                    ..Default::default()
                },
            );
            put_line(&mut p, &CHORUS_B[11..], 40);
            p
        },
        // 8 solo over the verse chords, full band
        with_line(
            pattern(
                &VERSE,
                Layers {
                    drums: 3,
                    brass: false,
                    fill: true,
                    ..verse
                },
            ),
            SOLO,
        ),
        // 9 outro: the band drops away after a bar, pad and bells ring into the night
        {
            let mut p = pattern(
                &VERSE,
                Layers {
                    pad: Some(40),
                    bells: true,
                    ep: true,
                    night: true,
                    ..Default::default()
                },
            );
            for (row, inst, ch, note) in [(0, KICK, CH_KICK, n(C, 3)), (0, BASS, CH_BASS, n(A, 2))]
            {
                put(&mut p, row, ch, note, inst, 58);
            }
            put(&mut p, 0, CH_SNARE, n(D, 4), SNARE, 40);
            gate(&mut p, 0, CH_SNARE, 2);
            put_line(
                &mut p,
                &[(0, (A, 5), 24, true), (32, (E, 5), 16, false)],
                44,
            );
            for k in 0..4 {
                put(&mut p, 52, CH_PAD + k, NOTE_OFF, 0, VOL_NONE);
            }
            for r in 48..64 {
                for ch in [CH_EP, CH_EP + 1, CH_EP + 2, CH_BELL] {
                    if let Some(c) = p.cell_mut(r, ch) {
                        *c = Cell::default();
                    }
                }
            }
            // the bass stops after its first note
            for r in 3..64 {
                if let Some(c) = p.cell_mut(r, CH_BASS) {
                    *c = Cell::default();
                }
            }
            put(&mut p, 8, CH_BASS, NOTE_OFF, 0, VOL_NONE);
            p
        },
    ];
    s.orders = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 4, 5, 6, 9, ORDER_END];
    // a darker snare than the preset, the gated thump without the sizzle: the filter down
    // two-thirds of an octave on every hit
    for p in &mut s.patterns {
        for row in 0..p.rows {
            if p.cell(row, CH_SNARE).instrument == SNARE && p.cell(row, CH_SNARE).effect == 0 {
                put_fx(p, row, CH_SNARE, b'Z', 0x36);
            }
        }
    }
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
        // 13 patterns × 64 rows × 6 ticks at 112 BPM ≈ 111 s, plus the outro's tail
        assert!(secs > 111.0 && secs < 120.0, "length {secs}");
        assert!(peak < 0.98 && peak > 0.3, "peak {peak}");
    }
}
