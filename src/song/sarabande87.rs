//! "Sarabande '87": Handel's Sarabande, HWV 437, as 80s stadium rock on a distorted keytar.
//! The notes are shared with [`super::sarabande`].

use super::demo::{n, release_idle_channels};
use super::sarabande::{
    THEME_BASS_1, THEME_BASS_2, THEME_BASS_4, THEME_IN1_1, THEME_IN1_2, THEME_IN1_4, THEME_IN2_1,
    THEME_IN2_2, THEME_IN2_4, THEME_MEL_1, THEME_MEL_2, THEME_MEL_4, VAR1_BASS_1, VAR1_BASS_2,
    VAR1_BASS_4, VAR1_IN_1, VAR1_IN_2, VAR1_IN_4, VAR1_MEL_1, VAR1_MEL_2, VAR1_MEL_4, parse, pitch,
    theme,
};
use super::*;
use crate::instrument::{classic, drum, factory as fac};

/// rows per quarter note: a row is a 32nd
const Q: usize = 8;
const BEAT: usize = 2 * Q;
const BAR: usize = 3 * BEAT;
const SEVEN: usize = 28;

// instruments (1-based)
const KEYTAR: u8 = 1;
const GUITAR: u8 = 2;
const BASS: u8 = 3;
const PAD: u8 = 4;
const BRASS: u8 = 5;
const KICK: u8 = 6;
const SNARE: u8 = 7;
const TOM: u8 = 8;
const HAT: u8 = 9;
const OPEN_HAT: u8 = 10;
const RIDE: u8 = 11;
const CRASH: u8 = 12;
const TIMPANI: u8 = 13;
const GONG: u8 = 14;

const CH_LEAD: usize = 0;
const CH_LEAD2: usize = 1;
const CH_GTR: usize = 2; // 2, 3: root and fifth
const CH_BASS: usize = 4;
const CH_PAD: usize = 5; // 5, 6
const CH_BRASS: usize = 7;
const CH_KICK: usize = 8;
const CH_SNARE: usize = 9;
const CH_TOM: usize = 10;
const CH_HAT: usize = 11;
const CH_CYM: usize = 12;
const CH_TIMP: usize = 13;
const CH_GONG: usize = 14;
const CH_CTRL: usize = 15;
const CHANNELS: usize = 16;

const DRUM: u8 = 61;
const LO: u8 = 54;
const HI: u8 = 90;

#[derive(Clone, Copy, PartialEq)]
struct Chord {
    root: u8,
    minor: bool,
}

const DM: Chord = Chord {
    root: 2,
    minor: true,
};
const AM: Chord = Chord {
    root: 9,
    minor: false,
};
const FM: Chord = Chord {
    root: 5,
    minor: false,
};
const CM: Chord = Chord {
    root: 0,
    minor: false,
};
const GM: Chord = Chord {
    root: 7,
    minor: true,
};
const BB: Chord = Chord {
    root: 10,
    minor: false,
};

/// The theme's harmony, one chord per half-note beat.
const CHORDS: [[Chord; 3]; 16] = [
    [DM; 3],
    [AM; 3],
    [FM; 3],
    [CM; 3],
    [GM; 3],
    [DM; 3],
    [BB; 3],
    [AM; 3],
    [DM; 3],
    [AM; 3],
    [FM; 3],
    [CM; 3],
    [GM, CM, CM],
    [FM, FM, BB],
    [GM, AM, AM],
    [DM; 3],
];

fn chord_at(row: usize) -> Chord {
    CHORDS[(row / BAR) % 16][(row % BAR) / BEAT]
}

fn pc(note: u8) -> u8 {
    (note - 1) % 12
}

impl Chord {
    fn triad(self) -> Vec<u8> {
        let third = if self.minor { 3 } else { 4 };
        vec![self.root, (self.root + third) % 12, (self.root + 7) % 12]
    }

    /// D harmonic minor, but with C natural over the C and F chords
    fn scale(self) -> Vec<u8> {
        let seventh = if matches!(self.root, 0 | 5) { 0 } else { 1 };
        vec![2, 4, 5, 7, 9, 10, seventh]
    }

    /// the arpeggio: over A, the diminished seventh on C♯
    fn arp(self) -> Vec<u8> {
        if self == AM {
            vec![1, 4, 7, 10]
        } else {
            self.triad()
        }
    }

    fn power(self) -> u8 {
        if self.root >= 7 {
            n(self.root, 3)
        } else {
            n(self.root, 4)
        }
    }
}

/// The k-th note of `pcs` below (or above) `note`, k from 1.
fn nth(note: u8, pcs: &[u8], k: usize, below: bool) -> u8 {
    let mut m = note;
    for _ in 0..k {
        loop {
            m = if below { m - 1 } else { m + 1 };
            if pcs.contains(&pc(m)) {
                break;
            }
        }
    }
    m
}

