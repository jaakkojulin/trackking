//! "Undertow": 2008–10 UK dubstep at 140 BPM half-time in G minor, on the Dubstep presets: a
//! deep kick and a big snare on beat three, shuffled hats and rims, a pure sub under a wobble
//! riff that writes its rhythm by switching between the three synced wobbles (quarters,
//! eighths, eighth triplets), a dark pad moving Gm – E♭ – Cm – D, the dub siren and dub chord
//! stabs into the echo, and the 2600 laser sweep for the builds. The kick ducks the bass and
//! pad.
//!
//! Arrangement (64-row patterns of four bars, about 6.9 s each):
//! dark intro (pad, siren) · hats and sub · build · first drop · half-step breakdown · build ·
//! second drop · outro.

use super::demo::{n, put, put_fx};
use super::*;
use crate::instrument::{classic2, dubstep, factory, jungle};

// instruments (1-based)
const KICK: u8 = 1;
const SNARE: u8 = 2;
const HAT: u8 = 3;
const RIM: u8 = 4;
const W4: u8 = 5;
const W8: u8 = 6;
const W8T: u8 = 7;
const SUB: u8 = 8;
const PAD: u8 = 9;
const SIREN: u8 = 10;
const CHORD: u8 = 11;
const LASER: u8 = 12;

const CH_KICK: usize = 0;
const CH_SNARE: usize = 1;
const CH_HAT: usize = 2;
const CH_RIM: usize = 3;
const CH_WOBBLE: usize = 4;
const CH_SUB: usize = 5;
const CH_PAD: usize = 6; // 6..9
const CH_SIREN: usize = 9;
const CH_CHORD: usize = 10; // 10..13
const CH_LASER: usize = 13;
const CHANNELS: usize = 14;

const BAR: usize = 16;
const ROWS: usize = 4 * BAR;

const C: u8 = 0;
const D: u8 = 2;
const DS: u8 = 3;
const F: u8 = 5;
const FS: u8 = 6;
const G: u8 = 7;
const A: u8 = 9;
const AS: u8 = 10;

/// A riff bar: (row, length in rows, pitch class, octave, wobble).
type RiffBar = &'static [(usize, usize, u8, u8, u8)];

/// The first drop's riff, four bars.
const RIFF_A: [RiffBar; 4] = [
    &[(0, 6, G, 1, W8), (8, 4, G, 1, W8T), (12, 4, AS, 1, W8)],
    &[(0, 8, G, 1, W4), (8, 4, F, 1, W8), (12, 4, D, 2, W8T)],
    &[(0, 6, G, 1, W8), (8, 4, G, 1, W8T), (12, 4, AS, 1, W8)],
    &[(0, 6, DS, 2, W4), (6, 2, D, 2, W8), (8, 8, D, 1, W8T)],
];

/// The second drop's riff: busier, more triplets, climbing at the end.
const RIFF_B: [RiffBar; 4] = [
    &[
        (0, 4, G, 1, W8T),
        (4, 2, G, 2, W8),
        (6, 2, G, 1, W8),
        (8, 8, G, 1, W4),
    ],
    &[
        (0, 6, AS, 1, W8),
        (6, 2, A, 1, W8),
        (8, 4, G, 1, W8T),
        (12, 4, F, 1, W8T),
    ],
    &[
        (0, 4, G, 1, W8T),
        (4, 2, G, 2, W8),
        (6, 2, G, 1, W8),
        (8, 8, DS, 2, W4),
    ],
    &[
        (0, 4, D, 2, W8T),
        (4, 4, C, 2, W8T),
        (8, 4, AS, 1, W8),
        (12, 4, A, 1, W8T),
    ],
];

/// The pad, a chord a bar: Gm – E♭ – Cm – D (scientific pitch, a tracker octave below).
const PADS: [[(u8, u8); 3]; 4] = [
    [(G, 3), (AS, 3), (D, 4)],
    [(DS, 3), (G, 3), (AS, 3)],
    [(C, 4), (DS, 4), (G, 4)],
    [(D, 4), (FS, 4), (A, 4)],
];

