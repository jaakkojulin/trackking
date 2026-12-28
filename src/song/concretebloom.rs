//! "Concrete Bloom": mid-2010s melodic trap at 140 BPM half-time in C minor, on the Trap
//! presets: a short kick, the long 808 gliding between the roots and their octaves, the clap
//! on beat three (snaps in the verses), hats in eighths broken by 32nd and triplet rolls, a
//! bell hook over bitcrushed keys and a night pad, moving Cm – A♭ – E♭ – B♭.
//!
//! Arrangement (64-row patterns of four bars, about 6.9 s each):
//! keys intro · hook · verse · hook · short verse · bridge (beat out, the 808 under the keys)
//! and a one-bar stop · last hook · outro.

use super::demo::{n, put, put_fx};
use super::*;
use crate::instrument::trap;

// instruments (1-based)
const KICK: u8 = 1;
const B808: u8 = 2;
const CLAP: u8 = 3;
const SNAP: u8 = 4;
const HAT: u8 = 5;
const OPEN: u8 = 6;
const BELL: u8 = 7;
const KEYS: u8 = 8;
const PAD: u8 = 9;

const CH_KICK: usize = 0;
const CH_808: usize = 1;
const CH_CLAP: usize = 2;
const CH_SNAP: usize = 3;
const CH_HAT: usize = 4;
const CH_OPEN: usize = 5;
const CH_BELL: usize = 6;
const CH_KEYS: usize = 7; // 7..10
const CH_PAD: usize = 10; // 10..13
const CHANNELS: usize = 13;

const BAR: usize = 16;
const ROWS: usize = 4 * BAR;

const C: u8 = 0;
const D: u8 = 2;
const DS: u8 = 3;
const F: u8 = 5;
const G: u8 = 7;
const GS: u8 = 8;
const AS: u8 = 10;

/// Scientific pitch to a Trackking note: middle C (C4) is C-5.
fn sci(pc: u8, oct: u8) -> u8 {
    n(pc, oct + 1)
}

/// The chords, a bar each: Cm – A♭ – E♭ – B♭, voiced close around middle C.
const CHORDS: [[(u8, u8); 3]; 4] = [
    [(G, 3), (C, 4), (DS, 4)],
    [(GS, 3), (C, 4), (DS, 4)],
    [(G, 3), (AS, 3), (DS, 4)],
    [(F, 3), (AS, 3), (D, 4)],
];

/// A bar of a line: (row, length in rows, pitch class, scientific octave).
type Line = &'static [(usize, usize, u8, u8)];

/// The 808, four bars: long notes, gliding where one runs into the next.
const BASS: [Line; 4] = [
    &[(0, 10, C, 1), (10, 6, C, 2)],
    &[(0, 12, GS, 1), (12, 4, G, 1)],
    &[(0, 10, DS, 1), (10, 6, F, 1)],
    &[(0, 6, AS, 1), (6, 10, G, 1)],
];

/// The bell hook, four bars; the second time round it ends on C.
const HOOK: [Line; 4] = [
    &[(0, 3, DS, 6), (3, 3, D, 6), (6, 4, C, 6), (10, 6, G, 5)],
    &[
        (0, 3, C, 6),
        (3, 3, AS, 5),
        (6, 4, GS, 5),
        (10, 2, DS, 5),
        (12, 4, G, 5),
    ],
    &[(0, 3, AS, 5), (3, 3, G, 5), (6, 4, DS, 6), (10, 6, D, 6)],
    &[
        (0, 3, D, 6),
        (3, 3, C, 6),
        (6, 4, AS, 5),
        (10, 4, F, 5),
        (14, 2, G, 5),
    ],
];
const HOOK_END: Line = &[(0, 3, D, 6), (3, 3, DS, 6), (6, 4, D, 6), (10, 6, C, 6)];

/// In the verses the bell only answers, at the end of every second bar.
const ANSWER: [Line; 2] = [
    &[(10, 2, G, 5), (12, 4, C, 6)],
    &[(10, 2, AS, 5), (12, 4, D, 6)],
];

#[derive(Clone, Copy, PartialEq)]
enum Hats {
    None,
    /// eighths, rolling into the bar lines
    Eighths,
    /// sixteenths and more rolls, for the verses
    Busy,
}

#[derive(Clone, Copy)]
struct Parts {
    kick: bool,
    clap: bool,
    snap: bool,
    hats: Hats,
    open: bool,
    bass: bool,
    keys: bool,
    pad: bool,
    hook: bool,
    /// the hook's second half, ending on C
    hook_end: bool,
    answer: bool,
    /// the last bar falls silent but for the keys
    stop: bool,
    end: bool,
}

