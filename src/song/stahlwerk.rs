//! "Stahlwerk": late-80s EBM at 122 BPM, on the EBM & Industrial presets: a stomping kick, a
//! crushed snare and hats, anvils and machine clank, the MS-20 Style sequencer bass playing a
//! sixteenth-note riff that leans on the Phrygian F (opened with Zxx sweeps), steel stabs
//! moving E – F – E – G over the E pedal, a barked formant voice (Zxx picks each vowel), the
//! MS-20 scream lead, a drone and the hiss of the machine hall.
//!
//! Arrangement (64-row patterns of four bars, about 7.9 s each, E Phrygian):
//! machine hall · the bass riff opening up · the groove · voice · stabs · voice break · full
//! body · scream lead · hard stop · finale · run-down.

use super::demo::{n, put, put_fx};
use super::*;
use crate::instrument::{classic2, ebm};

// instruments (1-based)
const KICK: u8 = 1;
const SNARE: u8 = 2;
const HAT: u8 = 3;
const ANVIL: u8 = 4;
const BURST: u8 = 5;
const BASS: u8 = 6;
const STAB: u8 = 7;
const VOICE: u8 = 8;
const LEAD: u8 = 9;
const DRONE: u8 = 10;
const HISS: u8 = 11;
const METAL: u8 = 12;

const CH_KICK: usize = 0;
const CH_SNARE: usize = 1;
const CH_HAT: usize = 2;
const CH_METAL: usize = 3;
const CH_ANVIL: usize = 4;
const CH_BURST: usize = 5;
const CH_BASS: usize = 6;
const CH_STAB: usize = 7; // 7..10
const CH_VOICE: usize = 10;
const CH_LEAD: usize = 11;
const CH_DRONE: usize = 12;
const CH_HISS: usize = 13;
const CHANNELS: usize = 14;
/// The drone and the hiss hold across patterns on purpose.
pub(super) const HELD: &[usize] = &[CH_DRONE, CH_HISS];

const BAR: usize = 16;
const ROWS: usize = 4 * BAR;

const C: u8 = 0;
const D: u8 = 2;
const E: u8 = 4;
const F: u8 = 5;
const G: u8 = 7;
const A: u8 = 9;
const B: u8 = 11;

/// The bass riff, two bars of sixteenths: (pitch class, octave), every step played.
const RIFF: [[(u8, u8); 16]; 2] = [
    [
        (E, 2),
        (E, 2),
        (E, 3),
        (E, 2),
        (F, 2),
        (E, 2),
        (E, 2),
        (E, 3),
        (E, 2),
        (E, 2),
        (E, 3),
        (E, 2),
        (G, 2),
        (F, 2),
        (E, 2),
        (E, 3),
    ],
    [
        (E, 2),
        (E, 2),
        (E, 3),
        (E, 2),
        (F, 2),
        (E, 2),
        (E, 2),
        (E, 3),
        (F, 2),
        (F, 2),
        (F, 3),
        (F, 2),
        (G, 2),
        (G, 2),
        (F, 2),
        (D, 2),
    ],
];

/// The stab chords, one a bar over the E pedal: i – ♭II – i – ♭III.
const STABS: [[(u8, u8); 3]; 4] = [
    [(E, 4), (G, 4), (B, 4)],
    [(F, 4), (A, 4), (C, 5)],
    [(E, 4), (G, 4), (B, 4)],
    [(G, 4), (B, 4), (D, 5)],
];

/// Vowels for the voice, as Zxx values (the formant filter moves one vowel per octave).
const AH: u8 = 0x40;
const EH: u8 = 0x50;
const EE: u8 = 0x60;
const OH: u8 = 0x70;
const OO: u8 = 0x80;

/// A shout: (bar, row, vowel, pitch class, length in rows).
type Shout = (usize, usize, u8, u8, usize);

/// The chant over the groove.
const CHANT: &[Shout] = &[
    (0, 0, AH, E, 3),
    (0, 6, OH, E, 2),
    (1, 0, AH, E, 3),
    (1, 6, OO, E, 2),
    (2, 0, EH, E, 2),
    (2, 4, EE, F, 2),
    (2, 8, AH, E, 4),
    (3, 8, OH, F, 6),
];

/// Calls into the empty hall of the break, left to the echo.
const CALLS: &[Shout] = &[
    (0, 0, AH, E, 6),
    (1, 8, OH, F, 6),
    (2, 0, AH, E, 6),
    (3, 4, EH, E, 2),
    (3, 8, OO, E, 8),
];

