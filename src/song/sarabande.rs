//! "Sarabande": Handel's Sarabande from the Keyboard Suite in D minor, HWV 437, with its two
//! variations, arranged as a tour of synthesizer styles. Handel's notes are public domain; they
//! were read from the first edition (London: Walsh, c.1733). The trills of that edition are
//! left out.
//!
//! - Theme: the grand style of a 70s film score, CS-80 strings over solemn timpani, brass
//!   joining for the second half.
//! - Variation 1: the "switched-on" style, each line of the counterpoint on its own Moog patch.
//! - Variation 2: a dreamy orchestral style, a whistling lead and string chords floating over
//!   the running bass on a delayed pluck, with undertone bells.
//! - Theme again, everything at once, slowing to a long final chord.
//!
//! The parts are written below as in the score: one string per voice, `note:length` with the
//! length in quarter notes of the 3/2 bar, `r` for a rest, `|` between bars. Note names are in
//! scientific pitch: C4 is middle C.

use super::demo::{n, release_idle_channels};
use super::*;
use crate::instrument::{InstrumentKind, classic, drum, factory as fac};

// ------------------------------------------------------------------------------- the score

/// The theme's first four bars, which also open its second half.
pub(super) const THEME_MEL_1: &str =
    "F5:2 F5:2 r:1 G5:1 | E5:2 E5:2 r:2 | A5:2 A5:2 r:1 Bb5:1 | G5:2 G5:2 r:1 A5:1 |";
pub(super) const THEME_MEL_2: &str =
    "Bb5:2 Bb5:2 r:1 C6:1 | A5:2 A5:2 r:1 A5:1 | D6:2 D6:2 r:1 E6:1 | C#6:2 C#6:2 r:2 |";
pub(super) const THEME_MEL_4: &str =
    "Bb5:2 Bb5:2 r:1 C6:1 | A5:3 A5:1 D6:1 C#6:1 | D6:1 E6:1 F6:2 E6:1.5 D6:0.5 | D6:2 D6:2 r:2";

pub(super) const THEME_IN1_1: &str =
    "D5:2 D5:2 r:1 E5:1 | C#5:2 C#5:2 r:2 | F5:2 F5:2 r:1 G5:1 | E5:2 E5:2 r:1 F#5:1 |";
pub(super) const THEME_IN1_2: &str =
    "G5:2 G5:2 r:1 A5:1 | F5:2 F5:2 r:1 E5:1 | A5:2 G5:2 r:1 Bb5:1 | A5:2 A5:2 r:2 |";
pub(super) const THEME_IN1_4: &str = "G5:2 G5:2 r:2 | F5:4 F5:2 | Bb5:2 D6:2 C#6:2 | A5:2 A5:2 r:2";

pub(super) const THEME_IN2_1: &str =
    "A4:2 A4:2 r:2 | A4:2 A4:2 r:2 | C5:2 C5:2 r:2 | C5:2 C5:2 r:2 |";
pub(super) const THEME_IN2_2: &str =
    "D5:2 D5:2 r:2 | D5:2 D5:2 r:1 C5:1 | Bb4:2 Bb4:2 r:2 | E5:2 E5:2 r:2 |";
pub(super) const THEME_IN2_4: &str = "D5:2 C5:2 r:2 | C5:4 F5:2 | Bb5:2 A5:2 G5:2 | F5:2 F5:2 r:2";

pub(super) const THEME_BASS_1: &str =
    "D3:2 D2:2 r:2 | A2:3 Bb2:1 A2:1 G2:1 | F2:2 F2:2 r:2 | C3:3 C3:1 Bb2:1 A2:1 |";
pub(super) const THEME_BASS_2: &str =
    "G2:2 G3:2 G2:2 | D3:2 D3:2 r:1 C3:1 | Bb2:2 Bb3:2 r:2 | A3:2 A2:1 G3:1 F3:1 E3:1 |";
pub(super) const THEME_BASS_4: &str =
    "G2:1 G3:1 E3:1 G3:1 C3:1 E3:1 | F3:3 D3:1 Bb3:2 | G3:2 A3:2 A2:2 | D3:2 D2:2 r:2";

/// Variation 1: the melody broken into running figures.
pub(super) const VAR1_MEL_1: &str =
    "F5:3 A5:1 G5:1 F5:1 | E5:2 r:4 | A5:3 C6:1 Bb5:1 A5:1 | G5:2 r:3 A5:1 |";
