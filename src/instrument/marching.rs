//! Marching Band presets: a 19th-century military band's brass, winds and percussion.

use super::drum::{Drum, mode};
use super::factory::{ana, base};
use super::*;

fn kit(name: &str, volume: f32, d: Drum) -> Instrument {
    Instrument {
        volume,
        nna: Nna::Cut,
        ..Instrument::new(name, InstrumentKind::Drum(d))
    }
}

fn brass(name: &str, volume: f32, cutoff: f32, attack: f32, env: f32) -> Instrument {
    ana(
        name,
        volume,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 6.0,
            cutoff,
            resonance: 0.15,
            filter_env_amount: env,
            filter_env: Adsr::new(attack, 0.35, 0.55, 0.2),
            amp_env: Adsr::new(attack, 0.25, 0.85, 0.18),
            key_track: 0.6,
            drive: 0.15,
            lfo_rate: 5.0,
            lfo_pitch: 0.08,
            lfo_delay: 0.6,
            vel_sens: 0.5,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn tuba() -> Instrument {
    brass("Tuba", 0.5, 380.0, 0.04, 1.4)
}

pub fn trombones() -> Instrument {
    brass("Trombones", 0.36, 800.0, 0.035, 1.6)
}

pub fn clarinets() -> Instrument {
    ana(
        "Clarinets",
        0.2,
        Analog {
            osc_mix: 0.0,
            pulse_width: 0.5,
            noise_level: 0.03,
            cutoff: 1900.0,
            resonance: 0.1,
            filter_env_amount: 0.4,
            filter_env: Adsr::new(0.03, 0.3, 0.7, 0.15),
            amp_env: Adsr::new(0.03, 0.2, 0.9, 0.12),
            key_track: 0.5,
            lfo_rate: 5.0,
            lfo_pitch: 0.06,
            lfo_delay: 0.5,
            unison: 2,
            unison_detune: 8.0,
            stereo_spread: 0.3,
            vel_sens: 0.4,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

pub fn piccolo() -> Instrument {
    ana(
        "Piccolo",
        0.42,
        Analog {
            osc2: Wave::Sine,
            osc2_semi: 12.0,
            osc_mix: 0.15,
            noise_level: 0.06,
            cutoff: 6000.0,
            amp_env: Adsr::new(0.02, 0.2, 0.85, 0.1),
            lfo_rate: 5.6,
            lfo_pitch: 0.12,
            lfo_delay: 0.3,
            vel_sens: 0.4,
            ..base(Wave::Triangle, Wave::Sine)
        },
    )
}

/// A high, tight snare with long wires, for rolls with Qxx.
pub fn field_snare() -> Instrument {
    kit(
        "Field Snare",
        0.55,
        Drum {
            tone: 280.0,
            modes: [
                mode(1.0, 0.45, 0.12),
                mode(1.59, 0.3, 0.09),
                mode(2.14, 0.18, 0.07),
                mode(2.65, 0.1, 0.05),
            ],
            bend: 2.0,
            bend_decay: 0.01,
            noise: 0.9,
            noise_decay: 0.28,
            noise_freq: 5200.0,
            noise_width: 0.9,
            click: 0.5,
            drive: 0.15,
            vel_sens: 0.6,
            ..Drum::default()
        },
    )
}

pub fn bass_drum() -> Instrument {
    kit(
        "Bass Drum",
        0.75,
        Drum {
            tone: 58.0,
            modes: [
                mode(1.0, 1.0, 0.9),
                mode(1.6, 0.35, 0.5),
                mode(2.3, 0.15, 0.3),
                mode(2.9, 0.08, 0.2),
            ],
            bend: 2.0,
            bend_decay: 0.04,
            noise: 0.15,
            noise_decay: 0.08,
            noise_freq: 600.0,
            noise_width: 0.6,
            click: 0.15,
            vel_sens: 0.6,
            ..Drum::default()
        },
    )
}

/// A pair of hand cymbals clashed together.
pub fn clash_cymbals() -> Instrument {
    kit(
        "Clash Cymbals",
        0.45,
        Drum {
            modes: [mode(1.0, 0.0, 0.1); 4],
            bend: 0.0,
            noise: 0.6,
            noise_decay: 1.6,
            noise_freq: 5500.0,
            noise_width: 1.0,
            metal: 0.8,
            metal_decay: 2.4,
            metal_freq: 420.0,
            metal_hpf: 3000.0,
            click: 0.35,
            choke: 0.15,
            vel_sens: 0.6,
            ..Drum::default()
        },
    )
}

/// The Turkish crescent: a pole hung with little bells, shaken on the beat.
pub fn schellenbaum() -> Instrument {
    kit(
        "Schellenbaum",
        0.45,
        Drum {
            tone: 2300.0,
            modes: [
                mode(1.0, 0.5, 0.7),
                mode(1.34, 0.45, 0.6),
                mode(1.87, 0.4, 0.5),
                mode(2.52, 0.3, 0.4),
            ],
            bend: 0.0,
            noise: 0.35,
            noise_decay: 0.25,
            noise_freq: 8000.0,
            noise_width: 0.8,
            metal: 0.45,
            metal_decay: 0.6,
            metal_freq: 1700.0,
            metal_hpf: 4000.0,
            click: 0.1,
            vel_sens: 0.6,
            ..Drum::default()
        },
    )
}
