//! "Harbour Lights": a late-80s synth-pop song in C# minor, a tour of the Juno, Alpha Juno,
//! CS-80 and DX7 style presets. The DX tine piano comps the chords, a chorused Juno
//! arpeggio runs underneath, an Alpha Juno square bass pushes the eighths, Juno strings and
//! a PWM pad hold the harmony, a CS-80 glide lead sings the chorus and the CS brass swells in
//! for the last choruses; DX tubular bells ring over the breakdown. The drums are the
//! Simmons Style kit (kick, snare, tom fills) with the Linn hat.
//!
//! Arrangement (64-row patterns, 4 bars each, 100 BPM):
//! intro · verse ×2 · chorus ×2 · breakdown · build · verse · chorus ×2 (with brass) · outro

use super::demo::{gate, n, put, put_fx, release_idle_channels};
use super::*;
use crate::instrument::{classic, factory as fac, machines};

const CS: u8 = 1;
const DS: u8 = 3;
const E: u8 = 4;
const FS: u8 = 6;
const GS: u8 = 8;
const A: u8 = 9;
const B: u8 = 11;
const C: u8 = 0;

// instruments
const PIANO: u8 = 1;
const ARP: u8 = 2;
const BASS: u8 = 3;
const STRINGS: u8 = 4;
const PAD: u8 = 5;
const BRASS: u8 = 6;
const LEAD: u8 = 7;
const VLEAD: u8 = 8;
const BELL: u8 = 9;
const KICK: u8 = 10;
const SNARE: u8 = 11;
const HAT: u8 = 12;
const CLAP: u8 = 13;
const TOM: u8 = 14;
const CRASH: u8 = 15;

// channels
const CH_KICK: usize = 0;
const CH_SNARE: usize = 1;
const CH_HAT: usize = 2;
const CH_TOM: usize = 3;
const CH_CRASH: usize = 4;
const CH_CLAP: usize = 5;
const CH_BASS: usize = 6;
const CH_PIANO: usize = 7; // 7..=9
const CH_ARP: usize = 10;
const CH_STR: usize = 11; // 11..=13
const CH_PAD: usize = 14; // 14..=15
const CH_BRASS: usize = 16; // 16..=18
const CH_LEAD: usize = 19;
const CH_BELL: usize = 20;
const CHANNELS: usize = 21;

type N = (u8, u8);

#[derive(Clone, Copy, PartialEq)]
struct Bar {
    chord: [N; 3],
    root: N,
}

const fn bar(chord: [N; 3], root: N) -> Bar {
    Bar { chord, root }
}

const CSM: Bar = bar([(GS, 3), (CS, 4), (E, 4)], (CS, 2));
const AMAJ: Bar = bar([(A, 3), (CS, 4), (E, 4)], (A, 1));
const EMAJ: Bar = bar([(GS, 3), (B, 3), (E, 4)], (E, 2));
const BMAJ: Bar = bar([(FS, 3), (B, 3), (DS, 4)], (B, 1));
const GSM: Bar = bar([(GS, 3), (B, 3), (DS, 4)], (GS, 1));
const FSM: Bar = bar([(A, 3), (CS, 4), (FS, 4)], (FS, 1));

const VERSE: [Bar; 4] = [CSM, AMAJ, EMAJ, BMAJ];
const CHORUS: [Bar; 4] = [AMAJ, BMAJ, GSM, CSM];
const BREAK: [Bar; 4] = [FSM, AMAJ, EMAJ, BMAJ];

/// Lead lines: (row, note, glide into it).
type Line = &'static [(usize, N, bool)];

const VERSE_A: Line = &[
    (0, (GS, 4), false),
    (4, (B, 4), false),
    (6, (CS, 5), false),
    (12, (B, 4), false),
    (16, (A, 4), false),
    (20, (CS, 5), false),
    (24, (E, 5), false),
    (28, (CS, 5), false),
    (32, (B, 4), false),
    (36, (GS, 4), false),
    (40, (E, 4), false),
    (48, (FS, 4), false),
    (52, (GS, 4), false),
    (56, (A, 4), false),
    (60, (B, 4), false),
];
const VERSE_B: Line = &[
    (0, (CS, 5), false),
    (6, (E, 5), false),
    (8, (DS, 5), false),
    (12, (CS, 5), false),
    (20, (B, 4), false),
    (24, (A, 4), false),
    (28, (B, 4), false),
    (32, (GS, 4), false),
    (40, (B, 4), false),
    (44, (E, 5), false),
    (48, (DS, 5), false),
    (56, (FS, 5), false),
    (60, (DS, 5), false),
];
const CHORUS_A: Line = &[
    (0, (E, 5), false),
    (6, (CS, 5), false),
    (8, (E, 5), false),
    (12, (A, 5), true),
    (16, (FS, 5), false),
    (22, (DS, 5), false),
    (24, (FS, 5), false),
    (28, (B, 5), true),
    (32, (GS, 5), false),
    (40, (DS, 5), false),
    (44, (FS, 5), false),
    (48, (E, 5), false),
    (52, (DS, 5), false),
    (56, (CS, 5), false),
    (60, (B, 4), false),
];
const CHORUS_B: Line = &[
    (0, (CS, 5), false),
    (4, (E, 5), false),
    (8, (A, 5), true),
    (16, (B, 5), false),
    (20, (A, 5), false),
    (24, (FS, 5), false),
    (28, (DS, 5), false),
    (32, (DS, 5), false),
    (36, (E, 5), false),
    (40, (GS, 5), true),
    (48, (E, 5), false),
    (52, (GS, 5), false),
    (56, (CS, 6), true),
];

