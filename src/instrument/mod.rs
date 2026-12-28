//! Instrument definitions: sample, analog subtractive synth, 4-op FM synth, MIDI out.

pub mod ambient;
pub mod classic;
pub mod classic2;
pub mod dnb;
pub mod drum;
pub mod dubstep;
pub mod ebm;
pub mod envelope;
pub mod factory;
pub mod hardcore;
pub mod house;
pub mod italo;
pub mod jungle;
pub mod library;
pub mod machines;
pub mod marching;
pub mod nes;
pub mod orchestral;
pub mod params;
pub mod presets;
pub mod sample;
pub mod synthwave;
pub mod trance;
pub mod trap;
pub mod wavetable;

use serde::{Deserialize, Serialize};

pub use envelope::Adsr;
#[cfg(test)]
pub use sample::SampleData;
pub use sample::{LoopMode, SampleInst};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Nna {
    /// Previous note is cut immediately (with a short de-click fade).
    Cut,
    /// Previous note goes into its release phase.
    #[default]
    Off,
    /// Previous note keeps playing.
    Continue,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Instrument {
    pub name: String,
    /// 0.0..=1.0
    pub volume: f32,
    /// -1.0..=1.0
    pub pan: f32,
    pub nna: Nna,
    /// Semitone transpose applied to every note.
    pub transpose: i8,
    /// Send levels to the song's delay and reverb (0..1).
    pub delay_send: f32,
    pub reverb_send: f32,
    /// Seconds for a new note to slide from the channel's previous note (0 = off).
    pub glide: f32,
    /// A new note while the previous one still sounds only changes the pitch (gliding if
    /// `glide` is set), without restarting the envelopes: TB-303 slides, 808 glides.
    pub legato: bool,
    /// How far the song's sidechain duck lowers this instrument, 0..1 (see `FxSettings`).
    pub duck: f32,
    /// Bitcrusher: output resolution in bits (16 = off) and the rate it is resampled at, in Hz
    /// (`CRUSH_OFF` and above = off), held between samples like a cheap sampler.
    pub crush_bits: u8,
    pub crush_rate: f32,
    pub kind: InstrumentKind,
}

/// `crush_rate` at or above this leaves the sound alone.
pub const CRUSH_OFF: f32 = 44100.0;

impl Instrument {
    /// Whether the bitcrusher changes the sound: (quantizer step, held fraction per sample).
    pub fn crush(&self, sr: f32) -> Option<(f32, f32)> {
        let bits = self.crush_bits.clamp(1, 16);
        let step = if bits < 16 {
            2.0 / (1u32 << bits) as f32
        } else {
            0.0
        };
        let rate = if self.crush_rate < CRUSH_OFF {
            (self.crush_rate.max(50.0) / sr).min(1.0)
        } else {
            1.0
        };
        (step > 0.0 || rate < 1.0).then_some((step, rate))
    }
}

impl Default for Instrument {
    fn default() -> Self {
        Instrument {
            name: String::new(),
            volume: 0.8,
            pan: 0.0,
            nna: Nna::Off,
            transpose: 0,
            delay_send: 0.0,
            reverb_send: 0.0,
            glide: 0.0,
            legato: false,
            duck: 0.0,
            crush_bits: 16,
            crush_rate: CRUSH_OFF,
            kind: InstrumentKind::Empty,
        }
    }
}

impl Instrument {
    pub fn new(name: &str, kind: InstrumentKind) -> Self {
        Instrument {
            name: name.into(),
            kind,
            ..Default::default()
        }
    }

    pub fn type_tag(&self) -> &'static str {
        self.kind.tag()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub enum InstrumentKind {
    #[default]
    Empty,
    Sample(SampleInst),
    Analog(Analog),
    Fm(Fm),
    Drum(drum::Drum),
    MidiOut(MidiOut),
}

impl InstrumentKind {
    pub fn tag(&self) -> &'static str {
        match self {
            InstrumentKind::Empty => "---",
            InstrumentKind::Sample(_) => "SMP",
            InstrumentKind::Analog(_) => "ANA",
            InstrumentKind::Fm(_) => "FM6",
            InstrumentKind::Drum(_) => "DRM",
            InstrumentKind::MidiOut(_) => "MID",
        }
    }

    pub const TYPE_NAMES: [&'static str; 6] =
        ["Empty", "Sample", "Analog", "FM", "Drum", "MIDI Out"];

    pub fn type_index(&self) -> usize {
        match self {
            InstrumentKind::Empty => 0,
            InstrumentKind::Sample(_) => 1,
            InstrumentKind::Analog(_) => 2,
            InstrumentKind::Fm(_) => 3,
            InstrumentKind::Drum(_) => 4,
            InstrumentKind::MidiOut(_) => 5,
        }
    }

    pub fn from_type_index(i: usize) -> Self {
        match i {
            1 => InstrumentKind::Sample(SampleInst::default()),
            2 => InstrumentKind::Analog(Analog::default()),
            3 => InstrumentKind::Fm(Fm::default()),
            4 => InstrumentKind::Drum(drum::Drum::default()),
            5 => InstrumentKind::MidiOut(MidiOut::default()),
            _ => InstrumentKind::Empty,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wave {
    Saw,
    Square,
    Triangle,
    Sine,
    Noise,
    /// Scans a wavetable bank (`Analog::wavetable`) at `Analog::wt_pos`.
    Table,
}

impl Wave {
    pub const ALL: [Wave; 6] = [
        Wave::Saw,
        Wave::Square,
        Wave::Triangle,
        Wave::Sine,
        Wave::Noise,
        Wave::Table,
    ];
    pub const NAMES: [&'static str; 6] =
        ["Saw", "Square", "Triangle", "Sine", "Noise", "Wavetable"];
    pub fn index(self) -> usize {
        Wave::ALL.iter().position(|w| *w == self).unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterType {
    LowPass,
    HighPass,
    BandPass,
    Off,
    /// Two cascaded stages: steeper, "ladder"-like slope.
    LowPass24,
    /// Two parallel band-passes at vowel formants (A–E–I–O–U, set by `vowel`): a talking,
    /// vocoder-like tone. Filter envelope, LFO and Zxx move through the vowels.
    Formant,
}

impl FilterType {
    pub const ALL: [FilterType; 6] = [
        FilterType::LowPass,
        FilterType::LowPass24,
        FilterType::HighPass,
        FilterType::BandPass,
        FilterType::Formant,
        FilterType::Off,
    ];
    pub const NAMES: [&'static str; 6] = [
        "Low-pass 12",
        "Low-pass 24",
        "High-pass",
        "Band-pass",
        "Formant",
        "Off",
    ];
    pub fn index(self) -> usize {
        FilterType::ALL.iter().position(|w| *w == self).unwrap_or(0)
    }
}

/// LFO waveform.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LfoShape {
    #[default]
    Sine,
    Triangle,
    SawUp,
    SawDown,
    Square,
    /// A new random level each cycle.
    SampleHold,
}

impl LfoShape {
    pub const ALL: [LfoShape; 6] = [
        LfoShape::Sine,
        LfoShape::Triangle,
        LfoShape::SawUp,
        LfoShape::SawDown,
        LfoShape::Square,
        LfoShape::SampleHold,
    ];
    pub const NAMES: [&'static str; 6] = [
        "Sine",
        "Triangle",
        "Saw up",
        "Saw down",
        "Square",
        "Sample & hold",
    ];
    pub fn index(self) -> usize {
        LfoShape::ALL.iter().position(|w| *w == self).unwrap_or(0)
    }

    /// The waveform at `phase` (0..1), in -1..1; all but saws and S&H start at 0 rising, like
    /// a sine. Sample & hold is the caller's held value (`held`).
    pub fn value(self, phase: f32, held: f32) -> f32 {
        match self {
            LfoShape::Sine => (phase * std::f32::consts::TAU).sin(),
            LfoShape::Triangle => 1.0 - 4.0 * ((phase + 0.25).fract() - 0.5).abs(),
            LfoShape::SawUp => 2.0 * phase - 1.0,
            LfoShape::SawDown => 1.0 - 2.0 * phase,
            LfoShape::Square => {
                if phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            LfoShape::SampleHold => held,
        }
    }
}

/// Tempo-synced LFO lengths: (name, length in rows), with four rows to a beat. Index 0 is
/// "Off": the LFO runs at `lfo_rate` Hz.
pub const LFO_SYNC: [(&str, f32); 15] = [
    ("Off", 0.0),
    ("1/32", 0.5),
    ("1/16T", 2.0 / 3.0),
    ("1/16", 1.0),
    ("1/8T", 4.0 / 3.0),
    ("1/16.", 1.5),
    ("1/8", 2.0),
    ("1/4T", 8.0 / 3.0),
    ("1/8.", 3.0),
    ("1/4", 4.0),
    ("1/4.", 6.0),
    ("1/2", 8.0),
    ("1/1", 16.0),
    ("2 bars", 32.0),
    ("4 bars", 64.0),
];

pub const LFO_SYNC_NAMES: [&str; 15] = {
    let mut v = [""; 15];
    let mut i = 0;
    while i < 15 {
        v[i] = LFO_SYNC[i].0;
        i += 1;
    }
    v
};

/// Two-oscillator subtractive "analog" synth.
/// Subharmonic oscillators per analog voice.
pub const SUBHARMS: usize = 4;

/// `#[serde(default)]` lets songs saved before a field existed still load.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Analog {
    pub osc1: Wave,
    pub osc2: Wave,
    /// osc2 transpose in semitones
    pub osc2_semi: f32,
    /// osc2 detune in cents
    pub osc2_detune: f32,
    /// 0 = only osc1, 1 = only osc2
    pub osc_mix: f32,
    /// pulse width for square waves, 0.05..0.95
    pub pulse_width: f32,
    pub sub_level: f32,
    /// Subharmonics, as on the Trautonium and the Subharchord: up to four tones at osc 1's
    /// frequency divided by a whole number (`subharm_div`, 1..=16), in osc 1's waveform and
    /// locked to it, each with its own level. Divisors 2, 3, 4, 5 give the undertone series
    /// an octave, a twelfth, two octaves and two octaves and a major third down.
    pub subharm_div: [u8; SUBHARMS],
    pub subharm: [f32; SUBHARMS],
    pub noise_level: f32,
    /// pre-filter saturation 0..1
    pub drive: f32,
    pub filter: FilterType,
    pub cutoff: f32,
    /// 0..1
    pub resonance: f32,
    /// filter envelope depth in octaves (-8..8)
    pub filter_env_amount: f32,
    /// 0..1, how much cutoff follows the keyboard
    pub key_track: f32,
    pub amp_env: Adsr,
    pub filter_env: Adsr,
    /// semitones of pitch drop at note start (positive = start higher)
    pub pitch_env_amount: f32,
    pub pitch_env_decay: f32,
    pub lfo_rate: f32,
    pub lfo_pitch: f32,
    pub lfo_cutoff: f32,
    pub lfo_pw: f32,
    /// 0..1, velocity → amplitude sensitivity
    pub vel_sens: f32,
    /// Stacked oscillator pairs per note (1..=7).
    pub unison: u8,
    /// Total detune spread across the unison voices, in cents.
    pub unison_detune: f32,
    /// 0..1, how far unison voices are panned apart.
    pub stereo_spread: f32,
    /// Hard-sync osc2 to osc1.
    pub sync: bool,
    /// Filter envelope → osc2 pitch, in semitones (the classic sync sweep).
    pub osc2_env: f32,
    /// Built-in 6-stage stereo phaser: depth (0 = off) and sweep rate in Hz.
    pub phaser: f32,
    pub phaser_rate: f32,
    /// Formant filter vowel: 0 = A, 1 = E, 2 = I, 3 = O, 4 = U (fractions morph).
    pub vowel: f32,
    /// Cross-modulation: osc2 frequency-modulates osc1 at audio rate (0..1), for the
    /// clangorous bells and growls of 80s poly synths.
    pub cross_mod: f32,
    /// SID-style ring modulation (0..1): osc1 is multiplied by the sign of osc2's square, so
    /// the two pitches give a metallic, inharmonic tone. Best with osc1 on triangle.
    #[serde(default)]
    pub ring: f32,
    /// Seconds for the noise to fall 60 dB (0 = steady): a burst at the note start, for
    /// C64-style drums that open with noise and fall to a pitched tone.
    #[serde(default)]
    pub noise_decay: f32,
    /// Non-resonant high-pass after the main filter, in Hz (20 = off). Thins pads and strings.
    pub hpf: f32,
    /// Juno-style stereo chorus: mix (0 = off, 1 = dry and wet equal) and sweep rate in Hz
    /// (0.5 is like chorus I, 0.83 like chorus II).
    pub chorus: f32,
    pub chorus_rate: f32,
    /// Seconds for the LFO to fade in after the note starts (0 = at once): delayed vibrato.
    pub lfo_delay: f32,
    /// Wavetable bank for oscillators set to `Wave::Table` (see `wavetable::NAMES`).
    pub wavetable: u8,
    /// Position through the bank, 0..1; the filter envelope (`wt_env`, -1..1) and the LFO
    /// (`wt_lfo`) move it.
    pub wt_pos: f32,
    pub wt_env: f32,
    pub wt_lfo: f32,
    pub lfo_shape: LfoShape,
    /// Index into `LFO_SYNC`: 0 = free at `lfo_rate`, otherwise a note length at the song tempo.
    pub lfo_sync: u8,
    /// Restart the LFO with each note (the default). Off, it follows the song position: synced
    /// LFOs stay on the beat grid and every voice moves together.
    pub lfo_retrig: bool,
    /// LFO → amplitude, 0..1: tremolo, or with a synced square a trance gate.
    pub lfo_amp: f32,
}

impl Analog {
    /// LFO frequency in Hz, given the length of a row in seconds.
    pub fn lfo_hz(&self, row_secs: f32) -> f32 {
        match LFO_SYNC.get(self.lfo_sync as usize) {
            Some(&(_, rows)) if rows > 0.0 => 1.0 / (rows * row_secs.max(1e-4)),
            _ => self.lfo_rate,
        }
    }

    pub fn uses_lfo(&self) -> bool {
        self.lfo_pitch != 0.0
            || self.lfo_cutoff != 0.0
            || self.lfo_pw != 0.0
            || self.lfo_amp != 0.0
            || (self.wt_lfo != 0.0 && (self.osc1 == Wave::Table || self.osc2 == Wave::Table))
    }
}

pub const MAX_UNISON: usize = 7;

impl Default for Analog {
    fn default() -> Self {
        Analog {
            osc1: Wave::Saw,
            osc2: Wave::Square,
            osc2_semi: 0.0,
            osc2_detune: 7.0,
            osc_mix: 0.5,
            pulse_width: 0.5,
            sub_level: 0.0,
            subharm_div: [2, 3, 4, 5],
            subharm: [0.0; SUBHARMS],
            noise_level: 0.0,
            drive: 0.0,
            filter: FilterType::LowPass,
            cutoff: 2000.0,
            resonance: 0.3,
            filter_env_amount: 2.0,
            key_track: 0.5,
            amp_env: Adsr::new(0.005, 0.3, 0.7, 0.3),
            filter_env: Adsr::new(0.005, 0.4, 0.2, 0.3),
            pitch_env_amount: 0.0,
            pitch_env_decay: 0.05,
            lfo_rate: 5.0,
            lfo_pitch: 0.0,
            lfo_cutoff: 0.0,
            lfo_pw: 0.0,
            vel_sens: 0.5,
            unison: 1,
            unison_detune: 0.0,
            stereo_spread: 0.0,
            sync: false,
            osc2_env: 0.0,
            phaser: 0.0,
            phaser_rate: 0.3,
            vowel: 0.0,
            cross_mod: 0.0,
            ring: 0.0,
            noise_decay: 0.0,
            hpf: 20.0,
            chorus: 0.0,
            chorus_rate: 0.5,
            lfo_delay: 0.0,
            wavetable: 0,
            wt_pos: 0.0,
            wt_env: 0.0,
            wt_lfo: 0.0,
            lfo_shape: LfoShape::Sine,
            lfo_sync: 0,
            lfo_retrig: true,
            lfo_amp: 0.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FmOp {
    /// frequency ratio relative to note
    pub ratio: f32,
    /// detune in cents
    pub detune: f32,
    /// output level 0..1
    pub level: f32,
    pub env: Adsr,
    /// velocity sensitivity 0..1
    pub vel_sens: f32,
}

impl Default for FmOp {
    fn default() -> Self {
        FmOp {
            ratio: 1.0,
            detune: 0.0,
            level: 0.5,
            env: Adsr::new(0.002, 0.5, 0.6, 0.3),
            vel_sens: 0.5,
        }
    }
}

pub const FM_OPS: usize = 6;

/// Six-operator FM synth. Algorithms 1–8 are four-operator ones (ops 1–4, modulation flowing
/// from op 1 down to op 4; feedback on op 1). Algorithms 9–40 are the 32 DX7 algorithms with
/// the DX7's own numbering: op 1 is a carrier, modulation flows down from op 6.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fm {
    /// 0..FM_ALGORITHMS.len()
    pub algorithm: u8,
    /// feedback 0..1, on the operator the algorithm names
    pub feedback: f32,
    /// Songs saved before there were six operators have four; the rest start as defaults.
    #[serde(deserialize_with = "ops_from_list")]
    pub ops: [FmOp; FM_OPS],
}

fn ops_from_list<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[FmOp; FM_OPS], D::Error> {
    struct Ops;
    impl<'de> serde::de::Visitor<'de> for Ops {
        type Value = [FmOp; FM_OPS];
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(f, "1 to {FM_OPS} FM operators")
        }
        fn visit_seq<A: serde::de::SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> Result<Self::Value, A::Error> {
            let mut ops: [FmOp; FM_OPS] = Default::default();
            let mut count = 0;
            while count < FM_OPS {
                match seq.next_element()? {
                    Some(op) => ops[count] = op,
                    None => break,
                }
                count += 1;
            }
            if count == 0 {
                return Err(serde::de::Error::invalid_length(0, &self));
            }
            Ok(ops)
        }
    }
    // written as a tuple; songs from before six operators hold four
    d.deserialize_tuple(FM_OPS, Ops)
}

/// The first DX7 algorithm's index: DX7 algorithm `n` (1..=32) is `FM_DX7 + n - 1`.
pub const FM_DX7: u8 = 8;

pub const FM_ALGORITHMS: [&str; 40] = [
    "1>2>3>4",
    "(1+2)>3>4",
    "(1+(2>3))>4",
    "((1>2)+3)>4",
    "(1>2)+(3>4)",
    "1>(2,3,4)",
    "(1>2)+3+4",
    "1+2+3+4",
    "DX7 1: 2>1 6>5>4>3 fb6",
    "DX7 2: 2>1 6>5>4>3 fb2",
    "DX7 3: 3>2>1 6>5>4 fb6",
    "DX7 4: 3>2>1 6>5>4 fb4>6",
    "DX7 5: 2>1 4>3 6>5 fb6",
    "DX7 6: 2>1 4>3 6>5 fb5>6",
    "DX7 7: 2>1 (4+6>5)>3 fb6",
    "DX7 8: 2>1 (4+6>5)>3 fb4",
    "DX7 9: 2>1 (4+6>5)>3 fb2",
    "DX7 10: 3>2>1 (5+6)>4 fb3",
    "DX7 11: 3>2>1 (5+6)>4 fb6",
    "DX7 12: 2>1 (4+5+6)>3 fb2",
    "DX7 13: 2>1 (4+5+6)>3 fb6",
    "DX7 14: 2>1 (5+6)>4>3 fb6",
    "DX7 15: 2>1 (5+6)>4>3 fb2",
    "DX7 16: (2+4>3+6>5)>1 fb6",
    "DX7 17: (2+4>3+6>5)>1 fb2",
    "DX7 18: (2+3+6>5>4)>1 fb3",
    "DX7 19: 3>2>1 6>(4,5) fb6",
    "DX7 20: 3>(1,2) (5+6)>4 fb3",
    "DX7 21: 3>(1,2) 6>(4,5) fb3",
    "DX7 22: 2>1 6>(3,4,5) fb6",
    "DX7 23: 1 3>2 6>(4,5) fb6",
    "DX7 24: 1 2 6>(3,4,5) fb6",
    "DX7 25: 1 2 3 6>(4,5) fb6",
    "DX7 26: 1 3>2 (5+6)>4 fb6",
    "DX7 27: 1 3>2 (5+6)>4 fb3",
    "DX7 28: 2>1 5>4>3 6 fb5",
    "DX7 29: 1 2 4>3 6>5 fb6",
    "DX7 30: 1 2 5>4>3 6 fb5",
    "DX7 31: 1 2 3 4 6>5 fb6",
    "DX7 32: 1 2 3 4 5 6 fb6",
];

/// How an algorithm connects the operators (0-based indices).
#[derive(Clone, Copy, Debug)]
pub struct FmRoute {
    /// bit j of `mods[k]`: operator j modulates operator k
    pub mods: [u8; FM_OPS],
    /// bit k: operator k is heard
    pub carriers: u8,
    /// feedback takes the output of `fb_from` into `fb_to` (the same operator for plain
    /// self-feedback; DX7 algorithms 4 and 6 loop back through two or three operators)
    pub fb_from: usize,
    pub fb_to: usize,
    /// evaluation order: every modulator before what it modulates
    pub order: &'static [usize],
}

impl FmRoute {
    pub fn is_carrier(&self, k: usize) -> bool {
        self.carriers >> k & 1 == 1
    }
    pub fn carrier_count(&self) -> usize {
        self.carriers.count_ones() as usize
    }
    pub fn modulators(&self, k: usize) -> impl Iterator<Item = usize> + '_ {
        (0..FM_OPS).filter(move |&j| self.mods[k] >> j & 1 == 1)
    }
}

/// (edges as (from, to), carriers, (feedback from, to)), all 1-based operator numbers.
type RouteDef = (&'static [(u8, u8)], &'static [u8], (u8, u8));

const FOUR_OP: [RouteDef; 8] = [
    (&[(1, 2), (2, 3), (3, 4)], &[4], (1, 1)),
    (&[(1, 3), (2, 3), (3, 4)], &[4], (1, 1)),
    (&[(2, 3), (1, 4), (3, 4)], &[4], (1, 1)),
    (&[(1, 2), (2, 4), (3, 4)], &[4], (1, 1)),
    (&[(1, 2), (3, 4)], &[2, 4], (1, 1)),
    (&[(1, 2), (1, 3), (1, 4)], &[2, 3, 4], (1, 1)),
    (&[(1, 2)], &[2, 3, 4], (1, 1)),
    (&[], &[1, 2, 3, 4], (1, 1)),
];

const DX7: [RouteDef; 32] = [
    (&[(6, 5), (5, 4), (4, 3), (2, 1)], &[1, 3], (6, 6)),
    (&[(6, 5), (5, 4), (4, 3), (2, 1)], &[1, 3], (2, 2)),
    (&[(6, 5), (5, 4), (3, 2), (2, 1)], &[1, 4], (6, 6)),
    (&[(6, 5), (5, 4), (3, 2), (2, 1)], &[1, 4], (4, 6)),
    (&[(6, 5), (4, 3), (2, 1)], &[1, 3, 5], (6, 6)),
    (&[(6, 5), (4, 3), (2, 1)], &[1, 3, 5], (5, 6)),
    (&[(6, 5), (5, 3), (4, 3), (2, 1)], &[1, 3], (6, 6)),
    (&[(6, 5), (5, 3), (4, 3), (2, 1)], &[1, 3], (4, 4)),
    (&[(6, 5), (5, 3), (4, 3), (2, 1)], &[1, 3], (2, 2)),
    (&[(3, 2), (2, 1), (5, 4), (6, 4)], &[1, 4], (3, 3)),
    (&[(3, 2), (2, 1), (5, 4), (6, 4)], &[1, 4], (6, 6)),
    (&[(2, 1), (4, 3), (5, 3), (6, 3)], &[1, 3], (2, 2)),
    (&[(2, 1), (4, 3), (5, 3), (6, 3)], &[1, 3], (6, 6)),
    (&[(6, 4), (5, 4), (4, 3), (2, 1)], &[1, 3], (6, 6)),
    (&[(6, 4), (5, 4), (4, 3), (2, 1)], &[1, 3], (2, 2)),
    (&[(2, 1), (4, 3), (3, 1), (6, 5), (5, 1)], &[1], (6, 6)),
    (&[(2, 1), (4, 3), (3, 1), (6, 5), (5, 1)], &[1], (2, 2)),
    (&[(2, 1), (3, 1), (6, 5), (5, 4), (4, 1)], &[1], (3, 3)),
    (&[(3, 2), (2, 1), (6, 4), (6, 5)], &[1, 4, 5], (6, 6)),
    (&[(3, 1), (3, 2), (5, 4), (6, 4)], &[1, 2, 4], (3, 3)),
    (&[(3, 1), (3, 2), (6, 4), (6, 5)], &[1, 2, 4, 5], (3, 3)),
    (&[(2, 1), (6, 3), (6, 4), (6, 5)], &[1, 3, 4, 5], (6, 6)),
    (&[(3, 2), (6, 4), (6, 5)], &[1, 2, 4, 5], (6, 6)),
    (&[(6, 3), (6, 4), (6, 5)], &[1, 2, 3, 4, 5], (6, 6)),
    (&[(6, 4), (6, 5)], &[1, 2, 3, 4, 5], (6, 6)),
    (&[(3, 2), (5, 4), (6, 4)], &[1, 2, 4], (6, 6)),
    (&[(3, 2), (5, 4), (6, 4)], &[1, 2, 4], (3, 3)),
    (&[(2, 1), (5, 4), (4, 3)], &[1, 3, 6], (5, 5)),
    (&[(4, 3), (6, 5)], &[1, 2, 3, 5], (6, 6)),
    (&[(5, 4), (4, 3)], &[1, 2, 3, 6], (5, 5)),
    (&[(6, 5)], &[1, 2, 3, 4, 5], (6, 6)),
    (&[], &[1, 2, 3, 4, 5, 6], (6, 6)),
];

const fn route(def: RouteDef, order: &'static [usize]) -> FmRoute {
    let (edges, carriers, (fb_from, fb_to)) = def;
    let mut mods = [0u8; FM_OPS];
    let mut i = 0;
    while i < edges.len() {
        let (from, to) = edges[i];
        mods[to as usize - 1] |= 1 << (from - 1);
        i += 1;
    }
    let mut c = 0u8;
    let mut i = 0;
    while i < carriers.len() {
        c |= 1 << (carriers[i] - 1);
        i += 1;
    }
    FmRoute {
        mods,
        carriers: c,
        fb_from: fb_from as usize - 1,
        fb_to: fb_to as usize - 1,
        order,
    }
}

const ROUTES: [FmRoute; 40] = {
    let mut r = [route(FOUR_OP[0], &[0, 1, 2, 3]); 40];
    let mut i = 0;
    while i < 8 {
        r[i] = route(FOUR_OP[i], &[0, 1, 2, 3]);
        i += 1;
    }
    let mut i = 0;
    while i < 32 {
        r[8 + i] = route(DX7[i], &[5, 4, 3, 2, 1, 0]);
        i += 1;
    }
    r
};

/// The routing of an algorithm (out-of-range values clamp to the last one).
pub fn fm_route(alg: u8) -> &'static FmRoute {
    &ROUTES[(alg as usize).min(ROUTES.len() - 1)]
}

impl Default for Fm {
    fn default() -> Self {
        let mut ops: [FmOp; FM_OPS] = Default::default();
        ops[3].level = 0.9;
        ops[2].level = 0.4;
        ops[2].ratio = 2.0;
        Fm {
            algorithm: 0,
            feedback: 0.0,
            ops,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MidiOut {
    /// MIDI channel 0..=15
    pub channel: u8,
    /// Program change sent before first note, -1 = none
    pub program: i16,
}

impl Default for MidiOut {
    fn default() -> Self {
        MidiOut {
            channel: 0,
            program: -1,
        }
    }
}

pub fn midi_to_hz(note: f32) -> f32 {
    440.0 * ((note - 69.0) / 12.0).exp2()
}

#[cfg(test)]
mod format_tests {
    use super::*;

    /// Version 1 songs stored four FM operators; they load, with the rest at defaults.
    #[test]
    fn four_operator_fm_loads() {
        #[derive(Serialize)]
        struct Fm4 {
            algorithm: u8,
            feedback: f32,
            ops: [FmOp; 4],
        }
        let mut ops: [FmOp; 4] = Default::default();
        ops[2].ratio = 3.5;
        let text = ron::to_string(&Fm4 {
            algorithm: 5,
            feedback: 0.25,
            ops,
        })
        .unwrap();
        let f: Fm = ron::from_str(&text).unwrap();
        assert_eq!((f.algorithm, f.feedback, f.ops[2].ratio), (5, 0.25, 3.5));
        assert_eq!(f.ops[5].ratio, FmOp::default().ratio);
        // and six round-trip
        let back: Fm = ron::from_str(&ron::to_string(&f).unwrap()).unwrap();
        assert_eq!(back.ops[2].ratio, 3.5);
    }
}