#[derive(Clone, Copy, PartialEq)]
enum Drums {
    None,
    /// hats and rims only
    Hats,
    /// the kick on the downbeats and the snare on three, no hats
    Half,
    Full,
}

#[derive(Clone, Copy)]
struct Parts {
    drums: Drums,
    /// a snare roll over the last two bars
    roll: bool,
    /// the wobble riff (None: no wobble)
    riff: Option<&'static [RiffBar; 4]>,
    /// the sub on the riff's notes, or held on the chord roots
    sub: bool,
    pad: bool,
    /// siren calls at the ends of bars 2 and 4
    siren: bool,
    /// dub chord stabs into the echo
    stabs: bool,
    /// the laser sweep over the pattern
    laser: bool,
    /// the last pattern: one hit, then everything rings out
    end: bool,
}

const NONE: Parts = Parts {
    drums: Drums::None,
    roll: false,
    riff: None,
    sub: false,
    pad: false,
    siren: false,
    stabs: false,
    laser: false,
    end: false,
};

/// A note with a note-off at its end, unless something already sits there.
fn note(p: &mut Pattern, row: usize, ch: usize, len: usize, (note, inst, vol): (u8, u8, u8)) {
    put(p, row, ch, note, inst, vol);
    let end = row + len;
    if end < p.rows && p.cell(end, ch).note == NOTE_NONE {
        put(p, end, ch, NOTE_OFF, 0, VOL_NONE);
    }
}

