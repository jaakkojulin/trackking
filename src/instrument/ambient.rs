//! Ambient presets.

use super::factory::{ana, base, fm, op};
use super::*;

pub fn tape_bell() -> Instrument {
    fm(
        "Tape Bell",
        0.55,
        4,
        0.0,
        [
            op(3.5, 0.0, 0.22, (0.002, 1.6, 0.0, 1.5), 0.6),
            op(1.0, 0.0, 0.6, (0.003, 5.0, 0.0, 3.5), 0.3),
            op(1.0, 0.0, 0.12, (0.002, 0.8, 0.0, 0.8), 0.5),
            op(2.0, 3.0, 0.25, (0.004, 3.0, 0.0, 2.5), 0.3),
        ],
    )
}

pub fn glass_shimmer() -> Instrument {
    ana(
        "Glass Shimmer",
        0.8,
        Analog {
            osc_mix: 0.4,
            osc2_semi: 12.0,
            osc2_detune: 5.0,
            unison: 3,
            unison_detune: 9.0,
            stereo_spread: 0.9,
            cutoff: 6000.0,
            resonance: 0.1,
            hpf: 500.0,
            amp_env: Adsr::new(2.2, 2.0, 0.8, 4.0),
            lfo_rate: 0.3,
            lfo_amp: 0.15,
            chorus: 1.0,
            chorus_rate: 0.25,
            ..base(Wave::Triangle, Wave::Sine)
        },
    )
}

pub fn drift_pad() -> Instrument {
    ana(
        "Drift Pad",
        0.42,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 8.0,
            unison: 2,
            unison_detune: 7.0,
            stereo_spread: 0.8,
            cutoff: 900.0,
            resonance: 0.2,
            key_track: 0.3,
            lfo_rate: 0.07,
            lfo_cutoff: 0.7,
            amp_env: Adsr::new(3.5, 2.0, 0.9, 5.0),
            chorus: 0.8,
            chorus_rate: 0.3,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn deep_drone() -> Instrument {
    ana(
        "Deep Drone",
        0.55,
        Analog {
            osc_mix: 0.25,
            osc2_semi: 12.0,
            osc2_detune: 3.0,
            sub_level: 0.3,
            cutoff: 350.0,
            resonance: 0.25,
            lfo_rate: 0.05,
            lfo_cutoff: 0.5,
            amp_env: Adsr::new(4.0, 2.0, 0.9, 6.0),
            ..base(Wave::Sine, Wave::Saw)
        },
    )
}

pub fn wind() -> Instrument {
    ana(
        "Wind",
        0.6,
        Analog {
            filter: FilterType::BandPass,
            cutoff: 900.0,
            resonance: 0.6,
            lfo_rate: 0.06,
            lfo_cutoff: 1.4,
            amp_env: Adsr::new(3.0, 2.0, 0.9, 5.0),
            stereo_spread: 0.5,
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}

pub fn felt_pluck() -> Instrument {
    ana(
        "Felt Pluck",
        0.5,
        Analog {
            osc_mix: 0.4,
            osc2_semi: 12.0,
            cutoff: 1100.0,
            resonance: 0.15,
            filter_env_amount: 1.2,
            filter_env: Adsr::new(0.002, 0.25, 0.0, 0.3),
            amp_env: Adsr::new(0.004, 1.4, 0.0, 1.2),
            key_track: 0.5,
            vel_sens: 0.5,
            ..base(Wave::Triangle, Wave::Sine)
        },
    )
}
