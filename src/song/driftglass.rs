//! "Driftglass": slow generative ambient at 70 BPM in D Lydian, on the Ambient presets. Short
//! bell and pluck phrases repeat in loops of different lengths (74, 102, 130 and 166 rows), so
//! they meet in ever-new combinations and the melody writes itself. Under them a deep drone on
//! D, wind, and a pad drifting between Dmaj7 and E over D (the Lydian colour); Wavestation
//! Style pads in the middle, D-50 Style bells at the turns, ARP 2600 Style chatter and a soft
//! CR-78 Style pulse in the third section.
//!
//! Four sections of about 75 s (64-row patterns, 13.7 s each): drone · bells over the pad ·
//! a gentle pulse · return to the drone.

use super::demo::{n, put};
use super::*;
use crate::instrument::{ambient, classic2, machines};

// instruments (1-based)
const DRONE: u8 = 1;
const WIND: u8 = 2;
const PAD: u8 = 3;
const VECTOR: u8 = 4;
const BELL: u8 = 5;
const SHIMMER: u8 = 6;
const PLUCK: u8 = 7;
const FANTASIA: u8 = 8;
const CHATTER: u8 = 9;
const KICK: u8 = 10;
const HAT: u8 = 11;
const BONGO: u8 = 12;
const GUIRO: u8 = 13;

const CH_DRONE: usize = 0;
const CH_WIND: usize = 1;
const CH_PAD: usize = 2; // 2..5
const CH_VECTOR: usize = 5; // 5..7
const CH_BELL_A: usize = 7;
const CH_BELL_B: usize = 8;
const CH_SHIMMER: usize = 9;
const CH_PLUCK: usize = 10;
const CH_FANTASIA: usize = 11;
const CH_CHATTER: usize = 12;
const CH_KICK: usize = 13;
const CH_HAT: usize = 14;
const CH_BONGO: usize = 15;
const CH_GUIRO: usize = 16;
const CHANNELS: usize = 17;
/// The drone, wind and pads hold across patterns on purpose.
pub(super) const HELD: &[usize] = &[
    CH_DRONE,
    CH_WIND,
    CH_PAD,
    CH_PAD + 1,
    CH_PAD + 2,
    CH_VECTOR,
    CH_VECTOR + 1,
];

const ROWS: usize = 64;
const PATTERNS: usize = 22;
const BAR: usize = 16;

// section boundaries, in rows from the start
const BELLS: usize = 5 * ROWS;
const PULSE: usize = 11 * ROWS;
const RETURN: usize = 17 * ROWS;
const END: usize = 21 * ROWS;

const C: u8 = 0;
const CS: u8 = 1;
const D: u8 = 2;
const E: u8 = 4;
const FS: u8 = 6;
const GS: u8 = 8;
const A: u8 = 9;
const B: u8 = 11;

/// A loop: a phrase of (offset, pitch class, octave, volume) repeating every `period` rows
/// from `start` until `end`, fading in over its first pass and out over its last.
struct Loop {
    ch: usize,
    inst: u8,
    period: usize,
    start: usize,
    end: usize,
    phrase: &'static [(usize, u8, u8, u8)],
    /// note length in rows for sustaining sounds (0: let it ring)
    hold: usize,
}

const LOOPS: [Loop; 5] = [
    Loop {
        ch: CH_BELL_A,
        inst: BELL,
        period: 74,
        start: 3 * ROWS,
        end: RETURN + 2 * ROWS,
        phrase: &[(0, A, 5, 40), (6, GS, 5, 32), (14, E, 5, 30)],
        hold: 0,
    },
    Loop {
        ch: CH_BELL_B,
        inst: BELL,
        period: 102,
        start: BELLS,
        end: END,
        phrase: &[(0, CS, 6, 46), (10, B, 5, 38)],
        hold: 0,
    },
    Loop {
        ch: CH_SHIMMER,
        inst: SHIMMER,
        period: 166,
        start: BELLS + 80,
        end: RETURN + 3 * ROWS,
        phrase: &[(0, B, 5, 30), (64, FS, 5, 26)],
        hold: 44,
    },
    Loop {
        ch: CH_PLUCK,
        inst: PLUCK,
        period: 130,
        start: BELLS + 3 * ROWS,
        end: RETURN + ROWS,
        phrase: &[
            (0, D, 5, 48),
            (4, FS, 5, 40),
            (8, A, 5, 42),
            (20, GS, 5, 38),
        ],
        hold: 0,
    },
    Loop {
        ch: CH_CHATTER,
        inst: CHATTER,
        period: 90,
        start: PULSE + ROWS,
        end: RETURN,
        phrase: &[(0, D, 5, 18)],
        hold: 24,
    },
];

