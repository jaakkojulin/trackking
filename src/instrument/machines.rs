//! Drum machine styles: the early-80s sampled punch of a LinnDrum and the soft, ticking
//! analog rhythm box of a CR-78.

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

// ----------------------------------------------------------------------------- LinnDrum

/// Tight and punchy, a short boom with a hard beater.
pub fn linn_kick() -> Instrument {
    kit(
        "Linn Kick",
        0.75,
        Drum {
            tone: 58.0,
            modes: [mode(1.0, 1.0, 0.32), mode(1.7, 0.15, 0.06), OFF, OFF],
            bend: 10.0,
            bend_decay: 0.018,
            noise: 0.15,
            noise_decay: 0.03,
            noise_freq: 3000.0,
            noise_width: 1.0,
            click: 0.7,
            drive: 0.25,
            ..Drum::default()
        },
    )
}

/// A crisp, bright snare with a short ring.
pub fn linn_snare() -> Instrument {
    kit(
        "Linn Snare",
        0.65,
        Drum {
            tone: 210.0,
            modes: [mode(1.0, 0.6, 0.12), mode(1.65, 0.3, 0.08), OFF, OFF],
            bend: 5.0,
            bend_decay: 0.01,
            noise: 0.85,
            noise_decay: 0.2,
            noise_freq: 5000.0,
            noise_width: 0.9,
            click: 0.5,
            drive: 0.2,
            ..Drum::default()
        },
    )
}

/// The big 80s snare: a fat burst held flat, then cut off as if by a gate on the reverb.
pub fn linn_gated_snare() -> Instrument {
    let mut i = ana(
        "Linn Gated Snare",
        0.42,
        Analog {
            osc_mix: 0.85,
            filter: FilterType::LowPass,
            cutoff: 6500.0,
            resonance: 0.05,
            filter_env_amount: 0.6,
            key_track: 0.0,
            pitch_env_amount: 12.0,
            pitch_env_decay: 0.025,
            amp_env: Adsr::new(0.0005, 0.05, 0.0, 0.03).with_hold(0.26),
            filter_env: Adsr::new(0.0005, 0.25, 0.35, 0.05),
            drive: 0.45,
            vel_sens: 0.6,
            ..base(Wave::Triangle, Wave::Noise)
        },
    );
    i.nna = Nna::Cut;
    i
}

pub fn linn_clap() -> Instrument {
    kit(
        "Linn Clap",
        0.9,
        Drum {
            tone: 300.0,
            modes: [mode(1.0, 0.1, 0.03), OFF, OFF, OFF],
            bend: 0.0,
            noise: 1.0,
            noise_decay: 0.18,
            noise_freq: 1600.0,
            noise_width: 0.45,
            click: 0.3,
            drive: 0.15,
            ..Drum::default()
        },
    )
}

pub fn linn_tambourine() -> Instrument {
    kit(
        "Linn Tambourine",
        0.8,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.5,
            noise_decay: 0.22,
            noise_freq: 8000.0,
            noise_width: 0.8,
            metal: 0.6,
            metal_decay: 0.25,
            metal_freq: 700.0,
            metal_hpf: 6500.0,
            click: 0.1,
            ..Drum::default()
        },
    )
}

/// Tuned by the note, for the descending fills of 80s pop.
pub fn linn_tom() -> Instrument {
    kit(
        "Linn Tom",
        0.7,
        Drum {
            tone: 200.0,
            key_track: 0.9,
            modes: [mode(1.0, 0.9, 0.45), mode(1.5, 0.2, 0.2), OFF, OFF],
            bend: 4.0,
            bend_decay: 0.04,
            noise: 0.1,
            noise_decay: 0.05,
            noise_freq: 2000.0,
            noise_width: 0.8,
            click: 0.4,
            drive: 0.15,
            ..Drum::default()
        },
    )
}

pub fn linn_hat() -> Instrument {
    kit(
        "Linn Hat",
        0.85,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.45,
            noise_decay: 0.05,
            noise_freq: 10000.0,
            noise_width: 1.0,
            metal: 0.7,
            metal_decay: 0.06,
            metal_freq: 430.0,
            metal_hpf: 8000.0,
            click: 0.1,
            ..Drum::default()
        },
    )
}

/// Rings until the next note on its channel, or a note-off chokes it.
pub fn linn_open_hat() -> Instrument {
    kit(
        "Linn Open Hat",
        0.75,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.4,
            noise_decay: 0.45,
            noise_freq: 9500.0,
            noise_width: 1.0,
            metal: 0.65,
            metal_decay: 0.5,
            metal_freq: 430.0,
            metal_hpf: 7500.0,
            click: 0.05,
            choke: 0.05,
            ..Drum::default()
        },
    )
}

// ------------------------------------------------------------------------------- CR-78

/// A soft, round thump with no beater.
pub fn cr_kick() -> Instrument {
    kit(
        "CR Kick",
        0.8,
        Drum {
            tone: 62.0,
            modes: [mode(1.0, 1.0, 0.26), OFF, OFF, OFF],
            bend: 2.0,
            bend_decay: 0.02,
            noise: 0.0,
            click: 0.15,
            ..Drum::default()
        },
    )
}