pub(super) const VAR1_MEL_2: &str = "Bb5:3 D6:1 C6:1 Bb5:1 | A5:2 r:3 A5:1 | D6:3 F6:1 E6:1 D6:1 | C#6:1 E6:1 A5:1 C#6:1 E5:1 G5:1 |";
pub(super) const VAR1_MEL_4: &str =
    "Bb5:3 D6:1 C6:1 Bb5:1 | A5:3 A5:1 D6:3 | E6:1 F6:2 E6:2 | D6:4 r:2";

pub(super) const VAR1_IN_1: &str =
    "r:1 A4:1 D5:2 r:2 | r:1 B4:1 C#5:2 r:2 | r:1 C5:1 F5:2 r:2 | r:1 D5:1 E5:1 B4:1 C5:2 |";
pub(super) const VAR1_IN_2: &str =
    "r:1 D5:1 G5:2 r:2 | r:1 G5:1 F5:1 E5:1 D5:1 A5:1 | r:1 A5:1 G5:2 r:2 | r:6 |";
pub(super) const VAR1_IN_4: &str = "r:1 D5:1 G5:2 r:2 | r:1 G5:1 F5:1 E5:1 r:1 F5:1 | Bb5:2 A5:1 D6:1 C#6:1 G5:1 | r:1 Bb4:1 A4:1 G4:1 F4:1 E4:1";

pub(super) const VAR1_BASS_1: &str =
    "D3:2 F3:2 D3:2 | A3:2 A2:1 G3:1 F3:1 E3:1 | F3:2 A3:2 F3:2 | C4:2 C3:2 r:1 F#3:1 |";
pub(super) const VAR1_BASS_2: &str =
    "G3:2 Bb3:2 G3:2 | D4:2 D3:2 r:1 C4:1 | Bb3:2 Bb2:2 Bb3:2 | A3:3 G3:1 F3:1 E3:1 |";
pub(super) const VAR1_BASS_4: &str =
    "G3:2 Bb3:2 G3:2 | D4:2 r:1 C4:1 Bb3:1 A3:1 | Bb3:1 G3:1 A3:2 A2:2 | D3:4 D2:2";

/// Variation 2: the harmony held in the right hand over a running bass.
pub(super) const VAR2_MEL: &str = "F5:2 F5:4 | E5:2 E5:4 | A5:2 A5:4 | G5:2 G5:4 | Bb5:2 Bb5:4 | A5:2 A5:4 | \
    D6:2 E6:3 D6:1 | C#6:6 | F5:2 F5:4 | E5:2 E5:4 | A5:2 A5:4 | G5:2 G5:4 | Bb5:2 Bb5:4 | \
    A5:3 A5:1 D6:1 C#6:1 | D6:1 E6:1 F6:2 E6:2 | D6:6";
pub(super) const VAR2_IN1: &str = "D5:2 D5:4 | C#5:2 C#5:4 | F5:2 F5:4 | E5:2 E5:4 | G5:2 G5:4 | F5:2 F5:4 | \
    A5:2 G5:4 | A5:6 | D5:2 D5:4 | C#5:2 C#5:4 | F5:2 F5:4 | E5:2 E5:4 | G5:2 G5:4 | \
    F5:3 F5:1 G5:2 | r:1 Bb5:1 A5:1 D6:1 C#6:1 A5:1 | A5:6";
pub(super) const VAR2_IN2: &str = "A4:2 A4:4 | A4:2 A4:4 | C5:2 C5:4 | C5:2 C5:4 | D5:2 D5:4 | D5:2 D5:4 | \
    F5:2 r:4 | E5:6 | A4:2 A4:4 | A4:2 A4:4 | C5:2 C5:4 | C5:2 C5:4 | D5:2 D5:4 | \
    D5:3 r:3 | r:6 | F5:6";
