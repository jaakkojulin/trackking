//! "Funkstille" (radio silence): a slow piece in the manner of 1960s East German radio-play
//! and studio electronics, for the Subharchord presets. An undertone drone hangs under
//! everything; a station's interval signal keeps calling into the dark; bells built from the
//! undertone series answer it; the formant choir enters with chords, then a heartbeat bass and
//! a mixture lead carry the theme. A sweep falls at each turn of the form.
//!
//! Arrangement (64-row patterns, 4 bars each, 72 BPM, D minor):
//! drone and signal · bells · choir · choir and bells · theme · theme' · breakdown on E flat ·
//! theme with all · ending, the signal slowing

use super::demo::{n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::classic;

const C: u8 = 0;
const CS: u8 = 1;
const D: u8 = 2;
const EB: u8 = 3;
const E: u8 = 4;
const F: u8 = 5;
const G: u8 = 7;
const A: u8 = 9;
const BB: u8 = 10;

// instruments (1-based)
const DRONE: u8 = 1;
const SIGNAL: u8 = 2;
const BELL: u8 = 3;
const CHOIR: u8 = 4;
const LEAD: u8 = 5;
const BASS: u8 = 6;
const SWEEP: u8 = 7;

const CH_DRONE: usize = 0;
const CH_SIGNAL: usize = 1;
const CH_BELL: usize = 2;
const CH_CHOIR: usize = 3; // 3..=4
const CH_LEAD: usize = 5;
const CH_BASS: usize = 6;
const CH_SWEEP: usize = 7;
const CHANNELS: usize = 8;

type N = (u8, u8);
/// (row, note, glide into it)
type Line = &'static [(usize, N, bool)];

/// The interval signal: a short call, then the last note held.
const SIGNAL_CALL: Line = &[
    (0, (A, 5), false),
    (2, (D, 6), false),
    (4, (E, 6), false),
    (6, (C, 6), false),
    (8, (A, 5), false),
    (12, (D, 6), false),
];

const BELLS_A: Line = &[
    (0, (A, 5), false),
    (8, (F, 5), false),
    (16, (E, 5), false),
    (28, (D, 5), false),
    (32, (C, 6), false),
    (40, (A, 5), false),
    (48, (G, 5), false),
    (56, (E, 5), false),
];

const BELLS_B: Line = &[
    (0, (F, 5), false),
    (8, (G, 5), false),
    (16, (A, 5), false),
    (24, (C, 6), false),
    (32, (D, 6), false),
    (44, (C, 6), false),
    (48, (A, 5), false),
    (60, (E, 5), false),
];

/// The theme, over Dm – Bb – Gm – A.
const THEME: Line = &[
    (0, (A, 5), false),
    (6, (G, 5), false),
    (8, (F, 5), false),
    (12, (E, 5), false),
    (14, (F, 5), false),
    (16, (D, 5), false),
    (24, (F, 5), false),
    (26, (G, 5), false),
    (28, (A, 5), false),
    (32, (BB, 5), false),
    (40, (A, 5), false),
    (42, (G, 5), false),
    (44, (D, 5), false),
    (48, (E, 5), false),
    (56, (CS, 5), false),
    (60, (E, 5), false),
];

/// The theme, its last bar climbing to a held C#6 and sliding up to D.
const THEME_2: Line = &[
    (0, (A, 5), false),
    (6, (G, 5), false),
    (8, (F, 5), false),
    (12, (E, 5), false),
    (14, (F, 5), false),
    (16, (D, 5), false),
    (24, (F, 5), false),
    (26, (G, 5), false),
    (28, (A, 5), false),
    (32, (BB, 5), false),
    (40, (A, 5), false),
    (42, (G, 5), false),
    (44, (D, 5), false),
    (48, (E, 5), false),
    (52, (A, 5), false),
    (56, (CS, 6), false),
    (62, (D, 6), true),
];

/// A bar: the choir's two notes and the bass root.
#[derive(Clone, Copy)]
struct Bar {
    choir: [N; 2],
    root: N,
}

const DM: Bar = Bar {
    choir: [(D, 5), (A, 5)],
    root: (D, 3),
};
const BBMAJ: Bar = Bar {
    choir: [(D, 5), (F, 5)],
    root: (BB, 2),
};
const GM: Bar = Bar {
    choir: [(D, 5), (G, 5)],
    root: (G, 2),
};
const AMAJ: Bar = Bar {
    choir: [(CS, 5), (E, 5)],
    root: (A, 2),
};
const EBMAJ: Bar = Bar {
    choir: [(EB, 5), (G, 5)],
    root: (EB, 3),
};

const OPENING: [Bar; 4] = [DM, DM, BBMAJ, AMAJ];
const THEME_BARS: [Bar; 4] = [DM, BBMAJ, GM, AMAJ];
const BREAK_BARS: [Bar; 4] = [EBMAJ, EBMAJ, DM, AMAJ];

#[derive(Clone, Copy)]
enum Drone {
    /// strike a new drone note at row 0
    Strike(N),
    /// keep the drone from the pattern before sounding
    Hold(N),
}

#[derive(Clone, Copy, Default)]
struct Parts {
    drone: Option<Drone>,
    /// rows the interval signal calls at
    signal: &'static [usize],
    bells: Option<Line>,
    choir: bool,
    bass: bool,
    lead: Option<Line>,
    sweep: bool,
}

/// A line, with slow vibrato written onto the long notes.
fn put_line(p: &mut Pattern, ch: usize, inst: u8, line: &[(usize, N, bool)], vol: u8, at: usize) {
    for (i, &(row, (pc, oct), glide)) in line.iter().enumerate() {
        let row = row + at;
        if row >= p.rows {
            break;
        }
        let note = n(pc, oct);
        if glide {
            put(p, row, ch, note, 0, VOL_NONE);
            put_fx(p, row, ch, b'G', 0x10);
        } else {
            put(p, row, ch, note, inst, vol);
        }
        let next = line.get(i + 1).map_or(p.rows, |l| (l.0 + at).min(p.rows));
        if inst == LEAD && next - row >= 6 {
            for r in row + 3..next {
                put_fx(p, r, ch, b'H', 0x42);
            }
        }
    }
}

fn pattern(bars: &[Bar; 4], l: Parts) -> Pattern {
    let mut p = Pattern::new(64, CHANNELS);
    match l.drone {
        Some(Drone::Strike((pc, oct))) => put(&mut p, 0, CH_DRONE, n(pc, oct), DRONE, 44),
        // the same note under a portamento: it keeps sounding, not struck again
        Some(Drone::Hold((pc, oct))) => {
            put(&mut p, 0, CH_DRONE, n(pc, oct), 0, VOL_NONE);
            put_fx(&mut p, 0, CH_DRONE, b'G', 0x10);
        }
        None => {}
    }
    for &at in l.signal {
        put_line(&mut p, CH_SIGNAL, SIGNAL, SIGNAL_CALL, 40, at);
    }
    if let Some(line) = l.bells {
        put_line(&mut p, CH_BELL, BELL, line, 38, 0);
    }
    if let Some(line) = l.lead {
        put_line(&mut p, CH_LEAD, LEAD, line, 46, 0);
    }
    if l.sweep {
        put(&mut p, 0, CH_SWEEP, n(D, 4), SWEEP, 40);
        put(&mut p, 40, CH_SWEEP, NOTE_OFF, 0, VOL_NONE);
    }
    for (b, bar) in bars.iter().enumerate() {
        let r0 = b * 16;
        if l.choir {
            for (k, &(pc, oct)) in bar.choir.iter().enumerate() {
                put(&mut p, r0, CH_CHOIR + k, n(pc, oct), CHOIR, 34);
            }
        }
        if l.bass {
            // a heartbeat: lub-dub, twice a bar
            let (pc, oct) = bar.root;
            for (s, vol) in [(0, 48), (2, 36), (8, 44), (10, 34)] {
                put(&mut p, r0 + s, CH_BASS, n(pc, oct), BASS, vol);
            }
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Funkstille".into();
    s.tempo = 72;
    s.speed = 6;
    s.mix_volume = 1.2;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_DRONE, "Drone"),
            (CH_SIGNAL, "Signal"),
            (CH_BELL, "Bell"),
            (CH_CHOIR, "Choir"),
            (CH_LEAD, "Lead"),
            (CH_BASS, "Bass"),
            (CH_SWEEP, "Sweep"),
        ],
    );
    s.instruments = vec![
        classic::sh_drone(),
        classic::sh_signal(),
        classic::sh_space_bell(),
        classic::sh_choir(),
        classic::sh_mixture(),
        classic::sh_bass(),
        classic::sh_sweep(),
    ];
    // a radio studio's echo and plate
    for (i, d, r) in [
        (DRONE, 0.0, 0.4),
        (SIGNAL, 0.5, 0.45),
        (BELL, 0.3, 0.5),
        (CHOIR, 0.1, 0.5),
        (LEAD, 0.25, 0.4),
        (BASS, 0.0, 0.15),
        (SWEEP, 0.35, 0.5),
    ] {
        s.instruments[i as usize - 1].delay_send = d;
        s.instruments[i as usize - 1].reverb_send = r;
    }
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.45,
        delay_tone: 0.4,
        delay_level: 0.6,
        reverb_size: 0.85,
        reverb_damp: 0.5,
        reverb_level: 0.8,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_SIGNAL, 0.35),
        (CH_BELL, -0.35),
        (CH_CHOIR, -0.4),
        (CH_CHOIR + 1, 0.4),
        (CH_SWEEP, -0.2),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let d = Some(Drone::Strike((D, 4)));
    let hold = Some(Drone::Hold((D, 4)));
    s.patterns = vec![
        // 0 the drone fades in under a falling sweep; the signal calls
        pattern(
            &OPENING,
            Parts {
                drone: d,
                signal: &[32],
                sweep: true,
                ..Default::default()
            },
        ),
        // 1 bells answer
        pattern(
            &OPENING,
            Parts {
                drone: hold,
                signal: &[0, 40],
                bells: Some(BELLS_A),
                ..Default::default()
            },
        ),
        // 2, 3 the choir
        pattern(
            &OPENING,
            Parts {
                drone: hold,
                choir: true,
                signal: &[48],
                ..Default::default()
            },
        ),
        pattern(
            &OPENING,
            Parts {
                drone: hold,
                choir: true,
                bells: Some(BELLS_B),
                ..Default::default()
            },
        ),
        // 4, 5 the theme over the heartbeat
        pattern(
            &THEME_BARS,
            Parts {
                drone: d,
                choir: true,
                bass: true,
                lead: Some(THEME),
                sweep: true,
                ..Default::default()
            },
        ),
        pattern(
            &THEME_BARS,
            Parts {
                choir: true,
                bass: true,
                drone: hold,
                lead: Some(THEME_2),
                bells: Some(BELLS_A),
                ..Default::default()
            },
        ),
        // 6 breakdown: the drone slips to E flat, the signal calls again and again
        pattern(
            &BREAK_BARS,
            Parts {
                drone: Some(Drone::Strike((EB, 4))),
                signal: &[0, 16, 32],
                choir: true,
                sweep: true,
                ..Default::default()
            },
        ),
        // 7 everything: the theme back over D
        pattern(
            &THEME_BARS,
            Parts {
                drone: d,
                choir: true,
                bass: true,
                lead: Some(THEME_2),
                bells: Some(BELLS_B),
                ..Default::default()
            },
        ),
        // 8 ending: the signal slows to half speed and the drone dies away
        {
            let mut p = Pattern::new(32, CHANNELS);
            put_fx(&mut p, 0, CH_SWEEP, b'A', 12);
            put(&mut p, 0, CH_DRONE, n(D, 4), DRONE, 40);
            put(&mut p, 0, CH_BELL, n(D, 5), BELL, 42);
            put_line(&mut p, CH_SIGNAL, SIGNAL, SIGNAL_CALL, 36, 4);
            for ch in [CH_DRONE, CH_CHOIR, CH_CHOIR + 1, CH_LEAD] {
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
        let samples = render_song(Arc::new(song), 44100, 8.0, &Progress::default()).unwrap();
        let secs = samples.len() as f32 / 2.0 / 44100.0;
        // 8 patterns of 64 rows at 72 BPM (4.8 rows a second), 32 rows at half speed, the tail
        let expect = 8.0 * 64.0 / 4.8 + 32.0 / 2.4;
        assert!(secs > expect && secs < expect + 10.0, "length {secs}");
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
            "Funkstille: {secs:.1}s peak {peak:.2} rms per 8s: {}",
            rms.join(" ")
        );
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
