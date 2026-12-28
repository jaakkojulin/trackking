//! "Chrome Horizon": outrun synthwave at 100 BPM, on the Synthwave presets: the LinnDrum Style
//! kit with its gated snare and electronic tom fills, the SH-101 Style sub bass pulsing in
//! eighths with octave jumps, a Juno arpeggio and strings, a gliding Outrun Lead for the
//! chorus theme, D-50 Style bells and breath pad in the bridge, and the Anthem Guitar for a
//! solo with bends.
//!
//! Arrangement (64-row patterns of four bars, about 9.6 s each, F♯ minor, F♯m – D – A – E):
//! intro (strings and arp, then bass and kick) · verse · chorus · verse with bells · chorus ·
//! bridge (Bm – D – E, drums out) · guitar solo over the chorus · breakdown (the theme alone) ·
//! last chorus, lead and guitar together · outro.

use super::demo::{n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{classic, classic2, drum, factory, machines, synthwave};

// instruments (1-based)
const KICK: u8 = 1;
const SNARE: u8 = 2;
const HAT: u8 = 3;
const OPEN_HAT: u8 = 4;
const TAMB: u8 = 5;
const TOM: u8 = 6;
const CRASH: u8 = 7;
const BASS: u8 = 8;
const ARP: u8 = 9;
const STRINGS: u8 = 10;
const LEAD: u8 = 11;
const GUITAR: u8 = 12;
const BELL: u8 = 13;
const BREATH: u8 = 14;

const CH_KICK: usize = 0;
const CH_SNARE: usize = 1;
const CH_HAT: usize = 2;
const CH_OPEN: usize = 3;
const CH_TAMB: usize = 4;
const CH_TOM: usize = 5;
const CH_CRASH: usize = 6;
const CH_BASS: usize = 7;
const CH_ARP: usize = 8;
const CH_STRINGS: usize = 9; // 9..12
const CH_LEAD: usize = 12;
const CH_LEAD2: usize = 13;
const CH_GUITAR: usize = 14;
const CH_BELL: usize = 15;
const CH_BREATH: usize = 16; // 16..19
const CHANNELS: usize = 19;

const BAR: usize = 16;
const ROWS: usize = 4 * BAR;

const C: u8 = 0;
const CS: u8 = 1;
const D: u8 = 2;
const E: u8 = 4;
const FS: u8 = 6;
const G: u8 = 7;
const GS: u8 = 8;
const A: u8 = 9;
const B: u8 = 11;

/// A chord: the bass root (octave 2, jumping to 3), a triad for the strings and four notes
/// for the arpeggio.
#[derive(Clone, Copy, PartialEq)]
struct Chord {
    root: u8,
    triad: [(u8, u8); 3],
    arp: [(u8, u8); 4],
}

const FSM: Chord = Chord {
    root: FS,
    triad: [(FS, 4), (A, 4), (CS, 5)],
    arp: [(FS, 5), (A, 5), (CS, 6), (A, 5)],
};
const DM: Chord = Chord {
    root: D,
    triad: [(FS, 4), (A, 4), (D, 5)],
    arp: [(D, 5), (FS, 5), (A, 5), (FS, 5)],
};
const AM: Chord = Chord {
    root: A,
    triad: [(E, 4), (A, 4), (CS, 5)],
    arp: [(A, 4), (CS, 5), (E, 5), (CS, 5)],
};
const EM: Chord = Chord {
    root: E,
    triad: [(E, 4), (GS, 4), (B, 4)],
    arp: [(E, 5), (GS, 5), (B, 5), (GS, 5)],
};
const BM: Chord = Chord {
    root: B,
    triad: [(FS, 4), (B, 4), (D, 5)],
    arp: [(B, 4), (D, 5), (FS, 5), (D, 5)],
};

const PROG: [Chord; 4] = [FSM, DM, AM, EM];
const BRIDGE: [Chord; 4] = [BM, DM, EM, EM];

/// (row, length in rows, pitch class, octave)
type Bar = &'static [(usize, usize, u8, u8)];

/// The chorus theme, eight bars.
const THEME: [Bar; 8] = [
    &[(0, 6, CS, 6), (6, 2, B, 5), (8, 4, A, 5), (12, 4, FS, 5)],
    &[(0, 6, A, 5), (6, 2, B, 5), (8, 8, D, 6)],
    &[(0, 6, CS, 6), (6, 2, D, 6), (8, 4, E, 6), (12, 4, CS, 6)],
    &[(0, 8, B, 5), (8, 4, GS, 5), (12, 4, B, 5)],
    &[(0, 6, CS, 6), (6, 2, B, 5), (8, 4, A, 5), (12, 4, FS, 6)],
    &[(0, 6, FS, 6), (6, 2, E, 6), (8, 8, D, 6)],
    &[(0, 4, CS, 6), (4, 4, E, 6), (8, 4, E, 6), (12, 4, CS, 6)],
    &[(0, 12, B, 5)],
];

/// How a solo note is played.
#[derive(Clone, Copy, PartialEq)]
enum Play {
    Plain,
    /// bent up into the note from the scale note below it
    Bend,
    /// held, with vibrato
    Vib,
}

/// (row, length in rows, pitch class, octave, how)
type SoloBar = &'static [(usize, usize, u8, u8, Play)];

/// The guitar solo, eight bars.
const SOLO: [SoloBar; 8] = [
    &[
        (0, 2, FS, 5, Play::Plain),
        (2, 2, A, 5, Play::Plain),
        (4, 4, B, 5, Play::Plain),
        (8, 8, CS, 6, Play::Bend),
    ],
    &[
        (0, 2, D, 6, Play::Plain),
        (2, 2, CS, 6, Play::Plain),
        (4, 4, A, 5, Play::Plain),
        (8, 8, FS, 6, Play::Bend),
    ],
    &[
        (0, 4, E, 6, Play::Vib),
        (4, 2, CS, 6, Play::Plain),
        (6, 2, E, 6, Play::Plain),
        (8, 8, A, 6, Play::Bend),
    ],
    &[
        (0, 4, GS, 6, Play::Plain),
        (4, 4, FS, 6, Play::Plain),
        (8, 8, E, 6, Play::Vib),
    ],
    &[
        (0, 2, CS, 6, Play::Plain),
        (2, 2, E, 6, Play::Plain),
        (4, 2, FS, 6, Play::Plain),
        (6, 2, GS, 6, Play::Plain),
        (8, 8, A, 6, Play::Bend),
    ],
    &[
        (0, 2, FS, 6, Play::Plain),
        (2, 2, A, 6, Play::Plain),
        (4, 4, FS, 6, Play::Plain),
        (8, 8, D, 6, Play::Vib),
    ],
    &[
        (0, 2, E, 6, Play::Plain),
        (2, 2, CS, 6, Play::Plain),
        (4, 2, A, 5, Play::Plain),
        (6, 2, CS, 6, Play::Plain),
        (8, 8, E, 6, Play::Bend),
    ],
    &[(0, 14, B, 5, Play::Vib)],
];

#[derive(Clone, Copy)]
struct Parts {
    kick: bool,
    /// snare, hats and tambourine
    beat: bool,
    bass: bool,
    arp: bool,
    strings: bool,
    lead: bool,
    /// the lead an octave down as well
    lead2: bool,
    guitar: bool,
    /// a bell on each new chord
    bells: bool,
    /// the bridge: Bm – D – E, the breath pad and bells over strings
    bridge: bool,
    /// electronic toms over the last two beats
    fill: bool,
    crash: bool,
    /// which half of the eight-bar theme and solo
    half: usize,
    /// the last pattern: the F♯m rings out after one bar
    end: bool,
}

const NONE: Parts = Parts {
    kick: false,
    beat: false,
    bass: false,
    arp: false,
    strings: false,
    lead: false,
    lead2: false,
    guitar: false,
    bells: false,
    bridge: false,
    fill: false,
    crash: false,
    half: 0,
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

/// The F♯ minor scale note below a note: a half step under A and D, a whole step elsewhere.
fn scale_below(note: u8) -> u8 {
    const SCALE: [u8; 7] = [FS, GS, A, B, CS, D, E];
    (1..=2)
        .map(|k| note - k)
        .find(|m| SCALE.contains(&((m - 1) % 12)))
        .unwrap()
}

fn solo_bar(p: &mut Pattern, at: usize, bar: SoloBar) {
    for &(r, len, pc, oct, how) in bar {
        let r = at + r;
        let target = n(pc, oct);
        match how {
            Play::Bend => {
                // from the scale note below, sliding up on the next row
                note(p, r, CH_GUITAR, len, (scale_below(target), GUITAR, 50));
                put(p, r + 1, CH_GUITAR, target, 0, VOL_NONE);
                put_fx(p, r + 1, CH_GUITAR, b'G', 0x18);
                for k in r + 4..(r + len).min(p.rows) {
                    put_fx(p, k, CH_GUITAR, b'H', 0x63);
                }
            }
            Play::Vib => {
                note(p, r, CH_GUITAR, len, (target, GUITAR, 50));
                for k in r + 3..(r + len).min(p.rows) {
                    put_fx(p, k, CH_GUITAR, b'H', 0x63);
                }
            }
            Play::Plain => note(p, r, CH_GUITAR, len, (target, GUITAR, 48)),
        }
    }
}

fn pattern(x: Parts) -> Pattern {
    let mut p = Pattern::new(ROWS, CHANNELS);
    let c5 = n(C, 5);
    let bars = if x.end { 1 } else { 4 };
    let prog = if x.bridge { BRIDGE } else { PROG };
    for (bar, &chord) in prog.iter().enumerate().take(bars) {
        let at = bar * BAR;
        let last = bar == 3;
        let fresh = bar == 0 || prog[bar - 1] != chord;
        if x.kick {
            for r in [0, 8] {
                put(&mut p, at + r, CH_KICK, c5, KICK, 60);
            }
            if bar % 2 == 1 {
                put(&mut p, at + 10, CH_KICK, c5, KICK, 50);
            }
        }
        if x.beat && !(x.fill && last) {
            put(&mut p, at + 4, CH_SNARE, c5, SNARE, 56);
            put(&mut p, at + 12, CH_SNARE, c5, SNARE, 56);
            for r in (0..BAR).step_by(2) {
                if r == 14 {
                    put(&mut p, at + r, CH_OPEN, c5, OPEN_HAT, 30);
                } else {
                    put(
                        &mut p,
                        at + r,
                        CH_HAT,
                        c5,
                        HAT,
                        if r % 4 == 2 { 30 } else { 22 },
                    );
                }
            }
            for r in [4, 12] {
                put(&mut p, at + r, CH_TAMB, c5, TAMB, 26);
            }
        }
        if x.fill && last {
            put(&mut p, at + 4, CH_SNARE, c5, SNARE, 56);
            for (i, (pc, oct)) in [(C, 6), (A, 5), (FS, 5), (D, 5), (B, 4), (G, 4)]
                .into_iter()
                .enumerate()
            {
                put(
                    &mut p,
                    at + 8 + i,
                    CH_TOM,
                    n(pc, oct),
                    TOM,
                    44 + i as u8 * 2,
                );
            }
            put(&mut p, at + 14, CH_SNARE, c5, SNARE, 58);
            put(&mut p, at + 15, CH_SNARE, c5, SNARE, 50);
        }
        if x.bass {
            // pulsing eighths, jumping an octave on the offbeats
            for e in 0..8 {
                let (oct, vol) = if e % 2 == 0 { (2, 54) } else { (3, 46) };
                note(
                    &mut p,
                    at + e * 2,
                    CH_BASS,
                    2,
                    (n(chord.root, oct), BASS, vol),
                );
            }
        }
        if x.arp {
            for r in 0..BAR {
                let (pc, oct) = chord.arp[r % 4];
                let vol = if r % 4 == 0 { 38 } else { 28 };
                put(&mut p, at + r, CH_ARP, n(pc, oct), ARP, vol);
            }
        }
        if x.strings && fresh {
            for (i, (pc, oct)) in chord.triad.iter().enumerate() {
                put(&mut p, at, CH_STRINGS + i, n(*pc, *oct), STRINGS, 30);
            }
        }
        if x.bridge && fresh {
            for (i, (pc, oct)) in chord.triad.iter().enumerate() {
                put(&mut p, at, CH_BREATH + i, n(*pc, *oct), BREATH, 34);
            }
        }
        if x.bells && fresh {
            let (pc, oct) = chord.triad[2];
            note(&mut p, at, CH_BELL, 12, (n(pc, oct + 1), BELL, 38));
        }
        if x.lead {
            let bar_m = THEME[x.half * 4 + bar];
            for &(r, len, pc, oct) in bar_m {
                note(&mut p, at + r, CH_LEAD, len, (n(pc, oct), LEAD, 50));
                if x.lead2 {
                    note(&mut p, at + r, CH_LEAD2, len, (n(pc, oct - 1), LEAD, 32));
                }
            }
        }
        if x.guitar {
            solo_bar(&mut p, at, SOLO[x.half * 4 + bar]);
        }
    }
    if x.crash {
        put(&mut p, 0, CH_CRASH, c5, CRASH, 44);
    }
    if x.end {
        // one more hit, the F♯m left to ring out
        let at = BAR;
        put(&mut p, at, CH_KICK, c5, KICK, 60);
        put(&mut p, at, CH_SNARE, c5, SNARE, 56);
        put(&mut p, at, CH_CRASH, c5, CRASH, 48);
        put(&mut p, at, CH_BASS, n(FS, 2), BASS, 54);
        for (i, (pc, oct)) in FSM.triad.iter().enumerate() {
            put(&mut p, at, CH_STRINGS + i, n(*pc, *oct), STRINGS, 36);
        }
        put(&mut p, at, CH_LEAD, n(CS, 6), LEAD, 46);
        for ch in [
            CH_HAT, CH_OPEN, CH_TAMB, CH_ARP, CH_LEAD2, CH_GUITAR, CH_BELL,
        ] {
            put(&mut p, at, ch, NOTE_OFF, 0, VOL_NONE);
        }
        put(&mut p, at + 8, CH_BASS, NOTE_OFF, 0, VOL_NONE);
        put(&mut p, at + 16, CH_LEAD, NOTE_OFF, 0, VOL_NONE);
        for ch in CH_STRINGS..CH_STRINGS + 3 {
            put(&mut p, at + 32, ch, NOTE_OFF, 0, VOL_NONE);
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Chrome Horizon".into();
    s.tempo = 100;
    s.speed = 6;
    s.mix_volume = 1.0;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_SNARE, "Snare"),
            (CH_HAT, "Hat"),
            (CH_OPEN, "Open Hat"),
            (CH_TAMB, "Tambourine"),
            (CH_TOM, "Tom"),
            (CH_CRASH, "Crash"),
            (CH_BASS, "Bass"),
            (CH_ARP, "Arp"),
            (CH_STRINGS, "Strings"),
            (CH_LEAD, "Lead"),
            (CH_LEAD2, "Lead Low"),
            (CH_GUITAR, "Guitar"),
            (CH_BELL, "Bell"),
            (CH_BREATH, "Breath"),
        ],
    );
    s.instruments = vec![
        machines::linn_kick(),
        machines::linn_gated_snare(),
        machines::linn_hat(),
        machines::linn_open_hat(),
        machines::linn_tambourine(),
        synthwave::electronic_tom(),
        drum::rock_crash(),
        classic2::sh101_sub_bass(),
        classic::juno_arp(),
        classic::juno_strings(),
        synthwave::outrun_lead(),
        factory::anthem_guitar(),
        classic2::d50_fantasia(),
        classic2::d50_breath_pad(),
    ];
    for (i, d, r) in [
        (SNARE, 0.05, 0.35),
        (TAMB, 0.0, 0.2),
        (TOM, 0.1, 0.35),
        (CRASH, 0.0, 0.25),
        (ARP, 0.35, 0.25),
        (STRINGS, 0.0, 0.45),
        (LEAD, 0.35, 0.4),
        (GUITAR, 0.3, 0.4),
        (BELL, 0.35, 0.5),
        (BREATH, 0.1, 0.55),
    ] {
        s.instruments[i as usize - 1].delay_send = d;
        s.instruments[i as usize - 1].reverb_send = r;
    }
    // a dotted-eighth echo and a big, bright hall
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.45,
        delay_tone: 0.6,
        delay_level: 0.6,
        reverb_size: 0.85,
        reverb_damp: 0.35,
        reverb_level: 0.65,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_HAT, 0.25),
        (CH_OPEN, 0.25),
        (CH_TAMB, -0.3),
        (CH_TOM, -0.1),
        (CH_ARP, -0.25),
        (CH_STRINGS, -0.45),
        (CH_STRINGS + 2, 0.45),
        (CH_LEAD2, -0.15),
        (CH_GUITAR, 0.15),
        (CH_BELL, 0.3),
        (CH_BREATH, -0.4),
        (CH_BREATH + 2, 0.4),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let verse = Parts {
        kick: true,
        beat: true,
        bass: true,
        arp: true,
        strings: true,
        ..NONE
    };
    let chorus = |half| Parts {
        lead: true,
        half,
        ..verse
    };

    s.patterns = vec![
        // intro: strings and arp, then the kick
        Parts {
            strings: true,
            arp: true,
            ..NONE
        },
        Parts {
            strings: true,
            arp: true,
            bass: true,
            ..NONE
        },
        Parts {
            strings: true,
            arp: true,
            kick: true,
            bass: true,
            fill: true,
            ..NONE
        },
        // verse
        Parts {
            crash: true,
            ..verse
        },
        Parts {
            fill: true,
            ..verse
        },
        // chorus
        Parts {
            crash: true,
            ..chorus(0)
        },
        Parts {
            fill: true,
            ..chorus(1)
        },
        // verse with bells
        Parts {
            bells: true,
            ..verse
        },
        Parts {
            bells: true,
            fill: true,
            ..verse
        },
        // chorus, the lead doubled
        Parts {
            crash: true,
            lead2: true,
            ..chorus(0)
        },
        Parts {
            lead2: true,
            fill: true,
            ..chorus(1)
        },
        // bridge: drums out, breath pad and bells, the kick returning
        Parts {
            bridge: true,
            bells: true,
            strings: true,
            ..NONE
        },
        Parts {
            bridge: true,
            bells: true,
            strings: true,
            arp: true,
            kick: true,
            bass: true,
            fill: true,
            ..NONE
        },
        // guitar solo over the chorus
        Parts {
            crash: true,
            guitar: true,
            ..verse
        },
        Parts {
            guitar: true,
            half: 1,
            fill: true,
            ..verse
        },
        // breakdown: the theme alone over strings and arp, the toms leading back in
        Parts {
            strings: true,
            arp: true,
            lead: true,
            fill: true,
            ..NONE
        },
        // last chorus: the lead with the guitar, twice
        Parts {
            crash: true,
            lead2: true,
            bells: true,
            ..chorus(0)
        },
        Parts {
            lead2: true,
            guitar: true,
            half: 1,
            ..chorus(1)
        },
        Parts {
            lead2: true,
            guitar: true,
            ..chorus(0)
        },
        Parts {
            lead2: true,
            bells: true,
            fill: true,
            ..chorus(1)
        },
        // outro: the beat thins out to strings and arp
        Parts {
            crash: true,
            bells: true,
            ..verse
        },
        Parts {
            beat: false,
            ..verse
        },
        Parts {
            strings: true,
            arp: true,
            bells: true,
            ..NONE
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
    fn bends_start_in_the_scale() {
        // A from G♯, C♯ from B, D from C♯, E from D, F♯ from E
        for (to, from) in [(A, GS), (CS, B), (D, CS), (E, D), (FS, E)] {
            assert_eq!(
                scale_below(n(to, 6)),
                n(from, if from > to { 5 } else { 6 })
            );
        }
    }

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
            "Chrome Horizon: {secs:.1}s peak {peak:.2} rms per 10s: {}",
            rms.join(" ")
        );
        assert!(secs > 200.0 && secs < 260.0, "length {secs}");
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