pub(super) const VAR2_BASS: &str = "D3:1 C#3:1 D3:1 E3:1 F3:1 G3:1 | A3:1 G3:1 A3:1 E3:1 C#3:1 A2:1 | \
    F3:1 E3:1 F3:1 G3:1 A3:1 Bb3:1 | C4:1 G3:1 E3:1 G3:1 C3:1 E3:1 | \
    G3:1 F#3:1 G3:1 A3:1 Bb3:1 C4:1 | D4:1 A3:1 F3:1 A3:1 D3:1 F3:1 | \
    Bb2:1 F3:1 Bb3:1 A3:1 G3:1 Bb3:1 | A3:1 Bb3:1 A3:1 G3:1 F3:1 E3:1 | \
    D3:1 A2:1 F2:1 A2:1 D2:1 F2:1 | A2:1 E3:1 A3:1 G3:1 F3:1 E3:1 | \
    F3:1 C3:1 A2:1 C3:1 F2:1 A2:1 | C3:1 Bb2:1 C3:1 D3:1 E3:1 F3:1 | \
    G3:1 D3:1 Bb2:1 D3:1 G2:1 Bb2:1 | D3:1 E3:1 D3:1 C3:1 Bb2:1 A2:1 | \
    Bb2:1 G2:1 A3:1 G3:1 A3:1 A2:1 | D3:1 A2:1 F2:1 A2:1 D2:2";

/// A 16-bar section from its quarters: bars 9–12 repeat bars 1–4, as in the theme and the
/// first variation.
pub(super) fn theme(b1: &str, b2: &str, b4: &str) -> String {
    format!("{b1} {b2} {b1} {b4}")
}

/// One note or rest: start row, note (None = rest), length in rows.
pub(super) type Event = (usize, Option<u8>, usize);

/// Rows per quarter note (a row is an eighth of the 3/2 bar).
const ROWS_PER_QUARTER: f32 = 2.0;
pub(super) const BAR: usize = 12;
pub(super) const SECTION: usize = 16 * BAR;

pub(super) fn parse(voice: &str) -> Vec<Event> {
    let mut row = 0;
    let mut out = Vec::new();
    for tok in voice.split_whitespace().filter(|t| *t != "|") {
        let (name, len) = tok.split_once(':').expect("note:length");
        let rows = len.parse::<f32>().expect("length") * ROWS_PER_QUARTER;
        assert!(rows.fract() == 0.0, "{tok}: not on the row grid");
        let rows = rows as usize;
        let note = (name != "r").then(|| pitch(name));
        out.push((row, note, rows));
        row += rows;
    }
    assert_eq!(row, SECTION, "a section is 16 bars: {voice:.40}");
    out
}

pub(super) fn pitch(name: &str) -> u8 {
    let b = name.as_bytes();
    let pc = match b[0] {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => panic!("note {name}"),
    };
    let (shift, rest) = match b[1] {
        b'#' => (1i8, &name[2..]),
        b'b' => (-1, &name[2..]),
        _ => (0, &name[1..]),
    };
    // the score's names are in scientific pitch (middle C = C4); Trackking's note numbers
    // put middle C at C-5
    let oct: u8 = rest.parse().expect("octave");
    (n(0, oct + 1) as i8 + pc + shift) as u8
}

// ---------------------------------------------------------------------------- the arrangement

// instruments (1-based)
const STRINGS: u8 = 1;
const BRASS: u8 = 2;
const CELLO: u8 = 3;
const TIMPANI: u8 = 4;
const MOOG_LEAD: u8 = 5;
const MOOG_FLUTE: u8 = 6;
const MOOG_BASS: u8 = 7;
const SOLINA: u8 = 8;
const WHISTLE: u8 = 9;
const PLUCK: u8 = 10;
const BELL: u8 = 11;
const BIG_BRASS: u8 = 12;
const CYMBAL: u8 = 13;

const CH_MEL: usize = 0;
const CH_MEL2: usize = 1;
const CH_IN1: usize = 2;
const CH_IN2: usize = 3;
const CH_BASS: usize = 4;
const CH_BASS2: usize = 5;
const CH_TIMP: usize = 6;
const CH_BELL: usize = 7;
const CH_IN1B: usize = 8;
const CH_IN2B: usize = 9;
const CH_CTRL: usize = 10;
const CHANNELS: usize = 11;

pub(super) const PAT: usize = 4 * BAR;

/// The whole song as one long run of rows, cut into patterns at the end.
pub(super) struct Score {
    rows: Vec<Vec<Cell>>,
    channels: usize,
}

impl Score {
    pub(super) fn new(len: usize, channels: usize) -> Self {
        Score {
            rows: vec![vec![Cell::default(); channels]; len],
            channels,
        }
    }

    pub(super) fn cell(&mut self, row: usize, ch: usize) -> &mut Cell {
        &mut self.rows[row][ch]
    }

    pub(super) fn note(&mut self, row: usize, ch: usize, note: u8, inst: u8, vol: u8) {
        let c = self.cell(row, ch);
        c.note = note;
        c.instrument = inst;
        c.volume = vol;
    }