/// The scream lead, eight bars: (bar, row, length, pitch class, octave).
const LEAD_LINE: &[(usize, usize, usize, u8, u8)] = &[
    (0, 0, 8, E, 5),
    (0, 8, 4, F, 5),
    (0, 12, 4, E, 5),
    (1, 0, 6, D, 5),
    (1, 6, 2, C, 5),
    (1, 8, 8, B, 4),
    (2, 0, 4, E, 5),
    (2, 4, 4, G, 5),
    (2, 8, 8, F, 5),
    (3, 0, 14, E, 5),
    (4, 0, 8, B, 5),
    (4, 8, 4, A, 5),
    (4, 12, 4, G, 5),
    (5, 0, 12, F, 5),
    (5, 12, 4, G, 5),
    (6, 0, 4, E, 5),
    (6, 4, 4, F, 5),
    (6, 8, 4, G, 5),
    (6, 12, 4, A, 5),
    (7, 0, 8, B, 5),
    (7, 8, 6, F, 5),
];

#[derive(Clone, Copy)]
struct Parts {
    kick: bool,
    /// snare and offbeat hats
    beat: bool,
    /// sixteenth hats as well
    hats16: bool,
    /// machine clank on the off-sixteenths
    metal: bool,
    /// anvil strikes at the ends of bars 2 and 4
    anvil: bool,
    bass: bool,
    /// a Zxx sweep on the bass through the pattern: (from, to)
    bass_z: Option<(u8, u8)>,
    stabs: bool,
    chant: bool,
    calls: bool,
    lead: bool,
    /// which half of the lead line
    half: usize,
    /// the drone and the hiss hold across patterns: started or released where they change
    drone: bool,
    hiss: bool,
    /// a noise burst on the downbeat
    burst: bool,
    /// everything stops dead at this row, a noise burst marking the cut
    stop: Option<usize>,
    /// only the first bar is played (the last pattern)
    end: bool,
}

