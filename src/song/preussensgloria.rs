//! "Preußens Gloria": J. G. Piefke's march (1871), in D♭ with the trio in G♭. It opens on the
//! NES Style chip and hands over, part by part, to a marching band. The melody follows the
//! public-domain march as transcribed at flutetunes.com; the harmony and parts are our own.

use super::demo::release_idle_channels;
use super::sarabande::pitch;
use super::*;
use crate::instrument::{factory as fac, marching, nes, orchestral};

/// ticks per quarter at speed 6, four rows to the quarter
const TPQ: usize = 24;
const ROW: usize = 6;
const BAR: usize = 8;
/// the march is in D♭: the score below is written a half step up, in D
const KEY: i8 = -1;

const PICKUP: &str = "A4:.25 A4:.25";
const A_BODY: &str = "D5:.5 A4:.5 F#4:.5 A4:.5 | F#4:.5 A4:.5 D5:.5 F#5:.5 | \
    E5:.5 E5:.25 E5:.25 E5:.5 D5:.25 E5:.25 | F#5:.5 E5:.5 D5:.5 A4:.25 A4:.25 | \
    D5:.5 A4:.5 F#4:.5 A4:.5 | F#4:.5 A4:.5 D5:.5 F#5:.5 | \
    E5:.5 E5:.25 E5:.25 E5:.5 F#5:.25 E5:.25";
const A_END: &str = "D5:.5 r:1 A4:.25 A4:.25";
const B: &str = "D5:.5 A4:.25 A4:.25 A4:.5 F#5:.5 | E5:.5 A4:.25 A4:.25 A4:.5 F#5:.5 | \
    E5:.5 A4:.25 A4:.25 A4:.5 F#5:.5 | E5:.5 F#5:.5 E5:.5 F#5:.5 | \
    E5:.5 A4:.25 A4:.25 A4:.5 A4:.25 A4:.25 | D5:.5 A4:.5 F#4:.5 A4:.5 | \
    F#4:.5 A4:.5 D5:.5 F#5:.5 | E5:.5 E5:.25 E5:.25 E5:.5 F#5:.25 E5:.25";
const B_END: &str = "D5:1 D5:.75 E5:1/8 F#5:1/8";
const BRIDGE: &str = "G5:.5 G4:.25 G4:.25 B4:1/3 G4:1/3 B4:1/3 | D5:1 D4:.5 E4:.25 F#4:.25";
const TRIO: &str = "G4:1 G4:1 | G4:1 D4:1 | D4:1.5 D4:.5 | G4:1 G4:1 | A4:1 D4:1 | B4:1 B4:1 | \
    B4:1.5 A4:.5 | G4:1 B4:1 | D5:1.5 C5:.5 | B4:1 D4:1 | D4:1.5 D4:.5 | G4:1 G4:1 | \
    A4:1 D4:1 | B4:1 B4:1 | A4:1.5 A4:.5 | D5:1 F#4:1 | G4:1 E4:1 | \
    D4:.5 D4:.25 D4:.25 D4:.5 D4:.5";
const TRIO2: &str = "D4:1.5 A4:.5 | A4:1 G4:1 | G4:1.5 F#4:.5 | F#4:2 | D4:1.5 C5:.5 | \
    C5:1 B4:1 | B4:1.5 A4:.5 | A4:2 | B4:1 D5:1 | C5:1.5 B4:.5 | A4:1 C5:1 | B4:2";
const TRIO2_END1: &str = "A4:1 C5:.5 A4:.5 | G4:1 G4:1 | A4:1.5 A4:.5 | B4:2";
const TRIO2_END2: &str = "A4:1 C5:.5 A4:.5 | G4:1 B4:1 | D5:1.5 F#4:.5 | G4:.5 G5:.25 G5:.25 G5:1";

#[derive(Clone, Copy)]
enum Q {
    Maj,
    Min,
    Dom,
}