    pub(super) fn fx(&mut self, row: usize, ch: usize, effect: u8, param: u8) {
        let c = self.cell(row, ch);
        c.effect = effect - b'A' + 1;
        c.param = param;
    }

    /// A voice placed at row `at`, from the section's row `from` on, with a note-off where a
    /// rest follows a note.
    pub(super) fn voice(&mut self, at: usize, text: &str, part: Part) {
        let events = parse(text);
        let Part {
            ch,
            inst,
            vol,
            transpose,
            vibrato,
            from,
        } = part;
        for (i, &(row, note, len)) in events.iter().enumerate() {
            if row < from {
                continue;
            }
            let r = at + row;
            match note {
                Some(nt) => {
                    self.note(r, ch, (nt as i8 + transpose) as u8, inst, vol);
                    if let Some(h) = vibrato.filter(|_| len >= 4) {
                        for k in r + 2..r + len {
                            self.fx(k, ch, b'H', h);
                        }
                    }
                }
                None => {
                    let after_note = i > 0 && events[i - 1].1.is_some();
                    if after_note {
                        self.note(r, ch, NOTE_OFF, 0, VOL_NONE);
                    }
                }
            }
        }
    }

    pub(super) fn into_patterns(self) -> Vec<Pattern> {
        let channels = self.channels;
        self.rows
            .chunks(PAT)
            .map(|rows| {
                let mut p = Pattern::new(rows.len(), channels);
                for (r, row) in rows.iter().enumerate() {
                    for (ch, c) in row.iter().enumerate() {
                        if let Some(dst) = p.cell_mut(r, ch) {
                            *dst = *c;
                        }
                    }
                }
                p
            })
            .collect()
    }
}

/// Where and how a voice plays.
#[derive(Clone, Copy)]
pub(super) struct Part {
    pub(super) ch: usize,
    pub(super) inst: u8,
    pub(super) vol: u8,
    /// semitones
    pub(super) transpose: i8,
    /// Hxy on notes of four rows or more, from their third row
    pub(super) vibrato: Option<u8>,
    /// the section's first row to play (earlier notes are left out)
    pub(super) from: usize,
}

pub(super) const fn part(ch: usize, inst: u8, vol: u8) -> Part {
    Part {
        ch,
        inst,
        vol,
        transpose: 0,
        vibrato: None,
        from: 0,
    }
}

/// Timpani: a stroke on D or A at the start of the given bars of a section.
fn timpani(s: &mut Score, at: usize, bars: &[(usize, u8, u8)]) {
    for &(bar, note, vol) in bars {
        // the strokes are written forte; the mix takes them down to sit under the strings
        s.note(
            at + bar * BAR,
            CH_TIMP,
            note,
            TIMPANI,
            (vol as f32 * 0.55) as u8,
        );
    }
}

