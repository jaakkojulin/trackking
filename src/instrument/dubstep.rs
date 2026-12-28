//! Dubstep presets.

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
        "Dubstep Kick",
        0.8,
        Drum {
            tone: 52.0,
            modes: [mode(1.0, 1.0, 0.32), mode(1.5, 0.2, 0.06), OFF, OFF],
            bend: 10.0,
            bend_decay: 0.03,
            noise: 0.15,
            noise_decay: 0.02,
            noise_freq: 2500.0,
            noise_width: 0.8,
            click: 0.6,
            drive: 0.5,
            ..Drum::default()
        },
    )
}

pub fn snare() -> Instrument {
    kit(
        "Dubstep Snare",
        0.8,
        Drum {
            tone: 190.0,
            modes: [mode(1.0, 0.7, 0.14), mode(1.6, 0.3, 0.08), OFF, OFF],
            bend: 3.0,
            bend_decay: 0.015,
            noise: 1.0,
            noise_decay: 0.3,
            noise_freq: 3000.0,
            noise_width: 0.9,
            click: 0.5,
            drive: 0.55,
            ..Drum::default()
        },
    )
}

pub fn hat() -> Instrument {
    kit(
        "Dubstep Hat",
        0.6,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.6,
            noise_decay: 0.03,
            noise_freq: 9500.0,
            noise_width: 1.0,
            metal: 0.5,
            metal_decay: 0.035,
            metal_freq: 480.0,
            metal_hpf: 8500.0,
            click: 0.1,
            drive: 0.2,
            ..Drum::default()
        },
    )
}

pub fn rim() -> Instrument {
    kit(
        "Dubstep Rim",
        0.6,
        Drum {
            tone: 480.0,
            modes: [mode(1.0, 0.7, 0.04), mode(2.3, 0.4, 0.025), OFF, OFF],
            bend: 1.0,
            bend_decay: 0.01,
            noise: 0.3,
            noise_decay: 0.02,
            noise_freq: 4000.0,
            noise_width: 0.8,
            click: 0.6,
            drive: 0.3,
            ..Drum::default()
        },
    )
}

fn wobble(name: &str, sync: u8) -> Instrument {
    Instrument {
        glide: 0.04,
        legato: true,
        ..ana(
            name,
            0.5,
            Analog {
                osc_mix: 0.45,
                osc2_semi: 12.0,
                osc2_detune: 7.0,
                sub_level: 0.35,
                filter: FilterType::LowPass24,
                cutoff: 420.0,
                resonance: 0.55,
                lfo_shape: LfoShape::Triangle,
                lfo_sync: sync,
                lfo_retrig: true,
                lfo_cutoff: 2.4,
                amp_env: Adsr::new(0.003, 0.2, 0.95, 0.08),
                drive: 0.65,
                ..base(Wave::Saw, Wave::Square)
            },
        )
    }
}

pub fn wobble_quarter() -> Instrument {
    wobble("Wobble 1/4", 9)
}

pub fn wobble_eighth() -> Instrument {
    wobble("Wobble 1/8", 6)
}

pub fn wobble_triplet() -> Instrument {
    wobble("Wobble 1/8T", 4)
}

pub fn sub() -> Instrument {
    Instrument {
        glide: 0.04,
        legato: true,
        ..ana(
            "Dubstep Sub",
            0.75,
            Analog {
                osc_mix: 0.0,
                cutoff: 2000.0,
                amp_env: Adsr::new(0.004, 0.2, 1.0, 0.1),
                ..base(Wave::Sine, Wave::Sine)
            },
        )
    }
}

pub fn dark_pad() -> Instrument {
    ana(
        "Dark Pad",
        0.6,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 10.0,
            unison: 2,
            unison_detune: 8.0,
            stereo_spread: 0.8,
            cutoff: 700.0,
            resonance: 0.25,
            lfo_rate: 0.1,
            lfo_cutoff: 0.4,
            amp_env: Adsr::new(1.2, 2.0, 0.85, 2.5),
            chorus: 0.6,
            chorus_rate: 0.35,
            hpf: 120.0,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}
