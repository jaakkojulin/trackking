//! Italo Dance presets: the turn-of-the-millennium Italian dance sound at 130–145 BPM. A
//! round kick with a long tail, offbeat open hats over a sixteenth-note shaker, a bass that
//! bounces between octaves, a hollow, chorused lead made for long echoes, a dreamy formant
//! voice, a bright pluck for arpeggios, a soft pad, and a falling noise sweep to mark each
//! new section.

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

const OFF: super::drum::DrumMode = mode(1.0, 0.0, 0.1);

/// Round and full, with a long tail and a soft beater.
pub fn kick() -> Instrument {
    kit(
        "Italo Kick",
        0.6,
        Drum {
            tone: 55.0,
            modes: [mode(1.0, 1.0, 0.38), mode(1.6, 0.12, 0.08), OFF, OFF],
            bend: 18.0,
            bend_decay: 0.025,
            noise: 0.08,
            noise_decay: 0.02,
            noise_freq: 2500.0,
            noise_width: 1.0,
            click: 0.45,
            drive: 0.3,
            ..Drum::default()
        },
    )
}

/// A wide, papery clap.
pub fn clap() -> Instrument {
    kit(
        "Italo Clap",
        0.9,
        Drum {
            tone: 240.0,
            modes: [mode(1.0, 0.12, 0.04), OFF, OFF, OFF],
            bend: 0.0,
            noise: 1.0,
            noise_decay: 0.22,
            noise_freq: 1300.0,
            noise_width: 0.5,
            click: 0.25,
            drive: 0.2,
            ..Drum::default()
        },
    )
}

/// The offbeat open hat.
pub fn open_hat() -> Instrument {
    kit(
        "Italo Open Hat",
        1.0,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.5,
            noise_decay: 0.2,
            noise_freq: 9500.0,
            noise_width: 1.0,
            metal: 0.5,
            metal_decay: 0.22,
            metal_freq: 450.0,
            metal_hpf: 8000.0,
            click: 0.05,
            ..Drum::default()
        },
    )
}

/// A quick, soft shaker for the sixteenths.
pub fn shaker() -> Instrument {
    kit(
        "Italo Shaker",
        1.0,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 1.0,
            noise_decay: 0.045,
            noise_freq: 7500.0,
            noise_width: 0.7,
            click: 0.0,
            ..Drum::default()
        },
    )
}

/// The bouncing bass: saw and square through a resonant filter that snaps shut, a little
/// drive. Alternate the root with its octave on the eighths.
pub fn bass() -> Instrument {
    ana(
        "Italo Bass",
        0.36,
        Analog {
            pulse_width: 0.45,
            osc_mix: 0.45,
            osc2_detune: 7.0,
            sub_level: 0.3,
            cutoff: 280.0,
            resonance: 0.4,
            filter_env_amount: 2.6,
            filter_env: Adsr::new(0.001, 0.15, 0.15, 0.08),
            amp_env: Adsr::new(0.001, 0.2, 0.5, 0.06),
            key_track: 0.4,
            drive: 0.4,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

/// Hollow and singing: a square and a triangle an octave up, chorused, with a gentle
/// filter blip and vibrato that comes in late. Give it plenty of echo.
pub fn lead() -> Instrument {
    ana(
        "Italo Lead",
        0.6,
        Analog {
            pulse_width: 0.5,
            osc2_semi: 12.0,
            osc_mix: 0.35,
            unison: 3,
            unison_detune: 12.0,
            stereo_spread: 0.5,
            cutoff: 2200.0,
            resonance: 0.2,
            filter_env_amount: 1.0,
            filter_env: Adsr::new(0.002, 0.3, 0.4, 0.2),
            amp_env: Adsr::new(0.004, 0.4, 0.7, 0.18),
            key_track: 0.5,
            lfo_rate: 5.5,
            lfo_pitch: 0.12,
            lfo_delay: 0.3,
            chorus: 0.45,
            chorus_rate: 0.7,
            ..base(Wave::Square, Wave::Triangle)
        },
    )
}

/// A bright, short pluck for sixteenth-note arpeggios.
pub fn pluck() -> Instrument {
    ana(
        "Italo Pluck",
        0.5,
        Analog {
            osc2_detune: 9.0,
            osc_mix: 0.45,
            unison: 2,
            unison_detune: 10.0,
            stereo_spread: 0.6,
            cutoff: 900.0,
            resonance: 0.3,
            filter_env_amount: 3.0,
            filter_env: Adsr::new(0.001, 0.12, 0.0, 0.1),
            amp_env: Adsr::new(0.001, 0.3, 0.0, 0.15),
            key_track: 0.6,
            vel_sens: 0.4,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// A soft, chorused pad.
pub fn pad() -> Instrument {
    ana(
        "Italo Pad",
        0.38,
        Analog {
            osc2_detune: 9.0,
            osc_mix: 0.5,
            unison: 4,
            unison_detune: 16.0,
            stereo_spread: 1.0,
            cutoff: 1600.0,
            resonance: 0.1,
            filter_env_amount: 0.6,
            filter_env: Adsr::new(0.8, 1.0, 0.6, 1.0),
            amp_env: Adsr::new(0.4, 0.8, 0.85, 1.0),
            key_track: 0.5,
            chorus: 0.6,
            chorus_rate: 0.35,
            ..base(Wave::Saw, Wave::Triangle)
        },
    )
}

/// A dreamy voice in the singer's range: saw and pulse through the formant filter, the
/// vowel opening as the note starts, a slow vibrato.
pub fn vox() -> Instrument {
    ana(
        "Italo Vox",
        0.75,
        Analog {
            pulse_width: 0.3,
            osc_mix: 0.35,
            osc2_detune: 5.0,
            filter: FilterType::Formant,
            vowel: 2.6,
            resonance: 0.55,
            filter_env_amount: -1.2,
            filter_env: Adsr::new(0.08, 0.35, 0.4, 0.3),
            amp_env: Adsr::new(0.02, 0.4, 0.85, 0.25),
            lfo_rate: 5.0,
            lfo_pitch: 0.15,
            lfo_delay: 0.25,
            unison: 2,
            unison_detune: 6.0,
            stereo_spread: 0.3,
            chorus: 0.3,
            chorus_rate: 0.5,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

/// A falling sweep of noise to mark a new section: from a hiss down to a rumble over four
/// seconds.
pub fn sweep() -> Instrument {
    Instrument {
        nna: Nna::Cut,
        ..ana(
            "Italo Sweep",
            1.2,
            Analog {
                filter: FilterType::BandPass,
                cutoff: 300.0,
                resonance: 0.45,
                filter_env_amount: 5.5,
                filter_env: Adsr::new(0.001, 4.0, 0.0, 1.0),
                amp_env: Adsr::new(0.001, 4.0, 0.0, 1.0),
                key_track: 0.0,
                stereo_spread: 0.6,
                ..base(Wave::Noise, Wave::Noise)
            },
        )
    }
}
