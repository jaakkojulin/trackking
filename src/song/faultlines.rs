//! "Fault Lines": early-80s synth-driven prog rock in B minor, in the odd meters of the era.
//! A stabbing OB-X style brass riff in 7/8 (grouped 2+2+3), verses that slip a bar of 3/4 in
//! after three of 7/8, a straight 4/4 chorus with sustained brass, a Mono/Poly sync-lead solo
//! over the riff, a 3/4 bridge, and a Minimoog style bass under all of it.
//!
//! Rows are 16ths at 144 BPM: a 7/8 bar is 14 rows, 3/4 is 12, 4/4 is 16.
//! Arrangement: intro riff · riff · verse ×2 · chorus · riff · verse · chorus 2 · solo ×2 ·
//! bridge ×2 · chorus · chorus 2 · riff · ending

use super::demo::{gate, n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{classic, drum};

const C: u8 = 0;
const CS: u8 = 1;
const D: u8 = 2;
const E: u8 = 4;
const FS: u8 = 6;
const G: u8 = 7;
const A: u8 = 9;
const AS: u8 = 10;
const B: u8 = 11;

// instruments
const BRASS: u8 = 1;
const STAB: u8 = 2;
const PAD: u8 = 3;
const SWEEP: u8 = 4;
const BASS: u8 = 5;
const ARP: u8 = 6;
const LEAD: u8 = 7;
const SOLO: u8 = 8;
const KICK: u8 = 9;
const SNARE: u8 = 10;
const HAT: u8 = 11;
const OPEN_HAT: u8 = 12;
const TOM: u8 = 13;
const CRASH: u8 = 14;
const RIDE: u8 = 15;

// channels
const CH_KICK: usize = 0;
const CH_SNARE: usize = 1;
const CH_HAT: usize = 2;
const CH_TOM: usize = 3;
const CH_CRASH: usize = 4;
const CH_BASS: usize = 5;
const CH_BRASS: usize = 6; // 6..=8
const CH_PAD: usize = 9; // 9..=11
const CH_ARP: usize = 12;
const CH_LEAD: usize = 13;
const CH_SOLO: usize = 14;
const CHANNELS: usize = 15;

type N = (u8, u8);

/// One bar: its length in rows, a three-note voicing, the bass root, and the riff's top
/// notes (the riff keeps the two lower voices and moves the top one on each hit).
#[derive(Clone, Copy, PartialEq)]
struct Bar {
    len: usize,
    chord: [N; 3],
    root: N,
    tops: [N; 3],
}

const fn bar(len: usize, chord: [N; 3], root: N) -> Bar {
    Bar {
        len,
        chord,
        root,
        tops: [chord[2]; 3],
    }
}

const fn riff(chord: [N; 3], root: N, tops: [N; 3]) -> Bar {
    Bar {
        len: 14,
        chord,
        root,
        tops,
    }
}

/// The riff: Bm – G – D/F# – A, four bars of 7/8.
const RIFF: [Bar; 4] = [
    riff(
        [(B, 3), (D, 4), (FS, 4)],
        (B, 1),
        [(FS, 4), (A, 4), (FS, 4)],
    ),
    riff([(B, 3), (D, 4), (G, 4)], (G, 1), [(G, 4), (A, 4), (B, 4)]),
    riff(
        [(A, 3), (D, 4), (FS, 4)],
        (FS, 1),
        [(FS, 4), (E, 4), (FS, 4)],
    ),
    riff([(A, 3), (CS, 4), (E, 4)], (A, 1), [(E, 4), (FS, 4), (A, 4)]),
];

/// Verse: three bars of 7/8 and one of 3/4. Bm – G – Em – F#.
const VERSE: [Bar; 4] = [
    bar(14, [(B, 3), (D, 4), (FS, 4)], (B, 1)),
    bar(14, [(B, 3), (D, 4), (G, 4)], (G, 1)),
    bar(14, [(B, 3), (E, 4), (G, 4)], (E, 2)),
    bar(12, [(AS, 3), (CS, 4), (FS, 4)], (FS, 1)),
];

/// Chorus, 4/4: D – A – Bm – G; the second time it turns to F# to lead back into the riff.
const CHORUS: [Bar; 4] = [
    bar(16, [(A, 3), (D, 4), (FS, 4)], (D, 2)),
    bar(16, [(A, 3), (CS, 4), (E, 4)], (A, 1)),
    bar(16, [(B, 3), (D, 4), (FS, 4)], (B, 1)),
    bar(16, [(B, 3), (D, 4), (G, 4)], (G, 1)),
];
const CHORUS_2: [Bar; 4] = [
    CHORUS[0],
    CHORUS[1],
    CHORUS[2],
    bar(16, [(AS, 3), (CS, 4), (FS, 4)], (FS, 1)),
];

/// Bridge, 3/4: Em – C – G – D/F#.
const BRIDGE: [Bar; 4] = [
    bar(12, [(B, 3), (E, 4), (G, 4)], (E, 2)),
    bar(12, [(C, 4), (E, 4), (G, 4)], (C, 2)),
    bar(12, [(B, 3), (D, 4), (G, 4)], (G, 1)),
    bar(12, [(A, 3), (D, 4), (FS, 4)], (FS, 1)),
];

/// Lead lines: (row, note, glide into it).
type Line = &'static [(usize, N, bool)];

const VERSE_1: Line = &[
    (0, (B, 4), false),
    (4, (D, 5), false),
    (8, (FS, 5), false),
    (14, (G, 5), false),
    (18, (FS, 5), false),
    (22, (D, 5), false),
    (28, (E, 5), false),
    (32, (G, 5), false),
    (36, (B, 5), false),
    (40, (A, 5), false),
    (42, (FS, 5), false),
    (46, (E, 5), false),
    (50, (CS, 5), false),
];
const VERSE_2: Line = &[
    (0, (D, 5), false),
    (6, (CS, 5), false),
    (8, (B, 4), false),
    (14, (D, 5), false),
    (18, (G, 5), false),
    (22, (FS, 5), false),
    (28, (G, 5), false),
    (32, (E, 5), false),
    (36, (B, 4), false),
    (42, (AS, 4), false),
    (46, (CS, 5), false),
    (50, (FS, 5), true),
];
const CHORUS_LINE: Line = &[
    (0, (FS, 5), false),
    (8, (A, 5), false),
    (12, (FS, 5), false),
    (16, (E, 5), false),
    (24, (CS, 5), false),
    (28, (E, 5), false),
    (32, (FS, 5), false),
    (40, (D, 5), false),
    (44, (B, 4), false),
    (48, (D, 5), false),
    (52, (E, 5), false),
    (56, (G, 5), false),
    (60, (FS, 5), false),
];
const CHORUS_LINE_2: Line = &[
    (0, (A, 5), false),
    (4, (B, 5), false),
    (8, (A, 5), false),
    (12, (FS, 5), false),
    (16, (E, 5), false),
    (20, (FS, 5), false),
    (24, (E, 5), false),
    (28, (CS, 5), false),
    (32, (D, 5), false),
    (36, (FS, 5), false),
    (40, (B, 5), true),
    (48, (AS, 5), false),
    (56, (CS, 6), false),
    (60, (FS, 5), false),
];
const BRIDGE_LINE: Line = &[
    (0, (B, 4), false),
    (6, (E, 5), false),
    (12, (G, 5), false),
    (20, (E, 5), false),
    (24, (D, 5), false),
    (30, (G, 5), false),
    (36, (FS, 5), false),
    (42, (A, 5), true),
];

/// B natural minor from B4 up, for the solo: index 7 is B5.
const SCALE: [N; 14] = [
    (B, 4),
    (CS, 5),
    (D, 5),
    (E, 5),
    (FS, 5),
    (G, 5),
    (A, 5),
    (B, 5),
    (CS, 6),
    (D, 6),
    (E, 6),
    (FS, 6),
    (G, 6),
    (A, 6),
];

/// Solo phrases over the riff: (row, scale degree, glide).
type Solo = &'static [(usize, usize, bool)];

const SOLO_1: Solo = &[
    (0, 7, false),
    (6, 6, false),
    (8, 4, false),
    (10, 5, false),
    (12, 4, false),
    (14, 5, false),
    (16, 4, false),
    (18, 2, false),
    (20, 0, false),
    (22, 2, false),
    (24, 4, false),
    (26, 5, false),
    (28, 9, true),
    (34, 7, false),
    (36, 8, false),
    (38, 7, false),
    (40, 6, false),
    (42, 8, false),
    (44, 7, false),
    (46, 6, false),
    (48, 4, false),
    (50, 6, false),
    (52, 7, false),
    (54, 8, false),
];

/// The second chorus of the solo: 16th-note runs around held, bent notes.
fn solo_2() -> Vec<(usize, usize, bool)> {
    let mut v = Vec::new();
    for (k, d) in [4, 5, 7, 5, 4, 5, 7, 9, 7, 5, 4, 2, 4, 5]
        .into_iter()
        .enumerate()
    {
        v.push((k, d, false));
    }
    v.extend([
        (14, 9, true),
        (20, 10, true),
        (24, 9, false),
        (26, 7, false),
    ]);
    for (k, d) in [11, 10, 9, 7, 9, 7, 6, 4, 6, 4, 2, 1, 2, 4]
        .into_iter()
        .enumerate()
    {
        v.push((28 + k, d, false));
    }
    v.extend([
        (42, 7, false),
        (44, 8, false),
        (46, 9, false),
        (48, 10, false),
        (50, 11, true),
    ]);
    v
}

#[derive(Clone, Copy, Default)]
struct Layers {
    /// the riff on the top three channels: instrument and volume
    riff: Option<(u8, u8)>,
    /// chords held for the bar: instrument and volume
    chords: Option<(u8, u8)>,
    /// sweep pad on root and fifth of the first bar, for the whole pattern
    drone: bool,
    /// Prophet pad, one chord per bar
    pad: bool,
    bass: Option<BassStyle>,
    /// 16th-note arpeggio through the chord, two octaves up
    arp: bool,
    drums: Option<Kit>,
    crash: bool,
    /// tom fill over the last 8 rows
    fill: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum BassStyle {
    /// eighths following the bar's grouping, with octave jumps
    Pulse,
    /// one held note per group
    Long,
}

#[derive(Clone, Copy, PartialEq)]
enum Kit {
    /// hats and a light kick only
    Light,
    Full,
    /// ride instead of hats
    Ride,
}

/// Where the hits of a bar fall: 7/8 is 2+2+3 eighths, 3/4 is 2+2+2, 4/4 is 2+2+2+2.
fn groups(len: usize) -> &'static [(usize, usize)] {
    match len {
        14 => &[(0, 4), (4, 4), (8, 6)],
        12 => &[(0, 4), (4, 4), (8, 4)],
        _ => &[(0, 4), (4, 4), (8, 4), (12, 4)],
    }
}

fn put_line(p: &mut Pattern, ch: usize, inst: u8, line: &[(usize, N, bool)], vol: u8) {
    for &(row, (pc, oct), glide) in line {
        let note = n(pc, oct);
        if glide {
            put(p, row, ch, note, 0, VOL_NONE);
            put_fx(p, row, ch, b'G', 0x18);
            for r in row + 1..(row + 3).min(p.rows) {
                put_fx(p, r, ch, b'G', 0x00);
            }
        } else {
            put(p, row, ch, note, inst, vol);
        }
    }
}

fn put_solo(p: &mut Pattern, solo: &[(usize, usize, bool)]) {
    let line: Vec<(usize, N, bool)> = solo.iter().map(|&(r, d, g)| (r, SCALE[d], g)).collect();
    put_line(p, CH_SOLO, SOLO, &line, 46);
}

fn pattern(bars: &[Bar; 4], l: Layers) -> Pattern {
    let rows: usize = bars.iter().map(|b| b.len).sum();
    let mut p = Pattern::new(rows, CHANNELS);
    let mut r0 = 0;
    for (b, bar) in bars.iter().enumerate() {
        let g = groups(bar.len);
        let (root, root_oct) = bar.root;
        if let Some((inst, vol)) = l.riff {
            for (k, &(start, len)) in g.iter().take(3).enumerate() {
                let notes = [bar.chord[0], bar.chord[1], bar.tops[k]];
                let accent = if k == 0 { 6 } else { 0 };
                for (c, &(pc, oct)) in notes.iter().enumerate() {
                    put(
                        &mut p,
                        r0 + start,
                        CH_BRASS + c,
                        n(pc, oct),
                        inst,
                        vol + accent,
                    );
                    gate(&mut p, r0 + start, CH_BRASS + c, len - 1);
                }
            }
        }
        if let Some((inst, vol)) = l.chords {
            let prev = (b > 0).then(|| bars[b - 1].chord);
            if prev != Some(bar.chord) {
                for (c, &(pc, oct)) in bar.chord.iter().enumerate() {
                    put(&mut p, r0, CH_BRASS + c, n(pc, oct), inst, vol);
                }
            }
        }
        if l.pad {
            for (c, &(pc, oct)) in bar.chord.iter().enumerate() {
                put(&mut p, r0, CH_PAD + c, n(pc, oct), PAD, 34);
            }
        }
        match l.bass {
            Some(BassStyle::Pulse) => {
                for (k, &(start, len)) in g.iter().enumerate() {
                    for e in (0..len).step_by(2) {
                        let up = e == len - 2 && k % 2 == 1;
                        let note = n(root, root_oct) + if up { 12 } else { 0 };
                        let vol = if e == 0 { 54 } else { 42 };
                        put(&mut p, r0 + start + e, CH_BASS, note, BASS, vol);
                        gate(&mut p, r0 + start + e, CH_BASS, 1);
                    }
                }
            }
            Some(BassStyle::Long) => {
                for &(start, _) in g {
                    put(&mut p, r0 + start, CH_BASS, n(root, root_oct), BASS, 50);
                }
            }
            None => {}
        }
        if l.arp {
            let tones = [
                bar.chord[0],
                bar.chord[1],
                bar.chord[2],
                (bar.chord[0].0, bar.chord[0].1 + 1),
            ];
            const ORDER: [usize; 6] = [0, 1, 2, 3, 2, 1];
            for s in 0..bar.len {
                let (pc, oct) = tones[ORDER[s % 6]];
                let vol = if s % 4 == 0 { 40 } else { 30 };
                put(&mut p, r0 + s, CH_ARP, n(pc, oct + 1), ARP, vol);
            }
        }
        if let Some(kit) = l.drums {
            // hats (or ride) on the eighths, accented at each group
            for e in (0..bar.len).step_by(2) {
                let accent = g.iter().any(|&(s, _)| s == e);
                let (inst, vol) = match kit {
                    Kit::Ride => (RIDE, if accent { 38 } else { 28 }),
                    _ => (HAT, if accent { 44 } else { 32 }),
                };
                put(&mut p, r0 + e, CH_HAT, n(C, 5), inst, vol);
            }
            let (kicks, snares): (&[usize], &[usize]) = match (kit, bar.len) {
                (Kit::Light, _) => (&[0], &[]),
                (_, 14) => (&[0, 6, 8], &[4, 12]),
                (_, 12) => (&[0, 8], &[4]),
                _ => (&[0, 8, 10], &[4, 12]),
            };
            for &k in kicks {
                put(
                    &mut p,
                    r0 + k,
                    CH_KICK,
                    n(C, 3),
                    KICK,
                    if k == 0 { 56 } else { 46 },
                );
            }
            for &s in snares {
                put(&mut p, r0 + s, CH_SNARE, n(C, 4), SNARE, 52);
            }
            if kit != Kit::Light {
                // ghost notes between the backbeats, the way a drummer fills the gaps
                let ghosts: &[usize] = match bar.len {
                    14 => &[7, 11],
                    12 => &[7, 10],
                    _ => &[7, 15],
                };
                for &g in ghosts {
                    put(&mut p, r0 + g, CH_SNARE, n(C, 4), SNARE, 14);
                }
            }
            if kit == Kit::Full {
                // the hat opens on the bar's last eighth, closed again by the next one
                put(&mut p, r0 + bar.len - 2, CH_HAT, n(C, 5), OPEN_HAT, 36);
            }
        }
        r0 += bar.len;
    }
    if l.drone {
        let (pc, oct) = bars[0].root;
        put(&mut p, 0, CH_PAD, n(pc, oct + 2), SWEEP, 40);
        put(&mut p, 0, CH_PAD + 1, n(pc + 7, oct + 2), SWEEP, 36);
    }
    if l.crash {
        put(&mut p, 0, CH_CRASH, n(C, 5), CRASH, 44);
        put(&mut p, 0, CH_KICK, n(C, 3), KICK, 60);
    }
    if l.fill {
        let from = rows - 8;
        for ch in [CH_KICK, CH_SNARE, CH_HAT] {
            for r in from..rows {
                if let Some(c) = p.cell_mut(r, ch) {
                    *c = Cell::default();
                }
            }
        }
        let toms = [
            (A, 3),
            (A, 3),
            (FS, 3),
            (FS, 3),
            (D, 3),
            (D, 3),
            (A, 2),
            (A, 2),
        ];
        for (k, r) in (from..rows).enumerate() {
            let (pc, oct) = toms[k];
            if k % 2 == 0 {
                put(&mut p, r, CH_TOM, n(pc, oct), TOM, 44 + k as u8 * 2);
            } else {
                put(&mut p, r, CH_SNARE, n(C, 4), SNARE, 30 + k as u8 * 2);
            }
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Fault Lines".into();
    s.tempo = 144;
    s.speed = 6;
    s.mix_volume = 0.85;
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
            (CH_BRASS, "Brass"),
            (CH_PAD, "Pad"),
            (CH_ARP, "Arp"),
            (CH_LEAD, "Lead"),
            (CH_SOLO, "Solo"),
        ],
    );
    s.instruments = {
        let mut v = vec![
            classic::obx_brass(),
            classic::obx_stab(),
            classic::p5_poly_pad(),
            classic::obx_sweep_pad(),
            classic::moog_bass(),
            classic::mp_arp_pluck(),
            classic::obx_lead(),
            classic::mp_sync_lead(),
            drum::rock_kick(),
            drum::rock_snare(),
            drum::rock_hat(),
            drum::rock_open_hat(),
            drum::rock_tom(),
            drum::rock_crash(),
            drum::rock_ride(),
        ];
        let sends: [(u8, f32, f32); 10] = [
            (BRASS, 0.05, 0.3),
            (STAB, 0.15, 0.25),
            (PAD, 0.0, 0.4),
            (SWEEP, 0.0, 0.5),
            (ARP, 0.3, 0.2),
            (LEAD, 0.25, 0.3),
            (SOLO, 0.3, 0.3),
            (SNARE, 0.0, 0.3),
            (TOM, 0.0, 0.3),
            (CRASH, 0.0, 0.2),
        ];
        for (i, d, r) in sends {
            v[i as usize - 1].delay_send = d;
            v[i as usize - 1].reverb_send = r;
        }
        v
    };
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.3,
        delay_tone: 0.5,
        delay_level: 0.6,
        reverb_size: 0.7,
        reverb_damp: 0.4,
        reverb_level: 0.8,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_HAT, 0.3),
        (CH_TOM, -0.25),
        (CH_BRASS, -0.35),
        (CH_BRASS + 2, 0.35),
        (CH_PAD, -0.5),
        (CH_PAD + 2, 0.5),
        (CH_ARP, 0.3),
        (CH_LEAD, -0.05),
        (CH_SOLO, 0.1),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let band = Layers {
        bass: Some(BassStyle::Pulse),
        drums: Some(Kit::Full),
        ..Default::default()
    };
    let riff = Layers {
        riff: Some((BRASS, 44)),
        ..band
    };
    let verse = Layers {
        pad: true,
        arp: true,
        bass: Some(BassStyle::Pulse),
        drums: Some(Kit::Light),
        ..Default::default()
    };
    let chorus = Layers {
        chords: Some((BRASS, 40)),
        crash: true,
        ..band
    };
    let solo = Layers {
        riff: Some((STAB, 42)),
        drums: Some(Kit::Ride),
        ..band
    };
    let bridge = Layers {
        drone: true,
        pad: true,
        bass: Some(BassStyle::Long),
        drums: Some(Kit::Ride),
        ..Default::default()
    };
    let with = |mut p: Pattern, f: &dyn Fn(&mut Pattern)| {
        f(&mut p);
        p
    };

    s.patterns = vec![
        // 0 intro: the riff alone over the sweep pad
        pattern(
            &RIFF,
            Layers {
                riff: Some((BRASS, 42)),
                drone: true,
                ..Default::default()
            },
        ),
        // 1 the band comes in
        pattern(
            &RIFF,
            Layers {
                crash: true,
                fill: true,
                ..riff
            },
        ),
        // 2, 3 verse
        with(pattern(&VERSE, verse), &|p| {
            put_line(p, CH_LEAD, LEAD, VERSE_1, 44)
        }),
        with(
            pattern(
                &VERSE,
                Layers {
                    fill: true,
                    ..verse
                },
            ),
            &|p| put_line(p, CH_LEAD, LEAD, VERSE_2, 44),
        ),
        // 4 chorus
        with(pattern(&CHORUS, chorus), &|p| {
            put_line(p, CH_LEAD, LEAD, CHORUS_LINE, 46)
        }),
        // 5 riff
        pattern(
            &RIFF,
            Layers {
                crash: true,
                ..riff
            },
        ),
        // 6 verse
        with(
            pattern(
                &VERSE,
                Layers {
                    fill: true,
                    ..verse
                },
            ),
            &|p| put_line(p, CH_LEAD, LEAD, VERSE_1, 44),
        ),
        // 7 chorus 2, turning to F#
        with(
            pattern(
                &CHORUS_2,
                Layers {
                    fill: true,
                    ..chorus
                },
            ),
            &|p| put_line(p, CH_LEAD, LEAD, CHORUS_LINE_2, 46),
        ),
        // 8, 9 solo over the riff
        with(
            pattern(
                &RIFF,
                Layers {
                    crash: true,
                    ..solo
                },
            ),
            &|p| put_solo(p, SOLO_1),
        ),
        with(pattern(&RIFF, Layers { fill: true, ..solo }), &|p| {
            put_solo(p, &solo_2())
        }),
        // 10, 11 bridge in 3/4; the second time the brass joins and the kit builds
        with(pattern(&BRIDGE, bridge), &|p| {
            put_line(p, CH_LEAD, LEAD, BRIDGE_LINE, 42)
        }),
        with(
            pattern(
                &BRIDGE,
                Layers {
                    chords: Some((BRASS, 36)),
                    drums: Some(Kit::Full),
                    fill: true,
                    ..bridge
                },
            ),
            &|p| put_line(p, CH_LEAD, LEAD, BRIDGE_LINE, 46),
        ),
        // 12, 13 chorus twice
        with(pattern(&CHORUS, chorus), &|p| {
            put_line(p, CH_LEAD, LEAD, CHORUS_LINE, 48)
        }),
        with(
            pattern(
                &CHORUS_2,
                Layers {
                    fill: true,
                    ..chorus
                },
            ),
            &|p| put_line(p, CH_LEAD, LEAD, CHORUS_LINE_2, 48),
        ),
        // 14 the riff one last time
        pattern(
            &RIFF,
            Layers {
                crash: true,
                fill: true,
                drone: true,
                ..riff
            },
        ),
        // 15 ending: one held B minor chord
        {
            let mut p = Pattern::new(32, CHANNELS);
            for (c, &(pc, oct)) in RIFF[0].chord.iter().enumerate() {
                put(&mut p, 0, CH_BRASS + c, n(pc, oct), BRASS, 50);
                put(&mut p, 0, CH_PAD + c, n(pc, oct), PAD, 36);
            }
            put(&mut p, 0, CH_BASS, n(B, 1), BASS, 56);
            put(&mut p, 0, CH_LEAD, n(FS, 5), LEAD, 44);
            put(&mut p, 0, CH_KICK, n(C, 3), KICK, 60);
            put(&mut p, 0, CH_CRASH, n(C, 5), CRASH, 50);
            for ch in [
                CH_BASS,
                CH_BRASS,
                CH_BRASS + 1,
                CH_BRASS + 2,
                CH_PAD,
                CH_PAD + 1,
                CH_PAD + 2,
                CH_LEAD,
            ] {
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
        // 16ths at 144 BPM: 9.6 rows a second, plus the tail
        let expect = rows as f32 / 9.6;
        assert!(secs > expect && secs < expect + 8.0, "length {secs}");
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
            "Fault Lines: {secs:.1}s peak {peak:.2} rms per 8s: {}",
            sec_rms.join(" ")
        );
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
