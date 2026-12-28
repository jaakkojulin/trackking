//! Table-driven parameter descriptions for the instrument editor.

use super::*;

#[derive(Clone, Copy)]
pub enum ParamKind {
    /// Linear float with fine step (coarse = 10×).
    Lin {
        min: f32,
        max: f32,
        step: f32,
        unit: &'static str,
    },
    /// Exponential float (frequencies, times).
    Log {
        min: f32,
        max: f32,
        unit: &'static str,
    },
    Int {
        min: f32,
        max: f32,
        coarse: f32,
        unit: &'static str,
    },
    Enum(&'static [&'static str]),
}

#[derive(Clone, Copy)]
pub struct ParamDef {
    pub label: &'static str,
    pub kind: ParamKind,
    pub get: fn(&Instrument) -> f32,
    pub set: fn(&mut Instrument, f32),
}

macro_rules! pf {
    ($var:ident, $b:ident, $label:expr, $kind:expr, $field:expr) => {
        ParamDef {
            label: $label,
            kind: $kind,
            get: |i: &Instrument| match &i.kind {
                InstrumentKind::$var($b) => $field as f32,
                _ => 0.0,
            },
            set: |i: &mut Instrument, v: f32| {
                if let InstrumentKind::$var($b) = &mut i.kind {
                    $field = v as _;
                }
            },
        }
    };
}

macro_rules! pe {
    ($var:ident, $b:ident, $label:expr, $names:expr, $all:expr, $field:expr) => {
        ParamDef {
            label: $label,
            kind: ParamKind::Enum(&$names),
            get: |i: &Instrument| match &i.kind {
                InstrumentKind::$var($b) => $field.index() as f32,
                _ => 0.0,
            },
            set: |i: &mut Instrument, v: f32| {
                if let InstrumentKind::$var($b) = &mut i.kind {
                    $field = $all[(v.max(0.0) as usize).min($all.len() - 1)];
                }
            },
        }
    };
}

const fn lin(min: f32, max: f32, step: f32, unit: &'static str) -> ParamKind {
    ParamKind::Lin {
        min,
        max,
        step,
        unit,
    }
}
const fn log(min: f32, max: f32, unit: &'static str) -> ParamKind {
    ParamKind::Log { min, max, unit }
}
const TIME: ParamKind = log(0.0005, 20.0, "s");
const HOLD: ParamKind = lin(0.0, 2.0, 0.01, "s");
const LEVEL: ParamKind = lin(0.0, 1.0, 0.01, "");
/// frequency divisor of a subharmonic
const DIVISOR: ParamKind = lin(1.0, 16.0, 1.0, "");
/// 0 = steady noise
const NOISE_DECAY: ParamKind = lin(0.0, 2.0, 0.005, "s");

const OFF_ON: [&str; 2] = ["Off", "On"];
const NNA_NAMES: [&str; 3] = ["Note cut", "Note off", "Continue"];
const NNA_ALL: [Nna; 3] = [Nna::Cut, Nna::Off, Nna::Continue];