#[derive(Clone, Copy)]
enum Kind {
    Scale,
    Fours,
    Arp,
}

/// `len` notes that lead into `target`: from below if `rising`, else from above.
fn approach(kind: Kind, len: usize, target: u8, rising: bool, chord: Chord) -> Vec<u8> {
    let step = |k| match kind {
        Kind::Arp => nth(target, &chord.arp(), k, rising),
        _ => nth(target, &chord.scale(), k, rising),
    };
    match kind {
        Kind::Scale | Kind::Arp => (1..=len).rev().map(step).collect(),
        Kind::Fours => {
            let groups = len / 4;
            (0..groups)
                .flat_map(|g| {
                    let s = 4 + groups - 1 - g;
                    (0..4).map(move |j| s - j)
                })
                .map(step)
                .collect()
        }
    }
}

/// Every note of `pcs` in the lead's range, low to high.
fn ladder(pcs: &[u8]) -> Vec<u8> {
    (LO..=HI).filter(|&m| pcs.contains(&pc(m))).collect()
}

fn nearest(l: &[u8], note: u8) -> usize {
    (0..l.len()).min_by_key(|&i| l[i].abs_diff(note)).unwrap()
}

/// `len` scale notes from a step past `from` to a step before `target`. When the two are
/// close, the run overshoots the target and turns back into it, or first winds away.
fn arc(len: usize, from: u8, target: u8, chord: Chord, wind: bool) -> Vec<u8> {
    let l = ladder(&chord.scale());
    let s = nearest(&l, from) as i32;
    let e = nearest(&l, target) as i32;
    let n = (e - s).abs();
    let total = len as i32 + 1;
    let degrees: Vec<i32> = if n >= total {
        (1..=len as i32)
            .map(|i| s + (i * (e - s)) / total)
            .collect()
    } else {
        let dir = if e != s {
            (e - s).signum()
        } else if from < 75 {
            1
        } else {
            -1
        };
        let o = (total - n) / 2;
        let extra = (total - n) % 2 == 1;
        let top = l.len() as i32 - 1;
        let over = e + dir * o;
        let away = s - dir * o;
        let use_wind = wind || !(0..=top).contains(&over);
        let use_wind = use_wind && (0..=top).contains(&away);
        let mut d = Vec::new();
        if extra {
            d.push(s);
        }
        if use_wind {
            d.extend((1..=o).map(|k| s - dir * k));
            d.extend((1..o + n).map(|k| away + dir * k));
        } else {
            d.extend((1..=n + o).map(|k| s + dir * k));
            d.extend((1..o).map(|k| over - dir * k));
        }
        d
    };
    degrees
        .into_iter()
        .map(|k| l[k.clamp(0, l.len() as i32 - 1) as usize])
        .collect()
}

/// A figure of `len` notes growing out of `from`: fours, or an arpeggio there and back.
fn figure(len: usize, from: u8, up: bool, chord: Chord, fours: bool) -> Vec<u8> {
    if fours {
        let l = ladder(&chord.scale());
        let s = nearest(&l, from) as i32;
        let dir = if up { 1 } else { -1 };
        (0..len as i32 / 4)
            .flat_map(|g| (0..4).map(move |j| s + dir * (1 + g + j)))
            .map(|k| l[k.clamp(0, l.len() as i32 - 1) as usize])
            .collect()
    } else {
        const WAVE: [usize; 12] = [1, 2, 3, 4, 5, 6, 5, 4, 3, 2, 1, 0];
        (0..len)
            .map(|k| match WAVE[k % 12] {
                0 => from,
                d => nth(from, &chord.arp(), d, !up),
            })
            .collect()
    }
}

/// A run of 32nds `len` rows long, from the note before into `target`.
fn flourish(len: usize, target: u8, from: u8, chord: Chord, seed: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = from;
    if len > 8 {
        let head = (len - 8) / 4 * 4;
        let (room_up, room_down) = (HI - at, at - LO);
        let up = if room_up >= 20 && room_down >= 20 {
            seed % 2 == 0
        } else {
            room_up > room_down
        };
        out = figure(head, at, up, chord, seed % 3 != 1);
        at = *out.last().unwrap();
    }
    out.extend(arc(len - out.len(), at, target, chord, seed % 2 == 1));
    out
}

#[derive(Clone, Copy, PartialEq)]
struct Ev {
    row: usize,
    note: Option<u8>,
    len: usize,
    /// cut short, so the next note is picked rather than slurred
    pick: bool,
    vol: Option<u8>,
}

fn score(text: &str) -> Vec<Ev> {
    parse(text)
        .into_iter()
        .map(|(row, note, len)| Ev {
            row: row * 4,
            note,
            len: len * 4,
            pick: false,
            vol: None,
        })
        .collect()
}

