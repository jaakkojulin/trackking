//! Drum & Bass presets, after late-90s liquid drum & bass at 170–176 BPM: a tight kick and a
//! crisp snare for a rolling two-step break (play the ghost notes on the same snare, softly),
//! a bright closed hat and a ride, a clean sub to sit under the Reese, a dark, slowly moving
//! atmosphere pad, and rain to fill the space. Pair with the Wavestation and D-50 Style pads
//! and bells.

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

/// Short and tight: a break kick that leaves the low end to the sub.
pub fn kick() -> Instrument {
    kit(
        "DnB Kick",
        0.7,
        Drum {
            tone: 58.0,
            modes: [mode(1.0, 1.0, 0.22), mode(1.7, 0.15, 0.05), OFF, OFF],
            bend: 20.0,
            bend_decay: 0.018,
            noise: 0.15,
            noise_decay: 0.015,
            noise_freq: 4000.0,
            noise_width: 1.0,
            click: 0.65,
            drive: 0.35,
            ..Drum::default()
        },
    )
}

/// Crisp and cracking, with a woody body; at low volume it is the ghost note.
pub fn snare() -> Instrument {
    kit(
        "DnB Snare",
        0.75,
        Drum {
            tone: 185.0,
            modes: [
                mode(1.0, 0.6, 0.09),
                mode(1.6, 0.25, 0.06),
                mode(2.3, 0.1, 0.04),
                OFF,
            ],
            bend: 4.0,
            bend_decay: 0.01,
            noise: 0.85,
            noise_decay: 0.16,
            noise_freq: 3800.0,
            noise_width: 0.85,
            click: 0.55,
            drive: 0.3,
            ..Drum::default()
        },
    )
}

/// Bright and very short, for the shuffling sixteenths of the break.
pub fn hat() -> Instrument {
    kit(
        "DnB Hat",
        0.7,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.6,
            noise_decay: 0.025,
            noise_freq: 11000.0,
            noise_width: 1.0,
            metal: 0.5,
            metal_decay: 0.03,
            metal_freq: 480.0,
            metal_hpf: 9500.0,
            click: 0.08,
            ..Drum::default()
        },
    )
}

/// A ride with a clear bell ping and a long shimmer.
pub fn ride() -> Instrument {
    kit(
        "DnB Ride",
        0.55,
        Drum {
            tone: 1250.0,
            modes: [mode(1.0, 0.25, 0.6), mode(2.7, 0.1, 0.4), OFF, OFF],
            bend: 0.0,
            noise: 0.2,
            noise_decay: 0.6,
            noise_freq: 8000.0,
            noise_width: 1.0,
            metal: 0.55,
            metal_decay: 1.2,
            metal_freq: 520.0,
            metal_hpf: 5000.0,
            click: 0.15,
            ..Drum::default()
        },
    )
}

/// A clean, round sub: nearly a sine, with a little drive for weight. Notes that follow on
/// glide into each other.
pub fn sub() -> Instrument {
    Instrument {
        nna: Nna::Cut,
        glide: 0.05,
        legato: true,
        ..ana(
            "Liquid Sub",
            0.75,
            Analog {
                osc_mix: 0.0,
                filter: FilterType::LowPass,
                cutoff: 400.0,
                resonance: 0.0,
                amp_env: Adsr::new(0.005, 0.5, 0.95, 0.12),
                key_track: 0.0,
                drive: 0.15,
                ..base(Wave::Sine, Wave::Sine)
            },
        )
    }
}

/// Dark and wide, slowly breathing through its filter: the space the music floats in.
pub fn atmos_pad() -> Instrument {
    ana(
        "Atmosphere Pad",
        0.5,
        Analog {
            osc_mix: 0.45,
            osc2_semi: 7.0,
            osc2_detune: 6.0,
            unison: 4,
            unison_detune: 14.0,
            stereo_spread: 1.0,
            cutoff: 900.0,
            resonance: 0.2,
            filter_env_amount: 0.8,
            filter_env: Adsr::new(2.0, 2.0, 0.6, 2.0),
            amp_env: Adsr::new(1.5, 1.0, 0.9, 2.5),
            key_track: 0.5,
            lfo_rate: 0.12,
            lfo_cutoff: 0.5,
            chorus: 0.6,
            chorus_rate: 0.25,
            hpf: 120.0,
            ..base(Wave::Saw, Wave::Triangle)
        },
    )
}

/// Soft rain: hiss broken into droplets by a fast random LFO. Hold a note.
pub fn rain() -> Instrument {
    ana(
        "Rain",
        0.8,
        Analog {
            filter: FilterType::BandPass,
            cutoff: 5000.0,
            resonance: 0.1,
            amp_env: Adsr::new(1.5, 0.5, 1.0, 2.5),
            key_track: 0.0,
            stereo_spread: 1.0,
            lfo_shape: LfoShape::SampleHold,
            lfo_rate: 24.0,
            lfo_amp: 0.7,
            lfo_cutoff: 0.6,
            hpf: 1500.0,
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}
