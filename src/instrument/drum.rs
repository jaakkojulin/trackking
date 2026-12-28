//! The drum synth: acoustic-style percussion from a few physical ingredients.
//! - a body of up to four decaying sine partials at inharmonic ratios (drum heads, the
//!   bell of a ride), with a pitch bend that falls as the skin settles;
//! - band-passed noise with its own decay (snare wires, the air of a cymbal);
//! - a metallic bank of six square waves at inharmonic ratios, high-passed (hats, cymbals);
//! - a short click for the stick or beater;
//! - drive, and a choke: a note-off damps the drum, like a hand on a cymbal.
//!
//! Decays are times to fall 60 dB.

use serde::{Deserialize, Serialize};

/// The metal bank's frequency ratios: the six-oscillator cymbal of classic drum machines.
pub const METAL_RATIOS: [f32; 6] = [1.0, 1.483, 1.8, 2.546, 2.63, 3.897];
/// The click's decay time constant in seconds.
/// Zxx on a drum: below Z40 a low-pass closes from `DRUM_Z_OPEN` Hz, `DRUM_Z_SLOPE` octaves
/// per Zxx octave (Z00 is about 280 Hz); Z40 and above leave the drum unfiltered.
pub const DRUM_Z_OPEN: f32 = 18000.0;
pub const DRUM_Z_SLOPE: f32 = 1.5;

/// The drum low-pass cutoff for a Zxx offset in octaves, or None when it is open.
pub fn drum_z_cutoff(oct: f32) -> Option<f32> {
    (oct < 0.0).then(|| DRUM_Z_OPEN * (DRUM_Z_SLOPE * oct).exp2())
}

pub const CLICK_TAU: f32 = 0.0015;
/// ln(1000): an envelope `exp(-DECAY_60DB * t / decay)` is 60 dB down at `decay`.
pub const DECAY_60DB: f32 = 6.907_755;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct DrumMode {
    /// frequency relative to the drum's tone
    pub ratio: f32,
    pub level: f32,
    /// seconds to fall 60 dB
    pub decay: f32,
}

impl Default for DrumMode {
    fn default() -> Self {
        DrumMode {
            ratio: 1.0,
            level: 0.0,
            decay: 0.3,
        }
    }
}