fn common() -> Vec<ParamDef> {
    vec![
        ParamDef {
            label: "Type",
            kind: ParamKind::Enum(&InstrumentKind::TYPE_NAMES),
            get: |i| i.kind.type_index() as f32,
            set: |i, v| {
                let idx = v as usize;
                if idx != i.kind.type_index() {
                    i.kind = InstrumentKind::from_type_index(idx);
                }
            },
        },
        ParamDef {
            label: "Volume",
            kind: LEVEL,
            get: |i| i.volume,
            set: |i, v| i.volume = v,
        },
        ParamDef {
            label: "Pan",
            kind: lin(-1.0, 1.0, 0.02, ""),
            get: |i| i.pan,
            set: |i, v| i.pan = v,
        },
        ParamDef {
            label: "Transpose",
            kind: ParamKind::Int {
                min: -48.0,
                max: 48.0,
                coarse: 12.0,
                unit: "st",
            },
            get: |i| i.transpose as f32,
            set: |i, v| i.transpose = v as i8,
        },
        ParamDef {
            label: "New note act.",
            kind: ParamKind::Enum(&NNA_NAMES),
            get: |i| NNA_ALL.iter().position(|n| *n == i.nna).unwrap_or(0) as f32,
            set: |i, v| i.nna = NNA_ALL[(v as usize).min(2)],
        },
        ParamDef {
            label: "Delay send",
            kind: LEVEL,
            get: |i| i.delay_send,
            set: |i, v| i.delay_send = v,
        },
        ParamDef {
            label: "Reverb send",
            kind: LEVEL,
            get: |i| i.reverb_send,
            set: |i, v| i.reverb_send = v,
        },
        ParamDef {
            label: "Glide",
            kind: lin(0.0, 2.0, 0.005, "s"),
            get: |i| i.glide,
            set: |i, v| i.glide = v,
        },
        ParamDef {
            label: "Legato",
            kind: ParamKind::Enum(&OFF_ON),
            get: |i| i.legato as u8 as f32,
            set: |i, v| i.legato = v >= 0.5,
        },
        ParamDef {
            label: "Duck",
            kind: LEVEL,
            get: |i| i.duck,
            set: |i, v| i.duck = v,
        },
        ParamDef {
            label: "Crush bits",
            kind: ParamKind::Int {
                min: 1.0,
                max: 16.0,
                coarse: 4.0,
                unit: "",
            },
            get: |i| i.crush_bits as f32,
            set: |i, v| i.crush_bits = v.clamp(1.0, 16.0) as u8,
        },
        ParamDef {
            label: "Crush rate",
            kind: log(200.0, CRUSH_OFF, "Hz"),
            get: |i| i.crush_rate,
            set: |i, v| i.crush_rate = v,
        },
    ]
}

/// Number of parameters shared by every instrument type (they come first).
pub const COMMON_LEN: usize = 12;
/// FM: common params, then algorithm and feedback, then 8 per operator (six operators).
pub const FM_OP_START: usize = COMMON_LEN + 2;

fn sample_params() -> Vec<ParamDef> {
    vec![
        pf!(
            Sample,
            s,
            "Base note",
            ParamKind::Int {
                min: 0.0,
                max: 127.0,
                coarse: 12.0,
                unit: "note"
            },
            s.base_note
        ),
        pf!(
            Sample,
            s,
            "Finetune",
            lin(-100.0, 100.0, 1.0, "ct"),
            s.finetune
        ),
        pe!(
            Sample,
            s,
            "Loop",
            LoopMode::NAMES,
            LoopMode::ALL,
            s.loop_mode
        ),
        pf!(
            Sample,
            s,
            "Loop start",
            ParamKind::Int {
                min: 0.0,
                max: 1.0e9,
                coarse: 1000.0,
                unit: "smp"
            },
            s.loop_start
        ),
        pf!(
            Sample,
            s,
            "Loop end",
            ParamKind::Int {
                min: 0.0,
                max: 1.0e9,
                coarse: 1000.0,
                unit: "smp"
            },
            s.loop_end
        ),
        pf!(Sample, s, "Attack", TIME, s.env.attack),
        pf!(Sample, s, "Hold", HOLD, s.env.hold),
        pf!(Sample, s, "Decay", TIME, s.env.decay),
        pf!(Sample, s, "Sustain", LEVEL, s.env.sustain),
        pf!(Sample, s, "Release", TIME, s.env.release),
    ]
}

