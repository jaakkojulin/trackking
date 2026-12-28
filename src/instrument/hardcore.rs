//! Happy Hardcore presets: the mid-90s sound at 170–200 BPM. A short, overdriven kick that
//! still leaves room between beats, offbeat hats and bass, bright rave piano, a wide supersaw
//! for the hook, a pitched-up "helium" voice from the formant filter, a euphoric pad for the
//! breakdowns, a snare that climbs in pitch for the rolls, and a noise riser for the builds.

use super::drum::{Drum, mode};
use super::factory::{ana, base, fm, op};
use super::*;

fn kit(name: &str, volume: f32, d: Drum) -> Instrument {
    Instrument {
        volume,
        nna: Nna::Cut,
        ..Instrument::new(name, InstrumentKind::Drum(d))
    }
}

const OFF: super::drum::DrumMode = mode(1.0, 0.0, 0.1);

/// A tight, distorted kick: a deep head with a fast, long pitch drop and a hard beater
/// click, short enough to leave a gap for the offbeat bass at 197 BPM.
pub fn kick() -> Instrument {
    kit(
        "HC Kick",
        0.55,
        Drum {
            tone: 50.0,
            modes: [mode(1.0, 1.0, 0.22), mode(2.0, 0.15, 0.06), OFF, OFF],
            bend: 30.0,
            bend_decay: 0.018,
            noise: 0.1,
            noise_decay: 0.02,
            noise_freq: 3000.0,
            noise_width: 1.0,
            click: 0.8,
            drive: 0.8,
            ..Drum::default()
        },
    )
}

/// A bright, snappy clap: band-passed noise with a little body.
pub fn clap() -> Instrument {
    kit(
        "HC Clap",
        0.95,
        Drum {
            tone: 220.0,
            modes: [mode(1.0, 0.2, 0.05), OFF, OFF, OFF],
            bend: 0.0,
            noise: 1.0,
            noise_decay: 0.16,
            noise_freq: 1500.0,
            noise_width: 0.6,
            click: 0.3,
            drive: 0.3,
            ..Drum::default()
        },
    )
}

/// A short snare whose pitch follows the note, so a roll can climb into the drop.
pub fn roll_snare() -> Instrument {
    kit(
        "HC Roll Snare",
        0.5,
        Drum {
            tone: 200.0,
            key_track: 1.0,
            modes: [mode(1.0, 0.5, 0.08), mode(1.7, 0.25, 0.05), OFF, OFF],
            bend: 3.0,
            bend_decay: 0.01,
            noise: 0.9,
            noise_decay: 0.1,
            noise_freq: 5000.0,
            noise_width: 0.9,
            click: 0.4,
            drive: 0.2,
            ..Drum::default()
        },
    )
}

/// A short open hat for the offbeats.
pub fn offbeat_hat() -> Instrument {
    kit(
        "HC Offbeat Hat",
        1.0,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.5,
            noise_decay: 0.14,
            noise_freq: 9000.0,
            noise_width: 1.0,
            metal: 0.6,
            metal_decay: 0.16,
            metal_freq: 420.0,
            metal_hpf: 8000.0,
            click: 0.1,
            ..Drum::default()
        },
    )
}

/// The bouncing offbeat bass: saw and square with a sub, a short plucked filter.
pub fn offbeat_bass() -> Instrument {
    ana(
        "HC Offbeat Bass",
        0.5,
        Analog {
            pulse_width: 0.4,
            osc_mix: 0.4,
            sub_level: 0.5,
            cutoff: 400.0,
            resonance: 0.25,
            filter_env_amount: 3.0,
            filter_env: Adsr::new(0.001, 0.12, 0.1, 0.06),
            amp_env: Adsr::new(0.001, 0.15, 0.4, 0.05),
            key_track: 0.3,
            drive: 0.3,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

/// The rave piano: a hard, bright FM hammer with a quick fall and a ringing body.
pub fn rave_piano() -> Instrument {
    fm(
        "Rave Piano",
        0.38,
        4,
        0.2,
        [
            op(1.0, 0.0, 0.6, (0.001, 0.5, 0.15, 0.25), 0.6),
            op(1.0, -5.0, 0.85, (0.001, 2.0, 0.2, 0.3), 0.3),
            op(4.0, 0.0, 0.35, (0.001, 0.18, 0.0, 0.15), 0.8),
            op(2.0, 5.0, 0.55, (0.001, 0.9, 0.15, 0.3), 0.4),
        ],
    )
}

/// The hook: seven wide saws an octave apart, bright, with a little blip of pitch at the
/// start of every note.
pub fn hook_saw() -> Instrument {
    ana(
        "HC Hook Saw",
        0.75,
        Analog {
            osc2_semi: 12.0,
            osc_mix: 0.35,
            unison: 7,
            unison_detune: 28.0,
            stereo_spread: 1.0,
            cutoff: 3000.0,
            resonance: 0.15,
            filter_env_amount: 1.5,
            filter_env: Adsr::new(0.001, 0.2, 0.5, 0.15),
            amp_env: Adsr::new(0.002, 0.2, 0.85, 0.12),
            key_track: 0.5,
            pitch_env_amount: 1.0,
            pitch_env_decay: 0.015,
            chorus: 0.3,
            chorus_rate: 0.6,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// A sped-up voice: a bright pulse through the formant filter, the vowel moving between "a"
/// and "e" as the note opens, and a quick vibrato. Play it high.
pub fn helium_vox() -> Instrument {
    ana(
        "Helium Vox",
        0.55,
        Analog {
            pulse_width: 0.35,
            osc_mix: 0.3,
            osc2_detune: 6.0,
            filter: FilterType::Formant,
            vowel: 0.3,
            resonance: 0.6,
            filter_env_amount: 0.8,
            filter_env: Adsr::new(0.05, 0.25, 0.3, 0.2),
            amp_env: Adsr::new(0.01, 0.3, 0.85, 0.15),
            lfo_rate: 6.5,
            lfo_pitch: 0.2,
            lfo_delay: 0.15,
            pitch_env_amount: -1.0,
            pitch_env_decay: 0.04,
            unison: 2,
            unison_detune: 7.0,
            stereo_spread: 0.3,
            ..base(Wave::Square, Wave::Saw)
        },
    )
}

/// A bright, wide pad for the breakdowns.
pub fn euphoria_pad() -> Instrument {
    ana(
        "Euphoria Pad",
        0.4,
        Analog {
            osc2_semi: 12.0,
            osc2_detune: 6.0,
            osc_mix: 0.4,
            unison: 5,
            unison_detune: 20.0,
            stereo_spread: 1.0,
            cutoff: 2500.0,
            resonance: 0.1,
            filter_env_amount: 0.8,
            filter_env: Adsr::new(0.6, 1.0, 0.7, 1.0),
            amp_env: Adsr::new(0.25, 0.8, 0.85, 0.9),
            key_track: 0.5,
            chorus: 0.5,
            chorus_rate: 0.4,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// White noise opening from a rumble to a hiss over about ten seconds: hold it through a
/// build.
pub fn rave_riser() -> Instrument {
    ana(
        "Rave Riser",
        1.8,
        Analog {
            filter: FilterType::BandPass,
            cutoff: 250.0,
            resonance: 0.5,
            filter_env_amount: 5.5,
            filter_env: Adsr::new(9.5, 0.5, 1.0, 0.5),
            amp_env: Adsr::new(2.5, 0.5, 1.0, 0.3),
            key_track: 0.0,
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}