fn run(at: usize, notes: &[u8], each: usize) -> Vec<Ev> {
    notes
        .iter()
        .enumerate()
        .map(|(i, &m)| Ev {
            row: at + i * each,
            note: Some(m),
            len: each,
            pick: true,
            vol: None,
        })
        .collect()
}

/// Fill the rests of the bars `fill` accepts with runs into the next note, and trill the notes
/// starting on the rows in `trills`, from the note above.
fn ornament(
    evs: &[Ev],
    fill: impl Fn(usize) -> bool,
    trills: &[usize],
    end: Option<u8>,
) -> Vec<Ev> {
    let mut out = Vec::new();
    let mut seed = 0;
    for (i, e) in evs.iter().enumerate() {
        let prev = evs[..i].iter().rev().find_map(|p| p.note);
        let next = evs[i + 1..].iter().find_map(|x| x.note).or(end);
        match (e.note, prev, next) {
            (None, Some(from), Some(to)) if fill(e.row / BAR) => {
                let mut notes = run(e.row, &flourish(e.len, to, from, chord_at(e.row), seed), 1);
                let k = notes.len();
                for (j, x) in notes.iter_mut().enumerate() {
                    x.vol = Some(40 + (10 * j / k) as u8);
                }
                notes[k - 1].pick = false;
                out.extend(notes);
                seed += 1;
            }
            (Some(m), _, _) if trills.contains(&e.row) => {
                let upper = nth(m, &chord_at(e.row).scale(), 1, false);
                let k = e.len / 2;
                for j in 0..k {
                    let note = if j % 2 == 0 { upper } else { m };
                    out.push(Ev {
                        row: e.row + j,
                        note: Some(note),
                        len: 1,
                        pick: false,
                        vol: None,
                    });
                }
                out.push(Ev {
                    row: e.row + k,
                    note: Some(m),
                    len: e.len - k,
                    pick: e.pick,
                    vol: e.vol,
                });
            }
            _ => out.push(*e),
        }
    }
    out
}

/// The second lead: a third below in the scale, from row `from` on.
fn harmony(evs: &[Ev], from: usize) -> Vec<Ev> {
    evs.iter()
        .filter(|e| e.row >= from)
        .map(|e| Ev {
            note: e.note.map(|m| nth(m, &chord_at(e.row).scale(), 2, true)),
            ..*e
        })
        .collect()
}

/// The keytar shredding over the harmony, anchored on the theme's notes.
fn shred(mel: &[Ev]) -> Vec<Ev> {
    let anchor = |row: usize| {
        let m = mel
            .iter()
            .filter(|e| e.row <= row)
            .filter_map(|e| e.note)
            .next_back()
            .unwrap();
        if m > pitch("A5") { m - 12 } else { m }
    };
    let mut out: Vec<Ev> = Vec::new();
    for bar in 0..16 {
        for beat in 0..3 {
            let r = bar * BAR + beat * BEAT;
            let chord = chord_at(r);
            let m = anchor(r);
            let top = nth(m - 1, &chord.triad(), 1, false);
            let next = if r + BEAT < 16 * BAR {
                anchor(r + BEAT)
            } else {
                pitch("D6")
            };
            let last = out.last().and_then(|e| e.note).unwrap_or(m);
            let sweep = |pcs: &[u8], up: usize| -> Vec<u8> {
                let low = nth(top, pcs, up, true);
                (0..8)
                    .map(|k| if k == 0 { low } else { nth(low, pcs, k, false) })
                    .collect()
            };
            let pedal: Vec<u8> = (1..=4)
                .flat_map(|k| [m, nth(m, &chord.triad(), k, true)])
                .collect();
            let notes = match (bar, beat, bar < 8) {
                (15, 1, _) | (15, 2, _) => continue,
                (_, 0, true) => run(r, &sweep(&chord.triad(), 4), 2),
                (_, 1, true) => run(r, &pedal, 2),
                (_, 0, false) => run(r, &pedal, 2),
                (_, 1, false) => {
                    let mut up = sweep(&chord.arp(), 3);
                    let down: Vec<u8> = up.iter().rev().copied().collect();
                    up.extend(down);
                    run(r, &up, 1)
                }
                (_, _, first) => {
                    let kind = if first { Kind::Fours } else { Kind::Scale };
                    run(r, &approach(kind, 16, next, next > last, chord), 1)
                }
            };
            out.extend(notes);
        }
    }
    out
}