const NONE: Parts = Parts {
    kick: false,
    beat: false,
    hats16: false,
    metal: false,
    anvil: false,
    bass: false,
    bass_z: None,
    stabs: false,
    chant: false,
    calls: false,
    lead: false,
    half: 0,
    drone: false,
    hiss: false,
    burst: false,
    stop: None,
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

fn shouts(p: &mut Pattern, lines: &[Shout]) {
    for &(bar, row, vowel, pc, len) in lines {
        let r = bar * BAR + row;
        note(p, r, CH_VOICE, len, (n(pc, 3), VOICE, 56));
        put_fx(p, r, CH_VOICE, b'Z', vowel);
    }
}

fn pattern(x: Parts) -> Pattern {
    let mut p = Pattern::new(ROWS, CHANNELS);
    let c5 = n(C, 5);
    let bars = if x.end { 1 } else { 4 };
    for bar in 0..bars {
        let at = bar * BAR;
        if x.kick {
            for r in [0, 4, 8, 12] {
                put(&mut p, at + r, CH_KICK, c5, KICK, 62);
            }
        }
        if x.beat {
            for r in [4, 12] {
                put(&mut p, at + r, CH_SNARE, c5, SNARE, 56);
            }
            for r in 0..BAR {
                if r % 4 == 2 {
                    put(&mut p, at + r, CH_HAT, c5, HAT, 40);
                } else if x.hats16 {
                    put(&mut p, at + r, CH_HAT, c5, HAT, 22);
                }
            }
        }
        if x.metal {
            for r in [3, 11] {
                put(&mut p, at + r, CH_METAL, n(E, 5), METAL, 30);
            }
            if bar % 2 == 1 {
                put(&mut p, at + 15, CH_METAL, n(F, 5), METAL, 24);
            }
        }
        if x.anvil && bar % 2 == 1 {
            put(&mut p, at + 14, CH_ANVIL, n(E, 5), ANVIL, 44);
        }
        if x.bass {
            for (step, &(pc, oct)) in RIFF[bar % 2].iter().enumerate() {
                let vol = match (step % 4, oct) {
                    (0, _) => 56,
                    (_, 3) => 40,
                    _ => 46,
                };
                put(&mut p, at + step, CH_BASS, n(pc, oct), BASS, vol);
            }
        }
        if x.stabs {
            for (i, &(pc, oct)) in STABS[bar].iter().enumerate() {
                for r in [2, 6, 10] {
                    let vol = if r == 2 { 44 } else { 36 };
                    note(&mut p, at + r, CH_STAB + i, 2, (n(pc, oct), STAB, vol));
                }
            }
        }
    }
    if x.chant {
        shouts(&mut p, CHANT);
    }
    if x.calls {
        shouts(&mut p, CALLS);
    }
    if x.lead {
        for &(bar, row, len, pc, oct) in LEAD_LINE {
            if bar / 4 == x.half {
                let r = (bar % 4) * BAR + row;
                note(&mut p, r, CH_LEAD, len, (n(pc, oct), LEAD, 50));
            }
        }
    }
    if let Some((from, to)) = x.bass_z {
        for r in 0..ROWS {
            let z = from as f32 + (to as f32 - from as f32) * r as f32 / (ROWS - 1) as f32;
            put_fx(&mut p, r, CH_BASS, b'Z', z.round() as u8);
        }
    }
    if x.burst {
        put(&mut p, 0, CH_BURST, c5, BURST, 50);
    }
    if let Some(stop) = x.stop {
        for r in stop..ROWS {
            for ch in 0..CHANNELS {
                if let Some(c) = p.cell_mut(r, ch) {
                    *c = Cell::default();
                }
            }
        }
        for ch in [
            CH_BASS,
            CH_STAB,
            CH_STAB + 1,
            CH_STAB + 2,
            CH_VOICE,
            CH_LEAD,
        ] {
            put(&mut p, stop, ch, NOTE_CUT, 0, VOL_NONE);
        }
        put(&mut p, stop, CH_BURST, c5, BURST, 56);
        put(&mut p, stop, CH_KICK, c5, KICK, 62);
    }
    if x.end {
        // the last hit, the machines left humming
        put(&mut p, 0, CH_ANVIL, n(E, 4), ANVIL, 52);
        for ch in [CH_BASS, CH_VOICE, CH_LEAD] {
            put(&mut p, 2, ch, NOTE_OFF, 0, VOL_NONE);
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Stahlwerk".into();
    s.tempo = 122;
    s.speed = 6;
    s.mix_volume = 1.0;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_SNARE, "Snare"),
            (CH_HAT, "Hat"),
            (CH_METAL, "Metal"),
            (CH_ANVIL, "Anvil"),
            (CH_BURST, "Noise"),
            (CH_BASS, "Bass"),
            (CH_STAB, "Stab"),
            (CH_VOICE, "Voice"),
            (CH_LEAD, "Lead"),
            (CH_DRONE, "Drone"),
            (CH_HISS, "Hiss"),
        ],
    );
    s.instruments = vec![
        ebm::kick(),
        ebm::snare(),
        ebm::hat(),
        ebm::anvil(),
        ebm::noise_burst(),
        classic2::ms_ebm_bass(),
        ebm::steel_stab(),
        ebm::barked_voice(),
        classic2::ms_scream_lead(),
        ebm::drone(),
        ebm::machine_hiss(),
        classic2::ms_metal_noise(),
    ];
    for (i, d, r) in [
        (SNARE, 0.1, 0.2),
        (ANVIL, 0.3, 0.35),
        (BURST, 0.2, 0.3),
        (STAB, 0.15, 0.15),
        (VOICE, 0.45, 0.25),
        (LEAD, 0.3, 0.3),
        (DRONE, 0.0, 0.4),
        (HISS, 0.0, 0.4),
        (METAL, 0.2, 0.2),
    ] {
        s.instruments[i as usize - 1].delay_send = d;
        s.instruments[i as usize - 1].reverb_send = r;
    }
    // a dotted-eighth echo and a hard, dark hall
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.4,
        delay_tone: 0.4,
        delay_level: 0.55,
        reverb_size: 0.7,
        reverb_damp: 0.6,
        reverb_level: 0.5,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_HAT, 0.2),
        (CH_METAL, -0.35),
        (CH_ANVIL, 0.35),
        (CH_STAB, -0.3),
        (CH_STAB + 2, 0.3),
        (CH_LEAD, 0.1),
        (CH_HISS, -0.2),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let hall = Parts {
        drone: true,
        hiss: true,
        ..NONE
    };
    let groove = Parts {
        kick: true,
        beat: true,
        bass: true,
        hiss: true,
        ..NONE
    };
    let body = Parts {
        hats16: true,
        metal: true,
        anvil: true,
        ..groove
    };

    let parts = vec![
        // the machine hall
        hall,
        Parts {
            metal: true,
            anvil: true,
            ..hall
        },
        // the bass riff opening up, then the kick
        Parts {
            bass: true,
            bass_z: Some((0x10, 0x2C)),
            ..hall
        },
        Parts {
            bass: true,
            bass_z: Some((0x2C, 0x40)),
            kick: true,
            metal: true,
            ..hall
        },
        // the groove
        Parts {
            burst: true,
            ..groove
        },
        groove,
        Parts {
            metal: true,
            ..groove
        },
        Parts {
            metal: true,
            anvil: true,
            ..groove
        },
        // the voice
        Parts {
            chant: true,
            burst: true,
            ..body
        },
        Parts {
            chant: true,
            ..body
        },
        // stabs
        Parts {
            stabs: true,
            ..body
        },
        Parts {
            stabs: true,
            chant: true,
            ..body
        },
        // voice break: the calls into the hall, the bass sweeping back in
        Parts {
            calls: true,
            anvil: true,
            ..hall
        },
        Parts {
            calls: true,
            bass: true,
            bass_z: Some((0x18, 0x40)),
            kick: true,
            ..hall
        },
        // full body
        Parts {
            stabs: true,
            chant: true,
            burst: true,
            ..body
        },
        Parts {
            stabs: true,
            ..body
        },
        Parts {
            stabs: true,
            chant: true,
            ..body
        },
        Parts {
            stabs: true,
            ..body
        },
        // the scream lead
        Parts {
            lead: true,
            burst: true,
            ..body
        },
        Parts {
            lead: true,
            half: 1,
            ..body
        },
        Parts {
            lead: true,
            stabs: true,
            ..body
        },
        Parts {
            lead: true,
            half: 1,
            stabs: true,
            ..body
        },
        // hard stop: three bars, then nothing; the hall and the calls alone
        Parts {
            stabs: true,
            chant: true,
            stop: Some(3 * BAR),
            ..body
        },
        Parts {
            calls: true,
            ..hall
        },
        // finale
        Parts {
            stabs: true,
            chant: true,
            burst: true,
            ..body
        },
        Parts {
            lead: true,
            stabs: true,
            ..body
        },
        Parts {
            lead: true,
            half: 1,
            stabs: true,
            chant: true,
            ..body
        },
        Parts {
            lead: true,
            stabs: true,
            ..body
        },
        Parts {
            lead: true,
            half: 1,
            stabs: true,
            chant: true,
            stop: Some(3 * BAR + 8),
            ..body
        },
        // run-down: the groove without its top, then the hall
        groove,
        Parts {
            bass: true,
            bass_z: Some((0x40, 0x10)),
            kick: true,
            ..hall
        },
        Parts { end: true, ..hall },
    ];

    s.patterns = parts.iter().map(|&x| pattern(x)).collect();
    // the drone and the hiss start and release only where they change
    let mut was = (false, false);
    for (p, x) in s.patterns.iter_mut().zip(&parts) {
        for (ch, inst, pitch, on, before) in [
            (CH_DRONE, DRONE, n(E, 2), x.drone, was.0),
            (CH_HISS, HISS, n(E, 5), x.hiss, was.1),
        ] {
            match (before, on) {
                (false, true) => put(p, 0, ch, pitch, inst, 40),
                (true, false) => put(p, 0, ch, NOTE_OFF, 0, VOL_NONE),
                _ => {}
            }
        }
        was = (x.drone, x.hiss);
    }
    // the end: the drone and hiss fade out over the last bars
    let last = s.patterns.last_mut().unwrap();
    for ch in [CH_DRONE, CH_HISS] {
        put(last, 32, ch, NOTE_OFF, 0, VOL_NONE);
    }
    // every other part that drops out is released
    for p in &mut s.patterns {
        for ch in 0..CH_DRONE {
            let idle = (0..p.rows).all(|r| p.cell(r, ch).note == NOTE_NONE);
            if idle && let Some(c) = p.cell_mut(0, ch) {
                c.note = NOTE_OFF;
            }
        }
    }
    s.orders = (0..s.patterns.len() as u16).collect();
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
        let samples = render_song(Arc::new(song), 44100, 6.0, &Progress::default()).unwrap();
        let secs = samples.len() as f32 / 2.0 / 44100.0;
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
            "Stahlwerk: {secs:.1}s peak {peak:.2} rms per 8s: {}",
            rms.join(" ")
        );
        assert!(secs > 220.0 && secs < 270.0, "length {secs}");
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