#[derive(Clone, Copy, Default)]
struct Layers {
    /// DX piano comping: on 1 and the "and" of 2
    piano: bool,
    /// Juno 16th arpeggio up through the chord
    arp: bool,
    bass: bool,
    /// held chords on the string channels: instrument and volume
    strings: Option<(u8, u8)>,
    /// CS brass swelling on each bar
    brass: bool,
    /// PWM pad on root and fifth for the whole pattern
    pad: bool,
    /// bells on the top chord note, every bar
    bells: bool,
    /// 16th hats only
    hats: bool,
    drums: bool,
    clap: bool,
    crash: bool,
    /// Simmons tom fill over the last bar
    fill: bool,
}

fn put_line(p: &mut Pattern, ch: usize, inst: u8, line: Line, vol: u8) {
    for &(row, (pc, oct), glide) in line {
        let note = n(pc, oct);
        if glide {
            put(p, row, ch, note, 0, VOL_NONE);
            put_fx(p, row, ch, b'G', 0x0C);
            for r in row + 1..(row + 4).min(p.rows) {
                put_fx(p, r, ch, b'G', 0x00);
            }
        } else {
            put(p, row, ch, note, inst, vol);
        }
    }
}

fn pattern(bars: &[Bar; 4], l: Layers) -> Pattern {
    let mut p = Pattern::new(64, CHANNELS);
    for (b, bar) in bars.iter().enumerate() {
        let r0 = b * 16;
        let (root, root_oct) = bar.root;
        if l.piano {
            for (step, vol) in [(0, 44), (6, 34), (10, 30)] {
                for (k, &(pc, oct)) in bar.chord.iter().enumerate() {
                    put(&mut p, r0 + step, CH_PIANO + k, n(pc, oct + 1), PIANO, vol);
                }
            }
        }
        if l.arp {
            let tones = [
                bar.chord[0],
                bar.chord[1],
                bar.chord[2],
                (bar.chord[0].0, bar.chord[0].1 + 1),
            ];
            for s in 0..16 {
                let (pc, oct) = tones[s % 4];
                let vol = if s % 4 == 0 { 40 } else { 30 };
                put(&mut p, r0 + s, CH_ARP, n(pc, oct + 1), ARP, vol);
            }
        }
        if l.bass {
            // pushing eighths with an octave pop before the next bar
            for (step, up, vol) in [
                (0, false, 54),
                (3, false, 40),
                (6, false, 46),
                (8, false, 50),
                (10, false, 40),
                (12, true, 44),
                (14, false, 42),
            ] {
                let note = n(root, root_oct) + if up { 12 } else { 0 };
                put(&mut p, r0 + step, CH_BASS, note, BASS, vol);
                gate(&mut p, r0 + step, CH_BASS, 2);
            }
        }
        if let Some((inst, vol)) = l.strings {
            let prev = (b > 0).then(|| bars[b - 1].chord);
            if prev != Some(bar.chord) {
                for (k, &(pc, oct)) in bar.chord.iter().enumerate() {
                    put(&mut p, r0, CH_STR + k, n(pc, oct + 1), inst, vol);
                }
            }
        }
        if l.brass {
            for (k, &(pc, oct)) in bar.chord.iter().enumerate() {
                put(&mut p, r0, CH_BRASS + k, n(pc, oct), BRASS, 40);
            }
        }
        if l.bells {
            let (pc, oct) = bar.chord[2];
            put(&mut p, r0, CH_BELL, n(pc, oct + 2), BELL, 34);
            if b % 2 == 1 {
                let (pc, oct) = bar.chord[1];
                put(&mut p, r0 + 8, CH_BELL, n(pc, oct + 2), BELL, 26);
            }
        }
        if l.drums || l.hats {
            for s in 0..16 {
                let vol = match s % 4 {
                    0 => 40,
                    2 => 48,
                    _ => 28,
                };
                put(&mut p, r0 + s, CH_HAT, n(C, 5), HAT, vol);
            }
        }
        if l.drums {
            for k in [0, 8, 11] {
                if k == 11 && b % 2 == 0 {
                    continue;
                }
                put(
                    &mut p,
                    r0 + k,
                    CH_KICK,
                    n(C, 3),
                    KICK,
                    if k == 0 { 46 } else { 40 },
                );
            }
            for k in [4, 12] {
                put(&mut p, r0 + k, CH_SNARE, n(E, 4), SNARE, 64);
                if l.clap {
                    put(&mut p, r0 + k, CH_CLAP, n(C, 4), CLAP, 36);
                }
            }
        }
    }
    if l.pad {
        let (pc, oct) = bars[0].root;
        put(&mut p, 0, CH_PAD, n(pc, oct + 2), PAD, 40);
        put(&mut p, 0, CH_PAD + 1, n(pc + 7, oct + 2), PAD, 36);
    }
    if l.crash {
        put(&mut p, 0, CH_CRASH, n(C, 5), CRASH, 40);
    }
    if l.fill {
        for ch in [CH_KICK, CH_SNARE, CH_HAT, CH_CLAP] {
            for r in 48..64 {
                if let Some(c) = p.cell_mut(r, ch) {
                    *c = Cell::default();
                }
            }
        }
        let toms = [
            (E, 4),
            (CS, 4),
            (A, 3),
            (FS, 3),
            (E, 3),
            (CS, 3),
            (A, 2),
            (A, 2),
        ];
        for (k, row) in (48..64).step_by(2).enumerate() {
            let (pc, oct) = toms[k];
            put(&mut p, row, CH_TOM, n(pc, oct), TOM, 40 + k as u8 * 2);
        }
        put(&mut p, 48, CH_KICK, n(C, 3), KICK, 46);
        put(&mut p, 60, CH_SNARE, n(E, 4), SNARE, 64);
    }
    p
}