/// A bar of the theme squeezed into 7/8: the first note long, the second shorter, the rest
/// tumbling after.
fn limp(bar: &[Ev]) -> Vec<Ev> {
    let lens: &[usize] = match bar.len() {
        1 => &[28],
        2 => &[12, 16],
        3 => &[12, 8, 8],
        4 => &[12, 8, 4, 4],
        5 => &[12, 8, 4, 2, 2],
        _ => &[12, 8, 2, 2, 2, 2],
    };
    let mut row = 0;
    bar.iter()
        .zip(lens)
        .map(|(e, &len)| {
            let ev = Ev { row, len, ..*e };
            row += len;
            ev
        })
        .collect()
}

/// The whole song as one run of rows, cut into patterns where `cut` says.
struct Tl {
    rows: Vec<Vec<Cell>>,
    cuts: Vec<usize>,
}

impl Tl {
    fn cell(&mut self, row: usize, ch: usize) -> &mut Cell {
        if row >= self.rows.len() {
            self.rows.resize(row + 1, vec![Cell::default(); CHANNELS]);
        }
        &mut self.rows[row][ch]
    }

    fn note(&mut self, row: usize, ch: usize, note: u8, inst: u8, vol: u8) {
        let c = self.cell(row, ch);
        c.note = note;
        c.instrument = inst;
        c.volume = vol;
    }

    fn hit(&mut self, row: usize, ch: usize, inst: u8, vol: u8) {
        self.note(row, ch, DRUM, inst, vol);
    }

    fn off(&mut self, row: usize, ch: usize) {
        self.note(row, ch, NOTE_OFF, 0, VOL_NONE);
    }

    fn fx(&mut self, row: usize, ch: usize, effect: u8, param: u8) {
        let c = self.cell(row, ch);
        c.effect = effect - b'A' + 1;
        c.param = param;
    }

    fn play(&mut self, at: usize, evs: &[Ev], ch: usize, inst: u8, vol: u8, transpose: i8) {
        for (i, e) in evs.iter().enumerate() {
            let r = at + e.row;
            match e.note {
                Some(m) => {
                    self.note(
                        r,
                        ch,
                        (m as i8 + transpose) as u8,
                        inst,
                        e.vol.unwrap_or(vol),
                    );
                    let next = evs.get(i + 1);
                    let again = next.is_some_and(|x| x.note == e.note && x.row == e.row + e.len);
                    if e.pick || again {
                        self.fx(r + e.len - 1, ch, b'S', 0xC2);
                    }
                }
                None if i > 0 && evs[i - 1].note.is_some() => self.off(r, ch),
                None => {}
            }
        }
    }

    /// Power chords on the guitar, struck on the rows given.
    fn power(&mut self, at: usize, rows: impl Iterator<Item = usize>, vol: u8, mute: bool) {
        for r in rows {
            let root = chord_at(r).power();
            for (ch, m) in [(CH_GTR, root), (CH_GTR + 1, root + 7)] {
                self.note(at + r, ch, m, GUITAR, vol);
                if mute {
                    self.fx(at + r, ch, b'S', 0xC2);
                }
            }
        }
    }

    fn tempo(&mut self, row: usize, bpm: u8) {
        self.fx(row, CH_CTRL, b'T', bpm);
    }

    fn tom_fill(&mut self, at: usize, rows: usize, vol: u8) {
        let toms = [n(7, 5), n(4, 5), n(0, 5), n(9, 4)];
        for k in 0..rows / 2 {
            self.note(at + 2 * k, CH_TOM, toms[k * 4 / (rows / 2)], TOM, vol);
        }
    }

    fn into_patterns(self) -> Vec<Pattern> {
        let mut cuts = self.cuts.clone();
        cuts.push(self.rows.len());
        cuts.sort_unstable();
        cuts.dedup();
        let mut start = 0;
        cuts.into_iter()
            .filter(|&c| c > 0)
            .map(|end| {
                let mut p = Pattern::new(end - start, CHANNELS);
                for (r, row) in self.rows[start..end].iter().enumerate() {
                    for (ch, c) in row.iter().enumerate() {
                        if let Some(dst) = p.cell_mut(r, ch) {
                            *dst = *c;
                        }
                    }
                }
                start = end;
                p
            })
            .collect()
    }
}

