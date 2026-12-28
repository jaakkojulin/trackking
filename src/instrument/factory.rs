//! Factory preset library: 80s-inspired keys, basses, leads, pads, brass & winds, bells,
//! drums, percussion and effects. Presets are built on demand, so this costs nothing until the
//! picker opens.

use super::presets::*;
use super::*;

/// The picker's two levels: groups, each with its categories in display order. The picker adds
/// a "User" category to the last group.
pub const GROUPS: [(&str, &[&str]); 5] = [
    (
        "Sounds",
        &[
            "Keys",
            "Bass",
            "Leads",
            "Pads & Strings",
            "Brass & Winds",
            "Bells & Mallets",
            "Orchestral",
            "Hits & FX",
        ],
    ),
    (
        "Drum Machines",
        &[
            "Drums",
            "Rock Kit",
            "Percussion",
            "Rhythm Composer",
            "LinnDrum Style",
            "CR-78 Style",
            "Simmons Style",
        ],
    ),
    (
        "Genres",
        &[
            "Ambient",
            "Drum & Bass",
            "Dubstep",
            "EBM & Industrial",
            "Electro",
            "Happy Hardcore",
            "House",
            "Italo Dance",
            "Jungle",
            "Marching Band",
            "Rave",
            "Synthwave",
            "Techno",
            "Trance",
            "Trap",
        ],
    ),
    (
        "Classic Synths",
        &[
            "Alpha Juno Style",
            "ARP 2600 Style",
            "CS-80 Style",
            "D-50 Style",
            "DX7 Style",
            "JP-8000 Style",
            "Juno-6 Style",
            "Jupiter Style",
            "JX-8P Style",
            "M1 Style",
            "Minimoog Style",
            "Mono/Poly Style",
            "MS-20 Style",
            "NES Style",
            "OB-X Style",
            "Odyssey Style",
            "Polysix Style",
            "PPG Wave Style",
            "Prophet-5 Style",
            "SH-101 Style",
            "SID Style",
            "Solina Style",
            "Subharchord Style",
            "TB-303 Style",
            "Wavestation Style",
        ],
    ),
    ("Init & User", &["Init"]),
];

/// Every factory category, group by group.
pub fn categories() -> Vec<&'static str> {
    GROUPS.iter().flat_map(|(_, c)| c.iter().copied()).collect()
}

/// Presets listed in a category besides their home one, by name: the Sounds categories gather
/// the best of the synth styles and genres by instrument type.
pub const ALSO: &[(&str, &[&str])] = &[
    (
        "Marching Band",
        &["Trumpets", "French Horns", "Glockenspiel"],
    ),
    ("Drums", &["Simmons Tom"]),
    (
        "Keys",
        &[
            "DX Tine Piano",
            "DX Grand",
            "M1 House Piano",
            "Rave Piano",
            "Harpsichord",
            "PPG Organ Wave",
            "House Organ",
        ],
    ),
    (
        "Bass",
        &[
            "Moog Bass",
            "Moog Funk Bass",
            "OBX Bass",
            "JX Bass",
            "DX Bass",
            "Juno Sub Bass",
            "AJ Square Bass",
            "Acid Line",
            "303 Saw",
            "101 Sub Bass",
            "M1 Organ Bass",
            "2600 Fat Bass",
            "Reese Bass",
            "SID Bass",
        ],
    ),
    (
        "Leads",
        &[
            "Moog Lead",
            "CS Glide Lead",
            "JP Sync Lead",
            "Odyssey Lead",
            "MP Unison Lead",
            "OBX Lead",
            "SID PWM Lead",
            "Eurodance Lead",
            "JP8 Supersaw Lead",
            "MS Scream Lead",
            "101 Lead",
        ],
    ),
    (
        "Pads & Strings",
        &[
            "JP Strings",
            "Juno Strings",
            "Juno PWM Pad",
            "CS Strings",
            "Solina Strings",
            "OBX Sweep Pad",
            "P5 Poly Pad",
            "PPG Vocal Pad",
            "DX Glass Pad",
            "JP8 Supersaw Pad",
            "M1 Universe Pad",
            "WS Vector Pad",
            "D50 Breath Pad",
            "Orchestral Violins",
        ],
    ),
    (
        "Brass & Winds",
        &[
            "JP Brass",
            "CS Brass",
            "OBX Brass",
            "P5 Sync Brass",
            "DX Brass",
            "JX Fanfare",
            "French Horns",
            "Trumpets",
            "Moog Flute Lead",
        ],
    ),
    (
        "Bells & Mallets",
        &[
            "DX Tubular Bells",
            "DX Harp",
            "JP Cross Bell",
            "CS Ring Bell",
            "P5 Poly-Mod Bell",
            "JX Metal Bell",
            "Subharchord Space Bell",
            "SID Ring Bell",
            "D50 Fantasia",
            "2600 Ring Bell",
            "PPG Glass Bell",
        ],
    ),
    ("Percussion", &["Concert Timpani"]),
    ("Rave", &["Reese Bass"]),
    ("Jungle", &["Liquid Sub", "Atmosphere Pad", "Reese Bass"]),
    (
        "Ambient",
        &[
            "WS Vector Pad",
            "WS Ambient Drone",
            "WS Choir Sweep",
            "D50 Fantasia",
            "D50 Breath Pad",
            "2600 S&H Chatter",
        ],
    ),
    ("Trap", &["Dark Pad", "M1 House Piano"]),
    ("Dubstep", &["Dub Siren", "Dub Chord", "2600 Laser Sweep"]),
    (
        "EBM & Industrial",
        &[
            "MS EBM Bass",
            "MS Scream Lead",
            "MS Metal Noise",
            "MS Sync Sweep",
        ],
    ),
    (
        "Synthwave",
        &[
            "Linn Kick",
            "Linn Gated Snare",
            "Linn Hat",
            "Linn Open Hat",
            "Linn Tambourine",
            "101 Sub Bass",
            "Juno Arp",
            "Juno Strings",
            "Polysynth Brass",
            "Night Lead",
            "Anthem Guitar",
            "D50 Fantasia",
            "D50 Breath Pad",
        ],
    ),
];

/// Indices into `lib` of the presets shown in `category`: its own, then those listed in `ALSO`.
pub fn listing(lib: &[Preset], category: &str) -> Vec<usize> {
    let mut v: Vec<usize> = (0..lib.len())
        .filter(|&i| lib[i].category == category)
        .collect();
    for (_, names) in ALSO.iter().filter(|(c, _)| *c == category) {
        for name in names.iter() {
            if let Some(i) = lib.iter().position(|p| p.instrument.name == *name) {
                v.push(i);
            }
        }
    }
    v
}

pub struct Preset {
    pub category: &'static str,
    pub instrument: Instrument,
}

pub fn ana(name: &str, volume: f32, a: Analog) -> Instrument {
    Instrument {
        volume,
        ..Instrument::new(name, InstrumentKind::Analog(a))
    }
}

pub fn drum(name: &str, volume: f32, a: Analog) -> Instrument {
    Instrument {
        volume,
        nna: Nna::Cut,
        ..Instrument::new(name, InstrumentKind::Analog(a))
    }
}

/// FM operator: ratio, detune (cents), level, (attack, decay, sustain, release), velocity.
pub fn op(
    ratio: f32,
    detune: f32,
    level: f32,
    (a, d, s, r): (f32, f32, f32, f32),
    vel_sens: f32,
) -> FmOp {
    FmOp {
        ratio,
        detune,
        level,
        env: Adsr::new(a, d, s, r),
        vel_sens,
    }
}

/// An FM instrument from up to six operators (the rest stay at their defaults, unused by the
/// four-operator algorithms).
pub fn fm<const N: usize>(
    name: &str,
    volume: f32,
    algorithm: u8,
    feedback: f32,
    ops: [FmOp; N],
) -> Instrument {
    let mut all: [FmOp; FM_OPS] = Default::default();
    for (o, x) in all.iter_mut().zip(ops) {
        *o = x;
    }
    Instrument {
        volume,
        ..Instrument::new(
            name,
            InstrumentKind::Fm(Fm {
                algorithm,
                feedback,
                ops: all,
            }),
        )
    }
}

/// A six-operator FM instrument on DX7 algorithm `alg` (1..=32), ops listed op 1 to op 6.
pub fn dx(name: &str, volume: f32, alg: u8, feedback: f32, ops: [FmOp; 6]) -> Instrument {
    fm(name, volume, FM_DX7 + alg - 1, feedback, ops)
}

/// Analog voice with no filter movement and a plain envelope: the base for most presets.
pub fn base(osc1: Wave, osc2: Wave) -> Analog {
    Analog {
        osc1,
        osc2,
        osc2_detune: 0.0,
        filter_env_amount: 0.0,
        resonance: 0.1,
        ..Analog::default()
    }
}

// ------------------------------------------------------------------------------------- keys

pub fn fm_grand() -> Instrument {
    fm(
        "FM Grand",
        0.7,
        1,
        0.2,
        [
            op(1.0, 0.0, 0.35, (0.001, 0.9, 0.05, 0.3), 0.8),
            op(3.0, 2.0, 0.18, (0.001, 0.4, 0.0, 0.2), 0.9),
            op(1.0, -3.0, 0.4, (0.001, 1.4, 0.1, 0.4), 0.7),
            op(1.0, 3.0, 0.85, (0.001, 3.5, 0.0, 0.5), 0.4),
        ],
    )
}

pub fn club_piano() -> Instrument {
    fm(
        "Club Piano",
        0.65,
        4,
        0.25,
        [
            op(1.0, 0.0, 0.55, (0.001, 0.35, 0.1, 0.2), 0.8),
            op(1.0, -4.0, 0.8, (0.001, 1.8, 0.15, 0.3), 0.4),
            op(3.0, 0.0, 0.3, (0.001, 0.25, 0.0, 0.2), 0.9),
            op(2.0, 4.0, 0.45, (0.001, 1.2, 0.1, 0.3), 0.5),
        ],
    )
}

pub fn tine_piano() -> Instrument {
    fm(
        "Tine Piano",
        0.75,
        4,
        0.05,
        [
            op(1.0, 0.0, 0.42, (0.001, 1.0, 0.05, 0.4), 0.9),
            op(1.0, 0.0, 0.8, (0.001, 2.8, 0.2, 0.6), 0.4),
            op(11.0, 0.0, 0.2, (0.001, 0.12, 0.0, 0.1), 0.9),
            op(1.0, 6.0, 0.3, (0.001, 0.5, 0.0, 0.3), 0.6),
        ],
    )
}

pub fn clav() -> Instrument {
    ana(
        "Funky Clav",
        0.55,
        Analog {
            osc1: Wave::Square,
            osc2: Wave::Saw,
            osc2_semi: 12.0,
            osc_mix: 0.3,
            pulse_width: 0.22,
            cutoff: 900.0,
            resonance: 0.5,
            filter_env_amount: 3.2,
            filter_env: Adsr::new(0.0005, 0.12, 0.15, 0.05),
            amp_env: Adsr::new(0.0005, 0.7, 0.0, 0.05),
            vel_sens: 0.8,
            ..base(Wave::Square, Wave::Saw)
        },
    )
}

pub fn drawbar_organ() -> Instrument {
    fm(
        "Drawbar Organ",
        0.45,
        7,
        0.0,
        [
            op(0.5, 0.0, 0.6, (0.003, 0.1, 1.0, 0.04), 0.0),
            op(1.0, 1.0, 0.75, (0.003, 0.1, 1.0, 0.04), 0.0),
            op(2.0, -1.0, 0.45, (0.003, 0.1, 1.0, 0.04), 0.0),
            op(3.0, 0.0, 0.35, (0.003, 0.08, 0.7, 0.04), 0.0),
        ],
    )
}

