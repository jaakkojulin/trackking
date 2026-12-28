//! Orchestral presets: synthesized sections of an orchestra, voiced for film-score and period
//! pieces rather than as string-machine pads. The strings bow in and fade in their vibrato,
//! the brass breathe, the harpsichord plucks bright and never changes with velocity, and the
//! timpani are tuned drums with the partials of a real kettle.

use super::drum::{Drum, mode};
use super::factory::{ana, base};
use super::*;

/// A bowed string section: detuned saws, a bow that takes a moment to speak, vibrato fading
/// in, and the chorus of many players.
fn section(
    name: &str,
    volume: f32,
    cutoff: f32,
    hpf: f32,
    attack: f32,
    vibrato: f32,
) -> Instrument {
    ana(
        name,
        volume,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 8.0,
            unison: 3,
            unison_detune: 12.0,
            stereo_spread: 0.6,
            cutoff,
            resonance: 0.1,
            key_track: 0.6,
            filter_env_amount: 0.6,
            filter_env: Adsr::new(attack * 1.5, 0.6, 0.8, 0.6),
            amp_env: Adsr::new(attack, 0.4, 0.9, 0.55),
            lfo_rate: 5.5,
            lfo_pitch: vibrato,
            lfo_delay: 0.45,
            hpf,
            chorus: 0.35,
            chorus_rate: 0.5,
            vel_sens: 0.4,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn violins() -> Instrument {
    section("Orchestral Violins", 0.38, 3200.0, 200.0, 0.16, 0.12)
}

pub fn cellos() -> Instrument {
    section("Orchestral Cellos", 0.34, 1800.0, 60.0, 0.14, 0.14)
}

pub fn contrabasses() -> Instrument {
    let mut i = section("Contrabasses", 0.42, 900.0, 25.0, 0.1, 0.06);
    if let InstrumentKind::Analog(a) = &mut i.kind {
        a.unison = 2;
        a.chorus = 0.0;
    }
    i
}

/// Plucked strings: a quick bright snap dying away.
pub fn pizzicato() -> Instrument {
    ana(
        "Pizzicato Strings",
        0.65,
        Analog {
            osc_mix: 0.4,
            unison: 2,
            unison_detune: 8.0,
            stereo_spread: 0.5,
            cutoff: 1200.0,
            resonance: 0.1,
            filter_env_amount: 2.0,
            filter_env: Adsr::new(0.001, 0.15, 0.0, 0.15),
            amp_env: Adsr::new(0.002, 0.35, 0.0, 0.2),
            key_track: 0.6,
            vel_sens: 0.5,
            ..base(Wave::Saw, Wave::Triangle)
        },
    )
}

/// Two thin pulses an octave apart, plucked bright, ringing on and stopping short when the
/// key is let go; no velocity, as on the real instrument.
pub fn harpsichord() -> Instrument {
    ana(
        "Harpsichord",
        0.3,
        Analog {
            pulse_width: 0.18,
            osc_mix: 0.35,
            osc2_semi: 12.0,
            osc2_detune: 3.0,
            cutoff: 2500.0,
            resonance: 0.15,
            filter_env_amount: 1.5,
            filter_env: Adsr::new(0.001, 0.5, 0.3, 0.15),
            amp_env: Adsr::new(0.001, 1.6, 0.0, 0.18),
            key_track: 0.7,
            hpf: 120.0,
            vel_sens: 0.0,
            ..base(Wave::Square, Wave::Saw)
        },
    )
}

/// Mellow horns: saw and triangle behind a low filter that opens as the note swells.
pub fn french_horns() -> Instrument {
    ana(
        "French Horns",
        0.4,
        Analog {
            osc_mix: 0.4,
            unison: 2,
            unison_detune: 6.0,
            stereo_spread: 0.4,
            cutoff: 700.0,
            resonance: 0.15,
            filter_env_amount: 1.2,
            filter_env: Adsr::new(0.12, 0.8, 0.5, 0.4),
            amp_env: Adsr::new(0.08, 0.5, 0.85, 0.4),
            key_track: 0.5,
            lfo_rate: 5.0,
            lfo_pitch: 0.08,
            lfo_delay: 0.6,
            vel_sens: 0.5,
            ..base(Wave::Saw, Wave::Triangle)
        },
    )
}

/// Bright trumpets with a quick, brassy filter blat.
pub fn trumpets() -> Instrument {
    ana(
        "Trumpets",
        0.34,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 5.0,
            cutoff: 1400.0,
            resonance: 0.2,
            filter_env_amount: 1.8,
            filter_env: Adsr::new(0.03, 0.4, 0.6, 0.25),
            amp_env: Adsr::new(0.025, 0.3, 0.85, 0.25),
            key_track: 0.5,
            drive: 0.15,
            lfo_rate: 5.5,
            lfo_pitch: 0.15,
            lfo_delay: 0.5,
            vel_sens: 0.5,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// A tuned kettle drum: the note sets its pitch (play D2, A1 and so on). The principal tone
/// with the kettle's overtones at about 1.5, 2 and 2.44 times it, a felt mallet's thud, and a
/// slight sag in pitch as the head settles. Note-offs don't damp it; retrigger it with Qxy
/// for a roll.
pub fn concert_timpani() -> Instrument {
    Instrument {
        volume: 0.3,
        nna: Nna::Cut,
        ..Instrument::new(
            "Concert Timpani",
            InstrumentKind::Drum(Drum {
                // middle C at full key tracking: every note sounds at its own pitch
                tone: 261.63,
                key_track: 1.0,
                modes: [
                    mode(1.0, 1.0, 3.5),
                    mode(1.5, 0.45, 2.2),
                    mode(1.98, 0.28, 1.6),
                    mode(2.44, 0.14, 1.1),
                ],
                bend: 0.6,
                bend_decay: 0.15,
                noise: 0.15,
                noise_decay: 0.08,
                noise_freq: 400.0,
                noise_width: 0.8,
                click: 0.1,
                vel_sens: 0.6,
                ..Drum::default()
            }),
        )
    }
}
