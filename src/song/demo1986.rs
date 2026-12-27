//! "Cinematic 1986": a slow, epic D-minor piece in the style of mid-80s blockbuster scores.
//! A DX7-style electric piano with dotted-eighth echoes, swelling strings, tubular bells,
//! gated snare and big toms, a gong, then heroic anthem sections led by an overdriven
//! guitar-like synth with bends, and a lift up a whole step for the final anthem.
//!
//! Arrangement (64-row patterns, 4 bars each):
//! intro · build · groove · theme · groove · theme · anthem ×2 · interlude · anthem ×2 (+2) · outro

use super::demo::{n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{factory as fac, presets};

const C: u8 = 0;
const D: u8 = 2;
const E: u8 = 4;
const F: u8 = 5;
const G: u8 = 7;
const A: u8 = 9;
const BB: u8 = 10;
const CS: u8 = 1;

// instrument numbers
const PIANO: u8 = 1;
const STRINGS: u8 = 2;
const BASS: u8 = 3;
const BELL: u8 = 4;
const TOM: u8 = 5;
const SNARE: u8 = 6;
const KICK: u8 = 7;
const BRASS: u8 = 8;
const HAT: u8 = 9;
const GUITAR: u8 = 10;
const CRASH: u8 = 11;
const GONG: u8 = 12;

// channels
const CH_KICK: usize = 0;
const CH_SNARE: usize = 1;
const CH_HAT: usize = 2;
const CH_TOM: usize = 3;
const CH_BASS: usize = 4;
const CH_STR: usize = 5; // 5..=7
const CH_ARP: usize = 8;
const CH_ECHO: usize = 9;
const CH_MEL: usize = 10;
const CH_BELL: usize = 11;
const CH_BRASS: usize = 12;
const CH_LEAD: usize = 13;
const CH_CRASH: usize = 14;
const CH_GONG: usize = 15;
const CHANNELS: usize = 16;

struct Chord {
    bass: (u8, u8),
    strings: [(u8, u8); 3],
    arp: [(u8, u8); 6],
}

/// Dm – B♭ – F – C, one chord per 16-row bar.
const CHORDS: [Chord; 4] = [
    Chord {
        bass: (D, 2),
        strings: [(D, 4), (F, 4), (A, 4)],
        arp: [(D, 3), (A, 3), (D, 4), (F, 4), (A, 4), (D, 5)],
    },
    Chord {
        bass: (BB, 1),
        strings: [(D, 4), (F, 4), (BB, 4)],
        arp: [(BB, 2), (F, 3), (BB, 3), (D, 4), (F, 4), (BB, 4)],
    },
    Chord {
        bass: (F, 2),
        strings: [(C, 4), (F, 4), (A, 4)],
        arp: [(F, 3), (C, 4), (F, 4), (A, 4), (C, 5), (F, 5)],
    },
    Chord {
        bass: (C, 2),
        strings: [(C, 4), (E, 4), (G, 4)],
        arp: [(C, 3), (G, 3), (C, 4), (E, 4), (G, 4), (C, 5)],
    },
];

/// 8th-note arpeggio with a dotted-8th echo (3 rows later, quieter, panned opposite).
fn piano_arps(p: &mut Pattern, chords: &[Chord; 4]) {
    const ORDER: [usize; 8] = [0, 1, 2, 3, 4, 5, 4, 3];
    const VEL: [u8; 8] = [46, 32, 38, 30, 40, 30, 36, 28];
    for (bar, chord) in chords.iter().enumerate() {
        for (k, &ix) in ORDER.iter().enumerate() {
            let row = bar * 16 + k * 2;
            let (pc, oct) = chord.arp[ix];
            put(p, row, CH_ARP, n(pc, oct), PIANO, VEL[k]);
            if row + 3 < p.rows {
                put(p, row + 3, CH_ECHO, n(pc, oct), PIANO, VEL[k] / 2);
            }
        }
    }
}

fn strings(p: &mut Pattern, chords: &[Chord; 4], vol: u8) {
    for (bar, chord) in chords.iter().enumerate() {
        for (k, &(pc, oct)) in chord.strings.iter().enumerate() {
            put(p, bar * 16, CH_STR + k, n(pc, oct), STRINGS, vol);
        }
    }
}

fn bass(p: &mut Pattern, chords: &[Chord; 4]) {
    for (bar, chord) in chords.iter().enumerate() {
        let (pc, oct) = chord.bass;
        put(p, bar * 16, CH_BASS, n(pc, oct), BASS, 56);
        put(p, bar * 16 + 10, CH_BASS, n(pc, oct), BASS, 40);
    }
}

fn bells(p: &mut Pattern, chords: &[Chord; 4]) {
    for (bar, chord) in chords.iter().enumerate() {
        let (pc, _) = chord.bass;
        put(
            p,
            bar * 16,
            CH_BELL,
            n(pc, 5),
            BELL,
            if bar == 0 { 44 } else { 30 },
        );
    }
}

/// Half-time 80s beat: kick on 1 and the "and" of 3, gated snare on 3.
fn drums(p: &mut Pattern) {
    for bar in 0..4 {
        let b = bar * 16;
        put(p, b, CH_KICK, n(C, 3), KICK, 60);
        put(p, b + 10, CH_KICK, n(C, 3), KICK, 46);
        if bar == 3 {
            put(p, b + 14, CH_KICK, n(C, 3), KICK, 40);
        }
        // gate: chop the snare's sustain after two rows
        put(p, b + 8, CH_SNARE, n(D, 4), SNARE, 58);
        put(p, b + 10, CH_SNARE, NOTE_CUT, 0, VOL_NONE);
        for i in (0..16).step_by(2) {
            put(
                p,
                b + i,
                CH_HAT,
                n(C, 6),
                HAT,
                if i % 4 == 2 { 22 } else { 14 },
            );
        }
    }
}

/// Descending tom fill over the last bar's second half.
fn tom_fill(p: &mut Pattern) {
    let fill = [
        (56, A, 3, 50),
        (58, F, 3, 52),
        (60, D, 3, 56),
        (61, C, 3, 50),
        (62, A, 2, 60),
        (63, A, 2, 44),
    ];
    for (row, pc, oct, vol) in fill {
        put(p, row, CH_TOM, n(pc, oct), TOM, vol);
    }
}

fn brass_stabs(p: &mut Pattern, chords: &[Chord; 4]) {
    for (bar, chord) in chords.iter().enumerate() {
        let (pc, oct) = chord.strings[0];
        put(p, bar * 16, CH_BRASS, n(pc, oct), BRASS, 46);
        put(p, bar * 16 + 6, CH_BRASS, NOTE_OFF, 0, VOL_NONE);
        put(p, bar * 16 + 14, CH_BRASS, n(pc, oct), BRASS, 30);
        put(p, bar * 16 + 15, CH_BRASS, NOTE_OFF, 0, VOL_NONE);
    }
}

fn melody(p: &mut Pattern) {
    let notes: [(usize, u8, u8, u8); 17] = [
        (0, A, 4, 50),
        (4, D, 5, 54),
        (6, E, 5, 46),
        (8, F, 5, 58),
        (12, E, 5, 46),
        (16, D, 5, 54),
        (22, C, 5, 44),
        (24, BB, 4, 50),
        (28, C, 5, 44),
        (32, A, 4, 50),
        (36, C, 5, 52),
        (40, F, 5, 58),
        (44, E, 5, 50),
        (48, G, 5, 60),
        (56, E, 5, 48),
        (60, C, 5, 44),
        (62, D, 5, 52),
    ];
    for (row, pc, oct, vol) in notes {
        put(p, row, CH_MEL, n(pc, oct), PIANO, vol);
    }
}

/// Anthem A: B♭ – C – F – C/E, rising.
const ANTHEM_A: [Chord; 4] = [
    Chord {
        bass: (BB, 1),
        strings: [(D, 4), (F, 4), (BB, 4)],
        arp: [(BB, 2), (F, 3), (BB, 3), (D, 4), (F, 4), (BB, 4)],
    },
    Chord {
        bass: (C, 2),
        strings: [(E, 4), (G, 4), (C, 5)],
        arp: [(C, 3), (G, 3), (C, 4), (E, 4), (G, 4), (C, 5)],
    },
    Chord {
        bass: (F, 2),
        strings: [(C, 4), (F, 4), (A, 4)],
        arp: [(F, 3), (C, 4), (F, 4), (A, 4), (C, 5), (F, 5)],
    },
    Chord {
        bass: (E, 2),
        strings: [(E, 4), (G, 4), (C, 5)],
        arp: [(C, 3), (G, 3), (C, 4), (E, 4), (G, 4), (C, 5)],
    },
];

/// Anthem B: B♭ – C – Dm – A, ending on the dominant.
const ANTHEM_B: [Chord; 4] = [
    Chord {
        bass: (BB, 1),
        strings: [(D, 4), (F, 4), (BB, 4)],
        arp: [(BB, 2), (F, 3), (BB, 3), (D, 4), (F, 4), (BB, 4)],
    },
    Chord {
        bass: (C, 2),
        strings: [(E, 4), (G, 4), (C, 5)],
        arp: [(C, 3), (G, 3), (C, 4), (E, 4), (G, 4), (C, 5)],
    },
    Chord {
        bass: (D, 2),
        strings: [(D, 4), (F, 4), (A, 4)],
        arp: [(D, 3), (A, 3), (D, 4), (F, 4), (A, 4), (D, 5)],
    },
    Chord {
        bass: (A, 1),
        strings: [(CS, 4), (E, 4), (A, 4)],
        arp: [(A, 2), (E, 3), (A, 3), (CS, 4), (E, 4), (A, 4)],
    },
];

/// Guitar-like lead lines: (row, note, length in rows, bend up a whole tone into the note).
type Line = &'static [(usize, (u8, u8), usize, bool)];
const LEAD_A: Line = &[
    (0, (D, 5), 6, true),
    (6, (C, 5), 2, false),
    (8, (D, 5), 4, false),
    (12, (F, 5), 4, false),
    (16, (E, 5), 8, true),
    (24, (D, 5), 4, false),
    (28, (C, 5), 4, false),
    (32, (C, 5), 6, false),
    (38, (A, 4), 2, false),
    (40, (C, 5), 4, false),
    (44, (F, 5), 4, false),
    (48, (G, 5), 12, true),
    (60, (E, 5), 4, false),
];
const LEAD_B: Line = &[
    (0, (F, 5), 6, true),
    (6, (D, 5), 2, false),
    (8, (F, 5), 4, false),
    (12, (BB, 5), 4, false),
    (16, (G, 5), 8, true),
    (24, (E, 5), 4, false),
    (28, (C, 5), 4, false),
    (32, (D, 5), 8, true),
    (40, (F, 5), 4, false),
    (44, (A, 5), 4, false),
    (48, (E, 5), 8, true),
    (56, (CS, 5), 4, false),
    (60, (E, 5), 4, false),
];

fn lead(p: &mut Pattern, line: Line, vol: u8) {
    for &(row, (pc, oct), len, bend) in line {
        let note = n(pc, oct);
        if bend && row + 2 < p.rows {
            // start a whole tone flat and glide up, like a bent guitar string
            put(p, row, CH_LEAD, note - 2, GUITAR, vol);
            put(p, row + 1, CH_LEAD, note, 0, VOL_NONE);
            put_fx(p, row + 1, CH_LEAD, b'G', 0x14);
            put_fx(p, row + 2, CH_LEAD, b'G', 0x00);
        } else {
            put(p, row, CH_LEAD, note, GUITAR, vol);
        }
        let end = row + len;
        if end < p.rows && p.cell(end, CH_LEAD).note == NOTE_NONE {
            put(p, end, CH_LEAD, NOTE_OFF, 0, VOL_NONE);
        }
    }
}

/// A full anthem pattern: everything plays, crashes open the phrase halves.
fn anthem(chords: &[Chord; 4], line: Line, fill: bool) -> Pattern {
    let mut p = Pattern::new(64, CHANNELS);
    piano_arps(&mut p, chords);
    strings(&mut p, chords, 50);
    bass(&mut p, chords);
    drums(&mut p);
    brass_stabs(&mut p, chords);
    lead(&mut p, line, 52);
    put(&mut p, 0, CH_CRASH, n(C, 5), CRASH, 44);
    put(&mut p, 32, CH_CRASH, n(C, 5), CRASH, 34);
    if fill {
        for r in [56, 58, 60, 62] {
            if let Some(c) = p.cell_mut(r, CH_HAT) {
                *c = Cell::default();
            }
        }
        tom_fill(&mut p);
    }
    p
}

/// Move every pitched channel up by `semis` (drums and cymbals stay put): the key change.
fn transpose(mut p: Pattern, semis: u8) -> Pattern {
    for ch in 0..p.channels {
        if matches!(ch, CH_KICK | CH_SNARE | CH_HAT | CH_CRASH | CH_GONG) {
            continue;
        }
        for r in 0..p.rows {
            if let Some(c) = p.cell_mut(r, ch)
                && (1..=NOTE_MAX - semis).contains(&c.note)
            {
                c.note += semis;
            }
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Cinematic 1986".into();
    s.tempo = 92;
    s.speed = 6;
    s.mix_volume = 0.75;
    s.set_channels(CHANNELS);
    s.instruments = vec![
        presets::dx_piano(),
        presets::cinema_strings(),
        presets::sub_bass(),
        presets::tubular_bell(),
        presets::big_tom(),
        presets::gated_snare(),
        presets::kick(),
        presets::synth_brass(),
        presets::hihat(),
        fac::anthem_guitar(),
        fac::crash_909(),
        fac::gong(),
    ];
    for (i, delay, reverb) in [
        (PIANO, 0.0, 0.2),
        (STRINGS, 0.0, 0.3),
        (BELL, 0.1, 0.35),
        (TOM, 0.0, 0.25),
        (SNARE, 0.0, 0.3),
        (GUITAR, 0.3, 0.35),
        (CRASH, 0.0, 0.2),
        (GONG, 0.0, 0.5),
    ] {
        s.instruments[i as usize - 1].delay_send = delay;
        s.instruments[i as usize - 1].reverb_send = reverb;
    }
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.35,
        delay_tone: 0.5,
        delay_level: 0.6,
        reverb_size: 0.8,
        reverb_damp: 0.4,
        reverb_level: 0.8,
    };
    let pans: [(usize, f32); 9] = [
        (CH_HAT, 0.3),
        (CH_TOM, -0.2),
        (CH_STR, -0.55),
        (CH_STR + 2, 0.55),
        (CH_ARP, -0.35),
        (CH_ECHO, 0.6),
        (CH_MEL, 0.1),
        (CH_BRASS, -0.15),
        (CH_LEAD, 0.05),
    ];
    for (ch, pan) in pans {
        s.channel_settings[ch].pan = pan;
    }
    s.channel_settings[CH_ECHO].volume = 52;

    // P0: intro — piano arpeggios with echo over swelling strings, a single bell
    let mut p0 = Pattern::new(64, CHANNELS);
    piano_arps(&mut p0, &CHORDS);
    strings(&mut p0, &CHORDS, 30);
    put(&mut p0, 0, CH_BELL, n(D, 5), BELL, 40);
    put(&mut p0, 0, CH_GONG, n(D, 3), GONG, 52);

    // P1: build — bass, bells on every chord, tom fill into the beat
    let mut p1 = Pattern::new(64, CHANNELS);
    piano_arps(&mut p1, &CHORDS);
    strings(&mut p1, &CHORDS, 40);
    bass(&mut p1, &CHORDS);
    bells(&mut p1, &CHORDS);
    tom_fill(&mut p1);

    // P2: full — half-time drums, gated snare, brass stabs
    let mut p2 = Pattern::new(64, CHANNELS);
    piano_arps(&mut p2, &CHORDS);
    strings(&mut p2, &CHORDS, 44);
    bass(&mut p2, &CHORDS);
    drums(&mut p2);
    brass_stabs(&mut p2, &CHORDS);
    put(&mut p2, 0, CH_BELL, n(D, 5), BELL, 36);

    // P3: theme — DX piano melody on top, tom fill at the end
    let mut p3 = p2.clone();
    melody(&mut p3);
    bells(&mut p3, &CHORDS);
    for r in [56, 58, 60, 62] {
        if let Some(c) = p3.cell_mut(r, CH_HAT) {
            *c = Cell::default();
        }
    }
    tom_fill(&mut p3);

    // P4: outro — strummed final Dm chord ringing out under strings and bell
    let mut p4 = Pattern::new(64, CHANNELS);
    put(&mut p4, 0, CH_KICK, n(C, 3), KICK, 56);
    put(&mut p4, 0, CH_TOM, n(D, 3), TOM, 40);
    put(&mut p4, 0, CH_BASS, n(D, 2), BASS, 56);
    for (k, &(pc, oct)) in CHORDS[0].strings.iter().enumerate() {
        put(&mut p4, 0, CH_STR + k, n(pc, oct), STRINGS, 44);
    }
    let strum = [
        (CH_ARP, D, 3, 0u8),
        (CH_ECHO, A, 3, 1),
        (CH_MEL, F, 4, 2),
        (CH_BRASS, D, 4, 3),
    ];
    for (ch, pc, oct, delay) in strum {
        put(&mut p4, 0, ch, n(pc, oct), PIANO, 48);
        if delay > 0 {
            put_fx(&mut p4, 0, ch, b'S', 0xD0 | delay);
        }
    }
    put(&mut p4, 0, CH_BELL, n(D, 5), BELL, 44);
    put(&mut p4, 0, CH_GONG, n(D, 3), GONG, 56);
    put(&mut p4, 0, CH_CRASH, n(C, 5), CRASH, 44);
    put(&mut p4, 24, CH_MEL, n(A, 5), PIANO, 30);
    put(&mut p4, 32, CH_MEL, n(D, 6), PIANO, 24);
    for ch in [CH_BASS, CH_STR, CH_STR + 1, CH_STR + 2] {
        put(&mut p4, 48, ch, NOTE_OFF, 0, VOL_NONE);
    }

    // P5, P6: the anthem; P7: interlude, a breath before the key change
    let p5 = anthem(&ANTHEM_A, LEAD_A, false);
    let p6 = anthem(&ANTHEM_B, LEAD_B, true);
    let mut p7 = Pattern::new(64, CHANNELS);
    piano_arps(&mut p7, &CHORDS);
    strings(&mut p7, &CHORDS, 36);
    bass(&mut p7, &CHORDS);
    bells(&mut p7, &CHORDS);
    put(&mut p7, 0, CH_GONG, n(D, 3), GONG, 40);
    // the last bar swells into the new key: a tom roll and a crash into P8
    for (k, row) in (48..64).step_by(2).enumerate() {
        put(&mut p7, row, CH_TOM, n(A, 2), TOM, 30 + 4 * k as u8);
    }
    // P8, P9: the anthem again, a whole step higher; P10 the outro in the new key
    let p8 = transpose(anthem(&ANTHEM_A, LEAD_A, false), 2);
    let p9 = transpose(anthem(&ANTHEM_B, LEAD_B, true), 2);
    let p10 = transpose(p4.clone(), 2);

    s.patterns = vec![p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10];
    s.orders = vec![0, 1, 2, 3, 2, 3, 5, 6, 7, 8, 9, 10, ORDER_END];
    release_idle_channels(&mut s);
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::{Progress, render_song};
    use std::sync::Arc;

    /// Rewrites the example songs from the code in this module and `demo.rs`.
    /// Run with: cargo test regenerate_examples -- --ignored
    #[test]
    #[ignore]
    fn regenerate_examples() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
        crate::song::io::save(
            &crate::song::demo_miami::demo_song(),
            &dir.join("biscaynenights.tkk"),
        )
        .unwrap();
        crate::song::io::save(&demo_song(), &dir.join("cinematic1986.tkk")).unwrap();
        crate::song::io::save(
            &crate::song::demo_techno::demo_song(),
            &dir.join("warehouse303.tkk"),
        )
        .unwrap();
        crate::song::io::save(
            &crate::song::demo_vangelis::demo_song(),
            &dir.join("neonrain.tkk"),
        )
        .unwrap();
        crate::song::io::save(
            &crate::song::demo_jarre::demo_song(),
            &dir.join("magneticshore.tkk"),
        )
        .unwrap();
        crate::song::io::save(
            &crate::song::demo_electro::demo_song(),
            &dir.join("gridcity.tkk"),
        )
        .unwrap();
    }

    #[test]
    fn renders_cleanly() {
        let samples = render_song(Arc::new(demo_song()), 44100, 6.0, &Progress::default()).unwrap();
        let secs = samples.len() as f32 / 2.0 / 44100.0;
        // 12 patterns × 64 rows × 6 ticks at 92 BPM ≈ 125 s, plus the outro's tail
        assert!(secs > 125.0 && secs < 135.0, "length {secs}");
        let peak = samples.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        let sec_rms: Vec<String> = samples
            .chunks(44100 * 2 * 10)
            .map(|c| {
                format!(
                    "{:.3}",
                    (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()
                )
            })
            .collect();
        println!(
            "{secs} s, peak {peak:.2}, rms per 10 s: {}",
            sec_rms.join(" ")
        );
        assert!(peak < 0.98 && peak > 0.3, "peak {peak}");
    }
}
