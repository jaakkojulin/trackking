//! "Sarabande (Grave)": Handel's Sarabande from the Suite in D minor, HWV 437, a second time,
//! in the manner of the grand period-film scores of the 1970s: slow and inexorable, a timpani
//! pulse on every beat of the bar from first to last, a harpsichord continuo, and the theme
//! coming round again and again, each time weightier. The notes are shared with
//! [`super::sarabande`], from the 1733 first edition.
//!
//! - two bars of timpani alone
//! - the theme on the cellos, an octave down, over harpsichord and pulse
//! - the theme on the violins, the inner parts on strings
//! - the second variation: the violins hold the harmony while cellos and harpsichord run
//! - the theme with the whole orchestra, brass, violins in octaves and contrabasses,
//!   broadening into a held D minor over a timpani roll

use super::demo::release_idle_channels;
use super::sarabande::*;
use super::*;
use crate::instrument::orchestral;

// instruments (1-based)
const VIOLINS: u8 = 1;
const CELLOS: u8 = 2;
/// second violins and violas: the inner parts
const STRINGS: u8 = 3;
const HARPSICHORD: u8 = 4;
const TIMPANI: u8 = 5;
const BRASS: u8 = 6;
const HORNS: u8 = 7;
const BASSES: u8 = 8;

const CH_MEL: usize = 0;
const CH_MEL2: usize = 1;
const CH_IN1: usize = 2;
const CH_IN2: usize = 3;
const CH_BASS: usize = 4;
const CH_BASS2: usize = 5;
const CH_TIMP: usize = 6;
const CH_HPS1: usize = 7;
const CH_HPS2: usize = 8;
const CH_HPSB: usize = 9;
const CH_BRASS1: usize = 10;
const CH_BRASS2: usize = 11;
const CH_CTRL: usize = 12;
const CHANNELS: usize = 13;

/// D2 and A1 in scientific pitch
const D2: u8 = 39;
const A1: u8 = 34;

/// The timpani's note on each of the three beats of each bar of the theme (and of the second
/// variation, over the same harmony): D or A where the chord has one, silent on the C major
/// bars.
const PULSE: [[Option<u8>; 3]; 16] = {
    const D: Option<u8> = Some(D2);
    const A: Option<u8> = Some(A1);
    [
        [D, D, D],          // Dm
        [A, A, A],          // A
        [A, A, A],          // F
        [None, None, None], // C
        [D, D, D],          // Gm
        [D, D, D],          // Dm
        [D, D, D],          // Bb
        [A, A, A],          // A
        [D, D, D],
        [A, A, A],
        [A, A, A],
        [None, None, None],
        [D, None, None], // Gm, then C
        [A, A, D],       // F, then Bb
        [D, A, A],       // Gm, then A
        [D, D, None],    // D minor
    ]
};

/// The pulse over a 16-bar section: the first beat strongest, the sarabande's second beat
/// leaning, the third lighter.
fn pulse(s: &mut Score, at: usize, vol: u8) {
    for (bar, beats) in PULSE.iter().enumerate() {
        for (beat, note) in beats.iter().enumerate() {
            if let Some(nt) = note {
                let v = ([1.0, 0.85, 0.6][beat] * vol as f32 * 1.4).min(64.0);
                s.note(at + bar * BAR + beat * 4, CH_TIMP, *nt, TIMPANI, v as u8);
            }
        }
    }
}