/// 0..1: rising over `fade` rows after `start`, falling over `fade` rows before `end`.
fn level(t: usize, start: usize, end: usize, fade: usize) -> f32 {
    let up = (t.saturating_sub(start)) as f32 / fade as f32;
    let down = (end.saturating_sub(t)) as f32 / fade as f32;
    up.min(down).clamp(0.0, 1.0)
}

/// Writes on the song's timeline, across the patterns.
struct Timeline(Vec<Pattern>);

impl Timeline {
    fn put(&mut self, t: usize, ch: usize, note: u8, inst: u8, vol: u8) {
        if let Some(p) = self.0.get_mut(t / ROWS) {
            put(p, t % ROWS, ch, note, inst, vol);
        }
    }
    fn free(&self, t: usize, ch: usize) -> bool {
        self.0
            .get(t / ROWS)
            .is_some_and(|p| p.cell(t % ROWS, ch).note == NOTE_NONE)
    }
    fn off(&mut self, t: usize, ch: usize) {
        if self.free(t, ch) {
            self.put(t, ch, NOTE_OFF, 0, VOL_NONE);
        }
    }
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Driftglass".into();
    s.tempo = 70;
    s.speed = 6;
    s.mix_volume = 1.0;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_DRONE, "Drone"),
            (CH_WIND, "Wind"),
            (CH_PAD, "Pad"),
            (CH_VECTOR, "Vector"),
            (CH_BELL_A, "Bell A"),
            (CH_BELL_B, "Bell B"),
            (CH_SHIMMER, "Shimmer"),
            (CH_PLUCK, "Pluck"),
            (CH_FANTASIA, "Fantasia"),
            (CH_CHATTER, "Chatter"),
            (CH_KICK, "Kick"),
            (CH_HAT, "Hat"),
            (CH_BONGO, "Bongo"),
            (CH_GUIRO, "Guiro"),
        ],
    );
    s.instruments = vec![
        ambient::deep_drone(),
        ambient::wind(),
        ambient::drift_pad(),
        classic2::ws_vector_pad(),
        ambient::tape_bell(),
        ambient::glass_shimmer(),
        ambient::felt_pluck(),
        classic2::d50_fantasia(),
        classic2::arp_chatter(),
        machines::cr_kick(),
        machines::cr_hat(),
        machines::cr_bongo(),
        machines::cr_guiro(),
    ];
    for (i, d, r) in [
        (DRONE, 0.0, 0.3),
        (WIND, 0.0, 0.5),
        (PAD, 0.1, 0.6),
        (VECTOR, 0.1, 0.6),
        (BELL, 0.45, 0.65),
        (SHIMMER, 0.2, 0.7),
        (PLUCK, 0.45, 0.55),
        (FANTASIA, 0.35, 0.7),
        (CHATTER, 0.4, 0.5),
        (KICK, 0.0, 0.2),
        (HAT, 0.2, 0.3),
        (BONGO, 0.35, 0.4),
        (GUIRO, 0.2, 0.4),
    ] {
        s.instruments[i as usize - 1].delay_send = d;
        s.instruments[i as usize - 1].reverb_send = r;
    }
    // a slow dotted-quarter echo and a very large, soft hall
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 6.0,
        delay_feedback: 0.55,
        delay_tone: 0.45,
        delay_level: 0.6,
        reverb_size: 0.95,
        reverb_damp: 0.5,
        reverb_level: 0.8,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_WIND, -0.3),
        (CH_PAD, -0.4),
        (CH_PAD + 2, 0.4),
        (CH_VECTOR, -0.2),
        (CH_VECTOR + 1, 0.2),
        (CH_BELL_A, -0.45),
        (CH_BELL_B, 0.45),
        (CH_SHIMMER, 0.15),
        (CH_PLUCK, -0.2),
        (CH_FANTASIA, 0.25),
        (CH_CHATTER, 0.35),
        (CH_HAT, 0.25),
        (CH_BONGO, -0.3),
        (CH_GUIRO, 0.3),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let mut tl = Timeline(
        (0..PATTERNS)
            .map(|_| Pattern::new(ROWS, CHANNELS))
            .collect(),
    );

    // the floor: the drone all through, the wind leaving for the pulse and returning
    tl.put(0, CH_DRONE, n(D, 2), DRONE, 20);
    tl.off(END + 32, CH_DRONE);
    tl.put(0, CH_WIND, n(C, 5), WIND, 34);
    tl.off(PULSE, CH_WIND);
    tl.put(RETURN, CH_WIND, n(C, 5), WIND, 34);
    tl.off(END, CH_WIND);

    // the pad drifting between Dmaj7 and E over D, every six bars
    let chords: [[(u8, u8); 3]; 2] = [[(FS, 4), (A, 4), (CS, 5)], [(E, 4), (GS, 4), (B, 4)]];
    let lows: [[(u8, u8); 2]; 2] = [[(D, 3), (A, 3)], [(E, 3), (B, 3)]];
    let mut t = ROWS;
    let mut k = 0;
    while t < END {
        let vol = (34.0 * level(t, ROWS, END, 2 * ROWS).max(0.6)) as u8;
        for (i, &(pc, oct)) in chords[k % 2].iter().enumerate() {
            tl.put(t, CH_PAD + i, n(pc, oct), PAD, vol);
        }
        if (BELLS..RETURN + ROWS).contains(&t) {
            for (i, &(pc, oct)) in lows[k % 2].iter().enumerate() {
                tl.put(t, CH_VECTOR + i, n(pc, oct), VECTOR, 22);
            }
        }
        t += 6 * BAR;
        k += 1;
    }
    for ch in CH_PAD..CH_PAD + 3 {
        tl.off(END, ch);
    }
    for ch in CH_VECTOR..CH_VECTOR + 2 {
        tl.off(RETURN + ROWS + 32, ch);
    }

    // the loops, each on its own cycle
    for lp in &LOOPS {
        let mut base = lp.start;
        while base < lp.end {
            for &(off, pc, oct, vol) in lp.phrase {
                let t = base + off;
                if t >= lp.end {
                    break;
                }
                let g = level(t, lp.start, lp.end, lp.period);
                let v = (vol as f32 * (0.35 + 0.65 * g)) as u8;
                tl.put(t, lp.ch, n(pc, oct), lp.inst, v);
                if lp.hold > 0 {
                    tl.off(t + lp.hold, lp.ch);
                }
            }
            base += lp.period;
        }
    }

    // D-50 bells marking the turns
    for (t, pc, oct) in [(BELLS, D, 5), (PULSE, A, 4), (RETURN, FS, 5), (END, D, 5)] {
        tl.put(t, CH_FANTASIA, n(pc, oct), FANTASIA, 36);
        tl.off(t + 40, CH_FANTASIA);
    }

    // the pulse: a soft rhythm box fading in and out again
    let (from, to) = (PULSE, RETURN + ROWS);
    for t in (from..to).step_by(2) {
        let g = level(t, from, to, 2 * ROWS);
        if g <= 0.0 {
            continue;
        }
        let v = |x: f32| (x * g).max(4.0) as u8;
        let r = t % BAR;
        let bar = (t - from) / BAR;
        if r == 0 || r == 10 {
            tl.put(t, CH_KICK, n(C, 5), KICK, v(40.0));
        }
        tl.put(
            t,
            CH_HAT,
            n(C, 5),
            HAT,
            v(if r % 4 == 2 { 34.0 } else { 22.0 }),
        );
        if r == 6 || (r == 14 && bar % 2 == 1) {
            let pitch = if r == 6 { n(A, 4) } else { n(D, 5) };
            tl.put(t, CH_BONGO, pitch, BONGO, v(28.0));
        }
        if r == 12 && bar % 4 == 3 {
            tl.put(t, CH_GUIRO, n(C, 5), GUIRO, v(24.0));
        }
    }

    s.patterns = tl.0;
    s.orders = (0..PATTERNS as u16).collect();
    s.orders.push(ORDER_END);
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
        let hanging = super::super::demo::notes_left_hanging_except(&song, HELD);
        assert!(hanging.is_empty(), "{hanging:?}");
        let samples = render_song(Arc::new(song), 44100, 10.0, &Progress::default()).unwrap();
        let secs = samples.len() as f32 / 2.0 / 44100.0;
        let peak = samples.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        let rms: Vec<String> = samples
            .chunks(44100 * 2 * 14)
            .map(|c| {
                format!(
                    "{:.3}",
                    (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()
                )
            })
            .collect();
        println!(
            "Driftglass: {secs:.1}s peak {peak:.2} rms per 14s: {}",
            rms.join(" ")
        );
        assert!(secs > 280.0 && secs < 340.0, "length {secs}");
        assert!(peak > 0.15 && peak <= 1.0, "peak {peak}");
    }
}