fn analog_params() -> Vec<ParamDef> {
    vec![
        pe!(Analog, a, "Osc1 wave", Wave::NAMES, Wave::ALL, a.osc1),
        pe!(Analog, a, "Osc2 wave", Wave::NAMES, Wave::ALL, a.osc2),
        ParamDef {
            label: "Wavetable",
            kind: ParamKind::Enum(&super::wavetable::NAMES),
            get: |i| match &i.kind {
                InstrumentKind::Analog(a) => a.wavetable as f32,
                _ => 0.0,
            },
            set: |i, v| {
                if let InstrumentKind::Analog(a) = &mut i.kind {
                    a.wavetable = (v.max(0.0) as u8).min(super::wavetable::NAMES.len() as u8 - 1);
                }
            },
        },
        pf!(Analog, a, "Wave position", LEVEL, a.wt_pos),
        pf!(Analog, a, "Env > wave", lin(-1.0, 1.0, 0.01, ""), a.wt_env),
        pf!(Analog, a, "LFO > wave", LEVEL, a.wt_lfo),
        pf!(
            Analog,
            a,
            "Osc2 semi",
            lin(-24.0, 24.0, 1.0, "st"),
            a.osc2_semi
        ),
        pf!(
            Analog,
            a,
            "Osc2 detune",
            lin(-100.0, 100.0, 1.0, "ct"),
            a.osc2_detune
        ),
        pf!(Analog, a, "Osc mix", LEVEL, a.osc_mix),
        pf!(
            Analog,
            a,
            "Pulse width",
            lin(0.05, 0.95, 0.01, ""),
            a.pulse_width
        ),
        pf!(Analog, a, "Sub osc", LEVEL, a.sub_level),
        pf!(Analog, a, "Subharm 1 div", DIVISOR, a.subharm_div[0]),
        pf!(Analog, a, "Subharm 1", LEVEL, a.subharm[0]),
        pf!(Analog, a, "Subharm 2 div", DIVISOR, a.subharm_div[1]),
        pf!(Analog, a, "Subharm 2", LEVEL, a.subharm[1]),
        pf!(Analog, a, "Subharm 3 div", DIVISOR, a.subharm_div[2]),
        pf!(Analog, a, "Subharm 3", LEVEL, a.subharm[2]),
        pf!(Analog, a, "Subharm 4 div", DIVISOR, a.subharm_div[3]),
        pf!(Analog, a, "Subharm 4", LEVEL, a.subharm[3]),
        pf!(Analog, a, "Noise", LEVEL, a.noise_level),
        pf!(Analog, a, "Noise decay", NOISE_DECAY, a.noise_decay),
        pf!(Analog, a, "Drive", LEVEL, a.drive),
        ParamDef {
            label: "Hard sync",
            kind: ParamKind::Enum(&OFF_ON),
            get: |i| match &i.kind {
                InstrumentKind::Analog(a) => a.sync as u8 as f32,
                _ => 0.0,
            },
            set: |i, v| {
                if let InstrumentKind::Analog(a) = &mut i.kind {
                    a.sync = v >= 0.5;
                }
            },
        },
        pf!(
            Analog,
            a,
            "Osc2 env",
            lin(-48.0, 48.0, 1.0, "st"),
            a.osc2_env
        ),
        pf!(Analog, a, "Cross mod", LEVEL, a.cross_mod),
        pf!(Analog, a, "Ring mod", LEVEL, a.ring),
        pf!(
            Analog,
            a,
            "Unison",
            ParamKind::Int {
                min: 1.0,
                max: MAX_UNISON as f32,
                coarse: 2.0,
                unit: "voices"
            },
            a.unison
        ),
        pf!(
            Analog,
            a,
            "Uni detune",
            lin(0.0, 100.0, 1.0, "ct"),
            a.unison_detune
        ),
        pf!(Analog, a, "Stereo spread", LEVEL, a.stereo_spread),
        pf!(Analog, a, "Phaser", LEVEL, a.phaser),
        pf!(
            Analog,
            a,
            "Phaser rate",
            ParamKind::Log {
                min: 0.02,
                max: 8.0,
                unit: "Hz"
            },
            a.phaser_rate
        ),
        pf!(Analog, a, "Chorus", LEVEL, a.chorus),
        pf!(
            Analog,
            a,
            "Chorus rate",
            log(0.05, 8.0, "Hz"),
            a.chorus_rate
        ),
        pe!(
            Analog,
            a,
            "Filter",
            FilterType::NAMES,
            FilterType::ALL,
            a.filter
        ),
        pf!(Analog, a, "Cutoff", log(20.0, 20000.0, "Hz"), a.cutoff),
        pf!(Analog, a, "Resonance", LEVEL, a.resonance),
        pf!(Analog, a, "High-pass", log(20.0, 2000.0, "Hz"), a.hpf),
        pf!(
            Analog,
            a,
            "Vowel (formant)",
            lin(0.0, 4.0, 0.05, ""),
            a.vowel
        ),
        pf!(
            Analog,
            a,
            "Filter env",
            lin(-8.0, 8.0, 0.1, "oct"),
            a.filter_env_amount
        ),
        pf!(Analog, a, "Key track", LEVEL, a.key_track),
        pf!(Analog, a, "Amp attack", TIME, a.amp_env.attack),
        pf!(Analog, a, "Amp hold", HOLD, a.amp_env.hold),
        pf!(Analog, a, "Amp decay", TIME, a.amp_env.decay),
        pf!(Analog, a, "Amp sustain", LEVEL, a.amp_env.sustain),
        pf!(Analog, a, "Amp release", TIME, a.amp_env.release),
        pf!(Analog, a, "Flt attack", TIME, a.filter_env.attack),
        pf!(Analog, a, "Flt decay", TIME, a.filter_env.decay),
        pf!(Analog, a, "Flt sustain", LEVEL, a.filter_env.sustain),
        pf!(Analog, a, "Flt release", TIME, a.filter_env.release),
        pf!(
            Analog,
            a,
            "Pitch env",
            lin(-48.0, 48.0, 1.0, "st"),
            a.pitch_env_amount
        ),
        pf!(Analog, a, "Pitch decay", TIME, a.pitch_env_decay),
        pe!(
            Analog,
            a,
            "LFO shape",
            LfoShape::NAMES,
            LfoShape::ALL,
            a.lfo_shape
        ),
        pf!(Analog, a, "LFO rate", log(0.01, 40.0, "Hz"), a.lfo_rate),
        ParamDef {
            label: "LFO sync",
            kind: ParamKind::Enum(&LFO_SYNC_NAMES),
            get: |i| match &i.kind {
                InstrumentKind::Analog(a) => a.lfo_sync as f32,
                _ => 0.0,
            },
            set: |i, v| {
                if let InstrumentKind::Analog(a) = &mut i.kind {
                    a.lfo_sync = (v.max(0.0) as u8).min(LFO_SYNC.len() as u8 - 1);
                }
            },
        },
        ParamDef {
            label: "LFO retrig",
            kind: ParamKind::Enum(&OFF_ON),
            get: |i| match &i.kind {
                InstrumentKind::Analog(a) => a.lfo_retrig as u8 as f32,
                _ => 0.0,
            },
            set: |i, v| {
                if let InstrumentKind::Analog(a) = &mut i.kind {
                    a.lfo_retrig = v >= 0.5;
                }
            },
        },
        pf!(
            Analog,
            a,
            "LFO delay",
            lin(0.0, 5.0, 0.05, "s"),
            a.lfo_delay
        ),
        pf!(
            Analog,
            a,
            "LFO > pitch",
            lin(0.0, 12.0, 0.01, "st"),
            a.lfo_pitch
        ),
        pf!(
            Analog,
            a,
            "LFO > cutoff",
            lin(0.0, 4.0, 0.05, "oct"),
            a.lfo_cutoff
        ),
        pf!(Analog, a, "LFO > PW", lin(0.0, 0.45, 0.01, ""), a.lfo_pw),
        pf!(Analog, a, "LFO > amp", LEVEL, a.lfo_amp),
        pf!(Analog, a, "Velocity", LEVEL, a.vel_sens),
    ]
}