/// A short tick of a snare: a high ping and a little narrow noise.
pub fn cr_snare() -> Instrument {
    kit(
        "CR Snare",
        0.75,
        Drum {
            tone: 240.0,
            modes: [mode(1.0, 0.6, 0.08), mode(1.8, 0.2, 0.05), OFF, OFF],
            bend: 1.0,
            bend_decay: 0.01,
            noise: 0.5,
            noise_decay: 0.11,
            noise_freq: 3500.0,
            noise_width: 0.45,
            click: 0.2,
            ..Drum::default()
        },
    )
}

/// The rhythm box "tss": thin noise, barely metallic.
pub fn cr_hat() -> Instrument {
    kit(
        "CR Hat",
        0.9,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.8,
            noise_decay: 0.045,
            noise_freq: 9000.0,
            noise_width: 0.6,
            metal: 0.2,
            metal_decay: 0.04,
            metal_freq: 500.0,
            metal_hpf: 8000.0,
            click: 0.0,
            ..Drum::default()
        },
    )
}

/// A rasping scrape: band-passed noise chopped by a fast square LFO.
pub fn cr_guiro() -> Instrument {
    let mut i = ana(
        "CR Guiro",
        1.0,
        Analog {
            filter: FilterType::BandPass,
            cutoff: 2800.0,
            resonance: 0.5,
            key_track: 0.0,
            amp_env: Adsr::new(0.01, 0.2, 0.0, 0.05),
            lfo_shape: LfoShape::Square,
            lfo_rate: 32.0,
            lfo_amp: 0.9,
            vel_sens: 0.5,
            ..base(Wave::Noise, Wave::Noise)
        },
    );
    i.nna = Nna::Cut;
    i
}

/// Pitched by the note: play high and low bongos from one instrument.
pub fn cr_bongo() -> Instrument {
    kit(
        "CR Bongo",
        0.75,
        Drum {
            tone: 420.0,
            key_track: 1.0,
            modes: [mode(1.0, 1.0, 0.12), mode(1.6, 0.15, 0.05), OFF, OFF],
            bend: 3.0,
            bend_decay: 0.01,
            noise: 0.0,
            click: 0.25,
            ..Drum::default()
        },
    )
}

/// The clanking "metal beat" of the rhythm box's accent voice.
pub fn cr_metal_beat() -> Instrument {
    kit(
        "CR Metal Beat",
        0.7,
        Drum {
            modes: [mode(1.0, 0.2, 0.08), OFF, OFF, OFF],
            tone: 800.0,
            bend: 0.0,
            noise: 0.0,
            metal: 0.85,
            metal_decay: 0.16,
            metal_freq: 620.0,
            metal_hpf: 2500.0,
            click: 0.1,
            ..Drum::default()
        },
    )
}

// ------------------------------------------------------------------------------- Simmons
// The SDS-V's hexagonal pads: each drum an oscillator swept down in pitch and a burst of
// filtered noise. It had kick, snare and toms only; the hats came from a drum machine. The
// toms (the Simmons Tom, and the Simmons Bend Tom below) sound at the note played.

/// The electronic kick: a sine swept down a long way, with a click.
pub fn simmons_kick() -> Instrument {
    super::factory::drum(
        "Simmons Kick",
        0.9,
        Analog {
            osc_mix: 0.0,
            noise_level: 0.12,
            cutoff: 1400.0,
            filter_env_amount: 1.2,
            filter_env: Adsr::new(0.0005, 0.08, 0.0, 0.05),
            pitch_env_amount: 20.0,
            pitch_env_decay: 0.09,
            amp_env: Adsr::new(0.0005, 0.55, 0.0, 0.15),
            drive: 0.3,
            vel_sens: 0.5,
            ..base(Wave::Sine, Wave::Sine)
        },
    )
}

/// The synthetic crack: a short swept tone under a burst of bright noise. Play around D-4.
pub fn simmons_snare() -> Instrument {
    super::factory::drum(
        "Simmons Snare",
        0.6,
        Analog {
            osc_mix: 0.6,
            filter: FilterType::LowPass,
            cutoff: 5500.0,
            resonance: 0.2,
            filter_env_amount: 0.8,
            filter_env: Adsr::new(0.0005, 0.2, 0.3, 0.08),
            pitch_env_amount: 14.0,
            pitch_env_decay: 0.05,
            amp_env: Adsr::new(0.0005, 0.32, 0.0, 0.12),
            drive: 0.35,
            vel_sens: 0.6,
            ..base(Wave::Sine, Wave::Noise)
        },
    )
}

/// The long "pew": a deeper, slower sweep than the Simmons Tom, for big fills.
pub fn simmons_bend_tom() -> Instrument {
    super::factory::drum(
        "Simmons Bend Tom",
        0.85,
        Analog {
            osc_mix: 0.0,
            noise_level: 0.15,
            cutoff: 1600.0,
            filter_env_amount: 1.5,
            filter_env: Adsr::new(0.0005, 0.25, 0.0, 0.1),
            pitch_env_amount: 24.0,
            pitch_env_decay: 0.45,
            amp_env: Adsr::new(0.0005, 1.3, 0.0, 0.3),
            key_track: 0.6,
            vel_sens: 0.5,
            ..base(Wave::Sine, Wave::Sine)
        },
    )
}
