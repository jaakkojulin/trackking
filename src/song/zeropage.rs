//! "Zero Page": a C64 game tune in the style of the mid-80s SID composers, on the SID presets
//! and kept to the chip's three voices. Voice 1 plays bass and drums together, the drum hits
//! taking the place of bass notes; voice 2 plays the chords as fast arpeggios (one note and
//! Jxy); voice 3 has the lead, with vibrato written in by hand on the long notes.
//!
//! Arrangement (64-row patterns, 4 bars each, 140 BPM, C minor):
//! bass intro · arps · theme A · A' · theme B · B (sync lead) · breakdown (filter bass, ring
//! bells) · arpeggio solo · A · A' · ending

use super::demo::{n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::classic;

const C: u8 = 0;
const D: u8 = 2;
const EB: u8 = 3;
const F: u8 = 5;
const G: u8 = 7;
const AB: u8 = 8;
const BB: u8 = 10;
const B: u8 = 11;

// instruments (1-based)
const LEAD: u8 = 1;
const SAW: u8 = 2;
const SYNC: u8 = 3;
const BASS: u8 = 4;
const FBASS: u8 = 5;
const ARP: u8 = 6;
const BELL: u8 = 7;
const KICK: u8 = 8;
const SNARE: u8 = 9;
const HAT: u8 = 10;

// the three SID voices
const V1: usize = 0;
const V2: usize = 1;
const V3: usize = 2;
const CHANNELS: usize = 3;

type N = (u8, u8);

/// A bar's chord: the bass root, and the arpeggio's base note and Jxy intervals.
#[derive(Clone, Copy)]
struct Chord {
    root: N,
    arp: N,
    j: u8,
    /// chord tones (pitch classes) for the solo's runs
    tones: [u8; 3],
}

const fn minor(root: u8, arp_oct: u8) -> Chord {
    Chord {
        root: (root, 2),
        arp: (root, arp_oct),
        j: 0x37,
        tones: [root, (root + 3) % 12, (root + 7) % 12],
    }
}

const fn major(root: u8, arp_oct: u8) -> Chord {
    Chord {
        root: (root, 2),
        arp: (root, arp_oct),
        j: 0x47,
        tones: [root, (root + 4) % 12, (root + 7) % 12],
    }
}

/// Cm – Ab – Bb – G
const PROG_A: [Chord; 4] = [minor(C, 4), major(AB, 3), major(BB, 3), major(G, 3)];
/// Fm – Cm – Ab – G
const PROG_B: [Chord; 4] = [minor(F, 4), minor(C, 4), major(AB, 3), major(G, 3)];

/// Lead lines: (row, note, glide into it).
type Line = &'static [(usize, N, bool)];

const THEME_A: Line = &[
    (0, (G, 5), false),
    (6, (F, 5), false),
    (8, (G, 5), false),
    (10, (EB, 5), false),
    (14, (D, 5), false),
    (16, (C, 5), false),
    (24, (EB, 5), false),
    (26, (F, 5), false),
    (28, (G, 5), false),
    (30, (AB, 5), false),
    (32, (BB, 5), false),
    (38, (AB, 5), false),
    (40, (G, 5), false),
    (42, (F, 5), false),
    (44, (G, 5), false),
    (48, (D, 5), false),
    (50, (G, 5), false),
    (52, (B, 5), false),
    (58, (G, 5), false),
    (60, (D, 5), false),
    (62, (B, 4), false),
];

/// Theme A, the last bar a 16th-note flurry up to a held D.
const THEME_A2: Line = &[
    (0, (G, 5), false),
    (6, (F, 5), false),
    (8, (G, 5), false),
    (10, (EB, 5), false),
    (14, (D, 5), false),
    (16, (C, 5), false),
    (24, (EB, 5), false),
    (26, (F, 5), false),
    (28, (G, 5), false),
    (30, (AB, 5), false),
    (32, (BB, 5), false),
    (38, (AB, 5), false),
    (40, (G, 5), false),
    (42, (F, 5), false),
    (44, (G, 5), false),
    (48, (G, 5), false),
    (49, (AB, 5), false),
    (50, (G, 5), false),
    (51, (F, 5), false),
    (52, (EB, 5), false),
    (53, (F, 5), false),
    (54, (G, 5), false),
    (55, (B, 5), false),
    (56, (D, 6), false),
    (62, (C, 6), true),
];

const THEME_B: Line = &[
    (0, (AB, 5), false),
    (6, (C, 6), false),
    (8, (BB, 5), false),
    (10, (AB, 5), false),
    (12, (G, 5), false),
    (14, (F, 5), false),
    (16, (G, 5), false),
    (24, (EB, 5), false),
    (26, (F, 5), false),
    (28, (G, 5), false),
    (30, (AB, 5), false),
    (32, (EB, 6), false),
    (40, (C, 6), false),
    (42, (BB, 5), false),
    (44, (AB, 5), false),
    (46, (G, 5), false),
    (48, (D, 6), false),
    (56, (C, 6), false),
    (57, (B, 5), false),
    (58, (G, 5), false),
    (59, (F, 5), false),
    (60, (D, 5), false),
    (61, (EB, 5), false),
    (62, (D, 5), false),
    (63, (B, 4), false),
];

/// Lead notes with vibrato written onto the long ones (from the third row on), as the C64
/// players did it, and a slide where marked.
fn put_lead(p: &mut Pattern, inst: u8, line: &[(usize, N, bool)], vol: u8) {
    for (i, &(row, (pc, oct), glide)) in line.iter().enumerate() {
        let note = n(pc, oct);
        if glide {
            put(p, row, V3, note, 0, VOL_NONE);
            put_fx(p, row, V3, b'G', 0x30);
        } else {
            put(p, row, V3, note, inst, vol);
        }
        let next = line.get(i + 1).map_or(p.rows, |l| l.0);
        if next - row >= 6 {
            for r in row + 3..next {
                put_fx(p, r, V3, b'H', 0x63);
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Parts {
    /// bass and drums on voice 1; `false` leaves the drums out of the first two bars
    groove: bool,
    drums_from_start: bool,
    /// snare roll over the last four rows
    roll: bool,
    /// arpeggio volume, 0 = none
    arp: u8,
    /// hats on voice 2 instead of the arpeggio, in bars 3 and 4
    hats: bool,
    /// filter-bass 16ths on voice 1 with a rising Zxx sweep, instead of the groove
    filter_bass: bool,
}

fn pattern(prog: &[Chord; 4], parts: Parts) -> Pattern {
    let mut p = Pattern::new(64, CHANNELS);
    for (b, ch) in prog.iter().enumerate() {
        let r0 = b * 16;
        let root = n(ch.root.0, ch.root.1);
        if parts.groove {
            let drums = parts.drums_from_start || b >= 2;
            for s in 0..16 {
                let r = r0 + s;
                if drums && s % 8 == 0 {
                    put(&mut p, r, V1, n(C, 3), KICK, 56);
                } else if drums && s % 8 == 4 {
                    put(&mut p, r, V1, n(E_SNARE.0, E_SNARE.1), SNARE, 50);
                } else {
                    // the bass bounces between the root and its octave
                    let up = s % 4 == 2;
                    let vol = if s % 4 == 0 { 50 } else { 42 };
                    put(&mut p, r, V1, root + if up { 12 } else { 0 }, BASS, vol);
                }
            }
        }
        if parts.filter_bass {
            for s in 0..16 {
                let up = s % 2 == 1;
                put(
                    &mut p,
                    r0 + s,
                    V1,
                    root + if up { 12 } else { 0 },
                    FBASS,
                    46,
                );
                let z = 0x10 + ((r0 + s) * 0x60 / 63) as u8;
                put_fx(&mut p, r0 + s, V1, b'Z', z);
            }
        }
        if parts.arp > 0 {
            put(&mut p, r0, V2, n(ch.arp.0, ch.arp.1), ARP, parts.arp);
            for s in 0..16 {
                put_fx(&mut p, r0 + s, V2, b'J', ch.j);
            }
        }
        if parts.hats && b >= 2 {
            for s in (0..16).step_by(2) {
                put(
                    &mut p,
                    r0 + s,
                    V2,
                    n(C, 6),
                    HAT,
                    if s % 4 == 0 { 44 } else { 32 },
                );
            }
        }
    }
    if parts.roll {
        for r in 60..64 {
            put(
                &mut p,
                r,
                V1,
                n(E_SNARE.0, E_SNARE.1),
                SNARE,
                40 + (r - 60) as u8 * 6,
            );
        }
    }
    p
}

/// The snare's base pitch (it drops an octave from here).
const E_SNARE: N = (4, 4);

/// 16th-note runs up and down the chord over two octaves, the way the solos raced.
fn solo(prog: &[Chord; 4]) -> Vec<(usize, N, bool)> {
    const IDX: [usize; 16] = [0, 1, 2, 3, 4, 3, 2, 1, 2, 3, 4, 5, 4, 3, 2, 1];
    let mut v = Vec::new();
    for (b, ch) in prog.iter().enumerate() {
        let mut tones = [(0u8, 0u8); 6];
        for (k, t) in tones.iter_mut().enumerate() {
            let pc = ch.tones[k % 3];
            // keep the run rising: a tone below the root goes up an octave
            let lift = u8::from(pc < ch.tones[0]);
            *t = (pc, 5 + (k / 3) as u8 + lift);
        }
        for (s, &i) in IDX.iter().enumerate() {
            if b == 3 && s >= 12 {
                break;
            }
            v.push((b * 16 + s, tones[i], false));
        }
    }
    // the last bar ends on a high D, sliding up to it
    v.push((60, (D, 6), true));
    v
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Zero Page".into();
    s.tempo = 140;
    s.speed = 6;
    s.mix_volume = 1.1;
    s.set_channels(CHANNELS);
    super::demo::name_channels(&mut s, &[(0, "Bass+Drum"), (1, "Arps"), (2, "Lead")]);
    s.instruments = vec![
        classic::sid_pwm_lead(),
        classic::sid_saw_lead(),
        classic::sid_sync_lead(),
        classic::sid_bass(),
        classic::sid_filter_bass(),
        classic::sid_arp(),
        classic::sid_ring_bell(),
        classic::sid_kick(),
        classic::sid_snare(),
        classic::sid_hat(),
    ];
    // the C64 is dry: a little delay on the leads, a touch of room
    for inst in s.instruments.iter_mut() {
        inst.delay_send = 0.0;
        inst.reverb_send = 0.05;
    }
    for i in [LEAD, SAW, SYNC] {
        s.instruments[i as usize - 1].delay_send = 0.15;
    }
    s.instruments[BELL as usize - 1].delay_send = 0.25;
    s.instruments[BELL as usize - 1].reverb_send = 0.2;
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.25,
        delay_tone: 0.4,
        delay_level: 0.5,
        reverb_size: 0.3,
        reverb_damp: 0.5,
        reverb_level: 0.5,
        ..Default::default()
    };
    // the chip is mono; a slight spread for headphones
    s.channel_settings[V2].pan = -0.2;
    s.channel_settings[V3].pan = 0.2;

    let groove = Parts {
        groove: true,
        drums_from_start: true,
        arp: 34,
        ..Default::default()
    };
    let with_lead = |mut p: Pattern, inst: u8, line: &[(usize, N, bool)], vol: u8| {
        put_lead(&mut p, inst, line, vol);
        p
    };
    let bells = |mut p: Pattern| {
        // the theme's long notes on the ring-mod bell, an octave down
        for (i, &(row, (pc, oct), _)) in THEME_A.iter().enumerate() {
            let next = THEME_A.get(i + 1).map_or(64, |l| l.0);
            if next - row >= 4 {
                put(&mut p, row, V3, n(pc, oct - 1), BELL, 48);
            }
        }
        p
    };

    s.patterns = vec![
        // 0 the bass alone, the drums joining in bar 3, hats on voice 2, a snare roll
        pattern(
            &PROG_A,
            Parts {
                groove: true,
                hats: true,
                roll: true,
                ..Default::default()
            },
        ),
        // 1 the arpeggios come in
        pattern(
            &PROG_A,
            Parts {
                arp: 42,
                roll: true,
                ..groove
            },
        ),
        // 2, 3 theme A
        with_lead(pattern(&PROG_A, groove), LEAD, THEME_A, 50),
        with_lead(pattern(&PROG_A, groove), LEAD, THEME_A2, 50),
        // 4, 5 theme B, the second time on the sync lead
        with_lead(pattern(&PROG_B, groove), LEAD, THEME_B, 50),
        with_lead(
            pattern(
                &PROG_B,
                Parts {
                    roll: true,
                    ..groove
                },
            ),
            SYNC,
            THEME_B,
            50,
        ),
        // 6 breakdown: filter bass sweeping open under ring-mod bells
        bells(pattern(
            &PROG_A,
            Parts {
                filter_bass: true,
                arp: 30,
                ..Default::default()
            },
        )),
        // 7 the solo: arpeggio runs on the saw lead
        with_lead(
            pattern(
                &PROG_A,
                Parts {
                    roll: true,
                    ..groove
                },
            ),
            SAW,
            &solo(&PROG_A),
            46,
        ),
        // 8, 9 theme A again
        with_lead(pattern(&PROG_A, groove), LEAD, THEME_A, 52),
        with_lead(
            pattern(
                &PROG_A,
                Parts {
                    roll: true,
                    ..groove
                },
            ),
            LEAD,
            THEME_A2,
            52,
        ),
        // 10 ending: kick and a held C minor, the arpeggio fading
        {
            let mut p = Pattern::new(32, CHANNELS);
            put(&mut p, 0, V1, n(C, 3), KICK, 60);
            put(&mut p, 2, V1, n(C, 2), BASS, 50);
            put(&mut p, 0, V2, n(C, 4), ARP, 42);
            for r in 0..24 {
                put_fx(&mut p, r, V2, b'J', 0x37);
            }
            for r in 8..24 {
                put_fx(&mut p, r, V2, b'D', 0x03);
            }
            put(&mut p, 0, V3, n(C, 6), LEAD, 52);
            for r in 3..24 {
                put_fx(&mut p, r, V3, b'H', 0x63);
            }
            for ch in [V1, V2, V3] {
                put(&mut p, 24, ch, NOTE_OFF, 0, VOL_NONE);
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
        let song = demo_song();
        let rows: usize = song.patterns.iter().map(|p| p.rows).sum();
        let samples = render_song(Arc::new(song), 44100, 6.0, &Progress::default()).unwrap();
        let secs = samples.len() as f32 / 2.0 / 44100.0;
        // 16ths at 140 BPM: 9.33 rows a second, plus the tail
        let expect = rows as f32 / (140.0 * 4.0 / 60.0);
        assert!(secs > expect && secs < expect + 8.0, "length {secs}");
        let peak = samples.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        let rms: Vec<String> = samples
            .chunks(44100 * 2 * 8)
            .map(|c| {
                format!(
                    "{:.3}",
                    (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()
                )
            })
            .collect();
        println!(
            "Zero Page: {secs:.1}s peak {peak:.2} rms per 8s: {}",
            rms.join(" ")
        );
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
