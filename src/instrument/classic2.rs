//! More classic synthesizer styles: the TB-303 and SH-101 basslines of acid and electro, the
//! MS-20's screaming filters, the ARP 2600's sci-fi patching, the JP-8000's supersaw, the
//! D-50's digital pads, the M1's house keys, and the Wavestation's moving wavetables.

use super::factory::{ana, base, dx, op};
use super::*;

fn mono(mut i: Instrument, glide: f32, legato: bool) -> Instrument {
    i.glide = glide;
    i.legato = legato;
    i.nna = Nna::Cut;
    i
}

fn hit(mut i: Instrument) -> Instrument {
    i.nna = Nna::Cut;
    i
}

fn table(bank: u8, a: Analog) -> Analog {
    Analog {
        wavetable: bank,
        ..a
    }
}

// ------------------------------------------------------------------------------- TB-303
// Legato and a short glide: a note that follows straight on from the last one slides into
// it, as on the 303; put a note-off before a note to retrigger it instead.

fn acid(wave: Wave, resonance: f32, env: f32, decay: f32, drive: f32) -> Analog {
    Analog {
        pulse_width: 0.5,
        osc_mix: 0.0,
        filter: FilterType::LowPass24,
        cutoff: 320.0,
        resonance,
        filter_env_amount: env,
        filter_env: Adsr::new(0.001, decay, 0.0, 0.08),
        amp_env: Adsr::new(0.002, 0.6, 0.7, 0.04),
        key_track: 0.3,
        drive,
        vel_sens: 0.5,
        ..base(wave, wave)
    }
}

pub fn tb_saw() -> Instrument {
    mono(
        ana("303 Saw", 0.5, acid(Wave::Saw, 0.75, 3.2, 0.22, 0.2)),
        0.06,
        true,
    )
}

pub fn tb_square() -> Instrument {
    mono(
        ana("303 Square", 0.45, acid(Wave::Square, 0.75, 3.0, 0.22, 0.2)),
        0.06,
        true,
    )
}

/// Resonance near self-oscillation and a snappy envelope: open it up with Zxx.
pub fn tb_squelch() -> Instrument {
    mono(
        ana("303 Squelch", 0.42, acid(Wave::Saw, 0.92, 4.5, 0.12, 0.35)),
        0.06,
        true,
    )
}

/// Through a fuzz pedal, as on the harder acid records.
pub fn tb_distorted() -> Instrument {
    let mut a = acid(Wave::Saw, 0.85, 3.8, 0.16, 1.0);
    a.hpf = 70.0;
    mono(ana("303 Distorted", 0.32, a), 0.06, true)
}

// ------------------------------------------------------------------------------- SH-101

/// Square with the sub-oscillator an octave down: the round bass of electro and house.
pub fn sh101_sub_bass() -> Instrument {
    mono(
        ana(
            "101 Sub Bass",
            0.42,
            Analog {
                pulse_width: 0.5,
                osc_mix: 0.0,
                sub_level: 0.6,
                filter: FilterType::LowPass24,
                cutoff: 480.0,
                resonance: 0.2,
                filter_env_amount: 1.6,
                filter_env: Adsr::new(0.001, 0.18, 0.2, 0.08),
                amp_env: Adsr::new(0.001, 0.3, 0.8, 0.06),
                key_track: 0.4,
                vel_sens: 0.4,
                ..base(Wave::Square, Wave::Square)
            },
        ),
        0.0,
        false,
    )
}

/// A plucky saw for the 101's own sequencer: sixteenths, filter snapping shut.
pub fn sh101_seq_pluck() -> Instrument {
    hit(ana(
        "101 Seq Pluck",
        0.45,
        Analog {
            osc_mix: 0.0,
            sub_level: 0.25,
            filter: FilterType::LowPass24,
            cutoff: 550.0,
            resonance: 0.5,
            filter_env_amount: 3.0,
            filter_env: Adsr::new(0.001, 0.15, 0.0, 0.08),
            amp_env: Adsr::new(0.001, 0.25, 0.0, 0.08),
            key_track: 0.5,
            vel_sens: 0.5,
            ..base(Wave::Saw, Wave::Saw)
        },
    ))
}