fn pattern(x: Parts) -> Pattern {
    let mut p = Pattern::new(ROWS, CHANNELS);
    let c5 = n(C, 5);
    let bars = if x.end { 1 } else { 4 };
    for bar in 0..bars {
        let at = bar * BAR;
        let rolling = x.roll && bar >= 2;
        // drums
        if matches!(x.drums, Drums::Half | Drums::Full) {
            put(&mut p, at, CH_KICK, c5, KICK, 62);
            if !rolling {
                put(&mut p, at + 8, CH_SNARE, c5, SNARE, 58);
            }
        }
        if x.drums == Drums::Full {
            // the kick's syncopations, different in the second and fourth bars
            let extra: &[usize] = if bar % 2 == 0 { &[10] } else { &[6, 11] };
            for &r in extra {
                put(&mut p, at + r, CH_KICK, c5, KICK, 52);
            }
        }
        if matches!(x.drums, Drums::Hats | Drums::Full) {
            for r in (0..BAR).step_by(2) {
                let vol = if r % 4 == 2 { 48 } else { 34 };
                put(&mut p, at + r, CH_HAT, c5, HAT, vol);
            }
            if bar % 2 == 1 {
                put(&mut p, at + 7, CH_HAT, c5, HAT, 26);
                put(&mut p, at + 15, CH_HAT, c5, HAT, 28);
            }
            put(
                &mut p,
                at + 14,
                CH_RIM,
                c5,
                RIM,
                if bar % 2 == 1 { 40 } else { 30 },
            );
            if bar == 3 {
                put(&mut p, at + 5, CH_RIM, c5, RIM, 26);
            }
        }
        if rolling {
            // eighths, then sixteenths, then 32nds over the last bar, rising
            let step = if bar == 2 { 2 } else { 1 };
            for r in (0..BAR).step_by(step) {
                let vol = (30 + (bar - 2) * 14 + r) as u8;
                put(&mut p, at + r, CH_SNARE, c5, SNARE, vol.min(60));
                if bar == 3 && r >= 8 {
                    put_fx(&mut p, at + r, CH_SNARE, b'Q', 0x03);
                }
            }
        }
        // the wobble riff and the sub under it
        if let Some(riff) = x.riff {
            for &(r, len, pc, oct, w) in riff[bar] {
                note(&mut p, at + r, CH_WOBBLE, len, (n(pc, oct + 1), w, 52));
                if x.sub {
                    note(&mut p, at + r, CH_SUB, len, (n(pc, oct + 1), SUB, 40));
                }
            }
        } else if x.sub {
            // held on the pad's roots, an octave below
            let (pc, _) = PADS[bar][0];
            put(&mut p, at, CH_SUB, n(pc, 2), SUB, 30);
        }
        if x.pad {
            for (i, &(pc, oct)) in PADS[bar].iter().enumerate() {
                put(&mut p, at, CH_PAD + i, n(pc, oct + 1), PAD, 34);
            }
        }
        if x.stabs && bar % 2 == 1 {
            for (i, &(pc, oct)) in PADS[bar].iter().enumerate() {
                note(&mut p, at + 6, CH_CHORD + i, 2, (n(pc, oct + 2), CHORD, 48));
            }
        }
        if x.siren && bar % 2 == 1 {
            note(&mut p, at + 4, CH_SIREN, 10, (n(D, 6), SIREN, 40));
        }
    }
    if x.laser {
        note(&mut p, 0, CH_LASER, 60, (n(G, 4), LASER, 44));
    }
    if x.end {
        put(&mut p, 0, CH_KICK, c5, KICK, 62);
        put(&mut p, 0, CH_SNARE, c5, SNARE, 58);
        note(&mut p, 0, CH_WOBBLE, 12, (n(G, 2), W4, 52));
        note(&mut p, 0, CH_SUB, 16, (n(G, 2), SUB, 50));
        for (i, &(pc, oct)) in PADS[0].iter().enumerate() {
            note(&mut p, 0, CH_PAD + i, 32, (n(pc, oct + 1), PAD, 34));
        }
        note(&mut p, 4, CH_SIREN, 10, (n(D, 6), SIREN, 40));
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Undertow".into();
    s.tempo = 140;
    s.speed = 6;
    s.mix_volume = 1.0;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_SNARE, "Snare"),
            (CH_HAT, "Hat"),
            (CH_RIM, "Rim"),
            (CH_WOBBLE, "Wobble"),
            (CH_SUB, "Sub"),
            (CH_PAD, "Pad"),
            (CH_SIREN, "Siren"),
            (CH_CHORD, "Dub Chord"),
            (CH_LASER, "Laser"),
        ],
    );
    s.instruments = vec![
        dubstep::kick(),
        dubstep::snare(),
        dubstep::hat(),
        dubstep::rim(),
        dubstep::wobble_quarter(),
        dubstep::wobble_eighth(),
        dubstep::wobble_triplet(),
        dubstep::sub(),
        dubstep::dark_pad(),
        jungle::siren(),
        factory::dub_chord(),
        classic2::arp_laser_sweep(),
    ];
    for (i, d, r) in [
        (SNARE, 0.15, 0.3),
        (RIM, 0.35, 0.3),
        (HAT, 0.0, 0.1),
        (PAD, 0.1, 0.55),
        (SIREN, 0.5, 0.4),
        (CHORD, 0.6, 0.35),
        (LASER, 0.3, 0.4),
    ] {
        s.instruments[i as usize - 1].delay_send = d;
        s.instruments[i as usize - 1].reverb_send = r;
    }
    // the kick ducks the bass and the pad
    for (i, duck) in [(W4, 0.3), (W8, 0.3), (W8T, 0.3), (SUB, 0.35), (PAD, 0.3)] {
        s.instruments[i as usize - 1].duck = duck;
    }
    // a dotted-eighth dub echo and a dark room
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.55,
        delay_tone: 0.45,
        delay_level: 0.6,
        reverb_size: 0.75,
        reverb_damp: 0.55,
        reverb_level: 0.55,
        duck_source: KICK,
        duck_release: 0.2,
    };
    // only the hats and rims shuffle
    s.swing = 0.57;
    for (ch, cs) in s.channel_settings.iter_mut().enumerate() {
        cs.swing = if ch == CH_HAT || ch == CH_RIM {
            1.0
        } else {
            0.0
        };
    }
    for (ch, pan) in [
        (CH_HAT, 0.2),
        (CH_RIM, -0.25),
        (CH_PAD, -0.4),
        (CH_PAD + 2, 0.4),
        (CH_SIREN, 0.3),
        (CH_CHORD, -0.3),
        (CH_CHORD + 2, 0.3),
        (CH_LASER, -0.15),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let intro = Parts {
        pad: true,
        siren: true,
        ..NONE
    };
    let drop_a = Parts {
        drums: Drums::Full,
        riff: Some(&RIFF_A),
        sub: true,
        ..NONE
    };
    let drop_b = Parts {
        riff: Some(&RIFF_B),
        ..drop_a
    };
    let breakdown = Parts {
        drums: Drums::Half,
        pad: true,
        sub: true,
        siren: true,
        ..NONE
    };
    let build = Parts {
        drums: Drums::Hats,
        pad: true,
        sub: true,
        laser: true,
        ..NONE
    };

    let parts = vec![
        // dark intro
        intro,
        intro,
        Parts {
            drums: Drums::Hats,
            ..intro
        },
        Parts {
            drums: Drums::Hats,
            sub: true,
            ..intro
        },
        Parts {
            drums: Drums::Hats,
            sub: true,
            stabs: true,
            ..intro
        },
        // build
        Parts {
            drums: Drums::Half,
            ..build
        },
        Parts {
            roll: true,
            ..build
        },
        // first drop
        drop_a,
        drop_a,
        Parts {
            stabs: true,
            ..drop_a
        },
        drop_a,
        Parts {
            siren: true,
            ..drop_a
        },
        drop_a,
        Parts {
            stabs: true,
            ..drop_a
        },
        Parts {
            roll: true,
            ..drop_a
        },
        // half-step breakdown
        breakdown,
        Parts {
            stabs: true,
            ..breakdown
        },
        breakdown,
        Parts {
            stabs: true,
            ..breakdown
        },
        // build
        Parts {
            drums: Drums::Half,
            ..build
        },
        Parts {
            roll: true,
            ..build
        },
        // second drop
        drop_b,
        drop_b,
        Parts {
            stabs: true,
            ..drop_b
        },
        drop_b,
        Parts {
            siren: true,
            pad: true,
            ..drop_b
        },
        Parts {
            pad: true,
            ..drop_b
        },
        Parts {
            stabs: true,
            pad: true,
            ..drop_b
        },
        Parts {
            roll: true,
            ..drop_b
        },
        // outro: the riff goes, the beat thins, the pad and siren are left
        Parts {
            riff: None,
            pad: true,
            stabs: true,
            ..drop_a
        },
        Parts {
            drums: Drums::Hats,
            pad: true,
            sub: true,
            siren: true,
            ..NONE
        },
        intro,
        intro,
        Parts { end: true, ..NONE },
    ];
    s.patterns = parts.into_iter().map(pattern).collect();
    s.orders = (0..s.patterns.len() as u16).collect();
    s.orders.push(ORDER_END);
    super::demo::release_idle_channels(&mut s);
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
        let hanging = super::super::demo::notes_left_hanging(&song);
        assert!(hanging.is_empty(), "{hanging:?}");
        let samples = render_song(Arc::new(song), 44100, 6.0, &Progress::default()).unwrap();
        let secs = samples.len() as f32 / 2.0 / 44100.0;
        let peak = samples.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        let rms: Vec<String> = samples
            .chunks(44100 * 2 * 7)
            .map(|c| {
                format!(
                    "{:.3}",
                    (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()
                )
            })
            .collect();
        println!(
            "Undertow: {secs:.1}s peak {peak:.2} rms per 7s: {}",
            rms.join(" ")
        );
        assert!(secs > 220.0 && secs < 270.0, "length {secs}");
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
