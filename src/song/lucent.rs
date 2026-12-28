//! "Lucent": late-90s uplifting trance at 138 BPM, on the Trance presets with the JP-8000
//! Style supersaws. An eight-bar anthem melody over Am – F – C – G, first heard slowly on a
//! piano in the breakdown, then at full speed on the supersaw lead at the drop; the last
//! drop lifts a whole tone to B minor.
//!
//! Arrangement (64-row patterns of four bars): intro (drums build up) · the arp section
//! (offbeat bass, pluck arpeggio, trance gate) · downlifter into the breakdown (strings, the
//! melody at half speed on piano) · snare-roll build with the riser · anthem drop (crash,
//! supersaw lead and pad) · short breakdown · second build · key-change drop · outro.
//!
//! Straight sixteenths, no swing. The kick ducks the bass, pads and strings: the pump.

use super::demo::{n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{classic, classic2, trance};

// instruments (1-based)
const KICK: u8 = 1;
const CLAP: u8 = 2;
const SNARE: u8 = 3;
const HAT: u8 = 4;
const OPEN_HAT: u8 = 5;
const CRASH: u8 = 6;
const BASS: u8 = 7;
const PLUCK: u8 = 8;
const GATE: u8 = 9;
const STRINGS: u8 = 10;
const SAW_PAD: u8 = 11;
const LEAD: u8 = 12;
const PIANO: u8 = 13;
const RISER: u8 = 14;
const DOWN: u8 = 15;

const CH_KICK: usize = 0;
const CH_CLAP: usize = 1;
const CH_SNARE: usize = 2;
const CH_HAT: usize = 3;
const CH_OPEN: usize = 4;
const CH_CRASH: usize = 5;
const CH_BASS: usize = 6;
const CH_PLUCK: usize = 7;
const CH_GATE: usize = 8; // 8..11
const CH_STRINGS: usize = 11; // 11..14
const CH_PAD: usize = 14; // 14..17
const CH_LEAD: usize = 17;
const CH_LEAD2: usize = 18;
const CH_PIANO: usize = 19;
const CH_FX: usize = 20;
const CHANNELS: usize = 21;

const BAR: usize = 16;
const ROWS: usize = 4 * BAR;

const C: u8 = 0;
const D: u8 = 2;
const E: u8 = 4;
const F: u8 = 5;
const G: u8 = 7;
const A: u8 = 9;
const B: u8 = 11;

/// A bar's chord: the bass's root, a three-note voicing for the pads and four notes for the
/// arpeggio.
#[derive(Clone, Copy)]
struct Chord {
    root: u8,
    pad: [(u8, u8); 3],
    arp: [(u8, u8); 4],
}

const AM: Chord = Chord {
    root: A,
    pad: [(A, 4), (C, 5), (E, 5)],
    arp: [(A, 4), (C, 5), (E, 5), (A, 5)],
};
const FM: Chord = Chord {
    root: F,
    pad: [(A, 4), (C, 5), (F, 5)],
    arp: [(F, 4), (A, 4), (C, 5), (F, 5)],
};
const CM: Chord = Chord {
    root: C,
    pad: [(G, 4), (C, 5), (E, 5)],
    arp: [(G, 4), (C, 5), (E, 5), (G, 5)],
};
const GM: Chord = Chord {
    root: G,
    pad: [(G, 4), (B, 4), (D, 5)],
    arp: [(G, 4), (B, 4), (D, 5), (G, 5)],
};

/// Am – F – C – G, twice: one chord a bar under the eight-bar melody.
const PROG: [Chord; 8] = [AM, FM, CM, GM, AM, FM, CM, GM];

/// (row, length in rows, pitch class, octave)
type Bar = &'static [(usize, usize, u8, u8)];

/// The anthem: eight bars, climbing in the first four, answering in the next four.
const MELODY: [Bar; 8] = [
    &[
        (0, 3, A, 5),
        (3, 3, C, 6),
        (6, 2, E, 6),
        (8, 3, D, 6),
        (11, 3, C, 6),
        (14, 2, B, 5),
    ],
    &[(0, 6, C, 6), (6, 2, A, 5), (8, 4, F, 5), (12, 4, A, 5)],
    &[
        (0, 3, G, 5),
        (3, 3, C, 6),
        (6, 2, E, 6),
        (8, 3, G, 6),
        (11, 3, E, 6),
        (14, 2, D, 6),
    ],
    &[(0, 6, D, 6), (6, 2, B, 5), (8, 8, G, 5)],
    &[
        (0, 3, A, 5),
        (3, 3, C, 6),
        (6, 2, E, 6),
        (8, 3, D, 6),
        (11, 3, C, 6),
        (14, 2, B, 5),
    ],
    &[
        (0, 3, C, 6),
        (3, 3, F, 6),
        (6, 2, E, 6),
        (8, 4, C, 6),
        (12, 4, A, 5),
    ],
    &[
        (0, 3, E, 6),
        (3, 3, G, 6),
        (6, 2, E, 6),
        (8, 3, D, 6),
        (11, 3, C, 6),
        (14, 2, D, 6),
    ],
    &[(0, 6, D, 6), (6, 10, B, 5)],
];

/// The arpeggio's order through the chord's four notes, one per sixteenth.
const ARP: [usize; 8] = [0, 1, 2, 1, 3, 1, 2, 1];

#[derive(Clone, Copy)]
struct Parts {
    kick: bool,
    clap: bool,
    hats: bool,
    open_hat: bool,
    bass: bool,
    pluck: bool,
    gate: bool,
    strings: bool,
    /// the supersaw pad
    pad: bool,
    lead: bool,
    /// the lead an octave up as well
    lead2: bool,
    /// the breakdown: the melody at half speed on piano, two bars per chord;
    /// which quarter of the melody this pattern plays (two melody bars)
    slow: Option<usize>,
    /// snare roll: 0 none, 1 quarters then eighths, 2 sixteenths then thirty-seconds
    roll: u8,
    riser: bool,
    downlifter: bool,
    /// a crash on the first beat
    crash: bool,
    /// which half of the eight-bar melody: bars 0–3 or 4–7
    half: usize,
    /// semitones up: 2 for the key-change drop
    shift: u8,
    /// the last pattern: the music stops after two bars, the tonic rings out
    end: bool,
}

const NONE: Parts = Parts {
    kick: false,
    clap: false,
    hats: false,
    open_hat: false,
    bass: false,
    pluck: false,
    gate: false,
    strings: false,
    pad: false,
    lead: false,
    lead2: false,
    slow: None,
    roll: 0,
    riser: false,
    downlifter: false,
    crash: false,
    half: 0,
    shift: 0,
    end: false,
};

/// Lay a melody bar on a channel, `stretch` times as long, with a note-off at each note's end
/// unless another note follows straight on.
fn melody(p: &mut Pattern, at: usize, (ch, inst, vol): (usize, u8, u8), bar: Bar, k: (u8, usize)) {
    let (shift, stretch) = k;
    for &(row, len, pc, oct) in bar {
        let r = at + row * stretch;
        put(p, r, ch, n(pc, oct) + shift, inst, vol);
        let end = r + len * stretch;
        if end < p.rows && p.cell(end, ch).note == NOTE_NONE {
            put(p, end, ch, NOTE_OFF, 0, VOL_NONE);
        }
    }
}

fn chord_tones(
    p: &mut Pattern,
    at: usize,
    ch: usize,
    (chord, shift): (Chord, u8),
    inst: u8,
    vol: u8,
) {
    for (i, (pc, oct)) in chord.pad.iter().enumerate() {
        put(p, at, ch + i, n(*pc, *oct) + shift, inst, vol);
    }
}

fn pattern(x: Parts) -> Pattern {
    let mut p = Pattern::new(ROWS, CHANNELS);
    let c5 = n(C, 5);
    let s = x.shift;
    let bars = if x.end { 2 } else { 4 };
    for bar in 0..bars {
        let at = bar * BAR;
        let chord = match x.slow {
            Some(q) => PROG[2 * q + bar / 2],
            None => PROG[x.half * 4 + bar],
        };
        if x.kick {
            for beat in 0..4 {
                put(&mut p, at + beat * 4, CH_KICK, c5, KICK, 60);
            }
        }
        if x.clap {
            put(&mut p, at + 4, CH_CLAP, c5, CLAP, 46);
            put(&mut p, at + 12, CH_CLAP, c5, CLAP, 46);
        }
        if x.hats {
            for r in 0..BAR {
                if x.open_hat && r % 4 == 2 {
                    continue;
                }
                put(&mut p, at + r, CH_HAT, c5, HAT, [22, 14, 26, 14][r % 4]);
            }
        }
        if x.open_hat {
            for beat in 0..4 {
                put(&mut p, at + beat * 4 + 2, CH_OPEN, c5, OPEN_HAT, 38);
            }
        }
        if x.bass {
            // the rolling offbeat: between the kicks, the last one an octave up
            for beat in 0..4 {
                let oct = if beat == 3 && bar % 2 == 1 { 4 } else { 3 };
                let r = at + beat * 4 + 2;
                put(&mut p, r, CH_BASS, n(chord.root, oct) + s, BASS, 54);
                put(&mut p, r + 2, CH_BASS, NOTE_OFF, 0, VOL_NONE);
            }
        }
        if x.pluck {
            for r in 0..BAR {
                let (pc, oct) = chord.arp[ARP[r % 8]];
                let vol = if r % 4 == 0 { 50 } else { 38 };
                put(&mut p, at + r, CH_PLUCK, n(pc, oct) + s, PLUCK, vol);
            }
        }
        if x.gate {
            chord_tones(&mut p, at, CH_GATE, (chord, s), GATE, 34);
        }
        if x.strings && (x.slow.is_none() || bar % 2 == 0) {
            chord_tones(&mut p, at, CH_STRINGS, (chord, s), STRINGS, 38);
        }
        if x.pad {
            chord_tones(&mut p, at, CH_PAD, (chord, s), SAW_PAD, 36);
        }
        if x.lead {
            let bar_m = MELODY[x.half * 4 + bar];
            melody(&mut p, at, (CH_LEAD, LEAD, 50), bar_m, (s, 1));
            if x.lead2 {
                melody(&mut p, at, (CH_LEAD2, LEAD, 30), bar_m, (s + 12, 1));
            }
        }
        if let Some(q) = x.slow
            && bar % 2 == 0
        {
            melody(
                &mut p,
                at,
                (CH_PIANO, PIANO, 48),
                MELODY[2 * q + bar / 2],
                (s, 2),
            );
        }
        match x.roll {
            1 => {
                let step = if bar < 2 { 4 } else { 2 };
                for r in (0..BAR).step_by(step) {
                    let k = at + r;
                    put(&mut p, k, CH_SNARE, c5, SNARE, 14 + (k * 22 / ROWS) as u8);
                }
            }
            2 => {
                for r in 0..BAR {
                    let k = at + r;
                    put(&mut p, k, CH_SNARE, c5, SNARE, 36 + (k * 26 / ROWS) as u8);
                    if bar == 3 {
                        // thirty-seconds in the last bar
                        put_fx(&mut p, k, CH_SNARE, b'Q', 0x03);
                    }
                }
            }
            _ => {}
        }
    }
    if x.riser {
        put(&mut p, 0, CH_FX, c5, RISER, 50);
        put(&mut p, ROWS - 1, CH_FX, NOTE_OFF, 0, VOL_NONE);
    }
    if x.downlifter {
        put(&mut p, 0, CH_FX, c5, DOWN, 44);
    }
    if x.crash {
        put(&mut p, 0, CH_CRASH, c5, CRASH, 50);
    }
    if x.end {
        // one more kick and crash, the tonic chord left to ring out in the echoes
        let at = 2 * BAR;
        put(&mut p, at, CH_KICK, c5, KICK, 60);
        put(&mut p, at, CH_CRASH, c5, CRASH, 50);
        put(&mut p, at, CH_BASS, n(A, 2) + s, BASS, 54);
        chord_tones(&mut p, at, CH_STRINGS, (AM, s), STRINGS, 44);
        put(&mut p, at, CH_LEAD, n(A, 5) + s, LEAD, 44);
        for ch in [
            CH_CLAP, CH_HAT, CH_OPEN, CH_PLUCK, CH_LEAD2, CH_PIANO, CH_SNARE,
        ] {
            put(&mut p, at, ch, NOTE_OFF, 0, VOL_NONE);
        }
        for ch in (CH_GATE..CH_GATE + 3).chain(CH_PAD..CH_PAD + 3) {
            put(&mut p, at, ch, NOTE_OFF, 0, VOL_NONE);
        }
        put(&mut p, at + 4, CH_BASS, NOTE_OFF, 0, VOL_NONE);
        put(&mut p, at + 8, CH_LEAD, NOTE_OFF, 0, VOL_NONE);
        for ch in CH_STRINGS..CH_STRINGS + 3 {
            put(&mut p, at + 16, ch, NOTE_OFF, 0, VOL_NONE);
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Lucent".into();
    s.tempo = 138;
    s.speed = 6;
    s.mix_volume = 1.0;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_CLAP, "Clap"),
            (CH_SNARE, "Snare"),
            (CH_HAT, "Hat"),
            (CH_OPEN, "Open Hat"),
            (CH_CRASH, "Crash"),
            (CH_BASS, "Bass"),
            (CH_PLUCK, "Arp"),
            (CH_GATE, "Gate"),
            (CH_STRINGS, "Strings"),
            (CH_PAD, "Supersaw"),
            (CH_LEAD, "Lead"),
            (CH_LEAD2, "Lead Hi"),
            (CH_PIANO, "Piano"),
            (CH_FX, "FX"),
        ],
    );
    s.instruments = vec![
        trance::kick(),
        trance::clap(),
        trance::snare(),
        trance::hat(),
        trance::open_hat(),
        trance::crash(),
        trance::bass(),
        crate::instrument::factory::trance_pluck(),
        trance::gate_pad(),
        trance::strings(),
        classic2::jp8_supersaw_pad(),
        classic2::jp8_supersaw_lead(),
        classic::dx_grand(),
        trance::riser(),
        trance::downlifter(),
    ];
    for (i, d, r) in [
        (CLAP, 0.05, 0.2),
        (SNARE, 0.05, 0.25),
        (CRASH, 0.0, 0.2),
        (PLUCK, 0.35, 0.25),
        (GATE, 0.2, 0.3),
        (STRINGS, 0.0, 0.5),
        (SAW_PAD, 0.0, 0.35),
        (LEAD, 0.3, 0.35),
        (PIANO, 0.35, 0.5),
        (RISER, 0.0, 0.4),
        (DOWN, 0.2, 0.5),
    ] {
        s.instruments[i as usize - 1].delay_send = d;
        s.instruments[i as usize - 1].reverb_send = r;
    }
    // the pump: the kick ducks everything that holds
    for (i, duck) in [
        (BASS, 0.6),
        (SAW_PAD, 0.5),
        (GATE, 0.35),
        (STRINGS, 0.35),
        (PLUCK, 0.25),
    ] {
        s.instruments[i as usize - 1].duck = duck;
    }
    // a dotted-eighth echo and a big hall
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.45,
        delay_tone: 0.5,
        delay_level: 0.6,
        reverb_size: 0.85,
        reverb_damp: 0.4,
        reverb_level: 0.65,
        duck_source: KICK,
        duck_release: 0.2,
    };
    for (ch, pan) in [
        (CH_HAT, 0.2),
        (CH_OPEN, -0.15),
        (CH_SNARE, 0.05),
        (CH_PLUCK, -0.2),
        (CH_GATE, -0.35),
        (CH_GATE + 2, 0.35),
        (CH_STRINGS, -0.45),
        (CH_STRINGS + 2, 0.45),
        (CH_PAD, -0.3),
        (CH_PAD + 2, 0.3),
        (CH_LEAD2, 0.15),
        (CH_PIANO, 0.1),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let drums = Parts {
        kick: true,
        clap: true,
        hats: true,
        open_hat: true,
        ..NONE
    };
    let arp = |half| Parts {
        bass: true,
        pluck: true,
        gate: true,
        half,
        ..drums
    };
    let drop = |half, shift| Parts {
        bass: true,
        pluck: true,
        pad: true,
        lead: true,
        half,
        shift,
        ..drums
    };
    let slow = |q| Parts {
        strings: true,
        slow: Some(q),
        ..NONE
    };

    s.patterns = vec![
        // intro: the drums build up
        Parts { kick: true, ..NONE },
        Parts {
            kick: true,
            hats: true,
            ..NONE
        },
        Parts {
            kick: true,
            hats: true,
            open_hat: true,
            ..NONE
        },
        drums,
        Parts {
            bass: true,
            ..drums
        },
        Parts {
            bass: true,
            half: 1,
            ..drums
        },
        // the arp section: pluck and trance gate over the bass
        Parts {
            crash: true,
            ..arp(0)
        },
        arp(1),
        arp(0),
        arp(1),
        Parts {
            strings: true,
            ..arp(0)
        },
        Parts {
            strings: true,
            roll: 1,
            ..arp(1)
        },
        // breakdown: strings and the melody at half speed on piano
        Parts {
            downlifter: true,
            ..slow(0)
        },
        slow(1),
        Parts {
            gate: true,
            ..slow(2)
        },
        Parts {
            gate: true,
            ..slow(3)
        },
        // build: the gate and arp return, the snare rolls, the riser climbs
        Parts {
            gate: true,
            pluck: true,
            strings: true,
            roll: 1,
            ..NONE
        },
        Parts {
            gate: true,
            pluck: true,
            strings: true,
            roll: 2,
            riser: true,
            half: 1,
            ..NONE
        },
        // the anthem drop
        Parts {
            crash: true,
            ..drop(0, 0)
        },
        drop(1, 0),
        Parts {
            lead2: true,
            ..drop(0, 0)
        },
        Parts {
            lead2: true,
            ..drop(1, 0)
        },
        Parts {
            lead2: true,
            gate: true,
            ..drop(0, 0)
        },
        Parts {
            lead2: true,
            gate: true,
            ..drop(1, 0)
        },
        // short breakdown: the lead alone over strings
        Parts {
            downlifter: true,
            strings: true,
            lead: true,
            ..NONE
        },
        Parts {
            strings: true,
            lead: true,
            gate: true,
            half: 1,
            ..NONE
        },
        // second build
        Parts {
            gate: true,
            pluck: true,
            strings: true,
            roll: 1,
            ..NONE
        },
        Parts {
            gate: true,
            pluck: true,
            strings: true,
            roll: 2,
            riser: true,
            half: 1,
            ..NONE
        },
        // the key change: a whole tone up
        Parts {
            crash: true,
            lead2: true,
            ..drop(0, 2)
        },
        Parts {
            lead2: true,
            ..drop(1, 2)
        },
        Parts {
            lead2: true,
            gate: true,
            ..drop(0, 2)
        },
        Parts {
            lead2: true,
            gate: true,
            ..drop(1, 2)
        },
        Parts {
            lead2: true,
            strings: true,
            crash: true,
            ..drop(0, 2)
        },
        Parts {
            lead2: true,
            strings: true,
            ..drop(1, 2)
        },
        // outro: back down to the drums, in B minor
        Parts { shift: 2, ..arp(0) },
        Parts { shift: 2, ..arp(1) },
        drums,
        Parts {
            shift: 2,
            end: true,
            ..drums
        },
    ]
    .into_iter()
    .map(pattern)
    .collect();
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
        let hanging = super::super::demo::notes_left_hanging(&song);
        assert!(hanging.is_empty(), "{hanging:?}");
        let samples = render_song(Arc::new(song), 44100, 6.0, &Progress::default()).unwrap();
        let secs = samples.len() as f32 / 2.0 / 44100.0;
        let peak = samples.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        let rms: Vec<String> = samples
            .chunks(44100 * 2 * 10)
            .map(|c| {
                format!(
                    "{:.3}",
                    (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()
                )
            })
            .collect();
        println!(
            "Lucent: {secs:.1}s peak {peak:.2} rms per 10s: {}",
            rms.join(" ")
        );
        assert!(secs > 250.0 && secs < 290.0, "length {secs}");
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
