//! NES Style presets: the 2A03's two pulse channels, its stepped triangle and its noise.

use super::factory::{ana, base};
use super::*;

fn chip(name: &str, volume: f32, bits: u8, rate: f32, a: Analog) -> Instrument {
    Instrument {
        nna: Nna::Cut,
        crush_bits: bits,
        crush_rate: rate,
        ..ana(name, volume, a)
    }
}

fn pulse(name: &str, volume: f32, width: f32, amp: Adsr) -> Instrument {
    chip(
        name,
        volume,
        16,
        CRUSH_OFF,
        Analog {
            osc_mix: 0.0,
            pulse_width: width,
            filter: FilterType::Off,
            amp_env: amp,
            vel_sens: 0.0,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

pub fn pulse_12() -> Instrument {
    pulse(
        "NES Pulse 12.5%",
        0.3,
        0.125,
        Adsr::new(0.001, 0.3, 0.6, 0.04),
    )
}

pub fn pulse_25() -> Instrument {
    pulse(
        "NES Pulse 25%",
        0.28,
        0.25,
        Adsr::new(0.001, 0.3, 0.6, 0.04),
    )
}

pub fn pulse_50() -> Instrument {
    pulse(
        "NES Pulse 50%",
        0.24,
        0.5,
        Adsr::new(0.001, 0.25, 0.5, 0.04),
    )
}

pub fn vibrato_lead() -> Instrument {
    let mut i = pulse(
        "NES Vibrato Lead",
        0.28,
        0.25,
        Adsr::new(0.001, 0.4, 0.7, 0.06),
    );
    if let InstrumentKind::Analog(a) = &mut i.kind {
        a.lfo_rate = 6.0;
        a.lfo_pitch = 0.3;
        a.lfo_delay = 0.25;
    }
    i
}

/// No volume control on the chip: full level until the note ends.
pub fn triangle() -> Instrument {
    chip(
        "NES Triangle",
        0.45,
        4,
        CRUSH_OFF,
        Analog {
            osc_mix: 0.0,
            filter: FilterType::Off,
            amp_env: Adsr::new(0.001, 0.0, 1.0, 0.01),
            vel_sens: 0.0,
            ..base(Wave::Triangle, Wave::Triangle)
        },
    )
}

pub fn kick() -> Instrument {
    chip(
        "NES Kick",
        0.55,
        4,
        CRUSH_OFF,
        Analog {
            osc_mix: 0.0,
            noise_level: 0.3,
            noise_decay: 0.02,
            filter: FilterType::Off,
            pitch_env_amount: 24.0,
            pitch_env_decay: 0.04,
            amp_env: Adsr::new(0.001, 0.14, 0.0, 0.03),
            key_track: 0.0,
            vel_sens: 0.3,
            ..base(Wave::Triangle, Wave::Triangle)
        },
    )
}

fn noise(name: &str, volume: f32, rate: f32, amp: Adsr) -> Instrument {
    chip(
        name,
        volume,
        8,
        rate,
        Analog {
            osc_mix: 0.0,
            noise_level: 1.0,
            filter: FilterType::Off,
            amp_env: amp,
            key_track: 0.0,
            vel_sens: 0.3,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

pub fn snare() -> Instrument {
    let mut i = noise("NES Snare", 0.3, 9000.0, Adsr::new(0.001, 0.16, 0.0, 0.04));
    if let InstrumentKind::Analog(a) = &mut i.kind {
        a.osc1 = Wave::Triangle;
        a.osc_mix = 0.0;
        a.pitch_env_amount = 12.0;
        a.pitch_env_decay = 0.03;
    }
    i
}

pub fn hat() -> Instrument {
    noise("NES Hat", 0.22, 30000.0, Adsr::new(0.001, 0.05, 0.0, 0.02))
}

pub fn crash() -> Instrument {
    noise("NES Crash", 0.24, 18000.0, Adsr::new(0.001, 0.9, 0.0, 0.2))
}