/// One chord a bar, as roots in D (pitch classes) and qualities.
type Chords = &'static [(u8, Q)];
const D: (u8, Q) = (2, Q::Maj);
const A7: (u8, Q) = (9, Q::Dom);
const G: (u8, Q) = (7, Q::Maj);
const D7: (u8, Q) = (2, Q::Dom);
const EM: (u8, Q) = (4, Q::Min);
const C: (u8, Q) = (0, Q::Maj);

const A_CHORDS: Chords = &[D, D, A7, D, D, D, A7, D];
const B_CHORDS: Chords = &[D, A7, A7, A7, A7, D, D, A7];
const BRIDGE_CHORDS: Chords = &[D, G, D7];
const TRIO_CHORDS: Chords = &[G, G, D7, G, D7, G, G, EM, D7, G, D7, G, D7, G, A7, D, C, D7];
const TRIO2_CHORDS: Chords = &[D, A7, D, D, D7, G, G, D7, G, C, D7, G];
const END1_CHORDS: Chords = &[D7, C, D7, G];
const END2_CHORDS: Chords = &[D7, G, D7, G];

/// A note: start and length in ticks, and its pitch, already in D♭.
#[derive(Clone, Copy)]
struct Note {
    tick: usize,
    len: usize,
    pitch: u8,
}