macro_rules! fm_op {
    ($k:literal, $n:literal) => {
        [
            pf!(
                Fm,
                f,
                concat!("Op", $n, " ratio"),
                log(0.125, 32.0, "x"),
                f.ops[$k].ratio
            ),
            pf!(
                Fm,
                f,
                concat!("Op", $n, " detune"),
                lin(-100.0, 100.0, 1.0, "ct"),
                f.ops[$k].detune
            ),
            pf!(Fm, f, concat!("Op", $n, " level"), LEVEL, f.ops[$k].level),
            pf!(
                Fm,
                f,
                concat!("Op", $n, " attack"),
                TIME,
                f.ops[$k].env.attack
            ),
            pf!(
                Fm,
                f,
                concat!("Op", $n, " decay"),
                TIME,
                f.ops[$k].env.decay
            ),
            pf!(
                Fm,
                f,
                concat!("Op", $n, " sustain"),
                LEVEL,
                f.ops[$k].env.sustain
            ),
            pf!(
                Fm,
                f,
                concat!("Op", $n, " release"),
                TIME,
                f.ops[$k].env.release
            ),
            pf!(
                Fm,
                f,
                concat!("Op", $n, " velocity"),
                LEVEL,
                f.ops[$k].vel_sens
            ),
        ]
    };
}