const NONE: Parts = Parts {
    kick: false,
    clap: false,
    snap: false,
    hats: Hats::None,
    open: false,
    bass: false,
    keys: false,
    pad: false,
    hook: false,
    hook_end: false,
    answer: false,
    stop: false,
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

/// A hat roll: `ret` is the Qxx retrigger (3: 32nds, 2: 32nd triplets) on each of the rows.
fn roll(p: &mut Pattern, at: usize, rows: std::ops::Range<usize>, ret: u8) {
    for (k, r) in rows.enumerate() {
        put(p, at + r, CH_HAT, n(C, 5), HAT, 36 + 6 * k as u8);
        put_fx(p, at + r, CH_HAT, b'Q', ret);
    }
}

/// Sixteenth triplets over two rows: Q04 on the first row, a hit delayed by two ticks on the
/// second (Qxx restarts its count each row, so it can't run across the line itself).
fn triplet(p: &mut Pattern, at: usize) {
    put(p, at, CH_HAT, n(C, 5), HAT, 42);
    put_fx(p, at, CH_HAT, b'Q', 0x04);
    put(p, at + 1, CH_HAT, n(C, 5), HAT, 46);
    put_fx(p, at + 1, CH_HAT, b'S', 0xD2);
}

fn pattern(x: Parts) -> Pattern {
    let mut p = Pattern::new(ROWS, CHANNELS);
    let c5 = n(C, 5);
    let bars = if x.end { 1 } else { 4 };
    for bar in 0..bars {
        let at = bar * BAR;
        let silent = x.stop && bar == 3;
        if !silent {
            if x.kick {
                let rows: &[usize] = match bar {
                    1 => &[0, 11],
                    3 => &[0, 3, 10],
                    _ => &[0, 10],
                };
                for &r in rows {
                    put(&mut p, at + r, CH_KICK, c5, KICK, 60);
                }
            }
            if x.clap {
                put(&mut p, at + 8, CH_CLAP, c5, CLAP, 56);
            }
            if x.snap {
                put(&mut p, at + 8, CH_SNAP, c5, SNAP, 60);
                if bar % 2 == 1 {
                    put(&mut p, at + 14, CH_SNAP, c5, SNAP, 42);
                }
            }
            match x.hats {
                Hats::None => {}
                Hats::Eighths => {
                    for r in (0..12).step_by(2) {
                        put(
                            &mut p,
                            at + r,
                            CH_HAT,
                            c5,
                            HAT,
                            if r % 4 == 0 { 52 } else { 42 },
                        );
                    }
                    match bar {
                        1 => roll(&mut p, at, 12..16, 3),
                        3 => {
                            put(&mut p, at + 12, CH_HAT, c5, HAT, 52);
                            triplet(&mut p, at + 14);
                        }
                        _ => {
                            put(&mut p, at + 12, CH_HAT, c5, HAT, 52);
                            put(&mut p, at + 14, CH_HAT, c5, HAT, 42);
                        }
                    }
                }
                Hats::Busy => {
                    for r in 0..16 {
                        let vol = match r % 4 {
                            0 => 50,
                            2 => 42,
                            _ => 32,
                        };
                        put(&mut p, at + r, CH_HAT, c5, HAT, vol);
                    }
                    match bar {
                        0 => triplet(&mut p, at + 6),
                        1 => roll(&mut p, at, 13..16, 2),
                        2 => {
                            triplet(&mut p, at + 4);
                            triplet(&mut p, at + 12);
                        }
                        _ => roll(&mut p, at, 10..16, 3),
                    }
                }
            }
            if x.open && bar % 2 == 0 {
                put(&mut p, at + 6, CH_OPEN, c5, OPEN, 48);
            }
            if x.bass {
                for &(r, len, pc, oct) in BASS[bar] {
                    note(&mut p, at + r, CH_808, len, (sci(pc, oct), B808, 46));
                }
            }
            if x.pad {
                for (i, &(pc, oct)) in CHORDS[bar].iter().enumerate() {
                    put(&mut p, at, CH_PAD + i, sci(pc, oct), PAD, 26);
                }
            }
            if x.hook {
                let line = if x.hook_end && bar == 3 {
                    HOOK_END
                } else {
                    HOOK[bar]
                };
                for &(r, len, pc, oct) in line {
                    note(&mut p, at + r, CH_BELL, len, (sci(pc, oct), BELL, 50));
                }
            }
            if x.answer && bar % 2 == 1 {
                for &(r, len, pc, oct) in ANSWER[bar / 2] {
                    note(&mut p, at + r, CH_BELL, len, (sci(pc, oct), BELL, 40));
                }
            }
        }
        if x.keys {
            // the chord on the downbeat and again on the and of three
            for (i, &(pc, oct)) in CHORDS[bar].iter().enumerate() {
                for (r, len, vol) in [(0, 8, 30), (10, 6, 24)] {
                    note(&mut p, at + r, CH_KEYS + i, len, (sci(pc, oct), KEYS, vol));
                }
            }
        }
        if silent {
            for ch in [CH_808, CH_BELL, CH_PAD, CH_PAD + 1, CH_PAD + 2] {
                put(&mut p, at, ch, NOTE_OFF, 0, VOL_NONE);
            }
        }
    }
    if x.end {
        put(&mut p, 0, CH_KICK, c5, KICK, 60);
        note(&mut p, 0, CH_808, 24, (sci(C, 1), B808, 46));
        note(&mut p, 0, CH_BELL, 16, (sci(C, 6), BELL, 46));
        for (i, &(pc, oct)) in CHORDS[0].iter().enumerate() {
            note(&mut p, 0, CH_KEYS + i, 24, (sci(pc, oct), KEYS, 30));
            note(&mut p, 0, CH_PAD + i, 32, (sci(pc, oct), PAD, 26));
        }
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Concrete Bloom".into();
    s.tempo = 140;
    s.speed = 6;
    s.mix_volume = 1.0;
    s.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut s,
        &[
            (CH_KICK, "Kick"),
            (CH_808, "808"),
            (CH_CLAP, "Clap"),
            (CH_SNAP, "Snap"),
            (CH_HAT, "Hat"),
            (CH_OPEN, "Open Hat"),
            (CH_BELL, "Bell"),
            (CH_KEYS, "Keys"),
            (CH_PAD, "Pad"),
        ],
    );
    s.instruments = vec![
        trap::kick(),
        trap::bass_808(),
        trap::clap(),
        trap::snap(),
        trap::hat(),
        trap::open_hat(),
        trap::bell(),
        trap::crushed_keys(),
        trap::night_pad(),
    ];
    for (i, d, r) in [
        (CLAP, 0.05, 0.25),
        (SNAP, 0.1, 0.3),
        (OPEN, 0.0, 0.15),
        (BELL, 0.35, 0.35),
        (KEYS, 0.15, 0.45),
        (PAD, 0.1, 0.5),
    ] {
        s.instruments[i as usize - 1].delay_send = d;
        s.instruments[i as usize - 1].reverb_send = r;
    }
    // the kick ducks the keys and pad a little
    for (i, duck) in [(KEYS, 0.2), (PAD, 0.25)] {
        s.instruments[i as usize - 1].duck = duck;
    }
    // a dotted-eighth echo for the bell and a soft room
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.4,
        delay_tone: 0.5,
        delay_level: 0.5,
        reverb_size: 0.6,
        reverb_damp: 0.5,
        reverb_level: 0.45,
        duck_source: KICK,
        duck_release: 0.18,
    };
    for (ch, pan) in [
        (CH_HAT, 0.15),
        (CH_OPEN, -0.2),
        (CH_SNAP, -0.15),
        (CH_BELL, 0.1),
        (CH_KEYS, -0.3),
        (CH_KEYS + 2, 0.3),
        (CH_PAD, -0.45),
        (CH_PAD + 2, 0.45),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let hook = Parts {
        kick: true,
        clap: true,
        hats: Hats::Eighths,
        bass: true,
        keys: true,
        pad: true,
        hook: true,
        ..NONE
    };
    let verse = Parts {
        kick: true,
        clap: true,
        snap: true,
        hats: Hats::Busy,
        open: true,
        bass: true,
        keys: true,
        answer: true,
        ..NONE
    };
    let parts = vec![
        // intro: the keys alone, then the pad and the hook on its own
        Parts { keys: true, ..NONE },
        Parts {
            keys: true,
            pad: true,
            ..NONE
        },
        Parts {
            keys: true,
            pad: true,
            hook: true,
            hook_end: true,
            hats: Hats::Eighths,
            stop: true,
            ..NONE
        },
        // hook
        hook,
        Parts {
            hook_end: true,
            ..hook
        },
        hook,
        Parts {
            hook_end: true,
            ..hook
        },
        // verse
        verse,
        verse,
        Parts { pad: true, ..verse },
        Parts { pad: true, ..verse },
        verse,
        Parts {
            stop: true,
            ..verse
        },
        // hook
        hook,
        Parts {
            hook_end: true,
            ..hook
        },
        Parts { open: true, ..hook },
        Parts {
            hook_end: true,
            open: true,
            ..hook
        },
        // a short second verse
        Parts { pad: true, ..verse },
        Parts {
            stop: true,
            ..verse
        },
        // bridge: the beat out, the 808 under keys and pad; hats creep back; a stop
        Parts {
            bass: true,
            keys: true,
            pad: true,
            ..NONE
        },
        Parts {
            bass: true,
            keys: true,
            pad: true,
            answer: true,
            ..NONE
        },
        Parts {
            bass: true,
            keys: true,
            pad: true,
            hats: Hats::Eighths,
            ..NONE
        },
        Parts {
            bass: true,
            keys: true,
            pad: true,
            hats: Hats::Busy,
            clap: true,
            stop: true,
            ..NONE
        },
        // last hook, with the open hats
        Parts { open: true, ..hook },
        Parts {
            hook_end: true,
            open: true,
            ..hook
        },
        Parts { open: true, ..hook },
        Parts {
            hook_end: true,
            open: true,
            ..hook
        },
        // outro: the beat goes, the hook and keys ring on
        Parts {
            kick: false,
            hats: Hats::Eighths,
            hook_end: true,
            ..hook
        },
        Parts {
            keys: true,
            pad: true,
            hook: true,
            hook_end: true,
            ..NONE
        },
        Parts {
            keys: true,
            pad: true,
            ..NONE
        },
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
            "Concrete Bloom: {secs:.1}s peak {peak:.2} rms per 7s: {}",
            rms.join(" ")
        );
        assert!(secs > 180.0 && secs < 240.0, "length {secs}");
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