pub fn synth_pluck() -> Instrument {
    ana(
        "Poly Pluck",
        0.5,
        Analog {
            osc2_detune: 9.0,
            osc_mix: 0.5,
            filter: FilterType::LowPass24,
            cutoff: 380.0,
            resonance: 0.3,
            filter_env_amount: 4.2,
            filter_env: Adsr::new(0.0005, 0.25, 0.0, 0.2),
            amp_env: Adsr::new(0.0005, 0.6, 0.0, 0.25),
            unison: 2,
            unison_detune: 10.0,
            stereo_spread: 0.6,
            vel_sens: 0.6,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn fm_harpsichord() -> Instrument {
    fm(
        "FM Harpsichord",
        0.55,
        4,
        0.3,
        [
            op(5.0, 0.0, 0.45, (0.0005, 0.35, 0.0, 0.1), 0.5),
            op(1.0, 0.0, 0.75, (0.0005, 1.6, 0.0, 0.15), 0.3),
            op(1.0, 0.0, 0.3, (0.0005, 0.6, 0.0, 0.1), 0.5),
            op(2.0, 5.0, 0.4, (0.0005, 1.2, 0.0, 0.15), 0.3),
        ],
    )
}

// ------------------------------------------------------------------------------------- bass

pub fn lately_bass() -> Instrument {
    fm(
        "Lately Bass",
        0.75,
        4,
        0.6,
        [
            op(1.0, 0.0, 0.5, (0.001, 0.4, 0.2, 0.08), 0.8),
            op(1.0, 0.0, 0.85, (0.001, 1.4, 0.55, 0.08), 0.3),
            op(2.0, 0.0, 0.22, (0.001, 0.18, 0.0, 0.08), 0.9),
            op(1.0, 0.0, 0.45, (0.001, 0.9, 0.3, 0.08), 0.3),
        ],
    )
}

pub fn solid_bass() -> Instrument {
    fm(
        "Solid Bass",
        0.75,
        2,
        0.45,
        [
            op(1.0, 0.0, 0.4, (0.001, 0.5, 0.25, 0.1), 0.6),
            op(0.5, 0.0, 0.3, (0.001, 0.15, 0.0, 0.1), 0.9),
            op(1.0, 0.0, 0.25, (0.001, 0.3, 0.1, 0.1), 0.6),
            op(0.5, 0.0, 0.95, (0.001, 1.2, 0.6, 0.08), 0.3),
        ],
    )
}

pub fn ladder_bass() -> Instrument {
    ana(
        "Ladder Bass",
        0.75,
        Analog {
            osc2_semi: -12.0,
            osc2_detune: 5.0,
            osc_mix: 0.45,
            sub_level: 0.3,
            drive: 0.45,
            filter: FilterType::LowPass24,
            cutoff: 170.0,
            resonance: 0.4,
            filter_env_amount: 3.8,
            key_track: 0.3,
            filter_env: Adsr::new(0.001, 0.35, 0.25, 0.1),
            amp_env: Adsr::new(0.002, 0.5, 0.8, 0.08),
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn pulse_bass() -> Instrument {
    ana(
        "Pulse Bass",
        0.7,
        Analog {
            pulse_width: 0.38,
            osc_mix: 0.0,
            sub_level: 0.5,
            filter: FilterType::LowPass24,
            cutoff: 280.0,
            resonance: 0.55,
            filter_env_amount: 3.0,
            filter_env: Adsr::new(0.001, 0.2, 0.1, 0.08),
            amp_env: Adsr::new(0.001, 0.3, 0.7, 0.06),
            ..base(Wave::Square, Wave::Square)
        },
    )
}

pub fn octave_bass() -> Instrument {
    ana(
        "Disco Octave",
        0.6,
        Analog {
            osc2_semi: 12.0,
            osc2_detune: 4.0,
            osc_mix: 0.35,
            cutoff: 600.0,
            resonance: 0.25,
            filter_env_amount: 2.2,
            filter_env: Adsr::new(0.001, 0.15, 0.35, 0.08),
            amp_env: Adsr::new(0.001, 0.25, 0.6, 0.06),
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn slap_bass() -> Instrument {
    fm(
        "FM Slap",
        0.7,
        4,
        0.3,
        [
            op(3.0, 0.0, 0.55, (0.0005, 0.08, 0.0, 0.05), 0.9),
            op(1.0, 0.0, 0.8, (0.0005, 0.9, 0.3, 0.08), 0.4),
            op(1.0, 0.0, 0.3, (0.0005, 0.25, 0.05, 0.08), 0.7),
            op(0.5, 0.0, 0.6, (0.0005, 1.0, 0.4, 0.08), 0.3),
        ],
    )
}

// ------------------------------------------------------------------------------------ leads

pub fn sync_lead() -> Instrument {
    ana(
        "Sync Lead",
        0.45,
        Analog {
            osc2_semi: 7.0,
            osc_mix: 0.8,
            sync: true,
            osc2_env: 24.0,
            cutoff: 4500.0,
            resonance: 0.15,
            filter_env: Adsr::new(0.002, 0.6, 0.2, 0.3),
            amp_env: Adsr::new(0.005, 0.3, 0.85, 0.2),
            lfo_rate: 5.5,
            lfo_pitch: 0.08,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn square_lead() -> Instrument {
    ana(
        "Square Lead",
        0.45,
        Analog {
            osc2_detune: 6.0,
            osc_mix: 0.25,
            cutoff: 2200.0,
            resonance: 0.2,
            filter_env_amount: 1.5,
            filter_env: Adsr::new(0.005, 0.3, 0.5, 0.2),
            amp_env: Adsr::new(0.004, 0.2, 0.8, 0.12),
            lfo_rate: 5.0,
            lfo_pitch: 0.06,
            ..base(Wave::Square, Wave::Saw)
        },
    )
}

pub fn whistle_lead() -> Instrument {
    ana(
        "Whistle Lead",
        0.5,
        Analog {
            noise_level: 0.04,
            filter: FilterType::LowPass,
            cutoff: 3000.0,
            amp_env: Adsr::new(0.03, 0.2, 0.9, 0.15),
            lfo_rate: 5.5,
            lfo_pitch: 0.22,
            vel_sens: 0.3,
            ..base(Wave::Sine, Wave::Sine)
        },
    )
}

pub fn supersaw_lead() -> Instrument {
    ana(
        "Supersaw",
        0.4,
        Analog {
            osc2_semi: 12.0,
            osc_mix: 0.3,
            cutoff: 5000.0,
            resonance: 0.1,
            filter_env_amount: 0.8,
            amp_env: Adsr::new(0.005, 0.3, 0.85, 0.3),
            unison: 7,
            unison_detune: 32.0,
            stereo_spread: 0.9,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn fifth_lead() -> Instrument {
    ana(
        "Fifth Lead",
        0.42,
        Analog {
            osc2_semi: 7.0,
            osc2_detune: 3.0,
            osc_mix: 0.45,
            cutoff: 2500.0,
            resonance: 0.25,
            filter_env_amount: 1.2,
            filter_env: Adsr::new(0.005, 0.4, 0.5, 0.2),
            amp_env: Adsr::new(0.005, 0.2, 0.85, 0.2),
            lfo_rate: 5.2,
            lfo_pitch: 0.05,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

// --------------------------------------------------------------------------- pads & strings

pub fn juno_pad() -> Instrument {
    ana(
        "Chorus Pad",
        0.4,
        Analog {
            pulse_width: 0.45,
            osc_mix: 0.4,
            cutoff: 1800.0,
            resonance: 0.15,
            filter_env_amount: 0.5,
            filter_env: Adsr::new(0.6, 1.0, 0.7, 1.5),
            amp_env: Adsr::new(0.5, 1.0, 0.9, 1.5),
            lfo_rate: 0.6,
            lfo_pw: 0.2,
            unison: 3,
            unison_detune: 12.0,
            stereo_spread: 0.9,
            vel_sens: 0.2,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn string_ensemble() -> Instrument {
    ana(
        "String Ensemble",
        0.4,
        Analog {
            osc2_semi: 12.0,
            osc_mix: 0.35,
            cutoff: 3500.0,
            resonance: 0.05,
            amp_env: Adsr::new(0.3, 1.0, 0.9, 1.2),
            lfo_rate: 6.0,
            lfo_pitch: 0.08,
            unison: 4,
            unison_detune: 20.0,
            stereo_spread: 1.0,
            vel_sens: 0.2,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn warm_pad() -> Instrument {
    ana(
        "Warm Pad",
        0.45,
        Analog {
            osc2_detune: 8.0,
            filter: FilterType::LowPass24,
            cutoff: 700.0,
            resonance: 0.2,
            filter_env_amount: 1.6,
            filter_env: Adsr::new(1.2, 1.5, 0.5, 1.8),
            amp_env: Adsr::new(0.8, 1.0, 0.85, 1.8),
            unison: 2,
            unison_detune: 6.0,
            stereo_spread: 0.7,
            vel_sens: 0.2,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn glass_pad() -> Instrument {
    fm(
        "Glass Pad",
        0.5,
        4,
        0.0,
        [
            op(3.0, 0.0, 0.25, (1.0, 2.0, 0.6, 1.5), 0.3),
            op(1.0, -4.0, 0.7, (0.9, 2.0, 0.85, 2.0), 0.2),
            op(7.0, 0.0, 0.12, (0.6, 1.5, 0.5, 1.5), 0.3),
            op(2.0, 4.0, 0.4, (0.6, 2.0, 0.7, 2.0), 0.2),
        ],
    )
}

pub fn synth_choir() -> Instrument {
    ana(
        "Synth Choir",
        0.6,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 5.0,
            noise_level: 0.03,
            filter: FilterType::BandPass,
            cutoff: 900.0,
            resonance: 0.5,
            amp_env: Adsr::new(0.7, 1.0, 0.9, 1.5),
            lfo_rate: 5.0,
            lfo_pitch: 0.07,
            unison: 3,
            unison_detune: 15.0,
            stereo_spread: 0.8,
            vel_sens: 0.2,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn sweep_pad() -> Instrument {
    ana(
        "Sweep Pad",
        0.42,
        Analog {
            osc2_detune: 10.0,
            filter: FilterType::LowPass24,
            cutoff: 350.0,
            resonance: 0.6,
            lfo_rate: 0.08,
            lfo_cutoff: 2.2,
            amp_env: Adsr::new(1.0, 1.0, 0.9, 2.0),
            unison: 2,
            unison_detune: 8.0,
            stereo_spread: 0.8,
            vel_sens: 0.2,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

// ---------------------------------------------------------------------------- brass & winds

pub fn jump_brass() -> Instrument {
    ana(
        "Jump Brass",
        0.42,
        Analog {
            osc2_detune: 8.0,
            cutoff: 900.0,
            resonance: 0.1,
            filter_env_amount: 2.6,
            filter_env: Adsr::new(0.015, 0.5, 0.55, 0.25),
            amp_env: Adsr::new(0.01, 0.3, 0.9, 0.2),
            unison: 2,
            unison_detune: 7.0,
            stereo_spread: 0.6,
            vel_sens: 0.4,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn fm_brass() -> Instrument {
    fm(
        "FM Brass",
        0.55,
        4,
        0.5,
        [
            op(1.0, 0.0, 0.5, (0.08, 0.5, 0.6, 0.2), 0.6),
            op(1.0, -5.0, 0.8, (0.05, 0.3, 0.9, 0.2), 0.3),
            op(1.0, 0.0, 0.42, (0.1, 0.5, 0.55, 0.2), 0.6),
            op(1.0, 5.0, 0.7, (0.05, 0.3, 0.9, 0.2), 0.3),
        ],
    )
}

pub fn pan_flute() -> Instrument {
    ana(
        "Pan Flute",
        0.55,
        Analog {
            osc2_semi: 12.0,
            osc_mix: 0.12,
            noise_level: 0.14,
            cutoff: 2600.0,
            amp_env: Adsr::new(0.04, 0.3, 0.85, 0.2),
            pitch_env_amount: -0.6,
            pitch_env_decay: 0.08,
            lfo_rate: 5.0,
            lfo_pitch: 0.08,
            vel_sens: 0.4,
            ..base(Wave::Sine, Wave::Triangle)
        },
    )
}

pub fn shakuhachi() -> Instrument {
    ana(
        "Shakuhachi",
        0.9,
        Analog {
            osc_mix: 0.0,
            noise_level: 0.35,
            filter: FilterType::BandPass,
            cutoff: 1100.0,
            resonance: 0.3,
            filter_env_amount: 1.5,
            filter_env: Adsr::new(0.01, 0.25, 0.3, 0.2),
            amp_env: Adsr::new(0.08, 0.4, 0.8, 0.25),
            pitch_env_amount: -1.0,
            pitch_env_decay: 0.12,
            lfo_rate: 4.8,
            lfo_pitch: 0.15,
            vel_sens: 0.5,
            ..base(Wave::Sine, Wave::Sine)
        },
    )
}

pub fn synth_flute() -> Instrument {
    ana(
        "Synth Flute",
        0.55,
        Analog {
            osc_mix: 0.0,
            noise_level: 0.06,
            cutoff: 2000.0,
            amp_env: Adsr::new(0.05, 0.3, 0.9, 0.15),
            lfo_rate: 5.2,
            lfo_pitch: 0.1,
            vel_sens: 0.4,
            ..base(Wave::Triangle, Wave::Triangle)
        },
    )
}

pub fn synth_oboe() -> Instrument {
    ana(
        "Synth Reed",
        0.6,
        Analog {
            pulse_width: 0.22,
            osc_mix: 0.3,
            filter: FilterType::BandPass,
            cutoff: 1400.0,
            resonance: 0.4,
            amp_env: Adsr::new(0.04, 0.2, 0.9, 0.12),
            lfo_rate: 5.5,
            lfo_pitch: 0.07,
            ..base(Wave::Square, Wave::Saw)
        },
    )
}

// -------------------------------------------------------------------------- bells & mallets

pub fn glockenspiel() -> Instrument {
    fm(
        "Glockenspiel",
        0.45,
        4,
        0.0,
        [
            op(3.5, 0.0, 0.45, (0.0005, 0.5, 0.0, 0.4), 0.6),
            op(2.0, 0.0, 0.7, (0.0005, 1.6, 0.0, 0.8), 0.3),
            op(7.0, 0.0, 0.2, (0.0005, 0.3, 0.0, 0.3), 0.6),
            op(4.0, 3.0, 0.3, (0.0005, 1.0, 0.0, 0.6), 0.3),
        ],
    )
}

pub fn marimba() -> Instrument {
    fm(
        "Marimba",
        0.65,
        4,
        0.0,
        [
            op(4.0, 0.0, 0.35, (0.0005, 0.07, 0.0, 0.05), 0.7),
            op(1.0, 0.0, 0.8, (0.0005, 0.55, 0.0, 0.15), 0.3),
            op(1.0, 0.0, 0.1, (0.0005, 0.2, 0.0, 0.1), 0.5),
            op(1.0, 0.0, 0.3, (0.0005, 0.35, 0.0, 0.1), 0.3),
        ],
    )
}

pub fn crystal() -> Instrument {
    fm(
        "Crystal",
        0.45,
        5,
        0.1,
        [
            op(7.0, 0.0, 0.3, (0.0005, 2.0, 0.1, 1.5), 0.6),
            op(1.0, -3.0, 0.6, (0.0005, 3.0, 0.2, 2.0), 0.3),
            op(2.01, 3.0, 0.4, (0.0005, 2.5, 0.1, 2.0), 0.3),
            op(4.0, 0.0, 0.25, (0.0005, 1.8, 0.0, 1.5), 0.3),
        ],
    )
}

pub fn celesta() -> Instrument {
    fm(
        "Celesta",
        0.5,
        4,
        0.0,
        [
            op(4.0, 0.0, 0.3, (0.0005, 0.6, 0.0, 0.4), 0.6),
            op(2.0, 0.0, 0.7, (0.0005, 2.0, 0.0, 0.8), 0.3),
            op(1.0, 0.0, 0.15, (0.0005, 0.5, 0.0, 0.3), 0.5),
            op(4.0, 2.0, 0.2, (0.0005, 1.0, 0.0, 0.5), 0.3),
        ],
    )
}

pub fn kalimba() -> Instrument {
    fm(
        "Kalimba",
        0.6,
        4,
        0.0,
        [
            op(3.0, 0.0, 0.4, (0.0005, 0.12, 0.0, 0.1), 0.7),
            op(1.0, 0.0, 0.8, (0.0005, 0.9, 0.0, 0.3), 0.3),
            op(5.4, 0.0, 0.15, (0.0005, 0.08, 0.0, 0.05), 0.7),
            op(2.0, 0.0, 0.2, (0.0005, 0.4, 0.0, 0.2), 0.3),
        ],
    )
}

// ------------------------------------------------------------------------------------ drums

pub fn kick_808() -> Instrument {
    drum(
        "808 Kick",
        1.0,
        Analog {
            osc_mix: 0.0,
            filter: FilterType::Off,
            pitch_env_amount: 24.0,
            pitch_env_decay: 0.06,
            amp_env: Adsr::new(0.0005, 1.2, 0.0, 0.1),
            drive: 0.15,
            key_track: 0.0,
            vel_sens: 0.5,
            ..base(Wave::Sine, Wave::Sine)
        },
    )
}

pub fn punch_kick() -> Instrument {
    drum(
        "909 Kick",
        1.0,
        Analog {
            osc_mix: 0.2,
            filter: FilterType::Off,
            pitch_env_amount: 36.0,
            pitch_env_decay: 0.03,
            amp_env: Adsr::new(0.0005, 0.45, 0.0, 0.06),
            drive: 0.6,
            key_track: 0.0,
            vel_sens: 0.6,
            ..base(Wave::Sine, Wave::Triangle)
        },
    )
}

pub fn simmons_tom() -> Instrument {
    drum(
        "Simmons Tom",
        0.85,
        Analog {
            osc_mix: 0.0,
            noise_level: 0.25,
            cutoff: 1800.0,
            filter_env_amount: 1.5,
            filter_env: Adsr::new(0.0005, 0.2, 0.0, 0.1),
            pitch_env_amount: 14.0,
            pitch_env_decay: 0.25,
            amp_env: Adsr::new(0.0005, 0.8, 0.0, 0.2),
            key_track: 0.6,
            vel_sens: 0.5,
            ..base(Wave::Sine, Wave::Sine)
        },
    )
}

pub fn clap() -> Instrument {
    drum(
        "Hand Clap",
        0.75,
        Analog {
            osc_mix: 0.0,
            filter: FilterType::BandPass,
            cutoff: 1100.0,
            resonance: 0.3,
            key_track: 0.0,
            amp_env: Adsr::new(0.0005, 0.22, 0.0, 0.08),
            vel_sens: 0.6,
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}

pub fn open_hat() -> Instrument {
    drum(
        "Open Hat",
        0.35,
        Analog {
            filter: FilterType::HighPass,
            cutoff: 6500.0,
            resonance: 0.2,
            key_track: 0.0,
            amp_env: Adsr::new(0.0005, 0.45, 0.0, 0.1),
            vel_sens: 0.7,
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}

pub fn rimshot() -> Instrument {
    drum(
        "Rimshot",
        0.6,
        Analog {
            osc2_semi: 7.0,
            osc_mix: 0.4,
            filter: FilterType::HighPass,
            cutoff: 600.0,
            key_track: 0.0,
            amp_env: Adsr::new(0.0005, 0.04, 0.0, 0.02),
            ..base(Wave::Triangle, Wave::Square)
        },
    )
}

// ------------------------------------------------------------------------------- percussion

pub fn cowbell() -> Instrument {
    // two detuned squares (ratio ≈ 540:800 Hz) through a resonant band-pass
    let mut i = drum(
        "Cowbell",
        0.45,
        Analog {
            pulse_width: 0.5,
            osc2_semi: 6.8,
            osc_mix: 0.5,
            filter: FilterType::BandPass,
            cutoff: 800.0,
            resonance: 0.35,
            key_track: 1.0,
            amp_env: Adsr::new(0.0005, 0.3, 0.0, 0.05),
            vel_sens: 0.5,
            ..base(Wave::Square, Wave::Square)
        },
    );
    i.transpose = 12;
    i
}

pub fn claves() -> Instrument {
    let mut i = drum(
        "Claves",
        0.55,
        Analog {
            osc_mix: 0.0,
            filter: FilterType::Off,
            amp_env: Adsr::new(0.0005, 0.06, 0.0, 0.03),
            ..base(Wave::Sine, Wave::Sine)
        },
    );
    i.transpose = 31;
    i
}

pub fn timpani() -> Instrument {
    drum(
        "Timpani",
        0.8,
        Analog {
            osc_mix: 0.0,
            noise_level: 0.05,
            cutoff: 600.0,
            key_track: 0.5,
            pitch_env_amount: 0.8,
            pitch_env_decay: 0.3,
            amp_env: Adsr::new(0.002, 2.0, 0.0, 0.5),
            ..base(Wave::Sine, Wave::Sine)
        },
    )
}

pub fn shaker() -> Instrument {
    drum(
        "Shaker",
        0.3,
        Analog {
            filter: FilterType::HighPass,
            cutoff: 5000.0,
            key_track: 0.0,
            amp_env: Adsr::new(0.02, 0.08, 0.0, 0.04),
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}

// -------------------------------------------------------------------------- rhythm composer
// 808/909-flavoured drum machine voices. Metallic sounds use two square oscillators spread
// into a six-oscillator cluster by wide unison detune, like the originals' square banks.

pub fn metal(cutoff: f32, decay: f32) -> Analog {
    Analog {
        pulse_width: 0.5,
        osc2_semi: 7.4,
        osc_mix: 0.5,
        noise_level: 0.25,
        filter: FilterType::HighPass,
        cutoff,
        resonance: 0.25,
        key_track: 0.0,
        amp_env: Adsr::new(0.0005, decay, 0.0, decay * 0.3),
        unison: 3,
        unison_detune: 70.0,
        vel_sens: 0.7,
        ..base(Wave::Square, Wave::Square)
    }
}

pub fn snare_808() -> Instrument {
    drum(
        "808 Snare",
        0.65,
        Analog {
            osc2_semi: 9.0,
            osc_mix: 0.35,
            noise_level: 0.5,
            filter: FilterType::HighPass,
            cutoff: 250.0,
            key_track: 0.0,
            pitch_env_amount: 3.0,
            pitch_env_decay: 0.02,
            amp_env: Adsr::new(0.0005, 0.2, 0.0, 0.05),
            vel_sens: 0.7,
            ..base(Wave::Triangle, Wave::Triangle)
        },
    )
}

pub fn snare_909() -> Instrument {
    drum(
        "909 Snare",
        0.65,
        Analog {
            osc2_semi: 5.0,
            osc_mix: 0.3,
            noise_level: 0.8,
            filter: FilterType::LowPass,
            cutoff: 7000.0,
            key_track: 0.0,
            pitch_env_amount: 8.0,
            pitch_env_decay: 0.015,
            amp_env: Adsr::new(0.0005, 0.25, 0.0, 0.08),
            drive: 0.3,
            vel_sens: 0.7,
            ..base(Wave::Triangle, Wave::Triangle)
        },
    )
}

pub fn hat_808_closed() -> Instrument {
    drum("808 Closed Hat", 1.0, metal(7000.0, 0.05))
}

pub fn hat_808_open() -> Instrument {
    drum("808 Open Hat", 1.0, metal(7000.0, 0.5))
}

pub fn hat_909_closed() -> Instrument {
    let mut a = metal(8500.0, 0.07);
    a.noise_level = 0.7;
    drum("909 Closed Hat", 0.7, a)
}

pub fn ride_909() -> Instrument {
    let mut a = metal(5000.0, 1.6);
    a.noise_level = 0.15;
    a.osc2_semi = 5.3;
    drum("909 Ride", 0.7, a)
}

pub fn crash_909() -> Instrument {
    let mut a = metal(4500.0, 2.2);
    a.noise_level = 0.9;
    drum("909 Crash", 0.45, a)
}

pub fn tom_808(name: &str, transpose: i8) -> Instrument {
    let mut i = drum(
        name,
        0.8,
        Analog {
            osc_mix: 0.0,
            noise_level: 0.03,
            filter: FilterType::Off,
            pitch_env_amount: 4.0,
            pitch_env_decay: 0.1,
            amp_env: Adsr::new(0.0005, 0.5, 0.0, 0.1),
            vel_sens: 0.5,
            ..base(Wave::Sine, Wave::Sine)
        },
    );
    i.transpose = transpose;
    i
}

pub fn conga_808() -> Instrument {
    let mut i = drum(
        "808 Conga",
        0.7,
        Analog {
            osc_mix: 0.0,
            filter: FilterType::Off,
            pitch_env_amount: 2.0,
            pitch_env_decay: 0.03,
            amp_env: Adsr::new(0.0005, 0.25, 0.0, 0.05),
            ..base(Wave::Sine, Wave::Sine)
        },
    );
    i.transpose = 12;
    i
}

pub fn rim_909() -> Instrument {
    let mut i = drum(
        "909 Rim",
        1.0,
        Analog {
            osc2_semi: 17.0,
            osc_mix: 0.5,
            filter: FilterType::BandPass,
            cutoff: 1300.0,
            resonance: 0.2,
            drive: 0.4,
            key_track: 0.0,
            amp_env: Adsr::new(0.0005, 0.03, 0.0, 0.02),
            ..base(Wave::Triangle, Wave::Triangle)
        },
    );
    i.transpose = 12;
    i
}

pub fn maracas_808() -> Instrument {
    drum(
        "808 Maracas",
        0.6,
        Analog {
            filter: FilterType::HighPass,
            cutoff: 7500.0,
            key_track: 0.0,
            amp_env: Adsr::new(0.0005, 0.04, 0.0, 0.03),
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}

pub fn clap_909() -> Instrument {
    drum(
        "909 Clap",
        0.75,
        Analog {
            filter: FilterType::BandPass,
            cutoff: 1300.0,
            resonance: 0.35,
            key_track: 0.0,
            // a slightly delayed, swelling attack mimics the multi-burst clap envelope
            amp_env: Adsr::new(0.008, 0.3, 0.0, 0.1),
            drive: 0.3,
            vel_sens: 0.6,
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}

// ---------------------------------------------------------------------------- techno & rave

pub fn acid_303() -> Instrument {
    ana(
        "Acid Line",
        0.55,
        Analog {
            osc_mix: 0.0,
            filter: FilterType::LowPass24,
            cutoff: 350.0,
            resonance: 0.85,
            filter_env_amount: 3.5,
            key_track: 0.3,
            filter_env: Adsr::new(0.001, 0.22, 0.0, 0.1),
            amp_env: Adsr::new(0.001, 0.3, 0.8, 0.04),
            drive: 0.35,
            vel_sens: 0.6,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn acid_square() -> Instrument {
    let mut i = acid_303();
    i.name = "Acid Square".into();
    if let InstrumentKind::Analog(a) = &mut i.kind {
        a.osc1 = Wave::Square;
        a.cutoff = 300.0;
    }
    i
}

pub fn hoover() -> Instrument {
    ana(
        "Hoover",
        0.35,
        Analog {
            pulse_width: 0.3,
            osc2_semi: -12.0,
            osc_mix: 0.45,
            lfo_rate: 1.2,
            lfo_pw: 0.25,
            cutoff: 3500.0,
            resonance: 0.1,
            pitch_env_amount: -5.0,
            pitch_env_decay: 0.18,
            amp_env: Adsr::new(0.01, 0.4, 0.85, 0.5),
            unison: 7,
            unison_detune: 45.0,
            stereo_spread: 1.0,
            drive: 0.25,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn rave_stab() -> Instrument {
    ana(
        "Rave Stab",
        0.4,
        Analog {
            osc2_semi: 7.0,
            osc_mix: 0.45,
            sub_level: 0.2,
            cutoff: 2400.0,
            resonance: 0.3,
            filter_env_amount: 2.5,
            filter_env: Adsr::new(0.0005, 0.18, 0.15, 0.1),
            amp_env: Adsr::new(0.0005, 0.35, 0.0, 0.12),
            unison: 3,
            unison_detune: 18.0,
            stereo_spread: 0.7,
            drive: 0.3,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn house_organ() -> Instrument {
    fm(
        "House Organ",
        0.7,
        7,
        0.2,
        [
            op(0.5, 0.0, 0.7, (0.001, 0.35, 0.3, 0.06), 0.4),
            op(1.0, 0.0, 0.6, (0.001, 0.3, 0.35, 0.06), 0.4),
            op(2.0, 2.0, 0.4, (0.001, 0.2, 0.2, 0.06), 0.5),
            op(4.0, 0.0, 0.18, (0.001, 0.08, 0.0, 0.05), 0.6),
        ],
    )
}

pub fn reese_bass() -> Instrument {
    ana(
        "Reese Bass",
        0.6,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 18.0,
            filter: FilterType::LowPass24,
            cutoff: 420.0,
            resonance: 0.2,
            amp_env: Adsr::new(0.005, 0.5, 0.95, 0.15),
            unison: 2,
            unison_detune: 22.0,
            stereo_spread: 0.3,
            drive: 0.4,
            lfo_rate: 0.15,
            lfo_cutoff: 0.6,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn gabber_kick() -> Instrument {
    drum(
        "Gabber Kick",
        0.6,
        Analog {
            osc_mix: 0.3,
            filter: FilterType::LowPass,
            cutoff: 2500.0,
            key_track: 0.0,
            pitch_env_amount: 30.0,
            pitch_env_decay: 0.04,
            amp_env: Adsr::new(0.0005, 0.6, 0.2, 0.08),
            drive: 1.0,
            ..base(Wave::Sine, Wave::Triangle)
        },
    )
}

pub fn dub_chord() -> Instrument {
    ana(
        "Dub Chord",
        0.8,
        Analog {
            osc2_semi: 7.0,
            osc_mix: 0.45,
            filter: FilterType::BandPass,
            cutoff: 900.0,
            resonance: 0.45,
            filter_env_amount: 1.5,
            filter_env: Adsr::new(0.002, 0.3, 0.2, 0.6),
            amp_env: Adsr::new(0.002, 0.5, 0.25, 0.9),
            unison: 2,
            unison_detune: 10.0,
            stereo_spread: 0.8,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn bleep() -> Instrument {
    ana(
        "Bleep",
        0.5,
        Analog {
            osc_mix: 0.0,
            filter: FilterType::Off,
            amp_env: Adsr::new(0.001, 0.12, 0.0, 0.05),
            ..base(Wave::Sine, Wave::Sine)
        },
    )
}

pub fn sine_sub() -> Instrument {
    ana(
        "Sine Sub",
        0.8,
        Analog {
            osc_mix: 0.0,
            filter: FilterType::Off,
            drive: 0.15,
            amp_env: Adsr::new(0.004, 0.4, 0.9, 0.08),
            ..base(Wave::Sine, Wave::Sine)
        },
    )
}

pub fn trance_pluck() -> Instrument {
    ana(
        "Trance Pluck",
        0.4,
        Analog {
            osc2_semi: 12.0,
            osc_mix: 0.3,
            filter: FilterType::LowPass24,
            cutoff: 600.0,
            resonance: 0.3,
            filter_env_amount: 4.0,
            filter_env: Adsr::new(0.0005, 0.18, 0.05, 0.2),
            amp_env: Adsr::new(0.0005, 0.45, 0.0, 0.3),
            unison: 5,
            unison_detune: 24.0,
            stereo_spread: 0.9,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn euro_lead() -> Instrument {
    ana(
        "Eurodance Lead",
        0.38,
        Analog {
            osc2_semi: 12.0,
            pulse_width: 0.35,
            osc_mix: 0.4,
            cutoff: 3800.0,
            resonance: 0.2,
            filter_env_amount: 1.0,
            amp_env: Adsr::new(0.003, 0.25, 0.8, 0.15),
            unison: 3,
            unison_detune: 16.0,
            stereo_spread: 0.7,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn detroit_strings() -> Instrument {
    let mut i = string_ensemble();
    i.name = "Detroit Strings".into();
    if let InstrumentKind::Analog(a) = &mut i.kind {
        a.cutoff = 2200.0;
        a.amp_env = Adsr::new(0.6, 1.0, 0.9, 2.0);
    }
    i
}

pub fn minimal_click() -> Instrument {
    drum(
        "Minimal Click",
        0.9,
        Analog {
            osc_mix: 0.0,
            filter: FilterType::HighPass,
            cutoff: 1500.0,
            key_track: 0.0,
            amp_env: Adsr::new(0.0005, 0.03, 0.0, 0.01),
            ..base(Wave::Square, Wave::Square)
        },
    )
}

// ---------------------------------------------------------------------------------- hits & fx

pub fn orchestra_hit() -> Instrument {
    drum(
        "Orchestra Hit",
        0.5,
        Analog {
            osc2_semi: 7.0,
            osc_mix: 0.4,
            sub_level: 0.4,
            drive: 0.3,
            cutoff: 3000.0,
            filter_env_amount: 2.0,
            filter_env: Adsr::new(0.0005, 0.15, 0.3, 0.2),
            amp_env: Adsr::new(0.0005, 0.5, 0.0, 0.15),
            pitch_env_amount: 1.0,
            pitch_env_decay: 0.02,
            unison: 5,
            unison_detune: 30.0,
            stereo_spread: 0.8,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn laser_zap() -> Instrument {
    drum(
        "Laser Zap",
        0.8,
        Analog {
            osc_mix: 0.0,
            filter: FilterType::LowPass24,
            cutoff: 3000.0,
            pitch_env_amount: 48.0,
            pitch_env_decay: 0.12,
            amp_env: Adsr::new(0.0005, 0.3, 0.0, 0.1),
            ..base(Wave::Square, Wave::Square)
        },
    )
}

pub fn scifi_sweep() -> Instrument {
    ana(
        "Sci-Fi Sweep",
        0.4,
        Analog {
            osc2_semi: 0.5,
            filter: FilterType::BandPass,
            cutoff: 800.0,
            resonance: 0.7,
            lfo_rate: 0.5,
            lfo_cutoff: 3.0,
            amp_env: Adsr::new(0.3, 1.0, 0.9, 1.5),
            unison: 3,
            unison_detune: 20.0,
            stereo_spread: 1.0,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn noise_riser() -> Instrument {
    ana(
        "Noise Riser",
        0.9,
        Analog {
            filter: FilterType::BandPass,
            cutoff: 250.0,
            resonance: 0.6,
            filter_env_amount: 5.0,
            filter_env: Adsr::new(3.0, 1.0, 1.0, 1.0),
            amp_env: Adsr::new(2.5, 1.0, 1.0, 0.8),
            key_track: 0.0,
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}

pub fn thunder_drop() -> Instrument {
    drum(
        "Thunder Drop",
        0.8,
        Analog {
            osc_mix: 0.6,
            cutoff: 200.0,
            filter_env_amount: 3.0,
            filter_env: Adsr::new(0.001, 2.0, 0.0, 1.0),
            pitch_env_amount: 12.0,
            pitch_env_decay: 0.6,
            amp_env: Adsr::new(0.001, 3.0, 0.0, 1.0),
            drive: 0.5,
            key_track: 0.0,
            ..base(Wave::Sine, Wave::Noise)
        },
    )
}

// ------------------------------------------------------------------- cinematic / polysynth
// Slow-swelling, heavily modulated polysynth voices in the spirit of early-80s film scores.

pub fn poly_brass() -> Instrument {
    ana(
        "Polysynth Brass",
        0.42,
        Analog {
            osc2_detune: 7.0,
            osc_mix: 0.5,
            cutoff: 500.0,
            resonance: 0.15,
            filter_env_amount: 2.5,
            filter_env: Adsr::new(0.5, 1.5, 0.5, 1.5),
            amp_env: Adsr::new(0.25, 1.0, 0.9, 1.6),
            pitch_env_amount: -0.3,
            pitch_env_decay: 0.25,
            lfo_rate: 5.0,
            lfo_pitch: 0.06,
            unison: 2,
            unison_detune: 10.0,
            stereo_spread: 0.8,
            vel_sens: 0.4,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn space_lead() -> Instrument {
    ana(
        "Space Lead",
        0.42,
        Analog {
            osc2_detune: 5.0,
            osc_mix: 0.3,
            cutoff: 1800.0,
            resonance: 0.25,
            filter_env_amount: 1.2,
            filter_env: Adsr::new(0.15, 1.0, 0.6, 1.0),
            amp_env: Adsr::new(0.08, 0.5, 0.9, 1.2),
            lfo_rate: 5.0,
            lfo_pitch: 0.12,
            unison: 2,
            unison_detune: 6.0,
            stereo_spread: 0.5,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn nebula_pad() -> Instrument {
    ana(
        "Nebula Pad",
        0.45,
        Analog {
            osc2_semi: 12.0,
            osc2_detune: 6.0,
            osc_mix: 0.35,
            filter: FilterType::LowPass24,
            cutoff: 500.0,
            resonance: 0.5,
            filter_env_amount: 1.0,
            filter_env: Adsr::new(2.0, 2.0, 0.6, 3.0),
            lfo_rate: 0.06,
            lfo_cutoff: 1.8,
            amp_env: Adsr::new(1.5, 1.0, 0.9, 3.0),
            unison: 3,
            unison_detune: 14.0,
            stereo_spread: 1.0,
            vel_sens: 0.2,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn gong() -> Instrument {
    let mut i = fm(
        "Gong",
        0.6,
        4,
        0.4,
        [
            op(1.41, 0.0, 0.5, (0.002, 3.0, 0.1, 3.0), 0.3),
            op(1.0, 0.0, 0.75, (0.01, 6.0, 0.0, 4.0), 0.2),
            op(2.76, 0.0, 0.35, (0.002, 2.0, 0.0, 2.0), 0.3),
            op(0.5, 7.0, 0.5, (0.02, 5.0, 0.0, 4.0), 0.2),
        ],
    );
    i.nna = Nna::Continue;
    i
}

pub fn ocean_swell() -> Instrument {
    ana(
        "Ocean Swell",
        1.0,
        Analog {
            cutoff: 900.0,
            resonance: 0.2,
            lfo_rate: 0.12,
            lfo_cutoff: 1.5,
            key_track: 0.0,
            amp_env: Adsr::new(2.0, 1.0, 1.0, 3.0),
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}

// ----------------------------------------------------------------- late-70s french electronic
// Phased string machines, bouncing sequencer basses and the soft preset-rhythm box sound.

pub fn phased_strings() -> Instrument {
    ana(
        "Phased Strings",
        0.42,
        Analog {
            osc2_semi: 12.0,
            osc2_detune: 4.0,
            osc_mix: 0.4,
            cutoff: 3200.0,
            resonance: 0.05,
            amp_env: Adsr::new(0.35, 1.0, 0.9, 1.5),
            unison: 3,
            unison_detune: 14.0,
            stereo_spread: 0.8,
            phaser: 0.9,
            phaser_rate: 0.18,
            lfo_rate: 5.5,
            lfo_pitch: 0.05,
            vel_sens: 0.2,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn bounce_bass() -> Instrument {
    ana(
        "Bounce Bass",
        0.65,
        Analog {
            pulse_width: 0.4,
            osc_mix: 0.35,
            osc2_detune: 6.0,
            cutoff: 380.0,
            resonance: 0.45,
            filter_env_amount: 3.2,
            key_track: 0.3,
            filter_env: Adsr::new(0.001, 0.16, 0.1, 0.1),
            amp_env: Adsr::new(0.001, 0.35, 0.5, 0.08),
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn ether_lead() -> Instrument {
    ana(
        "Ether Lead",
        0.45,
        Analog {
            pulse_width: 0.3,
            osc_mix: 0.25,
            cutoff: 1600.0,
            resonance: 0.35,
            filter_env_amount: 0.8,
            filter_env: Adsr::new(0.05, 0.4, 0.6, 0.5),
            amp_env: Adsr::new(0.04, 0.3, 0.9, 0.4),
            lfo_rate: 5.2,
            lfo_pitch: 0.14,
            ..base(Wave::Square, Wave::Triangle)
        },
    )
}

pub fn laser_harp() -> Instrument {
    ana(
        "Laser Harp",
        0.4,
        Analog {
            osc2_semi: 12.0,
            osc_mix: 0.3,
            cutoff: 1400.0,
            resonance: 0.35,
            filter_env_amount: 2.5,
            filter_env: Adsr::new(0.001, 0.5, 0.3, 0.8),
            amp_env: Adsr::new(0.002, 1.2, 0.5, 1.0),
            unison: 2,
            unison_detune: 8.0,
            stereo_spread: 0.6,
            lfo_rate: 5.0,
            lfo_pitch: 0.05,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn seq_pluck() -> Instrument {
    ana(
        "Sequence Pluck",
        0.5,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 7.0,
            filter: FilterType::LowPass24,
            cutoff: 500.0,
            resonance: 0.55,
            filter_env_amount: 3.0,
            filter_env: Adsr::new(0.0005, 0.12, 0.05, 0.1),
            amp_env: Adsr::new(0.0005, 0.25, 0.2, 0.1),
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn box_kick() -> Instrument {
    drum(
        "Box Kick",
        0.9,
        Analog {
            osc_mix: 0.0,
            filter: FilterType::Off,
            pitch_env_amount: 7.0,
            pitch_env_decay: 0.03,
            amp_env: Adsr::new(0.0005, 0.22, 0.0, 0.05),
            vel_sens: 0.5,
            ..base(Wave::Sine, Wave::Sine)
        },
    )
}

pub fn box_tick() -> Instrument {
    drum(
        "Box Tick",
        0.7,
        Analog {
            filter: FilterType::HighPass,
            cutoff: 8000.0,
            key_track: 0.0,
            amp_env: Adsr::new(0.0005, 0.03, 0.0, 0.02),
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}

pub fn wood_block() -> Instrument {
    let mut i = drum(
        "Wood Block",
        0.6,
        Analog {
            osc2_semi: 7.0,
            osc_mix: 0.3,
            filter: FilterType::Off,
            pitch_env_amount: 3.0,
            pitch_env_decay: 0.01,
            amp_env: Adsr::new(0.0005, 0.07, 0.0, 0.03),
            ..base(Wave::Triangle, Wave::Sine)
        },
    );
    i.transpose = 24;
    i
}

pub fn box_snare() -> Instrument {
    drum(
        "Box Snare",
        0.6,
        Analog {
            osc_mix: 0.0,
            noise_level: 0.6,
            filter: FilterType::BandPass,
            cutoff: 2500.0,
            resonance: 0.2,
            key_track: 0.0,
            amp_env: Adsr::new(0.0005, 0.12, 0.0, 0.05),
            ..base(Wave::Triangle, Wave::Triangle)
        },
    )
}

pub fn wind_sweep() -> Instrument {
    ana(
        "Wind Sweep",
        1.0,
        Analog {
            filter: FilterType::BandPass,
            cutoff: 700.0,
            resonance: 0.7,
            lfo_rate: 0.09,
            lfo_cutoff: 2.0,
            key_track: 0.0,
            amp_env: Adsr::new(1.5, 1.0, 1.0, 2.5),
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}

// ------------------------------------------------------------------------------------ electro
// Robot pop: vocoder-like formant voices, pure square melodies, tight electronic drums.

pub fn robot_choir() -> Instrument {
    ana(
        "Robot Choir",
        0.55,
        Analog {
            pulse_width: 0.3,
            osc_mix: 0.4,
            osc2_detune: 6.0,
            filter: FilterType::Formant,
            vowel: 3.0,
            resonance: 0.6,
            lfo_rate: 0.3,
            lfo_cutoff: 0.3,
            amp_env: Adsr::new(0.15, 0.5, 0.9, 0.6),
            unison: 2,
            unison_detune: 8.0,
            stereo_spread: 0.7,
            vel_sens: 0.3,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn robot_voice() -> Instrument {
    ana(
        "Robot Voice",
        0.6,
        Analog {
            pulse_width: 0.2,
            osc_mix: 0.3,
            noise_level: 0.05,
            filter: FilterType::Formant,
            vowel: 0.0,
            resonance: 0.7,
            amp_env: Adsr::new(0.01, 0.2, 0.85, 0.06),
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn vocoder_lead() -> Instrument {
    ana(
        "Vocoder Lead",
        0.55,
        Analog {
            osc_mix: 0.3,
            osc2_semi: 12.0,
            filter: FilterType::Formant,
            vowel: 4.0,
            resonance: 0.55,
            // "oo-wah": the filter envelope opens the vowel from U toward E, then settles back
            filter_env_amount: -3.0,
            filter_env: Adsr::new(0.08, 0.35, 0.0, 0.2),
            amp_env: Adsr::new(0.02, 0.3, 0.85, 0.25),
            lfo_rate: 5.0,
            lfo_pitch: 0.06,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn pure_square() -> Instrument {
    ana(
        "Pure Square",
        0.42,
        Analog {
            osc_mix: 0.0,
            cutoff: 3000.0,
            resonance: 0.1,
            filter_env_amount: 0.6,
            filter_env: Adsr::new(0.002, 0.2, 0.4, 0.1),
            amp_env: Adsr::new(0.002, 0.15, 0.8, 0.08),
            vel_sens: 0.3,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

pub fn electro_kick() -> Instrument {
    drum(
        "Electro Kick",
        1.0,
        Analog {
            osc_mix: 0.08,
            filter: FilterType::Off,
            pitch_env_amount: 24.0,
            pitch_env_decay: 0.015,
            amp_env: Adsr::new(0.0005, 0.3, 0.0, 0.05),
            drive: 0.2,
            vel_sens: 0.5,
            ..base(Wave::Sine, Wave::Square)
        },
    )
}

pub fn electro_snare() -> Instrument {
    drum(
        "Electro Snare",
        0.7,
        Analog {
            osc_mix: 0.0,
            noise_level: 0.7,
            filter: FilterType::HighPass,
            cutoff: 400.0,
            key_track: 0.0,
            pitch_env_amount: 6.0,
            pitch_env_decay: 0.02,
            amp_env: Adsr::new(0.0005, 0.15, 0.0, 0.05),
            vel_sens: 0.6,
            ..base(Wave::Triangle, Wave::Triangle)
        },
    )
}

pub fn metal_hit() -> Instrument {
    let mut i = fm(
        "Metal Hit",
        0.5,
        4,
        0.35,
        [
            op(3.53, 0.0, 0.55, (0.0005, 0.25, 0.0, 0.2), 0.6),
            op(1.0, 0.0, 0.75, (0.0005, 0.6, 0.0, 0.3), 0.3),
            op(5.19, 0.0, 0.4, (0.0005, 0.15, 0.0, 0.1), 0.6),
            op(1.41, 0.0, 0.5, (0.0005, 0.4, 0.0, 0.3), 0.3),
        ],
    );
    i.nna = Nna::Cut;
    i
}

pub fn electro_bass() -> Instrument {
    ana(
        "Electro Bass",
        0.65,
        Analog {
            pulse_width: 0.35,
            osc_mix: 0.0,
            cutoff: 700.0,
            resonance: 0.25,
            filter_env_amount: 1.8,
            filter_env: Adsr::new(0.001, 0.1, 0.2, 0.05),
            amp_env: Adsr::new(0.001, 0.18, 0.0, 0.05),
            ..base(Wave::Square, Wave::Square)
        },
    )
}

pub fn calculator() -> Instrument {
    let mut i = drum(
        "Calculator Blip",
        0.45,
        Analog {
            pulse_width: 0.25,
            osc_mix: 0.0,
            filter: FilterType::Off,
            amp_env: Adsr::new(0.0005, 0.06, 0.0, 0.02),
            ..base(Wave::Square, Wave::Square)
        },
    );
    i.nna = Nna::Cut;
    i
}

// ----------------------------------------------------------------------------- miami nights

/// Expressive, slightly overdriven lead that sings like a guitar; write bends with Gxx.
pub fn night_lead() -> Instrument {
    ana(
        "Night Lead",
        0.4,
        Analog {
            osc2_detune: 7.0,
            osc_mix: 0.4,
            cutoff: 2200.0,
            resonance: 0.3,
            filter_env_amount: 1.0,
            filter_env: Adsr::new(0.01, 0.5, 0.6, 0.3),
            amp_env: Adsr::new(0.01, 0.3, 0.9, 0.35),
            drive: 0.5,
            lfo_rate: 5.5,
            lfo_pitch: 0.12,
            unison: 2,
            unison_detune: 6.0,
            stereo_spread: 0.4,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

/// Heroic, overdriven "guitar" lead for big movie anthems; bend into notes with Gxx.
pub fn anthem_guitar() -> Instrument {
    ana(
        "Anthem Guitar",
        0.36,
        Analog {
            osc2_detune: 10.0,
            osc_mix: 0.5,
            cutoff: 2600.0,
            resonance: 0.2,
            filter_env_amount: 0.8,
            filter_env: Adsr::new(0.005, 0.6, 0.6, 0.4),
            amp_env: Adsr::new(0.01, 0.5, 0.85, 0.5),
            drive: 0.9,
            lfo_rate: 5.5,
            lfo_pitch: 0.14,
            unison: 2,
            unison_detune: 8.0,
            stereo_spread: 0.5,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn keytar_lead() -> Instrument {
    Instrument {
        glide: 0.035,
        legato: true,
        ..ana(
            "Keytar Lead",
            0.34,
            Analog {
                osc2: Wave::Square,
                osc2_detune: 7.0,
                osc_mix: 0.45,
                pulse_width: 0.35,
                drive: 0.85,
                cutoff: 3200.0,
                resonance: 0.25,
                filter_env_amount: 1.0,
                filter_env: Adsr::new(0.003, 0.35, 0.55, 0.3),
                amp_env: Adsr::new(0.004, 0.3, 0.9, 0.25),
                key_track: 0.5,
                lfo_rate: 5.8,
                lfo_pitch: 0.25,
                lfo_delay: 0.35,
                hpf: 120.0,
                ..base(Wave::Saw, Wave::Square)
            },
        )
    }
}

pub fn tambourine() -> Instrument {
    let mut a = metal(7000.0, 0.14);
    a.noise_level = 0.9;
    a.osc_mix = 0.5;
    drum("Tambourine", 0.6, a)
}

// ------------------------------------------------------------------------------------- init

pub fn init_fm() -> Instrument {
    Instrument::new("Init FM", InstrumentKind::Fm(Fm::default()))
}

pub fn init_sample() -> Instrument {
    Instrument::new(
        "Init Sample (^L to load)",
        InstrumentKind::Sample(SampleInst::default()),
    )
}

// ---------------------------------------------------------------------------- jupiter style
// Big 80s analog poly sounds: two VCOs with PWM, sync and cross-mod, a 24 dB low-pass with a
// separate high-pass, and lush unison.

/// Big two-saw poly brass: the filter swells open on every chord.
pub fn jp_brass() -> Instrument {
    ana(
        "JP Brass",
        0.42,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 9.0,
            filter: FilterType::LowPass24,
            cutoff: 700.0,
            resonance: 0.15,
            filter_env_amount: 2.6,
            filter_env: Adsr::new(0.08, 0.6, 0.45, 0.4),
            amp_env: Adsr::new(0.03, 0.4, 0.85, 0.45),
            key_track: 0.6,
            unison: 2,
            unison_detune: 10.0,
            stereo_spread: 0.5,
            lfo_rate: 5.5,
            lfo_pitch: 0.03,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// Lush PWM strings, high-passed so they float above the bass.
pub fn jp_strings() -> Instrument {
    ana(
        "JP Strings",
        0.45,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 6.0,
            pulse_width: 0.5,
            lfo_rate: 0.7,
            lfo_pw: 0.3,
            filter: FilterType::LowPass,
            cutoff: 3200.0,
            resonance: 0.05,
            key_track: 0.4,
            hpf: 220.0,
            amp_env: Adsr::new(0.6, 1.0, 0.9, 1.4),
            unison: 3,
            unison_detune: 14.0,
            stereo_spread: 0.85,
            phaser: 0.25,
            phaser_rate: 0.12,
            ..base(Wave::Square, Wave::Saw)
        },
    )
}

/// Screaming sync lead: osc2 swept against osc1 by the filter envelope.
pub fn jp_sync_lead() -> Instrument {
    ana(
        "JP Sync Lead",
        0.38,
        Analog {
            sync: true,
            osc_mix: 0.75,
            osc2_semi: 7.0,
            osc2_env: 18.0,
            filter: FilterType::LowPass,
            cutoff: 3500.0,
            resonance: 0.2,
            filter_env_amount: 1.0,
            filter_env: Adsr::new(0.001, 0.7, 0.25, 0.5),
            amp_env: Adsr::new(0.004, 0.5, 0.8, 0.35),
            drive: 0.25,
            lfo_rate: 5.2,
            lfo_pitch: 0.06,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// The Berlin-school sequencer voice: a short, resonant 24 dB pluck.
pub fn jp_sequencer() -> Instrument {
    ana(
        "JP Sequencer",
        0.5,
        Analog {
            osc_mix: 0.35,
            osc2_semi: 12.0,
            pulse_width: 0.35,
            filter: FilterType::LowPass24,
            cutoff: 380.0,
            resonance: 0.62,
            filter_env_amount: 3.4,
            filter_env: Adsr::new(0.0005, 0.14, 0.0, 0.1),
            key_track: 0.5,
            amp_env: Adsr::new(0.0005, 0.22, 0.15, 0.12),
            ..base(Wave::Square, Wave::Saw)
        },
    )
}

/// Round sequencer bass: saw plus sub through the 24 dB filter.
pub fn jp_seq_bass() -> Instrument {
    ana(
        "JP Seq Bass",
        0.55,
        Analog {
            osc_mix: 0.3,
            osc2_detune: 5.0,
            sub_level: 0.35,
            filter: FilterType::LowPass24,
            cutoff: 260.0,
            resonance: 0.35,
            filter_env_amount: 2.8,
            filter_env: Adsr::new(0.0005, 0.18, 0.1, 0.1),
            key_track: 0.3,
            amp_env: Adsr::new(0.0005, 0.3, 0.55, 0.08),
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

/// Cross-modulated bell: a sine rung by a second sine an octave and a fifth up.
pub fn jp_cross_bell() -> Instrument {
    ana(
        "JP Cross Bell",
        0.5,
        Analog {
            osc_mix: 0.0,
            osc2_semi: 19.0,
            cross_mod: 0.45,
            filter: FilterType::LowPass,
            cutoff: 1800.0,
            resonance: 0.0,
            filter_env_amount: 2.0,
            filter_env: Adsr::new(0.001, 1.2, 0.0, 1.0),
            key_track: 0.6,
            amp_env: Adsr::new(0.001, 2.2, 0.0, 1.6),
            ..base(Wave::Sine, Wave::Sine)
        },
    )
}

/// Dark growling bass: a saw cross-modulated by a square an octave below.
pub fn jp_growl_bass() -> Instrument {
    ana(
        "JP Growl Bass",
        0.5,
        Analog {
            osc_mix: 0.2,
            osc2_semi: -12.0,
            cross_mod: 0.25,
            filter: FilterType::LowPass24,
            cutoff: 400.0,
            resonance: 0.3,
            filter_env_amount: 2.0,
            filter_env: Adsr::new(0.001, 0.4, 0.2, 0.2),
            amp_env: Adsr::new(0.002, 0.4, 0.7, 0.15),
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

/// Slow sweeping pad: the filter breathes with a slow LFO over stacked detuned saws.
pub fn jp_sweep_pad() -> Instrument {
    ana(
        "JP Sweep Pad",
        0.45,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 8.0,
            filter: FilterType::LowPass24,
            cutoff: 500.0,
            resonance: 0.45,
            filter_env_amount: 2.5,
            filter_env: Adsr::new(2.5, 3.0, 0.5, 2.0),
            lfo_rate: 0.15,
            lfo_cutoff: 0.6,
            amp_env: Adsr::new(1.2, 1.0, 0.9, 2.5),
            unison: 3,
            unison_detune: 12.0,
            stereo_spread: 0.9,
            hpf: 120.0,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// Glassy arpeggio voice: a square with a touch of cross-mod from a sine two octaves up.
pub fn jp_glass_arp() -> Instrument {
    ana(
        "JP Glass Arp",
        0.45,
        Analog {
            osc_mix: 0.3,
            osc2_semi: 24.0,
            cross_mod: 0.15,
            pulse_width: 0.4,
            filter: FilterType::LowPass,
            cutoff: 2500.0,
            resonance: 0.3,
            filter_env_amount: 1.5,
            filter_env: Adsr::new(0.0005, 0.25, 0.1, 0.2),
            amp_env: Adsr::new(0.0005, 0.35, 0.1, 0.3),
            ..base(Wave::Square, Wave::Sine)
        },
    )
}

/// Fat solo lead: five stacked saws, made for Gxx glides.
pub fn jp_unison_lead() -> Instrument {
    ana(
        "JP Unison Lead",
        0.36,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 6.0,
            unison: 5,
            unison_detune: 18.0,
            stereo_spread: 0.4,
            filter: FilterType::LowPass24,
            cutoff: 2200.0,
            resonance: 0.25,
            filter_env_amount: 1.2,
            filter_env: Adsr::new(0.01, 0.8, 0.5, 0.4),
            amp_env: Adsr::new(0.01, 0.3, 0.9, 0.4),
            lfo_rate: 5.0,
            lfo_pitch: 0.08,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// Punchy poly stab for chords on the beat.
pub fn jp_poly_stab() -> Instrument {
    ana(
        "JP Poly Stab",
        0.45,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 7.0,
            filter: FilterType::LowPass24,
            cutoff: 900.0,
            resonance: 0.2,
            filter_env_amount: 2.5,
            filter_env: Adsr::new(0.001, 0.3, 0.2, 0.25),
            amp_env: Adsr::new(0.002, 0.5, 0.3, 0.3),
            unison: 2,
            unison_detune: 9.0,
            stereo_spread: 0.6,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

/// The whole factory library in display order.
pub fn factory() -> Vec<Preset> {
    let list: Vec<(&'static str, Vec<Instrument>)> = vec![
        (
            "Keys",
            vec![
                dx_piano(),
                fm_epiano(),
                tine_piano(),
                fm_grand(),
                club_piano(),
                clav(),
                drawbar_organ(),
                synth_pluck(),
                seq_pluck(),
                fm_harpsichord(),
            ],
        ),
        (
            "Bass",
            vec![
                analog_bass(),
                bounce_bass(),
                ladder_bass(),
                pulse_bass(),
                sub_bass(),
                octave_bass(),
                fm_bass(),
                lately_bass(),
                solid_bass(),
                slap_bass(),
            ],
        ),
        (
            "Leads",
            vec![
                analog_lead(),
                night_lead(),
                anthem_guitar(),
                keytar_lead(),
                space_lead(),
                ether_lead(),
                laser_harp(),
                sync_lead(),
                square_lead(),
                supersaw_lead(),
                fifth_lead(),
                whistle_lead(),
            ],
        ),
        (
            "Pads & Strings",
            vec![
                analog_pad(),
                nebula_pad(),
                phased_strings(),
                juno_pad(),
                warm_pad(),
                string_ensemble(),
                cinema_strings(),
                glass_pad(),
                synth_choir(),
                sweep_pad(),
            ],
        ),
        (
            "Brass & Winds",
            vec![
                synth_brass(),
                poly_brass(),
                jump_brass(),
                fm_brass(),
                pan_flute(),
                shakuhachi(),
                synth_flute(),
                synth_oboe(),
            ],
        ),
        (
            "Bells & Mallets",
            vec![
                fm_bell(),
                tubular_bell(),
                glockenspiel(),
                celesta(),
                crystal(),
                marimba(),
                kalimba(),
            ],
        ),
        (
            "Drums",
            vec![
                kick(),
                snare(),
                gated_snare(),
                clap(),
                hihat(),
                open_hat(),
                rimshot(),
                big_tom(),
            ],
        ),
        (
            "Rock Kit",
            vec![
                drum::rock_kick(),
                drum::rock_snare(),
                drum::rock_tom(),
                drum::rock_hat(),
                drum::rock_open_hat(),
                drum::rock_ride(),
                drum::rock_crash(),
            ],
        ),
        (
            "Percussion",
            vec![
                cowbell(),
                claves(),
                shaker(),
                tambourine(),
                timpani(),
                gong(),
            ],
        ),
        (
            "Rhythm Composer",
            vec![
                kick_808(),
                punch_kick(),
                snare_808(),
                snare_909(),
                clap_909(),
                hat_808_closed(),
                hat_808_open(),
                hat_909_closed(),
                ride_909(),
                crash_909(),
                tom_808("808 Low Tom", -5),
                tom_808("808 Mid Tom", 0),
                tom_808("808 High Tom", 5),
                conga_808(),
                rim_909(),
                maracas_808(),
                box_kick(),
                box_snare(),
                box_tick(),
                wood_block(),
            ],
        ),
        (
            "Techno",
            vec![
                acid_303(),
                acid_square(),
                dub_chord(),
                bleep(),
                sine_sub(),
                detroit_strings(),
                minimal_click(),
            ],
        ),
        (
            "Trance",
            vec![
                super::trance::kick(),
                super::trance::clap(),
                super::trance::snare(),
                super::trance::hat(),
                super::trance::open_hat(),
                super::trance::crash(),
                super::trance::bass(),
                super::trance::gate_pad(),
                super::trance::strings(),
                trance_pluck(),
                super::trance::riser(),
                super::trance::downlifter(),
            ],
        ),
        (
            "Rave",
            vec![hoover(), rave_stab(), euro_lead(), gabber_kick()],
        ),
        (
            "Drum & Bass",
            vec![
                super::dnb::kick(),
                super::dnb::snare(),
                super::dnb::hat(),
                super::dnb::ride(),
                super::dnb::sub(),
                reese_bass(),
                super::dnb::atmos_pad(),
                super::dnb::rain(),
            ],
        ),
        (
            "Jungle",
            vec![
                super::jungle::kick(),
                super::jungle::snare(),
                super::jungle::hat(),
                super::jungle::ride(),
                super::jungle::skank(),
                super::jungle::ragga_stab(),
                super::jungle::siren(),
                super::jungle::reverse_cymbal(),
            ],
        ),
        (
            "Ambient",
            vec![
                super::ambient::tape_bell(),
                super::ambient::glass_shimmer(),
                super::ambient::drift_pad(),
                super::ambient::deep_drone(),
                super::ambient::wind(),
                super::ambient::felt_pluck(),
            ],
        ),
        (
            "Dubstep",
            vec![
                super::dubstep::kick(),
                super::dubstep::snare(),
                super::dubstep::hat(),
                super::dubstep::rim(),
                super::dubstep::wobble_quarter(),
                super::dubstep::wobble_eighth(),
                super::dubstep::wobble_triplet(),
                super::dubstep::sub(),
                super::dubstep::dark_pad(),
            ],
        ),
        (
            "EBM & Industrial",
            vec![
                super::ebm::kick(),
                super::ebm::snare(),
                super::ebm::hat(),
                super::ebm::anvil(),
                super::ebm::noise_burst(),
                super::ebm::barked_voice(),
                super::ebm::steel_stab(),
                super::ebm::drone(),
                super::ebm::machine_hiss(),
            ],
        ),
        (
            "Trap",
            vec![
                super::trap::kick(),
                super::trap::bass_808(),
                super::trap::clap(),
                super::trap::snap(),
                super::trap::hat(),
                super::trap::open_hat(),
                super::trap::bell(),
                super::trap::crushed_keys(),
                super::trap::night_pad(),
            ],
        ),
        (
            "Synthwave",
            vec![
                super::synthwave::outrun_lead(),
                super::synthwave::electronic_tom(),
            ],
        ),
        (
            "Happy Hardcore",
            vec![
                super::hardcore::kick(),
                super::hardcore::clap(),
                super::hardcore::roll_snare(),
                super::hardcore::offbeat_hat(),
                super::hardcore::offbeat_bass(),
                super::hardcore::rave_piano(),
                super::hardcore::hook_saw(),
                super::hardcore::helium_vox(),
                super::hardcore::euphoria_pad(),
                super::hardcore::rave_riser(),
            ],
        ),
        (
            "House",
            vec![
                super::house::kick(),
                super::house::clap(),
                super::house::rim(),
                super::house::hat(),
                super::house::open_hat(),
                super::house::shaker(),
                super::house::conga(),
                super::house::deep_bass(),
                super::house::deep_epiano(),
                super::house::deep_pad(),
                super::house::vocal_chop(),
                house_organ(),
            ],
        ),
        (
            "Italo Dance",
            vec![
                super::italo::kick(),
                super::italo::clap(),
                super::italo::open_hat(),
                super::italo::shaker(),
                super::italo::bass(),
                super::italo::lead(),
                super::italo::pluck(),
                super::italo::pad(),
                super::italo::vox(),
                super::italo::sweep(),
            ],
        ),
        (
            "Electro",
            vec![
                robot_choir(),
                robot_voice(),
                vocoder_lead(),
                pure_square(),
                electro_bass(),
                electro_kick(),
                electro_snare(),
                metal_hit(),
                calculator(),
            ],
        ),
        (
            "Orchestral",
            vec![
                super::orchestral::violins(),
                super::orchestral::cellos(),
                super::orchestral::contrabasses(),
                super::orchestral::pizzicato(),
                super::orchestral::harpsichord(),
                super::orchestral::french_horns(),
                super::orchestral::trumpets(),
                super::orchestral::concert_timpani(),
            ],
        ),
        (
            "Jupiter Style",
            vec![
                jp_brass(),
                jp_strings(),
                jp_sweep_pad(),
                jp_sync_lead(),
                jp_unison_lead(),
                jp_sequencer(),
                jp_glass_arp(),
                jp_poly_stab(),
                jp_cross_bell(),
                jp_seq_bass(),
                jp_growl_bass(),
            ],
        ),
        (
            "Juno-6 Style",
            vec![
                classic::juno_strings(),
                classic::juno_pwm_pad(),
                classic::juno_brass(),
                classic::juno_arp(),
                classic::juno_lead(),
                classic::juno_sub_bass(),
            ],
        ),
        (
            "Alpha Juno Style",
            vec![
                classic::aj_hoover(),
                classic::aj_bell_pad(),
                classic::aj_pluck(),
                classic::aj_square_bass(),
            ],
        ),
        (
            "CS-80 Style",
            vec![
                classic::cs_brass(),
                classic::cs_strings(),
                classic::cs_vox_pad(),
                classic::cs_glide_lead(),
                classic::cs_ring_bell(),
            ],
        ),
        (
            "Mono/Poly Style",
            vec![
                classic::mp_unison_lead(),
                classic::mp_sync_lead(),
                classic::mp_xmod_lead(),
                classic::mp_arp_pluck(),
                classic::mp_fat_bass(),
            ],
        ),
        (
            "OB-X Style",
            vec![
                classic::obx_brass(),
                classic::obx_stab(),
                classic::obx_sweep_pad(),
                classic::obx_lead(),
                classic::obx_bass(),
            ],
        ),
        (
            "Prophet-5 Style",
            vec![
                classic::p5_sync_brass(),
                classic::p5_poly_pad(),
                classic::p5_polymod_bell(),
                classic::p5_hollow_pluck(),
            ],
        ),
        (
            "Minimoog Style",
            vec![
                classic::moog_bass(),
                classic::moog_funk_bass(),
                classic::moog_lead(),
                classic::moog_flute(),
            ],
        ),
        (
            "Polysix Style",
            vec![
                classic::polysix_brass(),
                classic::polysix_strings(),
                classic::polysix_pwm_pad(),
                classic::polysix_pluck(),
                classic::polysix_bass(),
            ],
        ),
        (
            "JX-8P Style",
            vec![
                classic::jx_fanfare(),
                classic::jx_anthem_brass(),
                classic::jx_horn_stab(),
                classic::jx_soft_pad(),
                classic::jx_metal_bell(),
                classic::jx_sync_lead(),
                classic::jx_bass(),
            ],
        ),
        (
            "Odyssey Style",
            vec![
                classic::odyssey_lead(),
                classic::odyssey_sync_sweep(),
                classic::odyssey_ring(),
                classic::odyssey_bass(),
            ],
        ),
        (
            "Solina Style",
            vec![
                classic::solina_strings(),
                classic::solina_violin(),
                classic::solina_cello(),
            ],
        ),
        (
            "PPG Wave Style",
            vec![
                classic::ppg_glass_sweep(),
                classic::ppg_glass_bell(),
                classic::ppg_vocal_pad(),
                classic::ppg_harmonic_pluck(),
                classic::ppg_pulse_lead(),
                classic::ppg_organ_wave(),
                classic::ppg_sync_bass(),
            ],
        ),
        (
            "DX7 Style",
            vec![
                classic::dx_tine_piano(),
                classic::dx_grand(),
                classic::dx_tubular_bells(),
                classic::dx_harp(),
                classic::dx_brass(),
                classic::dx_glass_pad(),
                classic::dx_bass(),
            ],
        ),
        (
            "Marching Band",
            vec![
                super::marching::piccolo(),
                super::marching::clarinets(),
                super::marching::trombones(),
                super::marching::tuba(),
                super::marching::field_snare(),
                super::marching::bass_drum(),
                super::marching::clash_cymbals(),
                super::marching::schellenbaum(),
            ],
        ),
        (
            "NES Style",
            vec![
                super::nes::pulse_12(),
                super::nes::pulse_25(),
                super::nes::pulse_50(),
                super::nes::vibrato_lead(),
                super::nes::triangle(),
                super::nes::kick(),
                super::nes::snare(),
                super::nes::hat(),
                super::nes::crash(),
            ],
        ),
        (
            "SID Style",
            vec![
                classic::sid_pwm_lead(),
                classic::sid_saw_lead(),
                classic::sid_sync_lead(),
                classic::sid_bass(),
                classic::sid_filter_bass(),
                classic::sid_arp(),
                classic::sid_ring_bell(),
                classic::sid_kick(),
                classic::sid_snare(),
                classic::sid_hat(),
            ],
        ),
        (
            "Subharchord Style",
            vec![
                classic::sh_mixture(),
                classic::sh_choir(),
                classic::sh_space_bell(),
                classic::sh_drone(),
                classic::sh_sweep(),
                classic::sh_bass(),
                classic::sh_signal(),
            ],
        ),
        (
            "LinnDrum Style",
            vec![
                super::machines::linn_kick(),
                super::machines::linn_snare(),
                super::machines::linn_gated_snare(),
                super::machines::linn_clap(),
                super::machines::linn_hat(),
                super::machines::linn_open_hat(),
                super::machines::linn_tambourine(),
                super::machines::linn_tom(),
            ],
        ),
        (
            "CR-78 Style",
            vec![
                super::machines::cr_kick(),
                super::machines::cr_snare(),
                super::machines::cr_hat(),
                super::machines::cr_guiro(),
                super::machines::cr_bongo(),
                super::machines::cr_metal_beat(),
            ],
        ),
        (
            "Simmons Style",
            vec![
                super::machines::simmons_kick(),
                super::machines::simmons_snare(),
                simmons_tom(),
                super::machines::simmons_bend_tom(),
            ],
        ),
        (
            "TB-303 Style",
            vec![
                super::classic2::tb_saw(),
                super::classic2::tb_square(),
                super::classic2::tb_squelch(),
                super::classic2::tb_distorted(),
            ],
        ),
        (
            "SH-101 Style",
            vec![
                super::classic2::sh101_sub_bass(),
                super::classic2::sh101_seq_pluck(),
                super::classic2::sh101_lead(),
                super::classic2::sh101_noise_snare(),
            ],
        ),
        (
            "MS-20 Style",
            vec![
                super::classic2::ms_scream_lead(),
                super::classic2::ms_ebm_bass(),
                super::classic2::ms_sync_sweep(),
                super::classic2::ms_metal_noise(),
            ],
        ),
        (
            "ARP 2600 Style",
            vec![
                super::classic2::arp_chatter(),
                super::classic2::arp_ring_bell(),
                super::classic2::arp_fat_bass(),
                super::classic2::arp_laser_sweep(),
            ],
        ),
        (
            "JP-8000 Style",
            vec![
                super::classic2::jp8_supersaw_lead(),
                super::classic2::jp8_supersaw_pad(),
                super::classic2::jp8_trance_pluck(),
                super::classic2::jp8_gated_pad(),
            ],
        ),
        (
            "D-50 Style",
            vec![
                super::classic2::d50_fantasia(),
                super::classic2::d50_staccato(),
                super::classic2::d50_breath_pad(),
                super::classic2::d50_crystal_pluck(),
            ],
        ),
        (
            "M1 Style",
            vec![
                super::classic2::m1_house_piano(),
                super::classic2::m1_organ_bass(),
                super::classic2::m1_universe_pad(),
                super::classic2::m1_slap_bass(),
            ],
        ),
        (
            "Wavestation Style",
            vec![
                super::classic2::ws_vector_pad(),
                super::classic2::ws_glass_arp(),
                super::classic2::ws_ambient_drone(),
                super::classic2::ws_choir_sweep(),
            ],
        ),
        (
            "Hits & FX",
            vec![
                orchestra_hit(),
                laser_zap(),
                scifi_sweep(),
                noise_riser(),
                ocean_swell(),
                wind_sweep(),
                thunder_drop(),
            ],
        ),
        (
            "Init",
            vec![init_synth(), init_fm(), init_sample(), midi_out()],
        ),
    ];
    list.into_iter()
        .flat_map(|(category, insts)| {
            insts.into_iter().map(move |mut instrument| {
                default_sends(category, &mut instrument);
                Preset {
                    category,
                    instrument,
                }
            })
        })
        .collect()
}

/// Effect sends that suit each kind of sound; the demo songs set their own.
fn default_sends(category: &str, i: &mut Instrument) {
    let (delay, reverb) = match (category, i.name.as_str()) {
        (_, "Dub Chord") => (0.55, 0.35),
        (_, "Bleep") => (0.4, 0.2),
        (_, "Acid Line" | "Acid Square") => (0.2, 0.05),
        (_, "Space Lead" | "Laser Harp" | "Ether Lead" | "Night Lead" | "Anthem Guitar") => {
            (0.3, 0.45)
        }
        (_, "Phased Strings") => (0.0, 0.3),
        (_, "Robot Choir" | "Vocoder Lead") => (0.1, 0.3),
        (_, "Pure Square" | "Calculator Blip") => (0.2, 0.15),
        (_, "Gong" | "Timpani") => (0.0, 0.4),
        (_, "JP Sequencer" | "JP Glass Arp") => (0.3, 0.2),
        (_, "JP Seq Bass" | "JP Growl Bass") => (0.0, 0.05),
        (_, "JP Strings" | "JP Sweep Pad") => (0.0, 0.45),
        (_, "JP Sync Lead" | "JP Unison Lead") => (0.25, 0.3),
        ("Jupiter Style", _) => (0.05, 0.3),
        (_, "Juno Arp" | "AJ Pluck" | "MP Arp Pluck") => (0.3, 0.2),
        ("Italo Dance", "Italo Lead" | "Italo Vox" | "Italo Pluck") => (0.35, 0.3),
        ("Italo Dance", "Italo Pad" | "Italo Sweep") => (0.0, 0.45),
        ("Italo Dance", "Italo Clap") => (0.1, 0.2),
        ("Italo Dance", _) => (0.0, 0.05),
        ("House", "Deep E.Piano" | "Vocal Chop") => (0.25, 0.3),
        ("House", "Deep Pad") => (0.0, 0.45),
        ("House", "House Clap" | "House Rim" | "House Conga") => (0.05, 0.2),
        ("House", _) => (0.0, 0.05),
        ("Drum & Bass", "Atmosphere Pad" | "Rain") => (0.0, 0.5),
        ("Drum & Bass", "DnB Snare" | "DnB Ride") => (0.05, 0.2),
        ("Drum & Bass", "Reese Bass") => (0.0, 0.15),
        ("Jungle", "Skank" | "Ragga Stab" | "Dub Siren") => (0.35, 0.3),
        ("Jungle", "Break Snare" | "Break Ride" | "Reverse Cymbal") => (0.05, 0.25),
        ("Jungle", _) => (0.0, 0.05),
        ("Ambient", "Tape Bell" | "Felt Pluck") => (0.4, 0.6),
        ("Ambient", _) => (0.1, 0.6),
        ("Dubstep", "Dubstep Snare" | "Dubstep Rim") => (0.15, 0.3),
        ("Dubstep", "Dark Pad") => (0.1, 0.5),
        ("Dubstep", _) => (0.0, 0.05),
        ("EBM & Industrial", "Barked Voice" | "Anvil") => (0.25, 0.2),
        ("EBM & Industrial", "Industrial Drone" | "Machine Hiss") => (0.0, 0.4),
        ("EBM & Industrial", "EBM Snare" | "Steel Stab") => (0.1, 0.15),
        ("EBM & Industrial", _) => (0.0, 0.05),
        ("Trap", "Trap Bell") => (0.35, 0.35),
        ("Trap", "Crushed Keys" | "Night Pad") => (0.15, 0.45),
        ("Trap", "Trap Clap" | "Trap Snap") => (0.05, 0.25),
        ("Trap", _) => (0.0, 0.05),
        ("Synthwave", "Outrun Lead") => (0.3, 0.35),
        ("Synthwave", _) => (0.0, 0.2),
        ("Drum & Bass", _) => (0.0, 0.05),
        ("Trance", "Trance Pluck" | "Trance Gate") => (0.3, 0.25),
        ("Trance", "Trance Strings" | "Trance Riser" | "Trance Downlifter") => (0.0, 0.45),
        ("Trance", "Trance Clap" | "Trance Snare" | "Trance Crash") => (0.05, 0.2),
        ("Trance", _) => (0.0, 0.05),
        ("Happy Hardcore", "HC Hook Saw" | "Helium Vox") => (0.2, 0.25),
        ("Happy Hardcore", "Rave Piano" | "HC Clap" | "HC Roll Snare") => (0.1, 0.25),
        ("Happy Hardcore", "Euphoria Pad" | "Rave Riser") => (0.0, 0.45),
        ("Happy Hardcore", _) => (0.0, 0.05),
        ("Orchestral", "Harpsichord") => (0.0, 0.3),
        ("Orchestral", _) => (0.0, 0.45),
        ("SID Style", n) if n.contains("Lead") => (0.15, 0.1),
        ("SID Style", n) if n.contains("Bell") => (0.1, 0.2),
        ("SID Style", _) => (0.0, 0.0),
        ("NES Style", _) => (0.0, 0.0),
        ("Marching Band", "Field Snare" | "Bass Drum") => (0.0, 0.2),
        ("Marching Band", "Clash Cymbals" | "Schellenbaum") => (0.0, 0.3),
        ("Marching Band", _) => (0.0, 0.3),
        ("Subharchord Style", n) if n.ends_with("Bass") => (0.0, 0.1),
        ("Subharchord Style", _) => (0.2, 0.45),
        (_, n) if n.ends_with("Bass") => (0.0, 0.05),
        (_, n) if n.contains("Lead") => (0.25, 0.3),
        (_, n) if n.contains("Pad") || n.contains("Strings") => (0.0, 0.45),
        (_, n) if n.contains("Bell") => (0.15, 0.4),
        (
            "Juno-6 Style" | "Alpha Juno Style" | "CS-80 Style" | "Mono/Poly Style" | "OB-X Style"
            | "Prophet-5 Style" | "Minimoog Style" | "Polysix Style" | "JX-8P Style"
            | "Odyssey Style" | "Solina Style" | "PPG Wave Style" | "DX7 Style",
            _,
        ) => (0.05, 0.3),
        ("Pads & Strings", _) => (0.0, 0.4),
        ("Bells & Mallets", _) => (0.15, 0.35),
        ("Leads", _) => (0.2, 0.25),
        ("Brass & Winds", _) => (0.05, 0.3),
        ("Keys", _) => (0.0, 0.2),
        ("Hits & FX", _) => (0.1, 0.4),
        ("Rock Kit", "Rock Snare" | "Rock Tom") => (0.0, 0.3),
        ("Rock Kit", "Rock Ride" | "Rock Crash") => (0.0, 0.2),
        ("Techno" | "Rave", _) => (0.0, 0.15),
        _ => (0.0, 0.0),
    };
    i.delay_send = delay;
    i.reverb_send = reverb;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::voice::{BLOCK, Voice};

    /// Names are unique, so cross-listings (and the picker's name lookup) find one preset.
    #[test]
    fn cross_listings_resolve() {
        let lib = factory();
        let mut names: Vec<&str> = lib.iter().map(|p| p.instrument.name.as_str()).collect();
        names.sort_unstable();
        let n = names.len();
        names.dedup();
        assert_eq!(names.len(), n, "duplicate preset names");
        for (cat, list) in ALSO {
            assert!(
                categories().contains(cat),
                "ALSO names unknown category {cat}"
            );
            for name in list.iter() {
                let p = lib.iter().find(|p| p.instrument.name == *name);
                let p = p.unwrap_or_else(|| panic!("ALSO lists unknown preset {name}"));
                assert_ne!(p.category, *cat, "{name} is already at home in {cat}");
            }
        }
        let keys: Vec<&str> = listing(&lib, "Keys")
            .into_iter()
            .map(|i| lib[i].instrument.name.as_str())
            .collect();
        assert!(keys.contains(&"DX Piano") && keys.contains(&"DX Grand"));
    }

    /// Every playable factory preset: finite, bounded, audible; and loudness roughly matched.
    #[test]
    fn factory_presets_are_sane() {
        let sr = 48000.0;
        let lib = factory();
        assert!(lib.len() >= 80, "only {} presets", lib.len());
        for cat in categories() {
            assert!(
                lib.iter().any(|p| p.category == cat),
                "empty category {cat}"
            );
        }
        for p in &lib {
            assert!(
                categories().contains(&p.category),
                "{} is in {}, which no group lists",
                p.instrument.name,
                p.category
            );
        }
        let mut report = Vec::new();
        let mut bad: Vec<String> = Vec::new();
        for p in &lib {
            let inst = &p.instrument;
            if !matches!(
                inst.kind,
                InstrumentKind::Analog(_) | InstrumentKind::Fm(_) | InstrumentKind::Drum(_)
            ) {
                continue;
            }
            let mut v = Voice::default();
            v.start(1, inst, 0, 60.0, 0.8, 1);
            let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
            let (mut peak, mut sum, mut count, mut best) = (0.0f32, 0.0f32, 0usize, 0.0f32);
            // held 1.5 s, or until a slow fade-in is complete, then released
            let attack = match &inst.kind {
                InstrumentKind::Analog(a) => a.amp_env.attack,
                InstrumentKind::Fm(f) => f.ops.iter().map(|o| o.env.attack).fold(0.0, f32::max),
                _ => 0.0,
            };
            let hold = 1.5f32.max(attack + 0.5);
            for b in 0..((hold + 0.5) * sr / BLOCK as f32) as usize {
                if b == (hold * sr / BLOCK as f32) as usize {
                    v.release();
                }
                v.render(inst, sr, &mut l, &mut r);
                for i in 0..BLOCK {
                    let (a, c) = (l[i] * inst.volume, r[i] * inst.volume);
                    assert!(a.is_finite() && c.is_finite(), "{} not finite", inst.name);
                    peak = peak.max(a.abs()).max(c.abs());
                    sum += a * a + c * c;
                    count += 2;
                }
                // loudest 100 ms window
                if count >= (0.1 * sr) as usize * 2 {
                    best = best.max((sum / count as f32).sqrt());
                    sum = 0.0;
                    count = 0;
                }
            }
            let rms = best;
            report.push(format!(
                "{:<18} {:<16} peak {peak:.2} rms {rms:.3}",
                p.category, inst.name
            ));
            if peak >= 1.2 {
                bad.push(format!("{} too loud: peak {peak}", inst.name));
            }
            if peak < 0.1 || rms < 0.01 {
                bad.push(format!("{} too quiet: peak {peak} rms {rms}", inst.name));
            }
        }
        println!("{}", report.join("\n"));
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