fn fm_params() -> Vec<ParamDef> {
    let mut v = vec![
        ParamDef {
            label: "Algorithm",
            kind: ParamKind::Enum(&FM_ALGORITHMS),
            get: |i| match &i.kind {
                InstrumentKind::Fm(f) => f.algorithm as f32,
                _ => 0.0,
            },
            set: |i, v| {
                if let InstrumentKind::Fm(f) = &mut i.kind {
                    f.algorithm = (v as u8).min(FM_ALGORITHMS.len() as u8 - 1);
                }
            },
        },
        pf!(Fm, f, "Feedback", LEVEL, f.feedback),
    ];
    v.extend(fm_op!(0, "1"));
    v.extend(fm_op!(1, "2"));
    v.extend(fm_op!(2, "3"));
    v.extend(fm_op!(3, "4"));
    v.extend(fm_op!(4, "5"));
    v.extend(fm_op!(5, "6"));
    v
}

fn midi_params() -> Vec<ParamDef> {
    vec![
        ParamDef {
            label: "MIDI channel",
            kind: ParamKind::Int {
                min: 1.0,
                max: 16.0,
                coarse: 4.0,
                unit: "",
            },
            get: |i| match &i.kind {
                InstrumentKind::MidiOut(m) => m.channel as f32 + 1.0,
                _ => 0.0,
            },
            set: |i, v| {
                if let InstrumentKind::MidiOut(m) = &mut i.kind {
                    m.channel = (v as u8).clamp(1, 16) - 1;
                }
            },
        },
        pf!(
            MidiOut,
            m,
            "Program",
            ParamKind::Int {
                min: -1.0,
                max: 127.0,
                coarse: 10.0,
                unit: "prog"
            },
            m.program
        ),
    ]
}

macro_rules! drum_mode {
    ($k:literal, $n:literal) => {
        [
            pf!(
                Drum,
                d,
                concat!("Mode", $n, " ratio"),
                log(0.25, 16.0, "x"),
                d.modes[$k].ratio
            ),
            pf!(
                Drum,
                d,
                concat!("Mode", $n, " level"),
                LEVEL,
                d.modes[$k].level
            ),
            pf!(
                Drum,
                d,
                concat!("Mode", $n, " decay"),
                TIME,
                d.modes[$k].decay
            ),
        ]
    };
}

fn drum_params() -> Vec<ParamDef> {
    let mut v = vec![
        pf!(Drum, d, "Tone", log(20.0, 4000.0, "Hz"), d.tone),
        pf!(Drum, d, "Key track", LEVEL, d.key_track),
        pf!(Drum, d, "Bend", lin(0.0, 36.0, 0.5, "st"), d.bend),
        pf!(Drum, d, "Bend decay", TIME, d.bend_decay),
    ];
    v.extend(drum_mode!(0, "1"));
    v.extend(drum_mode!(1, "2"));
    v.extend(drum_mode!(2, "3"));
    v.extend(drum_mode!(3, "4"));
    v.extend([
        pf!(Drum, d, "Noise", LEVEL, d.noise),
        pf!(Drum, d, "Noise decay", TIME, d.noise_decay),
        pf!(
            Drum,
            d,
            "Noise freq",
            log(100.0, 16000.0, "Hz"),
            d.noise_freq
        ),
        pf!(Drum, d, "Noise width", LEVEL, d.noise_width),
        pf!(Drum, d, "Metal", LEVEL, d.metal),
        pf!(Drum, d, "Metal decay", TIME, d.metal_decay),
        pf!(Drum, d, "Metal freq", log(50.0, 2000.0, "Hz"), d.metal_freq),
        pf!(Drum, d, "Metal HPF", log(200.0, 16000.0, "Hz"), d.metal_hpf),
        pf!(Drum, d, "Click", LEVEL, d.click),
        pf!(Drum, d, "Drive", LEVEL, d.drive),
        pf!(Drum, d, "Velocity", LEVEL, d.vel_sens),
        pf!(Drum, d, "Choke", TIME, d.choke),
    ]);
    v
}