fn parse(text: &str, at: usize) -> (Vec<Note>, usize) {
    let mut t = at;
    let mut out = Vec::new();
    for tok in text.split_whitespace().filter(|t| *t != "|") {
        let (name, len) = tok.split_once(':').expect("note:length");
        let q: f32 = match len.split_once('/') {
            Some((a, b)) => a.parse::<f32>().unwrap() / b.parse::<f32>().unwrap(),
            None => len.parse().unwrap(),
        };
        let ticks = (q * TPQ as f32).round() as usize;
        if name != "r" {
            out.push(Note {
                tick: t,
                len: ticks,
                pitch: (pitch(name) as i8 + KEY) as u8,
            });
        }
        t += ticks;
    }
    (out, t - at)
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Stage {
    /// the chip alone
    Chip,
    /// a second pulse on the afterbeats
    Chip2,
    /// the band's drums take over
    Drums,
    /// tuba, clarinets and the Schellenbaum
    Hand,
    /// the band alone, softly
    Band,
    /// everyone
    Full,
}

struct Bar {
    row: usize,
    chord: (u8, Q),
    stage: Stage,
    /// the bar's place in its section, and whether it ends the section
    k: usize,
    closes: bool,
}

fn section(
    t: &mut Tl,
    bars: &mut Vec<Bar>,
    tick: &mut usize,
    text: &str,
    chords: &[(u8, Q)],
    stage: Stage,
) -> Vec<Note> {
    let (notes, len) = parse(text, *tick);
    assert_eq!(len, chords.len() * 2 * TPQ, "{text:.30}");
    t.cuts.push(*tick / ROW);
    for (k, &chord) in chords.iter().enumerate() {
        bars.push(Bar {
            row: *tick / ROW + k * BAR,
            chord,
            stage,
            k,
            closes: k + 1 == chords.len(),
        });
    }
    *tick += len;
    notes
}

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

    fn fx(&mut self, row: usize, ch: usize, effect: u8, param: u8) {
        let c = self.cell(row, ch);
        c.effect = effect - b'A' + 1;
        c.param = param;
    }

    fn hit(&mut self, row: usize, ch: usize, inst: u8, vol: u8) {
        self.note(row, ch, 61, inst, vol);
    }

    /// The tune on one channel: `staccato` cuts each note to half its length.
    fn tune(
        &mut self,
        notes: &[Note],
        ch: usize,
        inst: u8,
        vol: u8,
        transpose: i8,
        staccato: bool,
    ) {
        for (i, nt) in notes.iter().enumerate() {
            let row = nt.tick / ROW;
            self.note(row, ch, (nt.pitch as i8 + transpose) as u8, inst, vol);
            if nt.tick % ROW != 0 {
                self.fx(row, ch, b'S', 0xD0 | (nt.tick % ROW) as u8);
            }
            let end = nt.tick + nt.len;
            let next = notes.get(i + 1).map_or(usize::MAX, |x| x.tick);
            if staccato && nt.len >= 2 * ROW {
                self.note(row + nt.len / ROW / 2, ch, NOTE_OFF, 0, VOL_NONE);
            } else if staccato && nt.tick % ROW == 0 {
                self.fx(row, ch, b'S', 0xC4);
            } else if next > end && end % ROW == 0 {
                self.note(end / ROW, ch, NOTE_OFF, 0, VOL_NONE);
            }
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

// instruments (1-based)
const CHIP_LEAD: u8 = 1;
const CHIP_PULSE: u8 = 2;
const CHIP_TRI: u8 = 3;
const CHIP_KICK: u8 = 4;
const CHIP_SNARE: u8 = 5;
const CHIP_HAT: u8 = 6;
const PICCOLO: u8 = 7;
const CLARINETS: u8 = 8;
const TRUMPETS: u8 = 9;
const HORNS: u8 = 10;
const TROMBONES: u8 = 11;
const TUBA: u8 = 12;
const GLOCK: u8 = 13;
const SNARE: u8 = 14;
const BASS_DRUM: u8 = 15;
const CYMBALS: u8 = 16;
const SCHELLENBAUM: u8 = 17;

const CH_LEAD: usize = 0;
const CH_PULSE: usize = 1;
const CH_TRI: usize = 2;
const CH_KICK: usize = 3;
const CH_NOISE: usize = 4;
const CH_PICCOLO: usize = 5;
const CH_CLAR: usize = 6;
const CH_TPT: usize = 7;
const CH_TBN: usize = 8;
const CH_HORN: usize = 9; // 9, 10
const CH_TUBA: usize = 11;
const CH_GLOCK: usize = 12;
const CH_SNARE: usize = 13;
const CH_BD: usize = 14;
const CH_CYM: usize = 15;
const CH_SCHELL: usize = 16;
const CHANNELS: usize = 17;

fn tones(chord: (u8, Q)) -> Vec<u8> {
    let (root, q) = chord;
    let iv: &[u8] = match q {
        Q::Maj => &[0, 4, 7],
        Q::Min => &[0, 3, 7],
        Q::Dom => &[0, 4, 7, 10],
    };
    iv.iter()
        .map(|i| ((root + i) as i8 + KEY).rem_euclid(12) as u8)
        .collect()
}

/// The lowest note of pitch class `pc` at or above `low`.
fn above(pc: u8, low: u8) -> u8 {
    (low..low + 12).find(|m| (m - 1) % 12 == pc).unwrap()
}

pub fn demo_song() -> Song {
    let mut song = Song::new();
    song.name = "Preußens Gloria (Piefke)".into();
    song.tempo = 112;
    song.speed = 6;
    song.mix_volume = 1.1;
    song.set_channels(CHANNELS);
    super::demo::name_channels(
        &mut song,
        &[
            (CH_LEAD, "Pulse 1"),
            (CH_PULSE, "Pulse 2"),
            (CH_TRI, "Triangle"),
            (CH_KICK, "Chip Kick"),
            (CH_NOISE, "Noise"),
            (CH_PICCOLO, "Piccolo"),
            (CH_CLAR, "Clarinets"),
            (CH_TPT, "Trumpets"),
            (CH_TBN, "Trombones"),
            (CH_HORN, "Horn"),
            (CH_TUBA, "Tuba"),
            (CH_GLOCK, "Lyra"),
            (CH_SNARE, "Snare"),
            (CH_BD, "Bass Drum"),
            (CH_CYM, "Cymbals"),
            (CH_SCHELL, "Schellenbaum"),
        ],
    );
    song.instruments = vec![
        nes::vibrato_lead(),
        nes::pulse_12(),
        nes::triangle(),
        nes::kick(),
        nes::snare(),
        nes::hat(),
        marching::piccolo(),
        marching::clarinets(),
        orchestral::trumpets(),
        orchestral::french_horns(),
        marching::trombones(),
        marching::tuba(),
        fac::glockenspiel(),
        marching::field_snare(),
        marching::bass_drum(),
        marching::clash_cymbals(),
        marching::schellenbaum(),
    ];
    for (i, r) in [
        (PICCOLO, 0.3),
        (CLARINETS, 0.3),
        (TRUMPETS, 0.3),
        (HORNS, 0.35),
        (TROMBONES, 0.3),
        (TUBA, 0.2),
        (GLOCK, 0.3),
        (SNARE, 0.2),
        (BASS_DRUM, 0.2),
        (CYMBALS, 0.3),
        (SCHELLENBAUM, 0.3),
    ] {
        song.instruments[i as usize - 1].reverb_send = r;
    }
    song.fx = crate::engine::fx::FxSettings {
        reverb_size: 0.7,
        reverb_damp: 0.5,
        reverb_level: 0.6,
        ..Default::default()
    };
    for (ch, pan) in [
        (CH_PULSE, 0.2),
        (CH_PICCOLO, 0.3),
        (CH_CLAR, -0.25),
        (CH_TPT, 0.15),
        (CH_TBN, -0.15),
        (CH_HORN, -0.4),
        (CH_HORN + 1, 0.4),
        (CH_GLOCK, 0.35),
        (CH_SNARE, -0.1),
        (CH_CYM, 0.2),
        (CH_SCHELL, -0.3),
    ] {
        song.channel_settings[ch].pan = pan;
    }

    let mut t = Tl {
        rows: Vec::new(),
        cuts: Vec::new(),
    };
    let mut bars: Vec<Bar> = Vec::new();
    let mut tick = 0;
    // two bars of chip drums, and the pickup
    let intro = 2 * BAR;
    for r in (0..intro).step_by(2) {
        t.hit(
            r,
            CH_NOISE,
            if r % 4 == 2 { CHIP_SNARE } else { CHIP_HAT },
            if r % 4 == 2 { 50 } else { 34 },
        );
        if r % 4 == 0 {
            t.hit(r, CH_KICK, CHIP_KICK, 52);
        }
    }
    tick += intro * ROW;
    t.cuts.push(0);
    let (pickup, _) = parse(PICKUP, tick - TPQ / 2);

    let a1 = section(
        &mut t,
        &mut bars,
        &mut tick,
        &format!("{A_BODY} | {A_END}"),
        A_CHORDS,
        Stage::Chip,
    );
    let a2 = section(
        &mut t,
        &mut bars,
        &mut tick,
        A_BODY,
        &A_CHORDS[..7],
        Stage::Chip2,
    );
    let b1 = section(&mut t, &mut bars, &mut tick, B, B_CHORDS, Stage::Drums);
    let b2 = section(&mut t, &mut bars, &mut tick, B, B_CHORDS, Stage::Hand);
    let bridge = section(
        &mut t,
        &mut bars,
        &mut tick,
        &format!("{B_END} | {BRIDGE}"),
        BRIDGE_CHORDS,
        Stage::Band,
    );
    let trio = section(&mut t, &mut bars, &mut tick, TRIO, TRIO_CHORDS, Stage::Band);
    let trio2 = section(
        &mut t,
        &mut bars,
        &mut tick,
        &format!("{TRIO2} | {TRIO2_END1}"),
        &[TRIO2_CHORDS, END1_CHORDS].concat(),
        Stage::Full,
    );
    let trio3 = section(
        &mut t,
        &mut bars,
        &mut tick,
        &format!("{TRIO2} | {TRIO2_END2}"),
        &[TRIO2_CHORDS, END2_CHORDS].concat(),
        Stage::Full,
    );
    let end = tick / ROW;

    // the tune
    let chip_tune: Vec<Note> = [&pickup[..], &a1, &a2, &b1, &b2].concat();
    t.tune(&chip_tune, CH_LEAD, CHIP_LEAD, 54, 0, true);
    t.tune(&b2, CH_CLAR, CLARINETS, 40, 0, true);
    t.tune(&bridge, CH_TPT, TRUMPETS, 50, 0, true);
    t.tune(&bridge, CH_CLAR, CLARINETS, 40, 12, true);
    t.tune(&trio, CH_CLAR, CLARINETS, 44, 12, false);
    t.tune(&trio, CH_HORN, HORNS, 36, 0, false);
    t.tune(&trio, CH_GLOCK, GLOCK, 46, 24, false);
    for part in [&trio2, &trio3] {
        t.tune(part, CH_TPT, TRUMPETS, 52, 12, false);
        t.tune(part, CH_TBN, TROMBONES, 46, 0, false);
        t.tune(part, CH_CLAR, CLARINETS, 44, 12, false);
        t.tune(part, CH_PICCOLO, PICCOLO, 40, 24, false);
        t.tune(part, CH_GLOCK, GLOCK, 48, 24, false);
    }

    // accompaniment, bar by bar
    for (i, bar) in bars.iter().enumerate() {
        let r = bar.row;
        let ch = tones(bar.chord);
        let root = above(ch[0], 37);
        let fifth = above(ch[2], 37);
        let fifth = if fifth > root + 4 { fifth - 12 } else { fifth };
        let upper: Vec<u8> = ch[1..].iter().map(|&pc| above(pc, 63)).collect();
        let (a, b) = (upper[0], *upper.last().unwrap());
        let phrase_end = bar.closes || bar.k % 4 == 3;
        let trio_hit =
            bar.stage == Stage::Band && i + 1 < bars.len() && bars[i + 1].stage == Stage::Full;
        let last = i + 1 == bars.len();
        match bar.stage {
            Stage::Chip | Stage::Chip2 | Stage::Drums => {
                t.note(r, CH_TRI, root, CHIP_TRI, 40);
                t.note(r + 2, CH_TRI, NOTE_OFF, 0, VOL_NONE);
                t.note(r + 4, CH_TRI, fifth, CHIP_TRI, 40);
                t.note(r + 6, CH_TRI, NOTE_OFF, 0, VOL_NONE);
            }
            _ => {}
        }
        if bar.stage >= Stage::Chip2 && bar.stage <= Stage::Hand {
            t.note(r + 2, CH_PULSE, a, CHIP_PULSE, 30);
            t.fx(r + 2, CH_PULSE, b'S', 0xC3);
            t.note(r + 6, CH_PULSE, b, CHIP_PULSE, 30);
            t.fx(r + 6, CH_PULSE, b'S', 0xC3);
        }
        if bar.stage <= Stage::Chip2 {
            t.hit(r, CH_KICK, CHIP_KICK, 52);
            t.hit(r + 4, CH_KICK, CHIP_KICK, 48);
            for k in (0..BAR).step_by(2) {
                let snare = k % 4 == 2;
                t.hit(
                    r + k,
                    CH_NOISE,
                    if snare { CHIP_SNARE } else { CHIP_HAT },
                    if snare { 48 } else { 32 },
                );
            }
            if phrase_end {
                t.hit(r + 7, CH_NOISE, CHIP_SNARE, 40);
            }
        }
        if bar.stage >= Stage::Hand {
            let vol = if bar.stage == Stage::Full { 56 } else { 50 };
            t.note(r, CH_TUBA, root, TUBA, vol);
            t.note(r + 3, CH_TUBA, NOTE_OFF, 0, VOL_NONE);
            t.note(r + 4, CH_TUBA, fifth, TUBA, vol - 4);
            t.note(r + 7, CH_TUBA, NOTE_OFF, 0, VOL_NONE);
        }
        if bar.stage >= Stage::Band {
            let horn_tune = bar.stage == Stage::Band && r >= trio[0].tick / ROW;
            for (k, m) in [(0, a), (1, b)] {
                if horn_tune && k == 0 {
                    continue;
                }
                for off in [2, 6] {
                    t.note(
                        r + off,
                        CH_HORN + k,
                        m,
                        HORNS,
                        if bar.stage == Stage::Full { 34 } else { 28 },
                    );
                    t.note(r + off + 1, CH_HORN + k, NOTE_OFF, 0, VOL_NONE);
                }
            }
        }
        if bar.stage >= Stage::Drums {
            let full = bar.stage == Stage::Full;
            t.hit(r, CH_BD, BASS_DRUM, if full { 50 } else { 44 });
            t.hit(r + 4, CH_BD, BASS_DRUM, if full { 46 } else { 40 });
            if phrase_end && !last {
                for k in 4..8 {
                    t.hit(r + k, CH_SNARE, SNARE, 30 + 4 * (k as u8 - 4));
                    t.fx(r + k, CH_SNARE, b'Q', 0x03);
                }
                t.hit(r, CH_SNARE, SNARE, 50);
            } else {
                for (k, v) in [(0, 50), (2, 34), (3, 30), (4, 44), (6, 34)] {
                    t.hit(r + k, CH_SNARE, SNARE, if full { v + 4 } else { v });
                }
            }
        }
        if bar.stage >= Stage::Hand {
            let vol = if bar.stage == Stage::Full { 46 } else { 42 };
            t.hit(r, CH_SCHELL, SCHELLENBAUM, vol);
            t.hit(r + 4, CH_SCHELL, SCHELLENBAUM, vol - 6);
            if bar.stage == Stage::Full {
                t.hit(r + 2, CH_SCHELL, SCHELLENBAUM, vol - 16);
                t.hit(r + 6, CH_SCHELL, SCHELLENBAUM, vol - 16);
            }
        }
        if bar.stage >= Stage::Band && (bar.k % 4 == 0 || bar.stage == Stage::Full) {
            t.hit(
                r,
                CH_CYM,
                CYMBALS,
                if bar.stage == Stage::Full { 54 } else { 50 },
            );
        }
        if trio_hit {
            t.hit(r + 4, CH_CYM, CYMBALS, 60);
        }
    }

    // the band's first entry: a clash on the bridge
    let bridge_row = bridge[0].tick / ROW;
    t.hit(bridge_row, CH_CYM, CYMBALS, 62);
    // the chip leaves after its last afterbeat
    let band_row = bridge_row;
    for ch in [CH_LEAD, CH_PULSE, CH_TRI, CH_KICK, CH_NOISE] {
        t.note(band_row, ch, NOTE_OFF, 0, VOL_NONE);
    }

    // the final chord: G♭ on the last beat, held, then released
    let fin = end - 4;
    for (ch, inst, m, v) in [
        (CH_TUBA, TUBA, above(6, 37), 60),
        (CH_HORN, HORNS, above(10, 63), 40),
        (CH_HORN + 1, HORNS, above(1, 63), 40),
    ] {
        t.note(fin, ch, m, inst, v);
    }
    t.hit(fin, CH_BD, BASS_DRUM, 62);
    t.hit(fin, CH_CYM, CYMBALS, 64);
    t.hit(fin, CH_SCHELL, SCHELLENBAUM, 50);
    let out = end + 4;
    for ch in [
        CH_TUBA,
        CH_HORN,
        CH_HORN + 1,
        CH_TPT,
        CH_TBN,
        CH_CLAR,
        CH_PICCOLO,
        CH_GLOCK,
    ] {
        t.note(out, ch, NOTE_OFF, 0, VOL_NONE);
    }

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
    fn renders_cleanly() {
        let song = demo_song();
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
            "Preußens Gloria: {secs:.1}s peak {peak:.2} rms per 10s: {}",
            rms.join(" ")
        );
        assert!(peak > 0.3 && peak <= 1.0, "peak {peak}");
    }
}
