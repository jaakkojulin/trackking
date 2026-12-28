//! "Warehouse 303": a 132 BPM acid techno track in A minor, built from the Rhythm Composer,
//! Techno, Rave and TB-303 Style presets. The acid line is played as on a 303: the 303
//! Squelch (the 303 Distorted in the drops) glides into a note that follows straight on, and
//! a note cut a half step early (SC3) restarts the envelope on the next one. Shows off Zxx
//! filter sweeps on the acid line, the delay send on dub chords and bleeps, the kick ducking
//! the chords, stabs, hoover and sub, and a hoover drop.
//!
//! Arrangement (64-row patterns, 4 bars each):
//! intro · build · groove A · breakdown · riser · drop · dub groove · drop · outro

use super::demo::{gate, n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{classic2, factory as fac};

const C: u8 = 0;
const D: u8 = 2;
const E: u8 = 4;
const F: u8 = 5;
const G: u8 = 7;
const A: u8 = 9;
const B: u8 = 11;

// instruments
const KICK: u8 = 1;
const CLAP: u8 = 2;
const CHH: u8 = 3;
const OHH: u8 = 4;
const RIDE: u8 = 5;
const SUB: u8 = 6;
const ACID: u8 = 7;
const CHORD: u8 = 8;
const HOOVER: u8 = 9;
const BLEEP: u8 = 10;
const CRASH: u8 = 11;
const RISER: u8 = 12;
const STAB: u8 = 13;
const RIM: u8 = 14;
const ACID_DIST: u8 = 15;

// channels
const CH_KICK: usize = 0;
const CH_CLAP: usize = 1;
const CH_CHH: usize = 2;
const CH_OHH: usize = 3;
const CH_RIDE: usize = 4;
const CH_SUB: usize = 5;
const CH_ACID: usize = 6;
const CH_CHORD: usize = 7; // 7..=9
const CH_HOOVER: usize = 10;
const CH_BLEEP: usize = 11;
const CH_CRASH: usize = 12;
const CH_FX: usize = 13;
const CH_STAB: usize = 14; // 14..=16
const CH_RIM: usize = 17;
const CHANNELS: usize = 18;

/// Bar roots and three-note chord voicings: Am7 – Am7 – Fmaj7 – G.
const ROOTS: [u8; 4] = [A, A, F, G];
const CHORDS: [[(u8, u8); 3]; 4] = [
    [(C, 4), (E, 4), (G, 4)],
    [(C, 4), (E, 4), (G, 4)],
    [(A, 3), (C, 4), (E, 4)],
    [(B, 3), (D, 4), (G, 4)],
];

/// One 16-step acid bar: (pitch class, octave, accent, slide). `None` is a rest.
type Step = Option<(u8, u8, bool, bool)>;
const RIFF_A: [Step; 16] = [
    Some((A, 2, true, false)),
    Some((A, 2, false, false)),
    Some((A, 3, false, true)),
    None,
    Some((A, 2, false, false)),
    Some((C, 3, false, false)),
    Some((A, 2, true, false)),
    Some((G, 2, false, false)),
    Some((A, 2, false, false)),
    None,
    Some((E, 3, true, true)),
    Some((D, 3, false, false)),
    Some((A, 2, false, false)),
    Some((C, 3, false, false)),
    Some((A, 3, true, false)),
    Some((G, 3, false, true)),
];
const RIFF_B: [Step; 16] = [
    Some((A, 2, true, false)),
    None,
    Some((A, 2, false, false)),
    Some((C, 3, false, true)),
    Some((D, 3, true, false)),
    None,
    Some((A, 2, false, false)),
    Some((A, 3, true, true)),
    Some((G, 3, false, false)),
    Some((E, 3, false, true)),
    Some((A, 2, true, false)),
    None,
    Some((C, 3, false, false)),
    Some((A, 2, false, false)),
    Some((E, 3, true, true)),
    Some((G, 2, false, false)),
];

#[derive(Clone, Copy, Default)]
struct Layers {
    kick: bool,
    clap: bool,
    hats: bool,
    open_hats: bool,
    ride: bool,
    sub: bool,
    /// Acid riff (false = A, true = B) with a cutoff sweep from Zxx to Zxx.
    acid: Option<(bool, u8, u8)>,
    /// the acid line on the 303 Distorted
    acid_dist: bool,
    chords: bool,
    hoover: bool,
    bleeps: bool,
    stabs: bool,
    rim: bool,
    crash: bool,
}

fn pattern(l: Layers) -> Pattern {
    let mut p = Pattern::new(64, CHANNELS);
    for row in 0..64 {
        let bar = row / 16;
        let step = row % 16;
        if l.kick && row % 4 == 0 {
            put(&mut p, row, CH_KICK, n(A, 3), KICK, 64);
        }
        if l.clap && row % 8 == 4 {
            put(&mut p, row, CH_CLAP, n(C, 5), CLAP, 50);
        }
        if l.hats && row % 4 != 2 {
            let v = if row % 2 == 0 { 26 } else { 36 };
            put(&mut p, row, CH_CHH, n(C, 5), CHH, v);
        }
        if l.open_hats && row % 4 == 2 {
            put(&mut p, row, CH_OHH, n(C, 5), OHH, 40);
            put_fx(&mut p, row, CH_OHH, b'S', 0xC4); // choke before the next hat
        }
        if l.ride && row % 4 == 0 {
            put(&mut p, row, CH_RIDE, n(C, 5), RIDE, 26);
        }
        if l.sub && row % 4 == 2 {
            put(&mut p, row, CH_SUB, n(ROOTS[bar], 1), SUB, 60);
            gate(&mut p, row, CH_SUB, 2);
        }
        if l.rim && matches!(step, 3 | 11 | 14) {
            put(
                &mut p,
                row,
                CH_RIM,
                n(C, 5),
                RIM,
                if step == 14 { 30 } else { 40 },
            );
        }
    }
    if let Some((b_riff, z0, z1)) = l.acid {
        let riff = if b_riff { &RIFF_B } else { &RIFF_A };
        let inst = if l.acid_dist { ACID_DIST } else { ACID };
        for row in 0..64 {
            let z = z0 as i32 + (z1 as i32 - z0 as i32) * row as i32 / 63;
            // a note that slides into the next keeps sounding (the preset glides into it);
            // otherwise it is cut a half step early, so the next note starts afresh
            let slides_on = matches!(riff[(row + 1) % 16], Some((_, _, _, true)));
            match riff[row % 16] {
                Some((pc, oct, accent, _)) => {
                    // the riff follows the chord roots in the last bar
                    let shift = if row / 16 == 3 { 10 } else { 0 }; // G under the G chord
                    let note = n(pc, oct) + shift - if shift > 0 { 12 } else { 0 };
                    put(
                        &mut p,
                        row,
                        CH_ACID,
                        note,
                        inst,
                        if accent { 64 } else { 40 },
                    );
                    if slides_on {
                        put_fx(&mut p, row, CH_ACID, b'Z', z as u8);
                    } else {
                        put_fx(&mut p, row, CH_ACID, b'S', 0xC3);
                    }
                }
                None => put_fx(&mut p, row, CH_ACID, b'Z', z as u8),
            }
        }
    }
    if l.chords {
        // dub stabs on the "and" of beat 1 and the last 16th of beat 3; the delay does the rest
        for (bar, chord) in CHORDS.iter().enumerate() {
            for (k, &(pc, oct)) in chord.iter().enumerate() {
                put(&mut p, bar * 16 + 2, CH_CHORD + k, n(pc, oct), CHORD, 40);
                put(&mut p, bar * 16 + 11, CH_CHORD + k, n(pc, oct), CHORD, 30);
            }
        }
    }
    if l.stabs {
        // rave stabs: syncopated minor-chord hits, one voice each
        for (bar, chord) in CHORDS.iter().enumerate() {
            for &row in &[0usize, 3, 6, 10] {
                for (k, &(pc, oct)) in chord.iter().enumerate() {
                    put(
                        &mut p,
                        bar * 16 + row,
                        CH_STAB + k,
                        n(pc, oct + 1),
                        STAB,
                        34,
                    );
                }
            }
        }
    }
    if l.hoover {
        // big hoover notes following the roots, sliding up into each bar
        for bar in 0..4 {
            let row = bar * 16;
            put(&mut p, row, CH_HOOVER, n(ROOTS[bar], 3), HOOVER, 52);
            put(
                &mut p,
                row + 12,
                CH_HOOVER,
                n(ROOTS[(bar + 1) % 4], 3),
                VOL_NONE,
                VOL_NONE,
            );
            // turn the passing note into a slide
            if let Some(c) = p.cell_mut(row + 12, CH_HOOVER) {
                c.instrument = 0;
            }
            put_fx(&mut p, row + 12, CH_HOOVER, b'G', 0x08);
            for r in row + 13..row + 16 {
                put_fx(&mut p, r, CH_HOOVER, b'G', 0x00);
            }
        }
    }
    if l.bleeps {
        let notes = [(A, 5), (E, 6), (C, 6), (G, 5)];
        for (bar, &(pc, oct)) in notes.iter().enumerate() {
            put(&mut p, bar * 16 + 7, CH_BLEEP, n(pc, oct), BLEEP, 36);
        }
    }
    if l.crash {
        put(&mut p, 0, CH_CRASH, n(C, 5), CRASH, 44);
    }
    p
}

/// Clap and snare-roll build over the last two bars, plus a noise riser.
fn build_roll(p: &mut Pattern) {
    for row in 32..64 {
        let every = if row < 48 {
            4
        } else if row < 56 {
            2
        } else {
            1
        };
        if row % every == 0 {
            put(
                p,
                row,
                CH_CLAP,
                n(C, 5),
                CLAP,
                (20 + (row - 32) * 4 / 3).min(64) as u8,
            );
        }
    }
    put(p, 16, CH_FX, n(C, 5), RISER, 56);
    put(p, 63, CH_FX, NOTE_CUT, 0, VOL_NONE);
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Warehouse 303".into();
    s.tempo = 132;
    s.speed = 6;
    s.mix_volume = 0.9;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_CLAP, "Clap"),
            (CH_CHH, "Hat"),
            (CH_OHH, "Open Hat"),
            (CH_RIDE, "Ride"),
            (CH_SUB, "Sub"),
            (CH_ACID, "Acid"),
            (CH_CHORD, "Chord"),
            (CH_HOOVER, "Hoover"),
            (CH_BLEEP, "Bleep"),
            (CH_CRASH, "Crash"),
            (CH_FX, "FX"),
            (CH_STAB, "Stab"),
            (CH_RIM, "Rim"),
        ],
    );
    s.instruments = {
        let mut v = vec![
            fac::punch_kick(),
            fac::clap_909(),
            fac::hat_909_closed(),
            fac::hat_808_open(),
            fac::ride_909(),
            fac::sine_sub(),
            classic2::tb_squelch(),
            fac::dub_chord(),
            fac::hoover(),
            fac::bleep(),
            fac::crash_909(),
            fac::noise_riser(),
            fac::rave_stab(),
            fac::rim_909(),
            classic2::tb_distorted(),
        ];
        let sends: [(u8, f32, f32); 8] = [
            (CLAP, 0.0, 0.2),
            (ACID, 0.22, 0.05),
            (ACID_DIST, 0.22, 0.05),
            (CHORD, 0.6, 0.35),
            (HOOVER, 0.0, 0.25),
            (BLEEP, 0.45, 0.25),
            (STAB, 0.15, 0.2),
            (RISER, 0.0, 0.4),
        ];
        for (i, d, r) in sends {
            v[i as usize - 1].delay_send = d;
            v[i as usize - 1].reverb_send = r;
        }
        v
    };
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.5,
        delay_tone: 0.45,
        delay_level: 0.8,
        reverb_size: 0.6,
        reverb_damp: 0.5,
        reverb_level: 0.7,
        duck_source: KICK,
        duck_release: 0.15,
    };
    // the kick ducks the chords, stabs, hoover and (a little) the sub; the acid cuts through
    for (i, duck) in [(CHORD, 0.3), (STAB, 0.35), (HOOVER, 0.3), (SUB, 0.15)] {
        s.instruments[i as usize - 1].duck = duck;
    }
    let pans = [
        (CH_CHH, 0.25),
        (CH_OHH, -0.2),
        (CH_RIDE, 0.35),
        (CH_CHORD, -0.3),
        (CH_CHORD + 2, 0.3),
        (CH_BLEEP, -0.35),
        (CH_STAB, -0.25),
        (CH_STAB + 2, 0.25),
        (CH_RIM, 0.4),
    ];
    for (ch, pan) in pans {
        s.channel_settings[ch].pan = pan;
    }

    let groove = Layers {
        kick: true,
        clap: true,
        hats: true,
        open_hats: true,
        sub: true,
        rim: true,
        ..Default::default()
    };
    let pats = vec![
        // 0 intro: kick and hats, rim from the second half
        pattern(Layers {
            kick: true,
            hats: true,
            ..Default::default()
        }),
        // 1 intro 2: open hats and dub chords appear
        pattern(Layers {
            kick: true,
            hats: true,
            open_hats: true,
            chords: true,
            rim: true,
            ..Default::default()
        }),
        // 2 build: acid enters closed, filter creeping open
        pattern(Layers {
            acid: Some((false, 0x10, 0x28)),
            chords: true,
            ..groove
        }),
        // 3 build 2
        pattern(Layers {
            acid: Some((false, 0x28, 0x3C)),
            chords: true,
            ..groove
        }),
        // 4 groove A: full beat, ride, bleeps
        pattern(Layers {
            acid: Some((false, 0x3C, 0x50)),
            ride: true,
            bleeps: true,
            crash: true,
            ..groove
        }),
        // 5 groove A, riff B, filter screaming then closing
        pattern(Layers {
            acid: Some((true, 0x58, 0x38)),
            ride: true,
            bleeps: true,
            chords: true,
            ..groove
        }),
        // 6 breakdown: no drums, dub chords and the acid line almost closed
        pattern(Layers {
            acid: Some((true, 0x18, 0x20)),
            chords: true,
            bleeps: true,
            crash: true,
            ..Default::default()
        }),
        // 7 riser: hoover appears, clap roll builds
        {
            let mut p = pattern(Layers {
                hoover: true,
                chords: true,
                acid: Some((false, 0x20, 0x48)),
                ..Default::default()
            });
            build_roll(&mut p);
            p
        },
        // 8 drop: everything, hoover and rave stabs
        pattern(Layers {
            acid: Some((false, 0x50, 0x60)),
            acid_dist: true,
            hoover: true,
            stabs: true,
            ride: true,
            crash: true,
            ..groove
        }),
        // 9 drop 2, riff B
        pattern(Layers {
            acid: Some((true, 0x60, 0x48)),
            acid_dist: true,
            hoover: true,
            stabs: true,
            ride: true,
            ..groove
        }),
        // 10 dub groove: stripped back, chords and bleeps with the acid filtered down
        pattern(Layers {
            acid: Some((true, 0x30, 0x24)),
            chords: true,
            bleeps: true,
            crash: true,
            ..groove
        }),
        // 11 dub groove 2: filter opens again toward the last drop
        {
            let mut p = pattern(Layers {
                acid: Some((false, 0x24, 0x48)),
                chords: true,
                ..groove
            });
            build_roll(&mut p);
            p
        },
        // 12 outro: kick, hats and the last echoes of the acid
        pattern(Layers {
            kick: true,
            hats: true,
            open_hats: true,
            acid: Some((false, 0x40, 0x10)),
            chords: true,
            crash: true,
            ..Default::default()
        }),
        // 13 outro 2: kick alone, final chord rings into the delay
        {
            let mut p = pattern(Layers {
                kick: true,
                ..Default::default()
            });
            for (k, &(pc, oct)) in CHORDS[0].iter().enumerate() {
                put(&mut p, 0, CH_CHORD + k, n(pc, oct), CHORD, 44);
            }
            for row in [48, 52, 56, 60] {
                if let Some(c) = p.cell_mut(row, CH_KICK) {
                    *c = Cell::default();
                }
            }
            p
        },
    ];
    s.patterns = pats;
    s.orders = vec![
        0, 1, 2, 3, 4, 5, 4, 5, 6, 7, 8, 9, 8, 9, 10, 11, 8, 9, 12, 13, ORDER_END,
    ];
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
        // 20 patterns × 64 rows × 6 ticks at 132 BPM ≈ 145 s, plus delay/reverb tail
        assert!(secs > 145.0 && secs < 152.0, "length {secs}");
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
        assert!(peak < 0.98 && peak > 0.3, "peak {peak}");
    }
}
