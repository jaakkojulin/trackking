//! EBM & Industrial presets, after late-80s Belgian and German body music at 118–126 BPM: a
//! stomping kick, a hard snare and hats run through the bitcrusher, an anvil and a noise burst
//! for the metal, a barked formant voice (Zxx picks the vowel), a steel stab for the chords, a
//! low drone and the hiss of a machine hall. The sequencer bass and the screaming lead are the
//! MS-20 Style ones (listed here too).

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

/// The bitcrusher on, at `bits` and `rate` Hz.
fn crushed(bits: u8, rate: f32, i: Instrument) -> Instrument {
    Instrument {
        crush_bits: bits,
        crush_rate: rate,
        ..i
    }
}

const OFF: DrumMode = mode(1.0, 0.0, 0.1);

/// Short, hard and dry: a kick that stomps rather than booms.
pub fn kick() -> Instrument {
    kit(
        "EBM Kick",
        0.8,
        Drum {
            tone: 58.0,
            modes: [mode(1.0, 1.0, 0.22), mode(1.6, 0.25, 0.06), OFF, OFF],
            bend: 14.0,
            bend_decay: 0.025,
            noise: 0.2,
            noise_decay: 0.03,
            noise_freq: 1500.0,
            noise_width: 0.8,
            click: 0.7,
            drive: 0.75,
            ..Drum::default()
        },
    )
}

/// A hard, metallic crack, crushed to twelve bits.
pub fn snare() -> Instrument {
    crushed(
        12,
        16000.0,
        kit(
            "EBM Snare",
            0.75,
            Drum {
                tone: 210.0,
                modes: [mode(1.0, 0.6, 0.1), mode(1.7, 0.3, 0.07), OFF, OFF],
                bend: 3.0,
                bend_decay: 0.015,
                noise: 1.0,
                noise_decay: 0.16,
                noise_freq: 3800.0,
                noise_width: 0.9,
                metal: 0.35,
                metal_decay: 0.09,
                metal_freq: 520.0,
                metal_hpf: 2500.0,
                click: 0.5,
                drive: 0.7,
                ..Drum::default()
            },
        ),
    )
}

/// A tight, crushed tick.
pub fn hat() -> Instrument {
    crushed(
        10,
        22000.0,
        kit(
            "EBM Hat",
            0.55,
            Drum {
                modes: [OFF; 4],
                bend: 0.0,
                noise: 0.7,
                noise_decay: 0.035,
                noise_freq: 9000.0,
                noise_width: 1.0,
                metal: 0.5,
                metal_decay: 0.04,
                metal_freq: 470.0,
                metal_hpf: 8000.0,
                click: 0.1,
                drive: 0.4,
                ..Drum::default()
            },
        ),
    )
}

/// Struck steel: inharmonic partials that ring, tuned by the note.
pub fn anvil() -> Instrument {
    crushed(
        10,
        18000.0,
        kit(
            "Anvil",
            0.55,
            Drum {
                tone: 520.0,
                key_track: 1.0,
                modes: [
                    mode(1.0, 0.7, 0.5),
                    mode(2.76, 0.5, 0.35),
                    mode(5.4, 0.35, 0.2),
                    mode(8.93, 0.2, 0.12),
                ],
                bend: 0.0,
                noise: 0.3,
                noise_decay: 0.02,
                noise_freq: 5000.0,
                noise_width: 0.8,
                metal: 0.4,
                metal_decay: 0.3,
                metal_freq: 610.0,
                metal_hpf: 1800.0,
                click: 0.8,
                drive: 0.5,
                ..Drum::default()
            },
        ),
    )
}

/// A blast of white noise, crushed hard: for the stops and the gaps.
pub fn noise_burst() -> Instrument {
    crushed(
        6,
        9000.0,
        kit(
            "Noise Burst",
            0.5,
            Drum {
                modes: [OFF; 4],
                bend: 0.0,
                noise: 1.0,
                noise_decay: 0.3,
                noise_freq: 4000.0,
                noise_width: 1.0,
                click: 0.3,
                drive: 0.6,
                ..Drum::default()
            },
        ),
    )
}

/// A barked syllable: a short, driven buzz through the formant filter, falling in pitch. Zxx
/// picks the vowel: Z40 "A", Z50 "E", Z60 "I", Z70 "O", Z80 "U".
pub fn barked_voice() -> Instrument {
    Instrument {
        nna: Nna::Cut,
        ..ana(
            "Barked Voice",
            0.6,
            Analog {
                pulse_width: 0.25,
                osc_mix: 0.35,
                osc2_detune: 9.0,
                noise_level: 0.15,
                filter: FilterType::Formant,
                vowel: 0.0,
                resonance: 0.65,
                amp_env: Adsr::new(0.005, 0.22, 0.35, 0.08),
                pitch_env_amount: -2.0,
                pitch_env_decay: 0.18,
                drive: 0.7,
                vel_sens: 0.4,
                ..base(Wave::Saw, Wave::Square)
            },
        )
    }
}

/// A hard brass-like stab for the chords: two saws a fifth apart through a snapping filter.
pub fn steel_stab() -> Instrument {
    Instrument {
        nna: Nna::Cut,
        ..ana(
            "Steel Stab",
            0.38,
            Analog {
                osc_mix: 0.45,
                osc2_detune: 12.0,
                cutoff: 700.0,
                resonance: 0.35,
                filter_env_amount: 2.6,
                filter_env: Adsr::new(0.001, 0.16, 0.1, 0.1),
                amp_env: Adsr::new(0.002, 0.25, 0.3, 0.12),
                drive: 0.6,
                hpf: 160.0,
                vel_sens: 0.5,
                ..base(Wave::Saw, Wave::Saw)
            },
        )
    }
}

/// Dark and low, the two oscillators ring-modulated against each other: the hum under the
/// floor.
pub fn drone() -> Instrument {
    ana(
        "Industrial Drone",
        0.45,
        Analog {
            osc_mix: 0.4,
            osc2_semi: 7.0,
            osc2_detune: 4.0,
            ring: 0.35,
            sub_level: 0.4,
            cutoff: 420.0,
            resonance: 0.4,
            lfo_rate: 0.15,
            lfo_cutoff: 0.8,
            amp_env: Adsr::new(1.5, 1.0, 0.9, 2.5),
            drive: 0.35,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

/// The machine hall: noise through a resonant band-pass that jumps to a new place every
/// sixteenth, on the beat grid.
pub fn machine_hiss() -> Instrument {
    ana(
        "Machine Hiss",
        0.9,
        Analog {
            filter: FilterType::BandPass,
            cutoff: 1500.0,
            resonance: 0.7,
            lfo_shape: LfoShape::SampleHold,
            lfo_sync: 3,
            lfo_retrig: false,
            lfo_cutoff: 1.5,
            amp_env: Adsr::new(0.8, 1.0, 0.9, 1.2),
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}