pub fn params_for(inst: &Instrument) -> Vec<ParamDef> {
    let mut v = common();
    if matches!(inst.kind, InstrumentKind::Empty) {
        return v;
    }
    v.extend(match &inst.kind {
        InstrumentKind::Sample(_) => sample_params(),
        InstrumentKind::Analog(_) => analog_params(),
        InstrumentKind::Fm(_) => fm_params(),
        InstrumentKind::Drum(_) => drum_params(),
        InstrumentKind::MidiOut(_) => midi_params(),
        InstrumentKind::Empty => vec![],
    });
    v
}

impl ParamDef {
    pub fn adjust(&self, inst: &mut Instrument, dir: i32, coarse: bool) {
        let v = (self.get)(inst);
        let d = dir as f32;
        let nv = match self.kind {
            ParamKind::Lin { min, max, step, .. } => {
                let s = if coarse { step * 10.0 } else { step };
                ((v + s * d) / step).round() * step
            }
            .clamp(min, max),
            ParamKind::Log { min, max, .. } => {
                let f: f32 = if coarse { 1.5 } else { 1.05 };
                (v.max(min) * f.powf(d)).clamp(min, max)
            }
            ParamKind::Int {
                min,
                max,
                coarse: c,
                ..
            } => (v + if coarse { c } else { 1.0 } * d).clamp(min, max),
            ParamKind::Enum(names) => {
                let n = names.len() as i32;
                ((v as i32 + dir).rem_euclid(n)) as f32
            }
        };
        (self.set)(inst, nv);
    }

    /// Position 0..1 for slider display.
    pub fn fraction(&self, inst: &Instrument) -> Option<f32> {
        let v = (self.get)(inst);
        match self.kind {
            ParamKind::Lin { min, max, .. } => Some((v - min) / (max - min)),
            ParamKind::Log { min, max, .. } => Some((v.max(min) / min).ln() / (max / min).ln()),
            ParamKind::Int { min, max, .. } if max - min < 1000.0 => Some((v - min) / (max - min)),
            _ => None,
        }
    }

    /// Inverse of [`fraction`](Self::fraction): sets the value from a 0..1 slider position.
    /// Returns false for parameters without a slider.
    pub fn set_fraction(&self, inst: &mut Instrument, f: f32) -> bool {
        let f = f.clamp(0.0, 1.0);
        let v = match self.kind {
            ParamKind::Lin { min, max, step, .. } => {
                ((min + f * (max - min)) / step).round() * step
            }
            ParamKind::Log { min, max, .. } => min * (max / min).powf(f),
            ParamKind::Int { min, max, .. } if max - min < 1000.0 => {
                (min + f * (max - min)).round()
            }
            _ => return false,
        };
        let v = match self.kind {
            ParamKind::Lin { min, max, .. }
            | ParamKind::Log { min, max, .. }
            | ParamKind::Int { min, max, .. } => v.clamp(min, max),
            ParamKind::Enum(_) => v,
        };
        (self.set)(inst, v);
        true
    }

    pub fn display(&self, inst: &Instrument) -> String {
        let v = (self.get)(inst);
        match self.kind {
            ParamKind::Enum(names) => names.get(v as usize).copied().unwrap_or("?").to_string(),
            ParamKind::Int { unit: "note", .. } => crate::song::note_name(v as u8 + 1),
            ParamKind::Int { unit: "prog", .. } if v < 0.0 => "none".into(),
            ParamKind::Int { unit, .. } => format!("{} {unit}", v as i64),
            ParamKind::Log { unit: "s", .. } => {
                if v < 1.0 {
                    format!("{:.1} ms", v * 1000.0)
                } else {
                    format!("{v:.2} s")
                }
            }
            ParamKind::Log { unit: "Hz", .. } if v >= 1000.0 => format!("{:.2} kHz", v / 1000.0),
            ParamKind::Log { unit, .. } => format!("{v:.2} {unit}"),
            ParamKind::Lin { step, unit, .. } => {
                if step >= 1.0 {
                    format!("{v:+.0} {unit}")
                } else if unit.is_empty() {
                    format!("{v:.2}")
                } else {
                    format!("{v:.2} {unit}")
                }
            }
        }
    }
}