pub fn demo_song() -> Song {
    let mut s = Song::new();
    s.name = "Harbour Lights".into();
    s.tempo = 100;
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
            (CH_CLAP, "Clap"),
            (CH_BASS, "Bass"),
            (CH_PIANO, "Piano"),
            (CH_ARP, "Arp"),
            (CH_STR, "Strings"),
            (CH_PAD, "Pad"),
            (CH_BRASS, "Brass"),
            (CH_LEAD, "Lead"),
            (CH_BELL, "Bell"),
        ],
    );
    s.instruments = {
        let mut v = vec![
            classic::dx_tine_piano(),
            classic::juno_arp(),
            classic::aj_square_bass(),
            classic::juno_strings(),
            classic::juno_pwm_pad(),
            classic::cs_brass(),
            classic::cs_glide_lead(),
            classic::juno_lead(),
            classic::dx_tubular_bells(),
            machines::simmons_kick(),
            machines::simmons_snare(),
            machines::linn_hat(),
            fac::clap(),
            fac::simmons_tom(),
            fac::crash_909(),
        ];
        let sends: [(u8, f32, f32); 11] = [
            (PIANO, 0.15, 0.25),
            (ARP, 0.3, 0.2),
            (STRINGS, 0.0, 0.4),
            (PAD, 0.0, 0.5),
            (BRASS, 0.05, 0.35),
            (LEAD, 0.3, 0.35),
            (VLEAD, 0.25, 0.3),
            (BELL, 0.3, 0.45),
            (SNARE, 0.0, 0.3),
            (CLAP, 0.0, 0.25),
            (TOM, 0.0, 0.3),
        ];
        for (i, d, r) in sends {
            v[i as usize - 1].delay_send = d;
            v[i as usize - 1].reverb_send = r;
        }
        v
    };
    s.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.35,
        delay_tone: 0.5,
        delay_level: 0.65,
        reverb_size: 0.8,
        reverb_damp: 0.35,
        reverb_level: 0.85,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_HAT, 0.25),
        (CH_TOM, -0.2),
        (CH_CLAP, 0.1),
        (CH_PIANO, -0.25),
        (CH_PIANO + 2, 0.25),
        (CH_ARP, 0.35),
        (CH_STR, -0.4),
        (CH_STR + 2, 0.4),
        (CH_PAD, -0.5),
        (CH_PAD + 1, 0.5),
        (CH_BRASS, -0.3),
        (CH_BRASS + 2, 0.3),
        (CH_BELL, -0.2),
    ] {
        s.channel_settings[ch].pan = pan;
    }

    let verse = Layers {
        piano: true,
        arp: true,
        bass: true,
        drums: true,
        ..Default::default()
    };
    let chorus = Layers {
        strings: Some((STRINGS, 34)),
        clap: true,
        ..verse
    };
    let lead = |mut p: Pattern, ch: usize, inst: u8, line: Line, vol: u8| {
        put_line(&mut p, ch, inst, line, vol);
        p
    };

    s.patterns = vec![
        // 0 intro: pad and piano, the arpeggio fading in under bells
        pattern(
            &VERSE,
            Layers {
                piano: true,
                pad: true,
                bells: true,
                ..Default::default()
            },
        ),
        // 1, 2 verse on the Juno lead
        lead(
            pattern(
                &VERSE,
                Layers {
                    crash: true,
                    ..verse
                },
            ),
            CH_LEAD,
            VLEAD,
            VERSE_A,
            42,
        ),
        lead(
            pattern(
                &VERSE,
                Layers {
                    fill: true,
                    ..verse
                },
            ),
            CH_LEAD,
            VLEAD,
            VERSE_B,
            42,
        ),
        // 3, 4 chorus on the CS glide lead
        lead(
            pattern(
                &CHORUS,
                Layers {
                    crash: true,
                    ..chorus
                },
            ),
            CH_LEAD,
            LEAD,
            CHORUS_A,
            46,
        ),
        lead(
            pattern(
                &CHORUS,
                Layers {
                    fill: true,
                    ..chorus
                },
            ),
            CH_LEAD,
            LEAD,
            CHORUS_B,
            46,
        ),
        // 5 breakdown: bells, pad and the arpeggio
        pattern(
            &BREAK,
            Layers {
                arp: true,
                pad: true,
                bells: true,
                strings: Some((STRINGS, 30)),
                ..Default::default()
            },
        ),
        // 6 build: hats and bass come back, tom fill into the verse
        pattern(
            &BREAK,
            Layers {
                arp: true,
                bass: true,
                hats: true,
                strings: Some((STRINGS, 34)),
                fill: true,
                ..Default::default()
            },
        ),
        // 7 verse
        lead(
            pattern(
                &VERSE,
                Layers {
                    crash: true,
                    fill: true,
                    ..verse
                },
            ),
            CH_LEAD,
            VLEAD,
            VERSE_A,
            42,
        ),
        // 8, 9 chorus with the CS brass
        lead(
            pattern(
                &CHORUS,
                Layers {
                    crash: true,
                    brass: true,
                    ..chorus
                },
            ),
            CH_LEAD,
            LEAD,
            CHORUS_A,
            48,
        ),
        lead(
            pattern(
                &CHORUS,
                Layers {
                    brass: true,
                    fill: true,
                    ..chorus
                },
            ),
            CH_LEAD,
            LEAD,
            CHORUS_B,
            48,
        ),
        // 10 outro: the verse chords on piano, pad and bells, then one last C#m
        {
            let mut p = pattern(
                &VERSE,
                Layers {
                    piano: true,
                    pad: true,
                    bells: true,
                    arp: true,
                    crash: true,
                    ..Default::default()
                },
            );
            for r in 48..64 {
                for ch in [CH_ARP, CH_PIANO, CH_PIANO + 1, CH_PIANO + 2, CH_BELL] {
                    if let Some(c) = p.cell_mut(r, ch) {
                        *c = Cell::default();
                    }
                }
            }
            for (k, &(pc, oct)) in CSM.chord.iter().enumerate() {
                put(&mut p, 48, CH_PIANO + k, n(pc, oct + 1), PIANO, 46);
            }
            put(&mut p, 48, CH_BELL, n(E, 6), BELL, 34);
            put(&mut p, 48, CH_ARP, NOTE_OFF, 0, VOL_NONE);
            put(&mut p, 56, CH_PAD, NOTE_OFF, 0, VOL_NONE);
            put(&mut p, 56, CH_PAD + 1, NOTE_OFF, 0, VOL_NONE);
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
        let samples = render_song(Arc::new(demo_song()), 44100, 6.0, &Progress::default()).unwrap();
        let secs = samples.len() as f32 / 2.0 / 44100.0;
        // 11 patterns × 64 rows at 100 BPM (6.67 rows a second) ≈ 105.6 s, plus the tail
        assert!(secs > 105.0 && secs < 113.0, "length {secs}");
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
            "Harbour Lights: {secs:.1}s peak {peak:.2} rms per 8s: {}",
            sec_rms.join(" ")
        );
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
