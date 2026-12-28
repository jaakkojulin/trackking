//! Trance presets, after late-90s uplifting trance at 136–140 BPM: a punchy kick with a long
//! low tail, a bright clap, a snare made for Qxx rolls, offbeat open hats, a crash for the
//! drops, a rolling offbeat bass to duck under the kick, a trance-gate pad chopped on the beat
//! grid, the arp pluck, a breakdown string pad, and a riser and a downlifter to frame
//! sections. Pair with the JP-8000 Style supersaws for the anthem lead.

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

/// Punchy, with a firm beater and a long, low tail.
pub fn kick() -> Instrument {
    kit(
        "Trance Kick",
        0.65,
        Drum {
            tone: 52.0,
            modes: [mode(1.0, 1.0, 0.5), mode(1.6, 0.15, 0.08), OFF, OFF],
            bend: 24.0,
            bend_decay: 0.022,
            noise: 0.12,
            noise_decay: 0.015,
            noise_freq: 3500.0,
            noise_width: 1.0,
            click: 0.7,
            drive: 0.45,
            ..Drum::default()
        },
    )
}

/// Bright and tight, for beats two and four.
pub fn clap() -> Instrument {
    kit(
        "Trance Clap",
        0.8,
        Drum {
            tone: 300.0,
            modes: [mode(1.0, 0.08, 0.03), OFF, OFF, OFF],
            bend: 0.0,
            noise: 1.0,
            noise_decay: 0.2,
            noise_freq: 1600.0,
            noise_width: 0.6,
            click: 0.25,
            drive: 0.15,
            ..Drum::default()
        },
    )
}

/// Short and crisp, made for rolls: Qxx retriggers it, rising volume builds the tension.
pub fn snare() -> Instrument {
    kit(
        "Trance Snare",
        0.7,
        Drum {
            tone: 210.0,
            modes: [mode(1.0, 0.5, 0.08), mode(1.7, 0.2, 0.05), OFF, OFF],
            bend: 3.0,
            bend_decay: 0.01,
            noise: 0.9,
            noise_decay: 0.12,
            noise_freq: 4000.0,
            noise_width: 0.8,
            click: 0.4,
            drive: 0.2,
            ..Drum::default()
        },
    )
}

pub fn hat() -> Instrument {
    kit(
        "Trance Hat",
        0.7,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.55,
            noise_decay: 0.035,
            noise_freq: 10000.0,
            noise_width: 1.0,
            metal: 0.55,
            metal_decay: 0.04,
            metal_freq: 460.0,
            metal_hpf: 9000.0,
            click: 0.05,
            ..Drum::default()
        },
    )
}

/// The offbeat open hat that drives the groove.
pub fn open_hat() -> Instrument {
    kit(
        "Trance Open Hat",
        0.75,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.5,
            noise_decay: 0.22,
            noise_freq: 9500.0,
            noise_width: 1.0,
            metal: 0.55,
            metal_decay: 0.25,
            metal_freq: 460.0,
            metal_hpf: 8000.0,
            click: 0.05,
            choke: 0.04,
            ..Drum::default()
        },
    )
}

/// A long, washy crash to mark the drop.
pub fn crash() -> Instrument {
    kit(
        "Trance Crash",
        0.6,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.6,
            noise_decay: 2.2,
            noise_freq: 7000.0,
            noise_width: 1.0,
            metal: 0.6,
            metal_decay: 2.6,
            metal_freq: 380.0,
            metal_hpf: 4500.0,
            click: 0.1,
            ..Drum::default()
        },
    )
}

/// Short saw and sub through a low-pass: play it on the offbeat eighths, between the kicks,
/// and let the kick duck it.
pub fn bass() -> Instrument {
    Instrument {
        nna: Nna::Cut,
        ..ana(
            "Trance Bass",
            0.6,
            Analog {
                osc_mix: 0.4,
                osc2_detune: 8.0,
                sub_level: 0.35,
                filter: FilterType::LowPass24,
                cutoff: 420.0,
                resonance: 0.2,
                filter_env_amount: 1.8,
                filter_env: Adsr::new(0.001, 0.12, 0.25, 0.08),
                amp_env: Adsr::new(0.002, 0.18, 0.6, 0.05),
                key_track: 0.4,
                ..base(Wave::Saw, Wave::Saw)
            },
        )
    }
}

/// A soft saw pad chopped into sixteenths by a square LFO on the beat grid: hold a chord.
pub fn gate_pad() -> Instrument {
    ana(
        "Trance Gate",
        0.5,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 10.0,
            unison: 4,
            unison_detune: 18.0,
            stereo_spread: 0.9,
            cutoff: 2600.0,
            resonance: 0.15,
            filter_env_amount: 0.4,
            filter_env: Adsr::new(0.3, 1.0, 0.7, 0.5),
            amp_env: Adsr::new(0.01, 1.0, 0.9, 0.25),
            key_track: 0.5,
            hpf: 200.0,
            lfo_shape: LfoShape::Square,
            lfo_sync: 3,
            lfo_retrig: false,
            lfo_amp: 0.9,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// Warm, slow strings for the breakdown, under the melody.
pub fn strings() -> Instrument {
    ana(
        "Trance Strings",
        0.42,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 11.0,
            unison: 5,
            unison_detune: 22.0,
            stereo_spread: 1.0,
            cutoff: 2200.0,
            resonance: 0.08,
            filter_env_amount: 0.6,
            filter_env: Adsr::new(1.2, 1.5, 0.7, 1.5),
            amp_env: Adsr::new(0.9, 1.0, 0.9, 2.0),
            key_track: 0.5,
            chorus: 0.5,
            chorus_rate: 0.3,
            hpf: 150.0,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// White noise swelling and rising over four bars (at 138 BPM): start it four bars before a
/// drop.
pub fn riser() -> Instrument {
    Instrument {
        nna: Nna::Cut,
        ..ana(
            "Trance Riser",
            0.9,
            Analog {
                filter: FilterType::BandPass,
                cutoff: 250.0,
                resonance: 0.5,
                filter_env_amount: 5.5,
                filter_env: Adsr::new(6.8, 0.1, 1.0, 0.3),
                amp_env: Adsr::new(6.5, 0.1, 1.0, 0.3),
                key_track: 0.0,
                stereo_spread: 0.8,
                ..base(Wave::Noise, Wave::Noise)
            },
        )
    }
}

/// Noise falling over two bars, to open a breakdown.
pub fn downlifter() -> Instrument {
    Instrument {
        nna: Nna::Cut,
        ..ana(
            "Trance Downlifter",
            1.0,
            Analog {
                filter: FilterType::BandPass,
                cutoff: 250.0,
                resonance: 0.45,
                filter_env_amount: 5.0,
                filter_env: Adsr::new(0.001, 3.0, 0.0, 1.0),
                amp_env: Adsr::new(0.001, 3.2, 0.0, 1.0),
                key_track: 0.0,
                stereo_spread: 0.8,
                ..base(Wave::Noise, Wave::Noise)
            },
        )
    }
}