/// Pulse-width modulated lead with delayed vibrato and a little glide.
pub fn sh101_lead() -> Instrument {
    mono(
        ana(
            "101 Lead",
            0.4,
            Analog {
                pulse_width: 0.4,
                osc_mix: 0.0,
                cutoff: 2200.0,
                resonance: 0.25,
                filter_env_amount: 1.2,
                filter_env: Adsr::new(0.005, 0.4, 0.5, 0.2),
                amp_env: Adsr::new(0.004, 0.3, 0.85, 0.2),
                key_track: 0.6,
                lfo_shape: LfoShape::Triangle,
                lfo_rate: 4.8,
                lfo_pw: 0.18,
                lfo_pitch: 0.12,
                lfo_delay: 0.4,
                ..base(Wave::Square, Wave::Square)
            },
        ),
        0.04,
        false,
    )
}

/// Noise and a falling square: the 101 standing in for a drum machine.
pub fn sh101_noise_snare() -> Instrument {
    hit(ana(
        "101 Noise Snare",
        0.5,
        Analog {
            osc_mix: 0.7,
            filter: FilterType::HighPass,
            cutoff: 900.0,
            resonance: 0.2,
            key_track: 0.0,
            pitch_env_amount: 14.0,
            pitch_env_decay: 0.03,
            amp_env: Adsr::new(0.0005, 0.16, 0.0, 0.06),
            vel_sens: 0.6,
            ..base(Wave::Square, Wave::Noise)
        },
    ))
}

// -------------------------------------------------------------------------------- MS-20

