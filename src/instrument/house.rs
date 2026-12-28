//! House presets, after late-80s deep house at 118–126 BPM: a soft, round kick on every beat,
//! gentle clap and rimshot, swung hats and shaker over tuned congas, a warm syncopated bass,
//! a mellow electric piano for minor-ninth chord stabs, a warm string pad and a breathy vocal
//! fragment. Swing the hats, shaker, congas and piano (song Swing around 56%), keep the kick,
//! clap and bass straight, and let the kick duck the pad and bass a little.

use super::drum::{Drum, DrumMode, mode};
use super::factory::{ana, base, fm, op};
use super::*;

fn kit(name: &str, volume: f32, d: Drum) -> Instrument {
    Instrument {
        volume,
        nna: Nna::Cut,
        ..Instrument::new(name, InstrumentKind::Drum(d))
    }
}

const OFF: DrumMode = mode(1.0, 0.0, 0.1);

/// Soft and round: a deep thump with little beater, so it sits under the bass.
pub fn kick() -> Instrument {
    kit(
        "House Kick",
        0.75,
        Drum {
            tone: 50.0,
            modes: [mode(1.0, 1.0, 0.42), mode(1.55, 0.1, 0.06), OFF, OFF],
            bend: 12.0,
            bend_decay: 0.028,
            noise: 0.05,
            noise_decay: 0.02,
            noise_freq: 2500.0,
            noise_width: 1.0,
            click: 0.3,
            drive: 0.2,
            ..Drum::default()
        },
    )
}

/// A gentle, roomy clap for beats two and four.
pub fn clap() -> Instrument {
    kit(
        "House Clap",
        0.85,
        Drum {
            tone: 260.0,
            modes: [mode(1.0, 0.1, 0.03), OFF, OFF, OFF],
            bend: 0.0,
            noise: 1.0,
            noise_decay: 0.26,
            noise_freq: 1200.0,
            noise_width: 0.55,
            click: 0.15,
            drive: 0.1,
            ..Drum::default()
        },
    )
}

/// A dry wooden rimshot for syncopated accents.
pub fn rim() -> Instrument {
    kit(
        "House Rim",
        0.6,
        Drum {
            tone: 520.0,
            modes: [mode(1.0, 0.8, 0.05), mode(2.3, 0.35, 0.03), OFF, OFF],
            bend: 0.0,
            noise: 0.2,
            noise_decay: 0.02,
            noise_freq: 3500.0,
            noise_width: 0.5,
            click: 0.6,
            ..Drum::default()
        },
    )
}

/// Tight and soft, for swung sixteenths.
pub fn hat() -> Instrument {
    kit(
        "House Hat",
        0.75,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.5,
            noise_decay: 0.04,
            noise_freq: 9500.0,
            noise_width: 1.0,
            metal: 0.5,
            metal_decay: 0.045,
            metal_freq: 440.0,
            metal_hpf: 8500.0,
            click: 0.05,
            ..Drum::default()
        },
    )
}

/// The offbeat open hat; the next note on its channel, or a note-off, chokes it.
pub fn open_hat() -> Instrument {
    kit(
        "House Open Hat",
        0.75,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.45,
            noise_decay: 0.3,
            noise_freq: 9000.0,
            noise_width: 1.0,
            metal: 0.5,
            metal_decay: 0.32,
            metal_freq: 440.0,
            metal_hpf: 8000.0,
            click: 0.03,
            choke: 0.04,
            ..Drum::default()
        },
    )
}

pub fn shaker() -> Instrument {
    kit(
        "House Shaker",
        0.95,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 1.0,
            noise_decay: 0.06,
            noise_freq: 6500.0,
            noise_width: 0.6,
            click: 0.0,
            ..Drum::default()
        },
    )
}

/// Tuned by the note: C-5 is a mid conga, play around it for a two-drum pattern.
pub fn conga() -> Instrument {
    kit(
        "House Conga",
        0.65,
        Drum {
            tone: 330.0,
            key_track: 1.0,
            modes: [
                mode(1.0, 1.0, 0.22),
                mode(1.5, 0.2, 0.08),
                mode(2.2, 0.08, 0.04),
                OFF,
            ],
            bend: 2.5,
            bend_decay: 0.012,
            noise: 0.1,
            noise_decay: 0.02,
            noise_freq: 2000.0,
            noise_width: 0.7,
            click: 0.35,
            ..Drum::default()
        },
    )
}

/// Warm and round with a soft pluck: saw and sub through a low-pass that closes quickly.
/// Play it syncopated, between the kicks.
pub fn deep_bass() -> Instrument {
    Instrument {
        nna: Nna::Cut,
        ..ana(
            "Deep Bass",
            0.7,
            Analog {
                osc_mix: 0.35,
                osc2_semi: -12.0,
                sub_level: 0.25,
                filter: FilterType::LowPass24,
                cutoff: 260.0,
                resonance: 0.25,
                filter_env_amount: 1.6,
                filter_env: Adsr::new(0.002, 0.22, 0.2, 0.1),
                amp_env: Adsr::new(0.003, 0.5, 0.7, 0.08),
                key_track: 0.4,
                vel_sens: 0.4,
                ..base(Wave::Saw, Wave::Sine)
            },
        )
    }
}

/// A mellow electric piano: a soft 1:1 body with only a hint of tine, so minor-ninth chords
/// stay warm rather than bright. Velocity brings out the bark.
pub fn deep_epiano() -> Instrument {
    fm(
        "Deep E.Piano",
        0.6,
        4,
        0.05,
        [
            op(14.0, 0.0, 0.08, (0.001, 0.2, 0.0, 0.15), 0.9),
            op(1.0, 3.0, 0.4, (0.001, 1.5, 0.15, 0.4), 0.7),
            op(1.0, 0.0, 0.18, (0.001, 1.0, 0.2, 0.4), 0.8),
            op(1.0, -3.0, 0.85, (0.002, 2.8, 0.3, 0.5), 0.4),
        ],
    )
}

/// Warm strings, slow to open, chorused wide.
pub fn deep_pad() -> Instrument {
    ana(
        "Deep Pad",
        0.5,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 12.0,
            unison: 3,
            unison_detune: 12.0,
            stereo_spread: 0.8,
            cutoff: 1300.0,
            resonance: 0.1,
            filter_env_amount: 0.8,
            filter_env: Adsr::new(1.0, 1.5, 0.6, 1.5),
            amp_env: Adsr::new(0.7, 1.2, 0.85, 1.6),
            key_track: 0.5,
            chorus: 0.6,
            chorus_rate: 0.45,
            hpf: 180.0,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// A breathy "ah" closing to "oh": short vocal fragments to answer the chords.
pub fn vocal_chop() -> Instrument {
    Instrument {
        nna: Nna::Cut,
        ..ana(
            "Vocal Chop",
            0.45,
            Analog {
                pulse_width: 0.3,
                osc_mix: 0.3,
                osc2_detune: 6.0,
                noise_level: 0.06,
                filter: FilterType::Formant,
                vowel: 3.0,
                resonance: 0.5,
                filter_env_amount: -3.0,
                filter_env: Adsr::new(0.05, 0.25, 0.0, 0.2),
                amp_env: Adsr::new(0.01, 0.3, 0.5, 0.15),
                lfo_rate: 5.0,
                lfo_pitch: 0.1,
                ..base(Wave::Saw, Wave::Square)
            },
        )
    }
}
