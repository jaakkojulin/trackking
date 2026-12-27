//! Instrument definitions: sample, analog subtractive synth, 4-op FM synth, MIDI out.

pub mod envelope;
pub mod factory;
pub mod library;
pub mod params;
pub mod presets;
pub mod sample;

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
    pub kind: InstrumentKind,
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
    MidiOut(MidiOut),
}

impl InstrumentKind {
    pub fn tag(&self) -> &'static str {
        match self {
            InstrumentKind::Empty => "---",
            InstrumentKind::Sample(_) => "SMP",
            InstrumentKind::Analog(_) => "ANA",
            InstrumentKind::Fm(_) => "FM4",
            InstrumentKind::MidiOut(_) => "MID",
        }
    }

    pub const TYPE_NAMES: [&'static str; 5] = ["Empty", "Sample", "Analog", "FM", "MIDI Out"];

    pub fn type_index(&self) -> usize {
        match self {
            InstrumentKind::Empty => 0,
            InstrumentKind::Sample(_) => 1,
            InstrumentKind::Analog(_) => 2,
            InstrumentKind::Fm(_) => 3,
            InstrumentKind::MidiOut(_) => 4,
        }
    }

    pub fn from_type_index(i: usize) -> Self {
        match i {
            1 => InstrumentKind::Sample(SampleInst::default()),
            2 => InstrumentKind::Analog(Analog::default()),
            3 => InstrumentKind::Fm(Fm::default()),
            4 => InstrumentKind::MidiOut(MidiOut::default()),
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
}

impl Wave {
    pub const ALL: [Wave; 5] = [
        Wave::Saw,
        Wave::Square,
        Wave::Triangle,
        Wave::Sine,
        Wave::Noise,
    ];
    pub const NAMES: [&'static str; 5] = ["Saw", "Square", "Triangle", "Sine", "Noise"];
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

/// Two-oscillator subtractive "analog" synth.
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
    /// Non-resonant high-pass after the main filter, in Hz (20 = off). Thins pads and strings.
    pub hpf: f32,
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
            hpf: 20.0,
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

/// Four-operator FM synth with 8 classic algorithms.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fm {
    /// 0..=7
    pub algorithm: u8,
    /// op1 self-feedback 0..1
    pub feedback: f32,
    pub ops: [FmOp; 4],
}

pub const FM_ALGORITHMS: [&str; 8] = [
    "1>2>3>4",
    "(1+2)>3>4",
    "(1+(2>3))>4",
    "((1>2)+3)>4",
    "(1>2)+(3>4)",
    "1>(2,3,4)",
    "(1>2)+3+4",
    "1+2+3+4",
];

/// Which operators (0-based) are carriers for each algorithm.
pub fn fm_carriers(alg: u8) -> &'static [usize] {
    match alg {
        0..=3 => &[3],
        4 => &[1, 3],
        5 | 6 => &[1, 2, 3],
        _ => &[0, 1, 2, 3],
    }
}

impl Default for Fm {
    fn default() -> Self {
        let mut ops: [FmOp; 4] = Default::default();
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