/// Both filters at work: resonant low-pass, the high-pass thinning it, all driven hard.
pub fn ms_scream_lead() -> Instrument {
    ana(
        "MS Scream Lead",
        0.32,
        Analog {
            osc_mix: 0.4,
            osc2_detune: 6.0,
            pulse_width: 0.35,
            cutoff: 1400.0,
            resonance: 0.85,
            filter_env_amount: 1.8,
            filter_env: Adsr::new(0.01, 0.5, 0.4, 0.3),
            amp_env: Adsr::new(0.005, 0.3, 0.9, 0.25),
            key_track: 0.7,
            drive: 0.7,
            hpf: 350.0,
            lfo_rate: 5.6,
            lfo_pitch: 0.15,
            lfo_delay: 0.35,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

/// The EBM sequencer bass: tight, gritty sixteenths.
pub fn ms_ebm_bass() -> Instrument {
    hit(ana(
        "MS EBM Bass",
        0.42,
        Analog {
            osc_mix: 0.3,
            osc2_semi: -12.0,
            filter: FilterType::LowPass24,
            cutoff: 260.0,
            resonance: 0.6,
            filter_env_amount: 3.0,
            filter_env: Adsr::new(0.001, 0.09, 0.1, 0.05),
            amp_env: Adsr::new(0.001, 0.12, 0.4, 0.04),
            key_track: 0.4,
            drive: 0.5,
            vel_sens: 0.5,
            ..base(Wave::Saw, Wave::Square)
        },
    ))
}

pub fn ms_sync_sweep() -> Instrument {
    ana(
        "MS Sync Sweep",
        0.34,
        Analog {
            osc_mix: 0.7,
            sync: true,
            osc2_env: 26.0,
            cutoff: 3000.0,
            resonance: 0.5,
            filter_env_amount: 0.8,
            filter_env: Adsr::new(0.01, 0.8, 0.1, 0.4),
            amp_env: Adsr::new(0.005, 0.5, 0.7, 0.3),
            drive: 0.4,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// Ring-modulated noise through a ringing band-pass: industrial clank.
pub fn ms_metal_noise() -> Instrument {
    hit(ana(
        "MS Metal Noise",
        0.6,
        Analog {
            osc_mix: 0.35,
            osc2_semi: 7.3,
            ring: 1.0,
            noise_level: 0.4,
            noise_decay: 0.08,
            filter: FilterType::BandPass,
            cutoff: 1800.0,
            resonance: 0.75,
            key_track: 0.6,
            amp_env: Adsr::new(0.0005, 0.22, 0.0, 0.08),
            drive: 0.5,
            vel_sens: 0.6,
            ..base(Wave::Triangle, Wave::Square)
        },
    ))
}

// ----------------------------------------------------------------------------- ARP 2600

/// Sample & hold on a resonant filter, synced to sixteenths: the robot burbling to itself.
pub fn arp_chatter() -> Instrument {
    ana(
        "2600 S&H Chatter",
        0.45,
        Analog {
            osc_mix: 0.5,
            osc2_semi: 7.0,
            cutoff: 900.0,
            resonance: 0.8,
            key_track: 0.5,
            amp_env: Adsr::new(0.005, 0.3, 0.9, 0.3),
            lfo_shape: LfoShape::SampleHold,
            lfo_sync: 3,
            lfo_cutoff: 2.5,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn arp_ring_bell() -> Instrument {
    ana(
        "2600 Ring Bell",
        0.45,
        Analog {
            osc_mix: 0.0,
            osc2_semi: 6.6,
            ring: 1.0,
            filter: FilterType::Off,
            amp_env: Adsr::new(0.001, 2.2, 0.0, 1.2),
            vel_sens: 0.5,
            ..base(Wave::Triangle, Wave::Square)
        },
    )
}

/// Three oscillators' worth of weight: saw, square an octave down and the sub.
pub fn arp_fat_bass() -> Instrument {
    hit(ana(
        "2600 Fat Bass",
        0.38,
        Analog {
            osc_mix: 0.45,
            osc2_semi: -12.0,
            osc2_detune: 5.0,
            sub_level: 0.3,
            filter: FilterType::LowPass24,
            cutoff: 420.0,
            resonance: 0.35,
            filter_env_amount: 2.2,
            filter_env: Adsr::new(0.001, 0.3, 0.25, 0.1),
            amp_env: Adsr::new(0.001, 0.4, 0.85, 0.1),
            key_track: 0.4,
            drive: 0.3,
            ..base(Wave::Saw, Wave::Square)
        },
    ))
}

/// A falling laser with a triangle wobble: sci-fi effects.
pub fn arp_laser_sweep() -> Instrument {
    ana(
        "2600 Laser Sweep",
        0.4,
        Analog {
            osc_mix: 0.3,
            osc2_semi: 12.0,
            cutoff: 2500.0,
            resonance: 0.6,
            pitch_env_amount: 36.0,
            pitch_env_decay: 0.35,
            amp_env: Adsr::new(0.002, 0.9, 0.0, 0.3),
            lfo_shape: LfoShape::Triangle,
            lfo_rate: 9.0,
            lfo_pitch: 1.5,
            ..base(Wave::Square, Wave::Saw)
        },
    )
}

// ----------------------------------------------------------------------------- JP-8000

fn supersaw(cutoff: f32, amp_env: Adsr) -> Analog {
    Analog {
        osc_mix: 0.5,
        osc2_detune: 9.0,
        unison: 7,
        unison_detune: 38.0,
        stereo_spread: 0.85,
        cutoff,
        resonance: 0.1,
        filter_env_amount: 0.4,
        filter_env: Adsr::new(0.01, 0.6, 0.6, 0.4),
        amp_env,
        key_track: 0.5,
        vel_sens: 0.3,
        hpf: 120.0,
        ..base(Wave::Saw, Wave::Saw)
    }
}

/// Seven detuned saws: the trance anthem lead, with a quick filter snap on each note.
pub fn jp8_supersaw_lead() -> Instrument {
    let mut a = supersaw(4200.0, Adsr::new(0.002, 0.3, 0.75, 0.3));
    a.filter_env_amount = 1.2;
    a.filter_env = Adsr::new(0.002, 0.22, 0.35, 0.3);
    a.vel_sens = 0.4;
    ana("JP8 Supersaw Lead", 0.55, a)
}

pub fn jp8_supersaw_pad() -> Instrument {
    ana(
        "JP8 Supersaw Pad",
        0.45,
        supersaw(3200.0, Adsr::new(0.45, 1.0, 0.85, 1.4)),
    )
}

pub fn jp8_trance_pluck() -> Instrument {
    let mut a = supersaw(900.0, Adsr::new(0.001, 0.3, 0.0, 0.2));
    a.unison = 5;
    a.filter_env_amount = 3.0;
    a.filter_env = Adsr::new(0.001, 0.18, 0.0, 0.12);
    hit(ana("JP8 Trance Pluck", 0.9, a))
}

/// The supersaw pad chopped into sixteenths on the beat grid: hold a chord.
pub fn jp8_gated_pad() -> Instrument {
    let mut a = supersaw(3500.0, Adsr::new(0.01, 1.0, 0.9, 0.3));
    a.lfo_shape = LfoShape::Square;
    a.lfo_sync = 3;
    a.lfo_retrig = false;
    a.lfo_amp = 1.0;
    ana("JP8 Gated Pad", 0.42, a)
}

// --------------------------------------------------------------------------------- D-50

/// A bell attack over a soft, breathing pad (three DX7-style pairs): the famous preset.
pub fn d50_fantasia() -> Instrument {
    dx(
        "D50 Fantasia",
        0.7,
        5,
        0.0,
        [
            op(1.0, 0.0, 0.55, (0.001, 2.5, 0.0, 1.2), 0.5),
            op(3.5, 0.0, 0.35, (0.001, 1.2, 0.0, 0.8), 0.7),
            op(1.0, 4.0, 0.5, (0.4, 1.0, 0.8, 1.8), 0.2),
            op(1.0, 0.0, 0.12, (0.6, 1.5, 0.5, 1.5), 0.2),
            op(2.0, -5.0, 0.3, (0.2, 2.0, 0.5, 1.8), 0.3),
            op(7.0, 0.0, 0.15, (0.001, 0.6, 0.0, 0.5), 0.6),
        ],
    )
}

/// Short, bright digital stabs: the late-80s pop chord.
pub fn d50_staccato() -> Instrument {
    dx(
        "D50 Staccato",
        0.5,
        5,
        0.15,
        [
            op(1.0, 0.0, 0.7, (0.001, 0.35, 0.0, 0.15), 0.5),
            op(2.0, 0.0, 0.45, (0.001, 0.2, 0.0, 0.1), 0.8),
            op(1.0, 6.0, 0.5, (0.001, 0.4, 0.0, 0.15), 0.5),
            op(1.0, 0.0, 0.35, (0.001, 0.25, 0.0, 0.1), 0.8),
            op(3.0, -6.0, 0.25, (0.001, 0.3, 0.0, 0.12), 0.5),
            op(5.0, 0.0, 0.2, (0.001, 0.12, 0.0, 0.1), 0.8),
        ],
    )
}

/// Breathy noise under a slow vowel: a choir in a cathedral of reverb.
pub fn d50_breath_pad() -> Instrument {
    ana(
        "D50 Breath Pad",
        0.55,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 10.0,
            noise_level: 0.12,
            filter: FilterType::Formant,
            vowel: 3.0,
            resonance: 0.4,
            filter_env_amount: -0.8,
            filter_env: Adsr::new(1.2, 2.0, 0.6, 2.0),
            amp_env: Adsr::new(0.8, 1.0, 0.85, 2.0),
            lfo_rate: 0.2,
            lfo_cutoff: 0.3,
            chorus: 0.6,
            chorus_rate: 0.5,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn d50_crystal_pluck() -> Instrument {
    dx(
        "D50 Crystal Pluck",
        0.5,
        5,
        0.0,
        [
            op(1.0, 0.0, 0.7, (0.001, 1.2, 0.0, 0.6), 0.5),
            op(7.0, 0.0, 0.3, (0.001, 0.5, 0.0, 0.3), 0.8),
            op(2.0, 3.0, 0.45, (0.001, 0.9, 0.0, 0.5), 0.5),
            op(5.0, 0.0, 0.2, (0.001, 0.3, 0.0, 0.2), 0.8),
            op(4.0, -3.0, 0.25, (0.001, 0.6, 0.0, 0.4), 0.5),
            op(1.0, 0.0, 0.1, (0.001, 0.2, 0.0, 0.2), 0.8),
        ],
    )
}

// ----------------------------------------------------------------------------------- M1

/// Bright and percussive, for offbeat house chords.
pub fn m1_house_piano() -> Instrument {
    dx(
        "M1 House Piano",
        0.6,
        3,
        0.15,
        [
            op(1.0, 0.0, 0.85, (0.001, 2.5, 0.0, 0.35), 0.4),
            op(1.0, 3.0, 0.5, (0.001, 1.2, 0.1, 0.3), 0.7),
            op(4.0, 0.0, 0.3, (0.001, 0.4, 0.0, 0.2), 0.9),
            op(1.0, -3.0, 0.6, (0.001, 2.0, 0.0, 0.35), 0.4),
            op(2.0, 0.0, 0.4, (0.001, 0.9, 0.05, 0.3), 0.7),
            op(7.0, 0.0, 0.2, (0.001, 0.2, 0.0, 0.15), 0.9),
        ],
    )
}

/// The organ bass of 90s house: a thick sine with a short click on top.
pub fn m1_organ_bass() -> Instrument {
    hit(dx(
        "M1 Organ Bass",
        0.55,
        5,
        0.1,
        [
            op(1.0, 0.0, 0.8, (0.001, 0.5, 0.6, 0.08), 0.4),
            op(1.0, 0.0, 0.35, (0.001, 0.3, 0.3, 0.08), 0.5),
            op(0.5, 0.0, 0.6, (0.001, 0.6, 0.7, 0.08), 0.4),
            op(1.0, 0.0, 0.15, (0.001, 0.4, 0.2, 0.08), 0.5),
            op(2.0, 0.0, 0.25, (0.001, 0.08, 0.0, 0.05), 0.6),
            op(5.0, 0.0, 0.3, (0.001, 0.05, 0.0, 0.05), 0.7),
        ],
    ))
}

/// A shimmering, widely chorused pad of saws and a sweet octave.
pub fn m1_universe_pad() -> Instrument {
    ana(
        "M1 Universe Pad",
        0.5,
        Analog {
            osc_mix: 0.35,
            osc2_semi: 12.0,
            osc2_detune: 6.0,
            unison: 3,
            unison_detune: 14.0,
            stereo_spread: 0.7,
            cutoff: 2600.0,
            resonance: 0.15,
            filter_env_amount: 0.8,
            filter_env: Adsr::new(0.8, 2.0, 0.6, 1.5),
            amp_env: Adsr::new(0.6, 1.5, 0.85, 1.8),
            key_track: 0.5,
            chorus: 0.7,
            chorus_rate: 0.6,
            hpf: 150.0,
            ..base(Wave::Saw, Wave::Triangle)
        },
    )
}

pub fn m1_slap_bass() -> Instrument {
    hit(dx(
        "M1 Slap Bass",
        0.55,
        5,
        0.3,
        [
            op(1.0, 0.0, 0.8, (0.001, 0.8, 0.3, 0.1), 0.5),
            op(1.0, 0.0, 0.5, (0.001, 0.25, 0.1, 0.1), 0.9),
            op(0.5, 0.0, 0.5, (0.001, 0.6, 0.3, 0.1), 0.5),
            op(3.0, 0.0, 0.25, (0.001, 0.12, 0.0, 0.1), 0.9),
            op(1.0, 2.0, 0.2, (0.001, 0.3, 0.0, 0.1), 0.6),
            op(9.0, 0.0, 0.2, (0.001, 0.04, 0.0, 0.05), 0.9),
        ],
    ))
}

// ---------------------------------------------------------------------------- Wavestation

/// Drifting slowly through the vocal waves, never quite the same twice.
pub fn ws_vector_pad() -> Instrument {
    ana(
        "WS Vector Pad",
        0.75,
        table(
            2,
            Analog {
                osc_mix: 0.5,
                osc2_semi: 7.0,
                osc2_detune: 6.0,
                wt_pos: 0.3,
                wt_lfo: 0.3,
                wt_env: 0.3,
                cutoff: 5000.0,
                resonance: 0.1,
                filter_env: Adsr::new(1.5, 3.0, 0.3, 2.0),
                amp_env: Adsr::new(0.9, 2.0, 0.85, 2.5),
                lfo_shape: LfoShape::Triangle,
                lfo_rate: 0.07,
                chorus: 0.5,
                chorus_rate: 0.4,
                ..base(Wave::Table, Wave::Table)
            },
        ),
    )
}

/// Short glassy notes sweeping through the bank: for arpeggios.
pub fn ws_glass_arp() -> Instrument {
    hit(ana(
        "WS Glass Arp",
        0.9,
        table(
            5,
            Analog {
                osc_mix: 0.3,
                osc2_semi: 12.0,
                wt_pos: 0.1,
                wt_env: 0.6,
                cutoff: 9000.0,
                resonance: 0.05,
                filter_env: Adsr::new(0.001, 0.4, 0.0, 0.2),
                amp_env: Adsr::new(0.001, 0.6, 0.0, 0.3),
                vel_sens: 0.5,
                ..base(Wave::Table, Wave::Table)
            },
        ),
    ))
}

/// A slow-breathing harmonic drone with subharmonics underneath.
pub fn ws_ambient_drone() -> Instrument {
    let mut subharm = [0.0; SUBHARMS];
    subharm[0] = 0.25;
    ana(
        "WS Ambient Drone",
        0.65,
        table(
            0,
            Analog {
                osc_mix: 0.4,
                osc2_semi: 12.0,
                osc2_detune: 4.0,
                subharm,
                wt_pos: 0.2,
                wt_lfo: 0.4,
                cutoff: 3000.0,
                resonance: 0.15,
                amp_env: Adsr::new(2.5, 3.0, 0.9, 4.0),
                lfo_shape: LfoShape::Triangle,
                lfo_rate: 0.04,
                lfo_retrig: false,
                lfo_cutoff: 0.6,
                chorus: 0.4,
                chorus_rate: 0.3,
                ..base(Wave::Table, Wave::Table)
            },
        ),
    )
}

/// Vocal waves through the formant filter, the vowel opening as the note swells.
pub fn ws_choir_sweep() -> Instrument {
    ana(
        "WS Choir Sweep",
        0.3,
        table(
            2,
            Analog {
                osc_mix: 0.5,
                osc2_detune: 9.0,
                wt_pos: 0.5,
                wt_env: 0.3,
                filter: FilterType::Formant,
                vowel: 4.0,
                resonance: 0.45,
                filter_env_amount: -3.0,
                filter_env: Adsr::new(2.0, 2.0, 0.5, 2.0),
                amp_env: Adsr::new(0.7, 1.5, 0.85, 2.0),
                chorus: 0.5,
                chorus_rate: 0.5,
                ..base(Wave::Table, Wave::Table)
            },
        ),
    )
}
