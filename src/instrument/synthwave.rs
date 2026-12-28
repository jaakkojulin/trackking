//! Synthwave presets, after 2010s outrun at 95–118 BPM. The genre is made of the classic 80s
//! sounds, so most of the Synthwave category lists presets from elsewhere (the LinnDrum Style
//! kit with its gated snare, the SH-101 Style sub bass, the Juno arp and strings, the D-50
//! bells, the anthem guitar); these two add what was missing: a bright, wide lead that glides,
//! and the electronic tom of the fills.

use super::drum::{Drum, DrumMode, mode};
use super::factory::{ana, base};
use super::*;

const OFF: DrumMode = mode(1.0, 0.0, 0.1);

/// Four detuned saws spread wide, bright and singing: notes that follow on glide into each
/// other, and the vibrato comes in late on held notes.
pub fn outrun_lead() -> Instrument {
    Instrument {
        glide: 0.05,
        legato: true,
        ..ana(
            "Outrun Lead",
            0.6,
            Analog {
                osc_mix: 0.5,
                osc2_detune: 9.0,
                unison: 4,
                unison_detune: 16.0,
                stereo_spread: 0.7,
                cutoff: 4500.0,
                resonance: 0.15,
                filter_env_amount: 0.8,
                filter_env: Adsr::new(0.005, 0.4, 0.6, 0.3),
                amp_env: Adsr::new(0.008, 0.4, 0.85, 0.35),
                key_track: 0.4,
                lfo_rate: 5.5,
                lfo_pitch: 0.18,
                lfo_delay: 0.45,
                chorus: 0.4,
                chorus_rate: 0.6,
                hpf: 150.0,
                ..base(Wave::Saw, Wave::Saw)
            },
        )
    }
}

/// The electronic tom: a pitched body sweeping down fast, a little noise on top. Tuned by the
/// note, for fills that run down the kit.
pub fn electronic_tom() -> Instrument {
    Instrument {
        volume: 0.55,
        nna: Nna::Cut,
        ..Instrument::new(
            "Electronic Tom",
            InstrumentKind::Drum(Drum {
                tone: 140.0,
                key_track: 1.0,
                modes: [mode(1.0, 1.0, 0.45), mode(1.5, 0.15, 0.15), OFF, OFF],
                bend: 9.0,
                bend_decay: 0.12,
                noise: 0.2,
                noise_decay: 0.08,
                noise_freq: 2500.0,
                noise_width: 0.8,
                click: 0.3,
                drive: 0.3,
                ..Drum::default()
            }),
        )
    }
}
