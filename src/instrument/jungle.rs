//! Jungle presets: 1994 jungle.

use super::drum::{Drum, DrumMode, mode};
use super::factory::{ana, base};
use super::*;

fn kit(name: &str, volume: f32, d: Drum) -> Instrument {
    Instrument {
        volume,
        nna: Nna::Cut,
        ..Instrument::new(name, InstrumentKind::Drum(d))
    }
}

const OFF: DrumMode = mode(1.0, 0.0, 0.1);

pub fn kick() -> Instrument {
    kit(
        "Break Kick",
        0.75,
        Drum {
            tone: 62.0,
            modes: [
                mode(1.0, 1.0, 0.3),
                mode(1.5, 0.3, 0.12),
                mode(2.4, 0.1, 0.05),
                OFF,
            ],
            bend: 9.0,
            bend_decay: 0.02,
            noise: 0.25,
            noise_decay: 0.06,
            noise_freq: 900.0,
            noise_width: 0.8,
            click: 0.3,
            drive: 0.4,
            ..Drum::default()
        },
    )
}

pub fn snare() -> Instrument {
    kit(
        "Break Snare",
        0.75,
        Drum {
            tone: 230.0,
            key_track: 1.0,
            modes: [
                mode(1.0, 0.55, 0.16),
                mode(1.45, 0.3, 0.12),
                mode(2.1, 0.15, 0.08),
                OFF,
            ],
            bend: 2.0,
            bend_decay: 0.01,
            noise: 0.9,
            noise_decay: 0.24,
            noise_freq: 3200.0,
            noise_width: 0.9,
            click: 0.45,
            drive: 0.45,
            ..Drum::default()
        },
    )
}

pub fn hat() -> Instrument {
    kit(
        "Break Hat",
        0.7,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.6,
            noise_decay: 0.05,
            noise_freq: 8000.0,
            noise_width: 1.0,
            metal: 0.6,
            metal_decay: 0.06,
            metal_freq: 400.0,
            metal_hpf: 7000.0,
            click: 0.1,
            drive: 0.3,
            ..Drum::default()
        },
    )
}

pub fn ride() -> Instrument {
    kit(
        "Break Ride",
        0.6,
        Drum {
            tone: 980.0,
            modes: [mode(1.0, 0.2, 0.5), mode(2.4, 0.08, 0.3), OFF, OFF],
            bend: 0.0,
            noise: 0.35,
            noise_decay: 0.9,
            noise_freq: 6500.0,
            noise_width: 1.0,
            metal: 0.6,
            metal_decay: 1.6,
            metal_freq: 430.0,
            metal_hpf: 4000.0,
            click: 0.12,
            drive: 0.25,
            ..Drum::default()
        },
    )
}

pub fn skank() -> Instrument {
    Instrument {
        nna: Nna::Cut,
        ..ana(
            "Skank",
            0.9,
            Analog {
                pulse_width: 0.3,
                osc_mix: 0.4,
                osc2_semi: 12.0,
                filter: FilterType::BandPass,
                cutoff: 1400.0,
                resonance: 0.3,
                filter_env_amount: 1.0,
                filter_env: Adsr::new(0.001, 0.08, 0.0, 0.05),
                amp_env: Adsr::new(0.001, 0.12, 0.0, 0.06),
                key_track: 0.6,
                hpf: 350.0,
                ..base(Wave::Square, Wave::Saw)
            },
        )
    }
}

pub fn ragga_stab() -> Instrument {
    Instrument {
        nna: Nna::Cut,
        ..ana(
            "Ragga Stab",
            0.45,
            Analog {
                osc_mix: 0.5,
                osc2_detune: 8.0,
                unison: 3,
                unison_detune: 14.0,
                stereo_spread: 0.5,
                cutoff: 900.0,
                resonance: 0.2,
                filter_env_amount: 2.2,
                filter_env: Adsr::new(0.01, 0.18, 0.2, 0.1),
                amp_env: Adsr::new(0.008, 0.3, 0.0, 0.15),
                key_track: 0.5,
                drive: 0.3,
                vel_sens: 0.4,
                ..base(Wave::Saw, Wave::Saw)
            },
        )
    }
}

pub fn siren() -> Instrument {
    ana(
        "Dub Siren",
        0.3,
        Analog {
            osc_mix: 0.0,
            pulse_width: 0.5,
            cutoff: 3000.0,
            resonance: 0.15,
            amp_env: Adsr::new(0.02, 0.2, 0.9, 0.3),
            key_track: 0.6,
            lfo_shape: LfoShape::SawUp,
            lfo_rate: 3.0,
            lfo_pitch: 7.0,
            hpf: 250.0,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

pub fn reverse_cymbal() -> Instrument {
    Instrument {
        nna: Nna::Cut,
        ..ana(
            "Reverse Cymbal",
            0.9,
            Analog {
                osc_mix: 0.7,
                osc2_semi: 7.3,
                filter: FilterType::HighPass,
                cutoff: 5500.0,
                resonance: 0.1,
                amp_env: Adsr::new(1.4, 0.1, 1.0, 0.02),
                key_track: 0.0,
                stereo_spread: 0.8,
                ..base(Wave::Noise, Wave::Square)
            },
        )
    }
}