pub fn demo_song() -> Song {
    let mut song = Song::new();
    song.name = "Sarabande '87".into();
    song.tempo = 76;
    song.speed = 3;
    song.mix_volume = 1.1;
    song.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut song,
        &[
            (CH_LEAD, "Keytar"),
            (CH_LEAD2, "Keytar 2"),
            (CH_GTR, "Guitar"),
            (CH_BASS, "Bass"),
            (CH_PAD, "Pad"),
            (CH_BRASS, "Brass"),
            (CH_KICK, "Kick"),
            (CH_SNARE, "Snare"),
            (CH_TOM, "Toms"),
            (CH_HAT, "Hats"),
            (CH_CYM, "Cymbals"),
            (CH_TIMP, "Timpani"),
            (CH_GONG, "Gong"),
            (CH_CTRL, "Tempo"),
        ],
    );
    song.instruments = {
        let mut v = vec![
            fac::keytar_lead(),
            fac::anthem_guitar(),
            classic::obx_bass(),
            classic::jx_soft_pad(),
            fac::jump_brass(),
            drum::rock_kick(),
            drum::rock_snare(),
            drum::rock_tom(),
            drum::rock_hat(),
            drum::rock_open_hat(),
            drum::rock_ride(),
            drum::rock_crash(),
            fac::timpani(),
            fac::gong(),
        ];
        for (i, d, r) in [
            (KEYTAR, 0.25, 0.3),
            (GUITAR, 0.0, 0.2),
            (BASS, 0.0, 0.05),
            (PAD, 0.0, 0.5),
            (BRASS, 0.1, 0.35),
            (KICK, 0.0, 0.1),
            (SNARE, 0.0, 0.4),
            (TOM, 0.0, 0.35),
            (HAT, 0.0, 0.15),
            (OPEN_HAT, 0.0, 0.2),
            (RIDE, 0.0, 0.2),
            (CRASH, 0.0, 0.3),
            (TIMPANI, 0.0, 0.45),
            (GONG, 0.0, 0.5),
        ] {
            v[i as usize - 1].delay_send = d;
            v[i as usize - 1].reverb_send = r;
        }
        v
    };
    song.fx = crate::engine::fx::FxSettings {
        delay_rows: 6.0,
        delay_feedback: 0.35,
        delay_tone: 0.5,
        delay_level: 0.45,
        reverb_size: 0.85,
        reverb_damp: 0.4,
        reverb_level: 0.8,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_LEAD2, 0.25),
        (CH_GTR, -0.4),
        (CH_GTR + 1, 0.4),
        (CH_PAD, -0.3),
        (CH_PAD + 1, 0.3),
        (CH_BRASS, 0.15),
        (CH_TOM, -0.1),
        (CH_HAT, 0.25),
        (CH_CYM, -0.2),
        (CH_TIMP, 0.1),
    ] {
        song.channel_settings[ch].pan = pan;
    }

    let mel = score(&theme(THEME_MEL_1, THEME_MEL_2, THEME_MEL_4));
    let in1 = score(&theme(THEME_IN1_1, THEME_IN1_2, THEME_IN1_4));
    let in2 = score(&theme(THEME_IN2_1, THEME_IN2_2, THEME_IN2_4));
    let bass = score(&theme(THEME_BASS_1, THEME_BASS_2, THEME_BASS_4));
    let v1_mel = score(&theme(VAR1_MEL_1, VAR1_MEL_2, VAR1_MEL_4));
    let v1_in = score(&theme(VAR1_IN_1, VAR1_IN_2, VAR1_IN_4));
    let v1_bass = score(&theme(VAR1_BASS_1, VAR1_BASS_2, VAR1_BASS_4));
    let section = 16 * BAR;
    let mut t = Tl {
        rows: Vec::new(),
        cuts: Vec::new(),
    };
    let cut_bars = |t: &mut Tl, at: usize, bars: usize, len: usize| {
        for k in (0..bars).step_by(4) {
            t.cuts.push(at + k * len);
        }
    };
    const D2: u8 = 39;
    const A1: u8 = 34;

    // power ballad
    let a = 0;
    cut_bars(&mut t, a, 16, BAR);
    t.tempo(a, 76);
    let lead = ornament(
        &mel,
        |bar| bar == 3 || bar == 7 || (8..15).contains(&bar),
        &[7 * BAR, 14 * BAR + 32],
        None,
    );
    t.play(a, &lead, CH_LEAD, KEYTAR, 50, 0);
    t.play(a, &in1, CH_PAD, PAD, 26, 0);
    t.play(a, &in2, CH_PAD + 1, PAD, 24, 0);
    t.play(a, &bass, CH_BASS, BASS, 48, -12);
    t.power(a, (0..8).map(|b| b * BAR), 24, false);
    t.power(a, (24..48).map(|k| k * BEAT), 30, false);
    t.hit(a, CH_CYM, CRASH, 44);
    for bar in 0..16 {
        let r = a + bar * BAR;
        let big = bar >= 8;
        t.hit(r, CH_KICK, KICK, 54);
        t.hit(r + 2 * BEAT, CH_KICK, KICK, 50);
        t.hit(r + BEAT, CH_SNARE, SNARE, if big { 62 } else { 56 });
        if big {
            t.hit(r + 2 * BEAT + Q, CH_KICK, KICK, 46);
        }
        for k in 0..6 {
            if big {
                t.hit(
                    r + k * Q,
                    CH_HAT,
                    OPEN_HAT,
                    if k % 2 == 0 { 26 } else { 20 },
                );
            } else {
                t.hit(r + k * Q, CH_HAT, HAT, 26);
            }
        }
        if bar % 4 == 0 && bar > 0 {
            t.hit(r, CH_CYM, CRASH, 42);
        }
        if bar == 7 || bar == 15 {
            t.tom_fill(r + 2 * BEAT, BEAT, 46);
        }
    }

    // Handel's first variation, driving
    let b = section;
    cut_bars(&mut t, b, 16, BAR);
    t.tempo(b, 104);
    let lead = ornament(&v1_mel, |_| true, &[], Some(pitch("F5")));
    t.play(b, &lead, CH_LEAD, KEYTAR, 50, 0);
    t.play(b, &harmony(&lead, 8 * BAR), CH_LEAD2, KEYTAR, 36, 0);
    t.play(b, &v1_in, CH_BRASS, BRASS, 30, 0);
    t.play(b, &v1_bass, CH_BASS, BASS, 48, -12);
    t.power(b, (0..section / 4).map(|k| k * 4), 22, true);
    for bar in 0..16 {
        let r = b + bar * BAR;
        for k in [0, 16, 20, 32] {
            t.hit(r + k, CH_KICK, KICK, 52);
        }
        for k in [8, 24, 40] {
            t.hit(r + k, CH_SNARE, SNARE, 60);
        }
        for k in 0..12 {
            t.hit(r + 4 * k, CH_HAT, HAT, if k % 2 == 0 { 28 } else { 20 });
        }
        if bar % 4 == 0 {
            t.hit(r, CH_CYM, CRASH, 42);
        }
        if bar == 15 {
            t.tom_fill(r + 2 * BEAT, BEAT, 48);
        }
    }

    // shred, the drums in double time
    let c = 2 * section;
    cut_bars(&mut t, c, 16, BAR);
    t.tempo(c, 126);
    let lead = shred(&mel);
    t.play(c, &lead, CH_LEAD, KEYTAR, 46, 0);
    t.play(c, &harmony(&lead, 8 * BAR), CH_LEAD2, KEYTAR, 32, 0);
    t.play(c, &mel, CH_BRASS, BRASS, 30, -12);
    let dive = c + 15 * BAR + BEAT;
    t.note(dive, CH_LEAD, pitch("D6"), KEYTAR, 50);
    t.note(dive, CH_LEAD2, pitch("A5"), KEYTAR, 34);
    for k in 2..BEAT {
        t.fx(dive + k, CH_LEAD, b'H', 0x64);
        t.fx(dive + k, CH_LEAD2, b'H', 0x64);
    }
    for k in 0..BEAT {
        t.fx(dive + BEAT + k, CH_LEAD, b'E', 0x0C);
        t.fx(dive + BEAT + k, CH_LEAD2, b'E', 0x0C);
    }
    t.power(c, (0..(15 * BAR + BEAT) / 4).map(|k| k * 4), 22, true);
    t.power(c, [15 * BAR + BEAT].into_iter(), 29, false);
    for k in 0..(15 * BAR + BEAT) / 4 {
        let r = k * 4;
        t.note(c + r, CH_BASS, n(chord_at(r).root, 3), BASS, 46);
    }
    t.note(dive, CH_BASS, n(2, 3), BASS, 50);
    for bar in 0..16 {
        let r = c + bar * BAR;
        let end = if bar == 15 { BEAT } else { BAR };
        for k in (0..end).step_by(Q) {
            if bar >= 12 {
                for j in (0..Q).step_by(2) {
                    t.hit(r + k + j, CH_KICK, KICK, if j == 0 { 50 } else { 38 });
                }
            } else {
                t.hit(r + k, CH_KICK, KICK, 50);
            }
            t.hit(r + k + Q / 2, CH_SNARE, SNARE, 55);
            t.hit(r + k, CH_HAT, RIDE, 28);
        }
        if bar % 4 == 0 {
            t.hit(r, CH_CYM, CRASH, 44);
        }
    }
    t.hit(dive, CH_CYM, CRASH, 48);
    t.hit(dive, CH_KICK, KICK, 56);
    t.off(c + section - 1, CH_LEAD);
    t.off(c + section - 1, CH_LEAD2);

    // breakdown, half time
    let d = 3 * section;
    cut_bars(&mut t, d, 8, BAR);
    let mut half: Vec<Ev> = mel.iter().copied().filter(|e| e.row < 8 * BAR).collect();
    let rest = half.last_mut().unwrap();
    rest.len = BEAT;
    let half = ornament(&half, |bar| bar == 7, &[], Some(pitch("F5")));
    for (i, e) in half.iter().enumerate() {
        let r = d + e.row;
        match e.note {
            Some(m) if e.len >= Q => {
                let below = nth(m, &chord_at(e.row).scale(), 1, true);
                t.note(r, CH_LEAD, below - 12, KEYTAR, 50);
                t.note(r + 1, CH_LEAD, m - 12, 0, VOL_NONE);
                t.fx(r + 1, CH_LEAD, b'G', 0x06);
                for k in r + 8..r + e.len {
                    t.fx(k, CH_LEAD, b'H', 0x65);
                }
                if half.get(i + 1).is_some_and(|x| x.note.is_some()) {
                    t.fx(r + e.len - 1, CH_LEAD, b'S', 0xC2);
                }
            }
            Some(m) => {
                t.note(r, CH_LEAD, m, KEYTAR, 48);
                t.fx(r, CH_LEAD, b'S', 0xC2);
            }
            None if i > 0 && half[i - 1].note.is_some() => t.off(r, CH_LEAD),
            None => {}
        }
    }
    const CHUG: [usize; 12] = [0, 2, 6, 12, 16, 18, 22, 28, 32, 34, 38, 44];
    for bar in 0..8 {
        let r = bar * BAR;
        t.power(d, CHUG.iter().map(|&k| r + k), 29, true);
        for &k in &CHUG {
            t.note(d + r + k, CH_BASS, n(chord_at(r + k).root, 3), BASS, 48);
            t.fx(d + r + k, CH_BASS, b'S', 0xC2);
            if k != 24 {
                t.hit(d + r + k, CH_KICK, KICK, 48);
            }
        }
        t.hit(d + r + 24, CH_SNARE, SNARE, 64);
        for k in 0..6 {
            t.hit(d + r + k * Q, CH_HAT, RIDE, 26);
        }
        if bar % 4 == 0 {
            t.hit(d + r, CH_CYM, CRASH, 44);
        }
    }

    // the theme limping in 7/8
    let e = d + 8 * BAR;
    t.tempo(e, 132);
    t.cuts.push(e);
    t.cuts.push(e + 4 * SEVEN);
    for bar in 0..8 {
        let r = e + bar * SEVEN;
        let in_bar = |v: &[Ev]| -> Vec<Ev> {
            v.iter()
                .filter(|x| x.row / BAR == bar)
                .map(|x| Ev {
                    row: x.row - bar * BAR,
                    ..*x
                })
                .collect()
        };
        let chord = chord_at(bar * BAR);
        t.play(r, &limp(&in_bar(&mel)), CH_LEAD, KEYTAR, 50, 0);
        t.play(r, &limp(&in_bar(&bass)), CH_BASS, BASS, 48, -12);
        for k in [0, 12, 20] {
            for (ch, m) in [(CH_GTR, chord.power()), (CH_GTR + 1, chord.power() + 7)] {
                t.note(r + k, ch, m, GUITAR, 29);
            }
        }
        t.hit(r, CH_KICK, KICK, 52);
        t.hit(r + 20, CH_KICK, KICK, 48);
        t.hit(r + 12, CH_SNARE, SNARE, 60);
        t.hit(r + 24, CH_SNARE, SNARE, 50);
        for k in 0..7 {
            t.hit(r + 4 * k, CH_HAT, HAT, 26);
        }
        if bar % 4 == 0 {
            t.hit(r, CH_CYM, CRASH, 42);
        }
    }
    // a bar of 5/8 that trips: one hit, then the snare rolls in
    let trip = e + 8 * SEVEN;
    t.cuts.push(trip);
    t.power(trip, [0].into_iter(), 32, false);
    t.note(trip, CH_BASS, n(2, 3), BASS, 50);
    t.note(trip, CH_LEAD, pitch("D6"), KEYTAR, 50);
    t.hit(trip, CH_KICK, KICK, 56);
    t.hit(trip, CH_CYM, CRASH, 46);
    for ch in [CH_GTR, CH_GTR + 1, CH_BASS, CH_LEAD] {
        t.off(trip + 4, ch);
    }
    for k in 8..20 {
        t.hit(trip + k, CH_SNARE, SNARE, 30 + 2 * (k as u8 - 8));
        t.fx(trip + k, CH_SNARE, b'Q', 0x01);
    }

    // the grand return
    let f = trip + 20;
    cut_bars(&mut t, f, 16, BAR);
    t.tempo(f, 80);
    let lead = ornament(&mel, |bar| bar < 15, &[BAR, 7 * BAR, 14 * BAR + 32], None);
    t.play(f, &lead, CH_LEAD, KEYTAR, 52, 0);
    t.play(f, &harmony(&lead, 0), CH_LEAD2, KEYTAR, 34, 0);
    t.play(f, &mel, CH_BRASS, BRASS, 32, -12);
    t.play(f, &in1, CH_PAD, PAD, 28, 0);
    t.play(f, &in2, CH_PAD + 1, PAD, 26, 0);
    t.play(f, &bass, CH_BASS, BASS, 50, -12);
    t.power(f, (0..47).map(|k| k * BEAT), 32, false);
    t.note(f, CH_GONG, n(2, 3), GONG, 54);
    for bar in 0..16 {
        let r = f + bar * BAR;
        t.hit(r, CH_KICK, KICK, 56);
        t.hit(r + 2 * BEAT, CH_KICK, KICK, 52);
        t.hit(r + 2 * BEAT + Q, CH_KICK, KICK, 46);
        t.hit(r + BEAT, CH_SNARE, SNARE, 64);
        for k in 0..6 {
            t.hit(r + k * Q, CH_HAT, RIDE, if k % 2 == 0 { 30 } else { 22 });
        }
        if bar % 2 == 0 {
            t.hit(r, CH_CYM, CRASH, if bar % 4 == 0 { 46 } else { 38 });
        }
        for beat in 0..3 {
            if bar < 12 && beat > 0 {
                continue;
            }
            let timp = match chord_at(bar * BAR + beat * BEAT).root {
                2 | 7 | 10 => D2,
                9 | 5 => A1,
                _ => continue,
            };
            t.note(r + beat * BEAT, CH_TIMP, timp, TIMPANI, 34);
        }
        if bar == 7 {
            t.tom_fill(r + 2 * BEAT, BEAT, 48);
        }
    }
    for (k, bpm) in [76u8, 72, 68, 64, 60, 56].iter().enumerate() {
        t.tempo(f + 14 * BAR + k * BEAT, *bpm);
    }

    // coda: the last chord held under a cadenza, then let ring
    let last = f + 15 * BAR + 2 * BEAT;
    for ch in [CH_LEAD, CH_LEAD2, CH_PAD, CH_PAD + 1, CH_BASS, CH_BRASS] {
        if t.cell(last, ch).note == NOTE_OFF {
            *t.cell(last, ch) = Cell::default();
        }
    }
    let coda = f + section;
    t.cuts.push(coda);
    t.tempo(coda, 96);
    let cadenza = flourish(2 * BEAT, pitch("D6"), pitch("D6"), DM, 0);
    let cadenza: Vec<Ev> = run(0, &cadenza, 1);
    t.play(coda, &cadenza, CH_LEAD, KEYTAR, 50, 0);
    t.off(coda, CH_LEAD2);
    let ring = coda + 2 * BEAT;
    t.tempo(ring, 60);
    t.note(ring, CH_LEAD, pitch("D6"), KEYTAR, 54);
    t.note(ring, CH_LEAD2, pitch("A5"), KEYTAR, 36);
    t.power(ring, [0].into_iter(), 34, false);
    t.note(ring, CH_BASS, n(2, 3), BASS, 52);
    t.note(ring, CH_GONG, n(2, 3), GONG, 56);
    t.hit(ring, CH_KICK, KICK, 58);
    t.hit(ring, CH_CYM, CRASH, 50);
    for k in 2..2 * BEAT {
        t.fx(ring + k, CH_LEAD, b'H', 0x64);
        t.fx(ring + k, CH_LEAD2, b'H', 0x64);
    }
    for k in 0..BEAT + Q {
        let vol = if k < Q {
            14 + 2 * k as u8
        } else {
            30 - (k - Q) as u8
        };
        t.note(ring + k, CH_TIMP, D2, TIMPANI, vol.max(10));
        t.fx(ring + k, CH_TIMP, b'Q', 0x02);
    }
    let end = ring + 2 * BEAT;
    for ch in [
        CH_LEAD,
        CH_LEAD2,
        CH_GTR,
        CH_GTR + 1,
        CH_BASS,
        CH_PAD,
        CH_PAD + 1,
        CH_BRASS,
        CH_TIMP,
    ] {
        t.off(end, ch);
    }
    t.hit(end, CH_KICK, KICK, 58);
    t.hit(end, CH_CYM, CRASH, 52);

    song.patterns = t.into_patterns();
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
    fn runs_land_next_to_their_target() {
        for (kind, rising) in [(Kind::Scale, true), (Kind::Fours, false), (Kind::Arp, true)] {
            let target = pitch("A5");
            let notes = approach(kind, 8, target, rising, DM);
            let last = *notes.last().unwrap();
            assert_eq!(last < target, rising);
            assert!(last.abs_diff(target) <= 4);
        }
        assert_eq!(flourish(16, pitch("F5"), pitch("C#6"), AM, 0).len(), 16);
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
            "Sarabande '87: {secs:.1}s peak {peak:.2} rms per 15s: {}",
            rms.join(" ")
        );
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
