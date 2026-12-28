//! Trap presets, after mid-2010s melodic trap at 130–150 BPM half-time: a short kick, the long
//! 808 that glides between notes, a clap and a snap for beat three, a tight hat for rolls and
//! an open hat, a glassy bell for the hook, lo-fi keys through the bitcrusher and a soft night
//! pad. The Dark Pad and the M1 House Piano the keys are made from are listed here too.

use super::drum::{Drum, DrumMode, mode};
use super::factory::{ana, base, dx, op};
use super::*;

fn kit(name: &str, volume: f32, d: Drum) -> Instrument {
    Instrument {
        volume,
        nna: Nna::Cut,
        ..Instrument::new(name, InstrumentKind::Drum(d))
    }
}

const OFF: DrumMode = mode(1.0, 0.0, 0.1);

/// Short and punchy, all click and chest: the 808 carries the low end.
pub fn kick() -> Instrument {
    kit(
        "Trap Kick",
        0.8,
        Drum {
            tone: 60.0,
            modes: [mode(1.0, 1.0, 0.16), mode(1.5, 0.25, 0.05), OFF, OFF],
            bend: 12.0,
            bend_decay: 0.02,
            noise: 0.2,
            noise_decay: 0.015,
            noise_freq: 3000.0,
            noise_width: 0.8,
            click: 0.8,
            drive: 0.6,
            ..Drum::default()
        },
    )
}

/// The long 808: a sine with a thump at the start, driven so it is heard on small speakers,
/// holding for as long as the note. Notes that follow on glide into each other without a new
/// thump; play the next note before the last one ends.
pub fn bass_808() -> Instrument {
    Instrument {
        glide: 0.09,
        legato: true,
        ..ana(
            "Trap 808",
            0.7,
            Analog {
                osc_mix: 0.0,
                filter: FilterType::Off,
                pitch_env_amount: 12.0,
                pitch_env_decay: 0.04,
                amp_env: Adsr::new(0.001, 2.5, 0.55, 0.25),
                drive: 0.45,
                vel_sens: 0.3,
                ..base(Wave::Sine, Wave::Sine)
            },
        )
    }
}

/// A wide, dry clap: three quick bursts of noise and a short tail.
pub fn clap() -> Instrument {
    kit(
        "Trap Clap",
        0.75,
        Drum {
            tone: 1100.0,
            modes: [mode(1.0, 0.1, 0.02), OFF, OFF, OFF],
            bend: 0.0,
            noise: 1.0,
            noise_decay: 0.2,
            noise_freq: 1500.0,
            noise_width: 0.6,
            click: 0.3,
            drive: 0.35,
            ..Drum::default()
        },
    )
}

/// A finger snap: a bright, very short crack.
pub fn snap() -> Instrument {
    kit(
        "Trap Snap",
        0.65,
        Drum {
            tone: 1800.0,
            modes: [mode(1.0, 0.3, 0.02), mode(1.7, 0.2, 0.015), OFF, OFF],
            bend: 0.5,
            bend_decay: 0.005,
            noise: 0.8,
            noise_decay: 0.05,
            noise_freq: 3500.0,
            noise_width: 0.5,
            click: 0.7,
            drive: 0.2,
            ..Drum::default()
        },
    )
}

/// A tight, bright hat, short enough for 32nd and triplet rolls.
pub fn hat() -> Instrument {
    kit(
        "Trap Hat",
        0.55,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.6,
            noise_decay: 0.025,
            noise_freq: 10000.0,
            noise_width: 1.0,
            metal: 0.55,
            metal_decay: 0.03,
            metal_freq: 500.0,
            metal_hpf: 9000.0,
            click: 0.15,
            drive: 0.2,
            ..Drum::default()
        },
    )
}

pub fn open_hat() -> Instrument {
    kit(
        "Trap Open Hat",
        0.5,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.5,
            noise_decay: 0.3,
            noise_freq: 9000.0,
            noise_width: 1.0,
            metal: 0.6,
            metal_decay: 0.35,
            metal_freq: 500.0,
            metal_hpf: 7500.0,
            click: 0.1,
            drive: 0.2,
            ..Drum::default()
        },
    )
}

/// A glassy bell for the hook: clear on top, a short shimmering tail.
pub fn bell() -> Instrument {
    dx(
        "Trap Bell",
        0.6,
        5,
        0.0,
        [
            op(1.0, 0.0, 0.65, (0.001, 1.6, 0.0, 0.8), 0.4),
            op(3.0, 0.0, 0.3, (0.001, 0.5, 0.0, 0.4), 0.7),
            op(2.0, 3.0, 0.3, (0.001, 1.2, 0.0, 0.7), 0.4),
            op(7.0, 0.0, 0.2, (0.001, 0.25, 0.0, 0.2), 0.8),
            op(4.0, -2.0, 0.15, (0.001, 0.9, 0.0, 0.5), 0.4),
            op(1.0, 0.0, 0.0, (0.001, 0.1, 0.0, 0.1), 0.0),
        ],
    )
}

/// The M1 house piano, darkened and crushed to eight bits at a low rate: keys from a worn
/// sample.
pub fn crushed_keys() -> Instrument {
    let mut i = super::classic2::m1_house_piano();
    i.name = "Crushed Keys".into();
    i.volume = 0.5;
    i.crush_bits = 8;
    i.crush_rate = 11025.0;
    i
}

/// A soft, airy pad to sit under the keys: filtered saws, slow in and out.
pub fn night_pad() -> Instrument {
    ana(
        "Night Pad",
        0.55,
        Analog {
            osc_mix: 0.4,
            osc2_detune: 9.0,
            unison: 2,
            unison_detune: 10.0,
            stereo_spread: 0.9,
            cutoff: 1400.0,
            resonance: 0.15,
            amp_env: Adsr::new(0.8, 2.0, 0.8, 2.0),
            chorus: 0.8,
            chorus_rate: 0.3,
            hpf: 200.0,
            noise_level: 0.04,
            ..base(Wave::Saw, Wave::Triangle)
        },
    )
}