pub fn demo_song() -> Song {
    let mut song = Song::new();
    song.name = "Sarabande (Handel)".into();
    song.tempo = 48;
    song.speed = 6;
    song.mix_volume = 1.25;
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
            (CH_BELL, "Bell"),
            (CH_IN1B, "Inner 1b"),
            (CH_IN2B, "Inner 2b"),
            (CH_CTRL, "Tempo"),
        ],
    );
    song.instruments = {
        let mut whistle = classic::moog_flute();
        whistle.name = "Tomita Whistle".into();
        if let InstrumentKind::Analog(a) = &mut whistle.kind {
            // nearly a sine, breathy, its vibrato played by hand
            a.osc_mix = 0.0;
            a.noise_level = 0.1;
            a.cutoff = 2400.0;
            a.lfo_pitch = 0.0;
            a.amp_env = crate::instrument::Adsr::new(0.12, 0.3, 0.9, 0.5);
        }
        let mut v = vec![
            classic::cs_strings(),
            classic::cs_brass(),
            classic::solina_cello(),
            fac::timpani(),
            classic::moog_lead(),
            classic::moog_flute(),
            classic::moog_bass(),
            classic::solina_strings(),
            whistle,
            classic::polysix_pluck(),
            classic::sh_space_bell(),
            classic::obx_brass(),
            drum::rock_crash(),
        ];
        for (i, d, r) in [
            (STRINGS, 0.0, 0.5),
            (BRASS, 0.05, 0.45),
            (CELLO, 0.0, 0.35),
            (TIMPANI, 0.0, 0.45),
            (MOOG_LEAD, 0.1, 0.15),
            (MOOG_FLUTE, 0.1, 0.15),
            (MOOG_BASS, 0.0, 0.05),
            (SOLINA, 0.0, 0.55),
            (WHISTLE, 0.35, 0.55),
            (PLUCK, 0.45, 0.35),
            (BELL, 0.3, 0.6),
            (BIG_BRASS, 0.05, 0.45),
            (CYMBAL, 0.0, 0.5),
        ] {
            v[i as usize - 1].delay_send = d;
            v[i as usize - 1].reverb_send = r;
        }
        v
    };
    song.fx = crate::engine::fx::FxSettings {
        delay_rows: 3.0,
        delay_feedback: 0.4,
        delay_tone: 0.45,
        delay_level: 0.55,
        reverb_size: 0.85,
        reverb_damp: 0.45,
        reverb_level: 0.85,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_MEL2, 0.15),
        (CH_IN1, -0.3),
        (CH_IN2, 0.3),
        (CH_IN1B, -0.45),
        (CH_IN2B, 0.45),
        (CH_BASS, -0.05),
        (CH_TIMP, 0.1),
        (CH_BELL, -0.25),
    ] {
        song.channel_settings[ch].pan = pan;
    }

    let mel = theme(THEME_MEL_1, THEME_MEL_2, THEME_MEL_4);
    let in1 = theme(THEME_IN1_1, THEME_IN1_2, THEME_IN1_4);
    let in2 = theme(THEME_IN2_1, THEME_IN2_2, THEME_IN2_4);
    let bass = theme(THEME_BASS_1, THEME_BASS_2, THEME_BASS_4);
    let v1_mel = theme(VAR1_MEL_1, VAR1_MEL_2, VAR1_MEL_4);
    let v1_in = theme(VAR1_IN_1, VAR1_IN_2, VAR1_IN_4);
    let v1_bass = theme(VAR1_BASS_1, VAR1_BASS_2, VAR1_BASS_4);

    // timpani on D2 and A1 (scientific pitch)
    const D2: u8 = 39;
    const A1: u8 = 34;
    let coda = 2 * BAR;
    let mut s = Score::new(4 * SECTION + coda, CHANNELS);

    // --- theme: strings and solemn timpani; brass joins the melody for the second half
    let t0 = 0;
    s.fx(t0, CH_CTRL, b'T', 48);
    s.voice(t0, &mel, part(CH_MEL, STRINGS, 60));
    s.voice(t0, &in1, part(CH_IN1, STRINGS, 26));
    s.voice(t0, &in2, part(CH_IN2, STRINGS, 24));
    s.voice(t0, &bass, part(CH_BASS, CELLO, 34));
    s.voice(
        t0,
        &mel,
        Part {
            from: 8 * BAR,
            ..part(CH_MEL2, BRASS, 44)
        },
    );
    timpani(
        &mut s,
        t0,
        &[
            (0, D2, 46),
            (4, D2, 42),
            (7, A1, 44),
            (8, D2, 50),
            (12, D2, 50),
            (15, D2, 56),
        ],
    );

    // --- variation 1: switched-on counterpoint, one Moog patch per line
    let t1 = SECTION;
    s.fx(t1, CH_CTRL, b'T', 58);
    s.voice(t1, &v1_mel, part(CH_MEL, MOOG_LEAD, 56));
    s.voice(t1, &v1_in, part(CH_IN1, MOOG_FLUTE, 40));
    s.voice(t1, &v1_bass, part(CH_BASS, MOOG_BASS, 30));

    // --- variation 2: a whistle and floating strings over the running bass, bells ringing
    let t2 = 2 * SECTION;
    s.fx(t2, CH_CTRL, b'T', 54);
    s.voice(
        t2,
        VAR2_MEL,
        Part {
            vibrato: Some(0x52),
            ..part(CH_MEL, WHISTLE, 44)
        },
    );
    s.voice(t2, VAR2_IN1, part(CH_IN1, SOLINA, 28));
    s.voice(t2, VAR2_IN2, part(CH_IN2, SOLINA, 26));
    s.voice(t2, VAR2_BASS, part(CH_BASS, PLUCK, 58));
    // bells on the downbeats of each four-bar phrase: F, B flat, F, B flat, and the last D
    for (bar, (pc, oct)) in [
        (0, (5, 6)),
        (4, (10, 6)),
        (8, (5, 6)),
        (12, (10, 6)),
        (15, (2, 7)),
    ] {
        s.note(t2 + bar * BAR, CH_BELL, n(pc, oct), BELL, 40);
    }

    // --- theme again, everything at once, slowing over the last two bars
    let t3 = 3 * SECTION;
    s.fx(t3, CH_CTRL, b'T', 46);
    s.voice(t3, &mel, part(CH_MEL, BRASS, 62));
    s.voice(
        t3,
        &mel,
        Part {
            transpose: 12,
            ..part(CH_MEL2, STRINGS, 46)
        },
    );
    s.voice(t3, &in1, part(CH_IN1, STRINGS, 30));
    s.voice(t3, &in2, part(CH_IN2, STRINGS, 28));
    s.voice(t3, &in1, part(CH_IN1B, BIG_BRASS, 22));
    s.voice(t3, &in2, part(CH_IN2B, BIG_BRASS, 20));
    s.voice(t3, &bass, part(CH_BASS, CELLO, 32));
    s.voice(
        t3,
        &bass,
        Part {
            transpose: -12,
            ..part(CH_BASS2, MOOG_BASS, 20)
        },
    );
    s.note(t3, CH_BELL, n(2, 5), CYMBAL, 40);
    timpani(
        &mut s,
        t3,
        &[
            (0, D2, 56),
            (2, D2, 48),
            (4, D2, 52),
            (6, D2, 48),
            (7, A1, 52),
            (8, D2, 58),
            (10, D2, 50),
            (12, D2, 56),
            (14, A1, 54),
        ],
    );
    for (k, t) in [44u8, 42, 40, 38, 36, 34].iter().enumerate() {
        s.fx(t3 + 14 * BAR + k * 4, CH_CTRL, b'T', *t);
    }

    // --- coda: the last bar's second D minor chord held on, the timpani rolling under it
    let end = 4 * SECTION;
    let last = end - BAR;
    for ch in [
        CH_MEL, CH_MEL2, CH_IN1, CH_IN2, CH_IN1B, CH_IN2B, CH_BASS, CH_BASS2,
    ] {
        if s.cell(last + 8, ch).note == NOTE_OFF {
            *s.cell(last + 8, ch) = Cell::default();
        }
    }
    // the roll: a stroke every row, retriggered every two ticks, swelling then fading
    for r in last + 4..end + coda - 8 {
        let k = r - (last + 4);
        let vol = if k < 8 {
            14 + k as u8 * 2
        } else {
            30u8.saturating_sub((k - 8) as u8)
        };
        s.note(r, CH_TIMP, D2, TIMPANI, vol.max(8));
        s.fx(r, CH_TIMP, b'Q', 0x02);
    }
    s.note(end, CH_BELL, n(2, 7), BELL, 44);
    for ch in [
        CH_MEL, CH_MEL2, CH_IN1, CH_IN2, CH_IN1B, CH_IN2B, CH_BASS, CH_BASS2, CH_TIMP,
    ] {
        s.note(end + coda - 8, ch, NOTE_OFF, 0, VOL_NONE);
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
    fn every_voice_fills_sixteen_bars() {
        for v in [
            theme(THEME_MEL_1, THEME_MEL_2, THEME_MEL_4),
            theme(THEME_IN1_1, THEME_IN1_2, THEME_IN1_4),
            theme(THEME_IN2_1, THEME_IN2_2, THEME_IN2_4),
            theme(THEME_BASS_1, THEME_BASS_2, THEME_BASS_4),
            theme(VAR1_MEL_1, VAR1_MEL_2, VAR1_MEL_4),
            theme(VAR1_IN_1, VAR1_IN_2, VAR1_IN_4),
            theme(VAR1_BASS_1, VAR1_BASS_2, VAR1_BASS_4),
            VAR2_MEL.into(),
            VAR2_IN1.into(),
            VAR2_IN2.into(),
            VAR2_BASS.into(),
        ] {
            parse(&v); // asserts 16 bars
            // and every bar is 12 rows: no note may straddle a bar line by accident
            // (the tie in variation 1, bar 14, is the one that does)
        }
        // scientific pitch: C4 is middle C, Trackking's C-5 (note value 61)
        assert_eq!(pitch("C4"), 61);
        assert_eq!(pitch("C#6"), n(1, 7));
        assert_eq!(pitch("Bb2"), n(10, 3));
    }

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
            "Sarabande: {secs:.1}s peak {peak:.2} rms per 15s: {}",
            rms.join(" ")
        );
        assert!(secs > 180.0 && secs < 300.0, "length {secs}");
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