pub fn demo_song() -> Song {
    let mut song = Song::new();
    song.name = "Sarabande (Grave)".into();
    song.tempo = 46;
    song.speed = 6;
    song.mix_volume = 1.5;
    song.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut song,
        &[
            (CH_MEL, "Melody"),
            (CH_MEL2, "Melody 2"),
            (CH_IN1, "Inner 1"),
            (CH_IN2, "Inner 2"),
            (CH_BASS, "Bass"),
            (CH_BASS2, "Bass 2"),
            (CH_TIMP, "Timpani"),
            (CH_HPS1, "Hpsd 1"),
            (CH_HPS2, "Hpsd 2"),
            (CH_HPSB, "Hpsd Bass"),
            (CH_BRASS1, "Brass 1"),
            (CH_BRASS2, "Brass 2"),
            (CH_CTRL, "Tempo"),
        ],
    );
    song.instruments = {
        let mut v = vec![
            orchestral::violins(),
            orchestral::cellos(),
            orchestral::violins(),
            orchestral::harpsichord(),
            orchestral::concert_timpani(),
            orchestral::trumpets(),
            orchestral::french_horns(),
            orchestral::contrabasses(),
        ];
        v[STRINGS as usize - 1].name = "Violas".into();
        for (i, d, r) in [
            (VIOLINS, 0.0, 0.5),
            (CELLOS, 0.0, 0.4),
            (STRINGS, 0.0, 0.5),
            (HARPSICHORD, 0.0, 0.3),
            (TIMPANI, 0.0, 0.45),
            (BRASS, 0.0, 0.45),
            (HORNS, 0.0, 0.45),
            (BASSES, 0.0, 0.35),
        ] {
            v[i as usize - 1].delay_send = d;
            v[i as usize - 1].reverb_send = r;
        }
        v
    };
    // a large hall, no echo
    song.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.0,
        delay_tone: 0.5,
        delay_level: 0.0,
        reverb_size: 0.9,
        reverb_damp: 0.5,
        reverb_level: 0.9,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_MEL, -0.15),
        (CH_MEL2, -0.3),
        (CH_IN1, -0.35),
        (CH_IN2, 0.35),
        (CH_BASS, 0.25),
        (CH_BASS2, 0.4),
        (CH_TIMP, 0.0),
        (CH_HPS1, 0.15),
        (CH_HPS2, 0.15),
        (CH_HPSB, 0.15),
        (CH_BRASS1, 0.2),
        (CH_BRASS2, 0.3),
    ] {
        song.channel_settings[ch].pan = pan;
    }

    let mel = theme(THEME_MEL_1, THEME_MEL_2, THEME_MEL_4);
    let in1 = theme(THEME_IN1_1, THEME_IN1_2, THEME_IN1_4);
    let in2 = theme(THEME_IN2_1, THEME_IN2_2, THEME_IN2_4);
    let bass = theme(THEME_BASS_1, THEME_BASS_2, THEME_BASS_4);
    let low = |transpose: i8, p: Part| Part { transpose, ..p };

    let intro = 2 * BAR;
    let coda = 2 * BAR;
    let mut s = Score::new(intro + 4 * SECTION + coda, CHANNELS);
    s.fx(0, CH_CTRL, b'T', 46);

    // --- two bars of timpani alone, growing
    for bar in 0..2 {
        for beat in 0..3 {
            let v = 16 + (bar * 3 + beat) as u8 * 3;
            s.note(bar * BAR + beat * 4, CH_TIMP, D2, TIMPANI, v);
        }
    }

    // --- 1: the cellos sing the theme an octave down; harpsichord continuo
    let t1 = intro;
    s.voice(t1, &mel, low(-12, part(CH_MEL, CELLOS, 50)));
    s.voice(t1, &in1, part(CH_HPS1, HARPSICHORD, 24));
    s.voice(t1, &in2, part(CH_HPS2, HARPSICHORD, 22));
    s.voice(t1, &bass, part(CH_HPSB, HARPSICHORD, 26));
    s.voice(t1, &bass, part(CH_BASS, CELLOS, 26));
    pulse(&mut s, t1, 26);

    // --- 2: the violins take it; the inner parts on strings
    let t2 = t1 + SECTION;
    s.voice(t2, &mel, part(CH_MEL, VIOLINS, 54));
    s.voice(t2, &in1, part(CH_IN1, STRINGS, 26));
    s.voice(t2, &in2, part(CH_IN2, STRINGS, 24));
    s.voice(t2, &in1, part(CH_HPS1, HARPSICHORD, 20));
    s.voice(t2, &in2, part(CH_HPS2, HARPSICHORD, 18));
    s.voice(t2, &bass, part(CH_HPSB, HARPSICHORD, 24));
    s.voice(t2, &bass, part(CH_BASS, CELLOS, 32));
    pulse(&mut s, t2, 32);

    // --- 3: the second variation, the cellos and harpsichord running under held violins
    let t3 = t2 + SECTION;
    s.voice(t3, VAR2_MEL, part(CH_MEL, VIOLINS, 48));
    s.voice(t3, VAR2_IN1, part(CH_IN1, STRINGS, 26));
    s.voice(t3, VAR2_IN2, part(CH_IN2, STRINGS, 24));
    s.voice(t3, VAR2_BASS, part(CH_BASS, CELLOS, 44));
    s.voice(t3, VAR2_BASS, part(CH_HPSB, HARPSICHORD, 26));
    pulse(&mut s, t3, 34);

    // --- 4: the whole orchestra
    let t4 = t3 + SECTION;
    s.fx(t4, CH_CTRL, b'T', 44);
    s.voice(t4, &mel, part(CH_MEL, VIOLINS, 58));
    s.voice(t4, &mel, low(12, part(CH_MEL2, VIOLINS, 38)));
    s.voice(t4, &mel, part(CH_BRASS1, BRASS, 40));
    s.voice(t4, &in1, part(CH_IN1, STRINGS, 30));
    s.voice(t4, &in2, part(CH_IN2, STRINGS, 28));
    s.voice(t4, &in1, part(CH_BRASS2, HORNS, 30));
    s.voice(t4, &in1, part(CH_HPS1, HARPSICHORD, 18));
    s.voice(t4, &in2, part(CH_HPS2, HARPSICHORD, 16));
    s.voice(t4, &bass, part(CH_HPSB, HARPSICHORD, 22));
    s.voice(t4, &bass, part(CH_BASS, CELLOS, 36));
    s.voice(t4, &bass, low(-12, part(CH_BASS2, BASSES, 32)));
    pulse(&mut s, t4, 42);
    // broadening over the last two bars
    for (k, t) in [42u8, 40, 38, 36, 34, 32].iter().enumerate() {
        s.fx(t4 + 14 * BAR + k * 4, CH_CTRL, b'T', *t);
    }

    // --- coda: the final D minor held, the timpani rolling under it and dying away
    let end = t4 + SECTION;
    let last = end - BAR;
    let held = [
        CH_MEL, CH_MEL2, CH_IN1, CH_IN2, CH_BASS, CH_BASS2, CH_BRASS1, CH_BRASS2,
    ];
    for ch in held {
        if s.cell(last + 8, ch).note == NOTE_OFF {
            *s.cell(last + 8, ch) = Cell::default();
        }
    }
    for r in last + 8..end + coda - 6 {
        let k = (r - (last + 8)) as u8;
        let vol = if k < 6 {
            16 + k * 3
        } else {
            34u8.saturating_sub((k - 6) * 2)
        };
        s.note(r, CH_TIMP, D2, TIMPANI, vol.max(8));
        s.fx(r, CH_TIMP, b'Q', 0x02);
    }
    for ch in held.into_iter().chain([CH_TIMP]) {
        s.note(end + coda - 6, ch, NOTE_OFF, 0, VOL_NONE);
    }

    song.patterns = s.into_patterns();
    song.orders = (0..song.patterns.len() as u16).collect();
    song.orders.push(ORDER_END);
    release_idle_channels(&mut song);
    song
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
        let peak = samples.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        let rms: Vec<String> = samples
            .chunks(44100 * 2 * 15)
            .map(|c| {
                format!(
                    "{:.3}",
                    (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()
                )
            })
            .collect();
        println!(
            "Sarabande (Grave): {secs:.1}s peak {peak:.2} rms per 15s: {}",
            rms.join(" ")
        );
        assert!(secs > 200.0 && secs < 320.0, "length {secs}");
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
