//! "Tidal Lock": late-90s liquid drum & bass at 174 BPM, on the Drum & Bass presets with the
//! Wavestation and D-50 Style pads and bells. A rolling two-step break with ghost notes, a
//! clean sub and a slowly moving Reese under a Dm9 – B♭maj9 vamp, a bell motif and crystal
//! arpeggios on top, rain in the background, and a section of jungle edits in the middle.
//!
//! Arrangement (64-row patterns of four bars, about 5.5 s each): intro (rain, pads, bells) ·
//! the break enters muffled and opens up · drop · jungle edits (the break chopped with Qxx rolls and SDx
//! delays) · breakdown (Gm9 – B♭maj9 – Dm9 – A7, no drums) · second drop with the ride ·
//! outro.
//!
//! The kick ducks the pads and the sub a little, so the break stays in front.

use super::demo::{n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{classic2, dnb, factory};

// instruments (1-based)
const KICK: u8 = 1;
const SNARE: u8 = 2;
const HAT: u8 = 3;
const RIDE: u8 = 4;
const SUB: u8 = 5;
const REESE: u8 = 6;
const ATMOS: u8 = 7;
const PAD: u8 = 8;
const BELL: u8 = 9;
const CRYSTAL: u8 = 10;
const RAIN: u8 = 11;

const CH_KICK: usize = 0;
const CH_SNARE: usize = 1;
const CH_GHOST: usize = 2;
const CH_HAT: usize = 3;
const CH_RIDE: usize = 4;
const CH_SUB: usize = 5;
const CH_REESE: usize = 6;
const CH_ATMOS: usize = 7; // 7..10
const CH_PAD: usize = 10; // 10..14
const CH_BELL: usize = 14;
const CH_CRYSTAL: usize = 15;
const CH_RAIN: usize = 16;
const CHANNELS: usize = 17;

const BAR: usize = 16;
const ROWS: usize = 4 * BAR;

const C: u8 = 0;
const CS: u8 = 1;
const D: u8 = 2;
const E: u8 = 4;
const F: u8 = 5;
const G: u8 = 7;
const A: u8 = 9;
const BB: u8 = 10;

/// A chord: the bass root (octave 3 for the sub), a low open voicing for the atmosphere pad
/// and a four-note rootless voicing for the vector pad.
#[derive(Clone, Copy)]
struct Chord {
    root: (u8, u8),
    low: [(u8, u8); 3],
    pad: [(u8, u8); 4],
}

const DM9: Chord = Chord {
    root: (D, 3),
    low: [(D, 3), (A, 3), (D, 4)],
    pad: [(F, 4), (A, 4), (C, 5), (E, 5)],
};
const BBMAJ9: Chord = Chord {
    root: (BB, 2),
    low: [(BB, 2), (F, 3), (BB, 3)],
    pad: [(D, 4), (F, 4), (A, 4), (C, 5)],
};
const GM9: Chord = Chord {
    root: (G, 2),
    low: [(G, 2), (D, 3), (G, 3)],
    pad: [(BB, 3), (D, 4), (F, 4), (A, 4)],
};
const A7SUS: Chord = Chord {
    root: (A, 2),
    low: [(A, 2), (E, 3), (A, 3)],
    pad: [(D, 4), (E, 4), (G, 4), (C, 5)],
};
const A7B9: Chord = Chord {
    root: (A, 2),
    low: [(A, 2), (E, 3), (A, 3)],
    pad: [(CS, 4), (E, 4), (G, 4), (BB, 4)],
};

/// The vamp, a chord every two bars.
const VAMP: [Chord; 4] = [DM9, DM9, BBMAJ9, BBMAJ9];
/// The breakdown, two patterns of four bars.
const TURN: [[Chord; 4]; 2] = [[GM9, GM9, BBMAJ9, BBMAJ9], [DM9, DM9, A7SUS, A7B9]];

/// (row, length in rows, pitch class, octave)
type Notes = &'static [(usize, usize, u8, u8)];

/// The bell motif over the vamp: four bars that rise and fall back.
const MOTIF: [Notes; 4] = [
    &[(0, 4, A, 5), (4, 4, E, 6), (8, 8, D, 6)],
    &[(2, 2, C, 6), (4, 4, A, 5), (10, 6, E, 5)],
    &[(0, 4, F, 5), (4, 4, C, 6), (8, 8, A, 5)],
    &[(2, 2, G, 5), (4, 4, F, 5), (10, 6, D, 5)],
];

/// Crystal arpeggio: rows and which note of the pad voicing (an octave up).
const ARP: [(usize, usize); 6] = [(0, 0), (3, 1), (6, 2), (8, 3), (11, 2), (14, 1)];

/// A break hit: row, drum (0 kick, 1 snare, 2 ghost snare, 3 hat), volume, and an effect.
#[derive(Clone, Copy)]
enum Fx {
    None,
    /// Qxx: retrigger every x ticks
    Roll(u8),
    /// SDx: delay the hit x ticks
    Late(u8),
    /// a sixteenth-note triplet over this row and the next: hits every 4 ticks (Q04 on this
    /// row, and the third hit on the next row, delayed by SD2)
    Triplet,
}
type Hits = &'static [(usize, u8, u8, Fx)];

const K: u8 = 0;
const S: u8 = 1;
const GH: u8 = 2;

/// The rolling two-step, two bars.
const BREAK: [Hits; 2] = [
    &[
        (0, K, 60, Fx::None),
        (4, S, 56, Fx::None),
        (7, GH, 18, Fx::None),
        (9, GH, 14, Fx::None),
        (10, K, 54, Fx::None),
        (12, S, 56, Fx::None),
        (15, GH, 16, Fx::None),
    ],
    &[
        (0, K, 60, Fx::None),
        (2, K, 44, Fx::None),
        (4, S, 56, Fx::None),
        (6, GH, 14, Fx::None),
        (9, GH, 18, Fx::None),
        (10, K, 54, Fx::None),
        (11, GH, 12, Fx::None),
        (12, S, 56, Fx::None),
        (14, GH, 16, Fx::None),
    ],
];

/// Jungle edits, four bars: the break cut up, stuttered and pushed.
const EDITS: [Hits; 4] = [
    &[
        (0, K, 60, Fx::None),
        (4, S, 56, Fx::None),
        (6, S, 30, Fx::None),
        (7, GH, 20, Fx::None),
        (10, K, 54, Fx::None),
        (12, S, 54, Fx::Roll(3)),
        (13, S, 40, Fx::Roll(3)),
    ],
    &[
        (0, K, 60, Fx::None),
        (2, S, 40, Fx::Late(3)),
        (4, S, 56, Fx::None),
        (8, K, 50, Fx::None),
        (10, K, 54, Fx::None),
        (11, S, 36, Fx::None),
        (12, S, 56, Fx::None),
        (14, GH, 20, Fx::Late(2)),
        (15, S, 30, Fx::None),
    ],
    &[
        (0, K, 60, Fx::None),
        (4, S, 56, Fx::None),
        (5, S, 26, Fx::None),
        (7, S, 34, Fx::Late(3)),
        (10, K, 54, Fx::None),
        (12, S, 56, Fx::None),
        (14, S, 44, Fx::Triplet),
    ],
    &[
        (0, K, 60, Fx::None),
        (2, K, 48, Fx::None),
        (4, S, 56, Fx::Roll(3)),
        (8, S, 30, Fx::Triplet),
        (10, S, 38, Fx::Triplet),
        (12, S, 46, Fx::Triplet),
        (14, S, 54, Fx::Roll(3)),
    ],
];

#[derive(Clone, Copy, PartialEq)]
enum Beat {
    None,
    /// the rolling break
    Roll,
    /// the jungle edits
    Edits,
}

#[derive(Clone, Copy)]
struct Parts {
    beat: Beat,
    hats: bool,
    ride: bool,
    sub: bool,
    reese: bool,
    /// Reese filter, Zxx at the start and end of the pattern
    reese_z: (u8, u8),
    atmos: bool,
    pad: bool,
    bells: bool,
    crystal: bool,
    rain: bool,
    /// breakdown chords: which of the two turnaround patterns
    turn: Option<usize>,
    /// jungle edits over the last bar
    fill: bool,
    /// a snare roll over the last bar, into the drop
    roll: bool,
    /// the break heard through a closing filter: Zxx on the drums at the start and end of the
    /// pattern (the ride stays clear above it)
    muffle: Option<(u8, u8)>,
    /// the last pattern: the Dm9 rings out after one bar
    end: bool,
}

const NONE: Parts = Parts {
    beat: Beat::None,
    hats: false,
    ride: false,
    sub: false,
    reese: false,
    reese_z: (0x40, 0x40),
    atmos: false,
    pad: false,
    bells: false,
    crystal: false,
    rain: false,
    turn: None,
    fill: false,
    roll: false,
    muffle: None,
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

fn hits(p: &mut Pattern, at: usize, bar: Hits) {
    let c5 = n(C, 5);
    for &(r, drum, vol, fx) in bar {
        let (ch, inst) = match drum {
            K => (CH_KICK, KICK),
            S => (CH_SNARE, SNARE),
            _ => (CH_GHOST, SNARE),
        };
        put(p, at + r, ch, c5, inst, vol);
        match fx {
            Fx::Roll(x) => put_fx(p, at + r, ch, b'Q', x),
            Fx::Late(x) => put_fx(p, at + r, ch, b'S', 0xD0 | x),
            Fx::Triplet => {
                put_fx(p, at + r, ch, b'Q', 4);
                put(p, at + r + 1, ch, c5, inst, vol);
                put_fx(p, at + r + 1, ch, b'S', 0xD2);
            }
            Fx::None => {}
        }
    }
}

fn pattern(x: Parts) -> Pattern {
    let mut p = Pattern::new(ROWS, CHANNELS);
    let c5 = n(C, 5);
    let bars = if x.end { 1 } else { 4 };
    let chords = match x.turn {
        Some(t) => TURN[t],
        None => VAMP,
    };
    for bar in 0..bars {
        let at = bar * BAR;
        let chord = chords[bar];
        let last = bar == 3;
        // a new chord every two bars, or every bar when it changes
        let fresh = bar == 0 || chords[bar - 1].pad != chord.pad;
        match x.beat {
            _ if x.fill && last => hits(&mut p, at, EDITS[3]),
            Beat::Roll => hits(&mut p, at, BREAK[bar % 2]),
            Beat::Edits => hits(&mut p, at, EDITS[bar]),
            Beat::None => {}
        }
        if x.roll && last {
            for r in 0..BAR {
                let vol = 20 + (r * 36 / BAR) as u8;
                put(&mut p, at + r, CH_SNARE, c5, SNARE, vol);
                if r >= 8 {
                    put_fx(&mut p, at + r, CH_SNARE, b'Q', if r >= 12 { 2 } else { 3 });
                }
            }
        }
        if x.hats {
            for r in (0..BAR).step_by(2) {
                let vol = if r % 4 == 2 { 26 } else { 16 };
                put(&mut p, at + r, CH_HAT, c5, HAT, vol);
            }
            if x.beat == Beat::Edits {
                for r in [7, 13] {
                    put(&mut p, at + r, CH_HAT, c5, HAT, 12);
                }
            }
        }
        if x.ride {
            for r in (0..BAR).step_by(2) {
                let vol = if r % 4 == 0 { 30 } else { 20 };
                put(&mut p, at + r, CH_RIDE, c5, RIDE, vol);
            }
        }
        if x.sub {
            // long notes with the kick, sliding into the next
            let (pc, oct) = chord.root;
            let (first, second) = if bar % 2 == 0 { (10, 6) } else { (7, 9) };
            put(&mut p, at, CH_SUB, n(pc, oct), SUB, 56);
            let next = if bar % 2 == 0 {
                n(pc, oct)
            } else {
                n(pc, oct + 1)
            };
            note(&mut p, at + first, CH_SUB, second, (next, SUB, 50));
        }
        if x.reese && fresh {
            let (pc, oct) = chord.root;
            put(&mut p, at, CH_REESE, n(pc, oct), REESE, 40);
        }
        if x.atmos && fresh {
            for (i, (pc, oct)) in chord.low.iter().enumerate() {
                put(&mut p, at, CH_ATMOS + i, n(*pc, *oct), ATMOS, 30);
            }
        }
        if x.pad && fresh {
            for (i, (pc, oct)) in chord.pad.iter().enumerate() {
                // behind the beat, the top voice softest
                let vol = if i == 3 { 18 } else { 22 };
                put(&mut p, at, CH_PAD + i, n(*pc, *oct), PAD, vol);
            }
        }
        if x.bells {
            match x.turn {
                // over the breakdown, the top of each chord as it arrives
                Some(_) if fresh => {
                    let (pc, oct) = chord.pad[3];
                    note(&mut p, at, CH_BELL, 24, (n(pc, oct + 1), BELL, 40));
                }
                Some(_) => {}
                None => {
                    for &(r, len, pc, oct) in MOTIF[bar] {
                        note(&mut p, at + r, CH_BELL, len, (n(pc, oct), BELL, 40));
                    }
                }
            }
        }
        if x.crystal && (x.turn.is_some() || bar % 2 == 1) {
            for &(r, i) in &ARP {
                let (pc, oct) = chord.pad[i];
                let vol = if r == 0 { 38 } else { 30 };
                put(&mut p, at + r, CH_CRYSTAL, n(pc, oct + 1), CRYSTAL, vol);
            }
        }
    }
    if x.reese {
        // the Reese opens and closes slowly, one step a beat
        let (z0, z1) = (x.reese_z.0 as i32, x.reese_z.1 as i32);
        for beat in 0..bars * 4 {
            let z = z0 + (z1 - z0) * beat as i32 / (bars * 4 - 1).max(1) as i32;
            put_fx(&mut p, beat * 4, CH_REESE, b'Z', z as u8);
        }
    }
    if let Some((z0, z1)) = x.muffle {
        // the filter opens one step a beat; cells with an effect of their own keep it
        for beat in 0..bars * 4 {
            let z =
                z0 as i32 + (z1 as i32 - z0 as i32) * beat as i32 / (bars * 4 - 1).max(1) as i32;
            for ch in [CH_KICK, CH_SNARE, CH_GHOST, CH_HAT] {
                if p.cell(beat * 4, ch).effect == 0 {
                    put_fx(&mut p, beat * 4, ch, b'Z', z as u8);
                }
            }
        }
        // make sure the last value lands, on the last row free of other effects
        for ch in [CH_KICK, CH_SNARE, CH_GHOST, CH_HAT] {
            if let Some(r) = (0..ROWS).rev().find(|&r| p.cell(r, ch).effect == 0) {
                put_fx(&mut p, r, ch, b'Z', z1);
            }
        }
    }
    if x.rain {
        put(&mut p, 0, CH_RAIN, c5, RAIN, 40);
    }
    if x.end {
        // the last chord: Dm9 left to ring, with the bell on top
        let at = BAR;
        put(&mut p, at, CH_KICK, c5, KICK, 56);
        put(&mut p, at, CH_SUB, n(D, 3), SUB, 54);
        for (i, (pc, oct)) in DM9.low.iter().enumerate() {
            put(&mut p, at, CH_ATMOS + i, n(*pc, *oct), ATMOS, 34);
        }
        for (i, (pc, oct)) in DM9.pad.iter().enumerate() {
            put(&mut p, at, CH_PAD + i, n(*pc, *oct), PAD, 26);
        }
        put(&mut p, at, CH_BELL, n(D, 6), BELL, 44);
        for ch in [CH_SNARE, CH_GHOST, CH_HAT, CH_RIDE, CH_REESE, CH_CRYSTAL] {
            put(&mut p, at, ch, NOTE_OFF, 0, VOL_NONE);
        }
        put(&mut p, at + 8, CH_SUB, NOTE_OFF, 0, VOL_NONE);
        for ch in (CH_ATMOS..CH_ATMOS + 3)
            .chain(CH_PAD..CH_PAD + 4)
            .chain([CH_RAIN])
        {
            put(&mut p, at + 32, ch, NOTE_OFF, 0, VOL_NONE);
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Tidal Lock".into();
    s.tempo = 174;
    s.speed = 6;
    s.mix_volume = 1.0;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_SNARE, "Snare"),
            (CH_GHOST, "Ghost"),
            (CH_HAT, "Hat"),
            (CH_RIDE, "Ride"),
            (CH_SUB, "Sub"),
            (CH_REESE, "Reese"),
            (CH_ATMOS, "Atmos"),
            (CH_PAD, "Pad"),
            (CH_BELL, "Bell"),
            (CH_CRYSTAL, "Crystal"),
            (CH_RAIN, "Rain"),
        ],
    );
    s.instruments = vec![
        dnb::kick(),
        dnb::snare(),
        dnb::hat(),
        dnb::ride(),
        dnb::sub(),
        factory::reese_bass(),
        dnb::atmos_pad(),
        classic2::ws_vector_pad(),
        classic2::d50_fantasia(),
        classic2::d50_crystal_pluck(),
        dnb::rain(),
    ];
    for (i, d, r) in [
        (SNARE, 0.05, 0.22),
        (HAT, 0.0, 0.1),
        (RIDE, 0.05, 0.25),
        (REESE, 0.0, 0.1),
        (ATMOS, 0.0, 0.5),
        (PAD, 0.1, 0.65),
        (BELL, 0.35, 0.5),
        (CRYSTAL, 0.4, 0.4),
        (RAIN, 0.0, 0.4),
    ] {
        s.instruments[i as usize - 1].delay_send = d;
        s.instruments[i as usize - 1].reverb_send = r;
    }
    // a dotted-eighth echo and a long, dark hall
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.5,
        delay_tone: 0.4,
        delay_level: 0.6,
        reverb_size: 0.85,
        reverb_damp: 0.55,
        reverb_level: 0.65,
        duck_source: KICK,
        duck_release: 0.12,
    };
    // the kick cuts a little room in the pads and the sub
    for (i, duck) in [(PAD, 0.3), (ATMOS, 0.25), (SUB, 0.25)] {
        s.instruments[i as usize - 1].duck = duck;
    }
    for (ch, pan) in [
        (CH_GHOST, 0.1),
        (CH_HAT, 0.25),
        (CH_RIDE, -0.25),
        (CH_ATMOS, -0.3),
        (CH_ATMOS + 2, 0.3),
        (CH_PAD, -0.45),
        (CH_PAD + 1, -0.15),
        (CH_PAD + 2, 0.15),
        (CH_PAD + 3, 0.45),
        (CH_BELL, 0.2),
        (CH_CRYSTAL, -0.2),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let space = Parts {
        atmos: true,
        pad: true,
        rain: true,
        ..NONE
    };
    let drop = Parts {
        beat: Beat::Roll,
        hats: true,
        sub: true,
        reese: true,
        reese_z: (0x34, 0x48),
        atmos: true,
        pad: true,
        ..NONE
    };
    let turn = |t| Parts {
        turn: Some(t),
        bells: true,
        crystal: true,
        ..space
    };

    s.patterns = vec![
        // intro: rain and the atmosphere, then the pads and the bells
        Parts {
            atmos: true,
            rain: true,
            ..NONE
        },
        space,
        Parts {
            bells: true,
            ..space
        },
        Parts {
            bells: true,
            ride: true,
            ..space
        },
        // the break enters muffled, as from the next room, and opens up with the Reese
        Parts {
            beat: Beat::Roll,
            muffle: Some((0x08, 0x24)),
            hats: true,
            ride: true,
            bells: true,
            reese: true,
            reese_z: (0x20, 0x30),
            ..space
        },
        Parts {
            beat: Beat::Roll,
            muffle: Some((0x26, 0x40)),
            hats: true,
            ride: true,
            bells: true,
            reese: true,
            reese_z: (0x30, 0x38),
            roll: true,
            ..space
        },
        // drop
        drop,
        drop,
        drop,
        Parts { fill: true, ..drop },
        Parts {
            bells: true,
            ..drop
        },
        Parts {
            bells: true,
            reese_z: (0x48, 0x34),
            ..drop
        },
        Parts {
            bells: true,
            crystal: true,
            ..drop
        },
        Parts {
            bells: true,
            crystal: true,
            fill: true,
            ..drop
        },
        // jungle edits: the break chopped up, the Reese opening
        Parts {
            beat: Beat::Edits,
            reese_z: (0x30, 0x40),
            pad: false,
            ..drop
        },
        Parts {
            beat: Beat::Edits,
            reese_z: (0x40, 0x50),
            pad: false,
            ..drop
        },
        Parts {
            beat: Beat::Edits,
            reese_z: (0x50, 0x58),
            pad: false,
            ..drop
        },
        Parts {
            beat: Beat::Edits,
            reese_z: (0x58, 0x40),
            ..drop
        },
        Parts {
            beat: Beat::Edits,
            crystal: true,
            ..drop
        },
        Parts {
            beat: Beat::Edits,
            crystal: true,
            reese_z: (0x48, 0x30),
            ..drop
        },
        // breakdown: no drums, the chords turn
        turn(0),
        turn(1),
        turn(0),
        turn(1),
        Parts {
            ride: true,
            ..turn(0)
        },
        Parts {
            ride: true,
            roll: true,
            ..turn(1)
        },
        // second drop, with the ride and the bells
        Parts {
            ride: true,
            bells: true,
            ..drop
        },
        Parts {
            ride: true,
            bells: true,
            ..drop
        },
        Parts {
            ride: true,
            bells: true,
            crystal: true,
            ..drop
        },
        Parts {
            ride: true,
            bells: true,
            crystal: true,
            fill: true,
            ..drop
        },
        Parts {
            ride: true,
            crystal: true,
            reese_z: (0x40, 0x54),
            ..drop
        },
        Parts {
            ride: true,
            crystal: true,
            reese_z: (0x54, 0x40),
            fill: true,
            ..drop
        },
        Parts {
            ride: true,
            bells: true,
            crystal: true,
            rain: true,
            ..drop
        },
        Parts {
            ride: true,
            bells: true,
            crystal: true,
            fill: true,
            ..drop
        },
        Parts {
            beat: Beat::Edits,
            ride: true,
            bells: true,
            ..drop
        },
        Parts {
            ride: true,
            bells: true,
            crystal: true,
            fill: true,
            ..drop
        },
        Parts {
            ride: true,
            bells: true,
            crystal: true,
            ..drop
        },
        Parts {
            ride: true,
            bells: true,
            crystal: true,
            fill: true,
            ..drop
        },
        // outro: the bass leaves, then the break, back into the rain
        Parts {
            ride: true,
            bells: true,
            rain: true,
            ..drop
        },
        Parts {
            sub: false,
            reese: false,
            ride: true,
            bells: true,
            ..drop
        },
        Parts {
            ride: true,
            bells: true,
            ..space
        },
        Parts {
            bells: true,
            ..space
        },
        Parts { end: true, ..NONE },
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
            "Tidal Lock: {secs:.1}s peak {peak:.2} rms per 10s: {}",
            rms.join(" ")
        );
        assert!(secs > 220.0 && secs < 260.0, "length {secs}");
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