pub const fn mode(ratio: f32, level: f32, decay: f32) -> DrumMode {
    DrumMode {
        ratio,
        level,
        decay,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Drum {
    /// body pitch in Hz at C-5 (note 60)
    pub tone: f32,
    /// 0 = every note plays the same drum, 1 = the pitch follows the note (toms)
    pub key_track: f32,
    pub modes: [DrumMode; 4],
    /// semitones the body starts above its tone, and the time constant of the fall (s)
    pub bend: f32,
    pub bend_decay: f32,
    /// noise: level, decay, band centre (Hz) and width (0 narrow .. 1 wide)
    pub noise: f32,
    pub noise_decay: f32,
    pub noise_freq: f32,
    pub noise_width: f32,
    /// metal bank: level, decay, base frequency (Hz), high-pass (Hz)
    pub metal: f32,
    pub metal_decay: f32,
    pub metal_freq: f32,
    pub metal_hpf: f32,
    /// stick or beater click level
    pub click: f32,
    pub drive: f32,
    /// velocity sensitivity 0..1
    pub vel_sens: f32,
    /// seconds to fall 60 dB after a note-off (0 = note-offs are ignored)
    pub choke: f32,
}

impl Default for Drum {
    fn default() -> Self {
        Drum {
            tone: 120.0,
            key_track: 0.0,
            modes: [
                mode(1.0, 0.8, 0.4),
                mode(1.5, 0.3, 0.2),
                DrumMode::default(),
                DrumMode::default(),
            ],
            bend: 3.0,
            bend_decay: 0.03,
            noise: 0.2,
            noise_decay: 0.15,
            noise_freq: 3000.0,
            noise_width: 0.8,
            metal: 0.0,
            metal_decay: 0.3,
            metal_freq: 400.0,
            metal_hpf: 6000.0,
            click: 0.3,
            drive: 0.0,
            vel_sens: 0.5,
            choke: 0.0,
        }
    }
}

impl Drum {
    /// Band-pass damping for the noise: wide bands are gentle, narrow ones ring.
    pub fn noise_k(&self) -> f32 {
        0.1 + 1.9 * self.noise_width.clamp(0.0, 1.0)
    }
}

// ------------------------------------------------------------------------------- the kit

fn kit(name: &str, volume: f32, d: Drum) -> super::Instrument {
    super::Instrument {
        volume,
        nna: super::Nna::Cut,
        ..super::Instrument::new(name, super::InstrumentKind::Drum(d))
    }
}

const OFF: DrumMode = mode(1.0, 0.0, 0.1);

/// A big rock kick: a deep, pitch-dropping head, beater click and a little drive.
pub fn rock_kick() -> super::Instrument {
    kit(
        "Rock Kick",
        0.7,
        Drum {
            tone: 52.0,
            modes: [
                mode(1.0, 0.9, 0.5),
                mode(1.58, 0.3, 0.18),
                mode(2.4, 0.12, 0.08),
                OFF,
            ],
            bend: 14.0,
            bend_decay: 0.025,
            noise: 0.2,
            noise_decay: 0.06,
            noise_freq: 2500.0,
            noise_width: 0.9,
            click: 0.5,
            drive: 0.35,
            ..Drum::default()
        },
    )
}

/// The shell's partials under a long burst of snare wires.
pub fn rock_snare() -> super::Instrument {
    kit(
        "Rock Snare",
        0.6,
        Drum {
            tone: 190.0,
            modes: [
                mode(1.0, 0.55, 0.2),
                mode(1.6, 0.35, 0.14),
                mode(2.2, 0.2, 0.09),
                mode(2.7, 0.12, 0.07),
            ],
            bend: 4.0,
            bend_decay: 0.015,
            noise: 0.9,
            noise_decay: 0.32,
            noise_freq: 4200.0,
            noise_width: 0.95,
            click: 0.45,
            drive: 0.25,
            ..Drum::default()
        },
    )
}

/// Toms tuned by the note: A-3 is a rack tom, A-2 a floor tom.
pub fn rock_tom() -> super::Instrument {
    kit(
        "Rock Tom",
        0.6,
        Drum {
            tone: 240.0,
            key_track: 0.7,
            modes: [
                mode(1.0, 0.85, 0.7),
                mode(1.52, 0.25, 0.35),
                mode(2.1, 0.1, 0.18),
                OFF,
            ],
            bend: 5.0,
            bend_decay: 0.05,
            noise: 0.12,
            noise_decay: 0.1,
            noise_freq: 1500.0,
            noise_width: 0.8,
            click: 0.3,
            drive: 0.2,
            ..Drum::default()
        },
    )
}

pub fn rock_hat() -> super::Instrument {
    kit(
        "Rock Hat",
        0.9,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.35,
            noise_decay: 0.06,
            noise_freq: 9000.0,
            noise_width: 1.0,
            metal: 0.8,
            metal_decay: 0.08,
            metal_freq: 410.0,
            metal_hpf: 7500.0,
            click: 0.15,
            ..Drum::default()
        },
    )
}

/// Rings until the next note on its channel, or a note-off closes it.
pub fn rock_open_hat() -> super::Instrument {
    kit(
        "Rock Open Hat",
        0.8,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.3,
            noise_decay: 0.5,
            noise_freq: 8500.0,
            noise_width: 1.0,
            metal: 0.7,
            metal_decay: 0.7,
            metal_freq: 410.0,
            metal_hpf: 7000.0,
            click: 0.15,
            choke: 0.1,
            ..Drum::default()
        },
    )
}

/// A long metallic wash over the bell's partials.
pub fn rock_ride() -> super::Instrument {
    kit(
        "Rock Ride",
        0.6,
        Drum {
            tone: 600.0,
            modes: [
                mode(1.0, 0.18, 1.5),
                mode(1.52, 0.12, 1.0),
                mode(2.37, 0.08, 0.8),
                OFF,
            ],
            bend: 0.0,
            noise: 0.12,
            noise_decay: 2.0,
            noise_freq: 8000.0,
            noise_width: 1.0,
            metal: 0.45,
            metal_decay: 3.0,
            metal_freq: 330.0,
            metal_hpf: 4000.0,
            click: 0.25,
            ..Drum::default()
        },
    )
}

pub fn rock_crash() -> super::Instrument {
    kit(
        "Rock Crash",
        0.45,
        Drum {
            modes: [OFF; 4],
            bend: 0.0,
            noise: 0.55,
            noise_decay: 2.5,
            noise_freq: 6500.0,
            noise_width: 1.0,
            metal: 0.75,
            metal_decay: 3.2,
            metal_freq: 360.0,
            metal_hpf: 3500.0,
            click: 0.2,
            drive: 0.1,
            choke: 0.2,
            ..Drum::default()
        },
    )
}
