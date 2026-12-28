//! Presets in the style of classic polysynths: the Juno-6 and Alpha Juno (one DCO, 24 dB
//! filter, the chorus that makes them), the CS-80 (two detuned layers, slow brassy filters,
//! delayed vibrato), the Mono/Poly (four VCOs stacked, sync and cross-mod), the OB-X (fat
//! 12 dB brass), the DX7 (six operators on its own algorithms), the C64's SID chip, and the
//! Subharchord (subharmonic mixtures through formant filters).

use super::factory::{ana, base, dx, op};
use super::*;

/// Juno chorus I and II sweep rates.
const CHORUS_I: f32 = 0.5;
const CHORUS_II: f32 = 0.83;

// ---------------------------------------------------------------------------------- Juno-6

/// Saw and pulse together through chorus I: the classic string machine replacement.
pub fn juno_strings() -> Instrument {
    ana(
        "Juno Strings",
        0.4,
        Analog {
            osc_mix: 0.35,
            pulse_width: 0.5,
            lfo_rate: 0.6,
            lfo_pw: 0.2,
            cutoff: 2800.0,
            resonance: 0.05,
            key_track: 0.5,
            hpf: 180.0,
            amp_env: Adsr::new(0.35, 1.0, 0.9, 1.0),
            vel_sens: 0.2,
            chorus: 1.0,
            chorus_rate: CHORUS_I,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

/// One pulse wave with slow PWM through chorus II: wide and moving.
pub fn juno_pwm_pad() -> Instrument {
    ana(
        "Juno PWM Pad",
        0.36,
        Analog {
            osc_mix: 0.0,
            pulse_width: 0.5,
            lfo_rate: 0.7,
            lfo_pw: 0.35,
            cutoff: 1600.0,
            resonance: 0.1,
            filter_env_amount: 1.0,
            filter_env: Adsr::new(0.8, 2.0, 0.6, 1.5),
            amp_env: Adsr::new(0.7, 1.0, 0.9, 1.6),
            vel_sens: 0.2,
            chorus: 1.0,
            chorus_rate: CHORUS_II,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

/// Pulse plus the sub oscillator, a snappy envelope and no chorus: the Juno bass.
pub fn juno_sub_bass() -> Instrument {
    ana(
        "Juno Sub Bass",
        0.36,
        Analog {
            osc_mix: 0.0,
            pulse_width: 0.5,
            sub_level: 0.6,
            cutoff: 280.0,
            resonance: 0.2,
            filter_env_amount: 2.4,
            filter_env: Adsr::new(0.001, 0.25, 0.2, 0.1),
            amp_env: Adsr::new(0.001, 0.5, 0.8, 0.08),
            key_track: 0.4,
            vel_sens: 0.4,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

pub fn juno_brass() -> Instrument {
    ana(
        "Juno Brass",
        0.45,
        Analog {
            osc_mix: 0.0,
            cutoff: 600.0,
            resonance: 0.1,
            filter_env_amount: 2.8,
            filter_env: Adsr::new(0.06, 0.5, 0.4, 0.3),
            amp_env: Adsr::new(0.02, 0.3, 0.85, 0.3),
            key_track: 0.5,
            vel_sens: 0.4,
            chorus: 0.8,
            chorus_rate: CHORUS_I,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// A short pulse pluck for the arpeggiator, through chorus II.
pub fn juno_arp() -> Instrument {
    ana(
        "Juno Arp",
        0.52,
        Analog {
            osc_mix: 0.0,
            pulse_width: 0.35,
            cutoff: 900.0,
            resonance: 0.25,
            filter_env_amount: 3.0,
            filter_env: Adsr::new(0.001, 0.18, 0.0, 0.15),
            amp_env: Adsr::new(0.001, 0.3, 0.0, 0.2),
            key_track: 0.6,
            vel_sens: 0.5,
            chorus: 1.0,
            chorus_rate: CHORUS_II,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

/// Saw and pulse with vibrato that fades in once the note has been held.
pub fn juno_lead() -> Instrument {
    ana(
        "Juno Lead",
        0.4,
        Analog {
            osc_mix: 0.4,
            pulse_width: 0.4,
            cutoff: 2200.0,
            resonance: 0.15,
            filter_env_amount: 0.8,
            filter_env: Adsr::new(0.005, 0.6, 0.6, 0.3),
            amp_env: Adsr::new(0.005, 0.3, 0.9, 0.3),
            key_track: 0.5,
            lfo_rate: 5.5,
            lfo_pitch: 0.25,
            lfo_delay: 0.7,
            chorus: 0.6,
            chorus_rate: CHORUS_I,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

// ------------------------------------------------------------------------------ Alpha Juno

/// The rave "hoover": PWM saws an octave apart, a pitch drop on every note, chorus on top.
pub fn aj_hoover() -> Instrument {
    ana(
        "AJ Hoover",
        0.32,
        Analog {
            pulse_width: 0.3,
            osc2_semi: -12.0,
            osc_mix: 0.5,
            lfo_rate: 1.5,
            lfo_pw: 0.3,
            cutoff: 4000.0,
            resonance: 0.1,
            pitch_env_amount: -7.0,
            pitch_env_decay: 0.25,
            amp_env: Adsr::new(0.01, 0.5, 0.85, 0.6),
            unison: 3,
            unison_detune: 25.0,
            stereo_spread: 0.8,
            drive: 0.2,
            chorus: 1.0,
            chorus_rate: CHORUS_II,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn aj_square_bass() -> Instrument {
    ana(
        "AJ Square Bass",
        0.34,
        Analog {
            osc_mix: 0.0,
            pulse_width: 0.45,
            sub_level: 0.5,
            cutoff: 450.0,
            resonance: 0.3,
            filter_env_amount: 2.0,
            filter_env: Adsr::new(0.001, 0.2, 0.3, 0.1),
            amp_env: Adsr::new(0.001, 0.4, 0.85, 0.08),
            key_track: 0.4,
            vel_sens: 0.4,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

/// Cross-modulated triangle and pulse an octave up: a glassy, chorused bell pad.
pub fn aj_bell_pad() -> Instrument {
    ana(
        "AJ Bell Pad",
        0.48,
        Analog {
            osc2_semi: 12.0,
            osc_mix: 0.4,
            cross_mod: 0.35,
            cutoff: 3500.0,
            resonance: 0.05,
            amp_env: Adsr::new(0.01, 2.5, 0.5, 1.8),
            key_track: 0.5,
            vel_sens: 0.4,
            chorus: 1.0,
            chorus_rate: CHORUS_I,
            ..base(Wave::Triangle, Wave::Square)
        },
    )
}

pub fn aj_pluck() -> Instrument {
    ana(
        "AJ Pluck",
        0.55,
        Analog {
            osc_mix: 0.5,
            pulse_width: 0.4,
            cutoff: 700.0,
            resonance: 0.2,
            filter_env_amount: 3.5,
            filter_env: Adsr::new(0.001, 0.22, 0.05, 0.2),
            amp_env: Adsr::new(0.001, 0.5, 0.0, 0.3),
            key_track: 0.6,
            vel_sens: 0.5,
            chorus: 1.0,
            chorus_rate: CHORUS_II,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

// ---------------------------------------------------------------------------------- CS-80

/// Two detuned layers swelling open, then a vibrato that creeps in: the film-noir brass.
pub fn cs_brass() -> Instrument {
    ana(
        "CS Brass",
        0.4,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 12.0,
            filter: FilterType::LowPass,
            cutoff: 500.0,
            resonance: 0.2,
            hpf: 120.0,
            filter_env_amount: 3.0,
            filter_env: Adsr::new(0.35, 1.2, 0.55, 0.8),
            amp_env: Adsr::new(0.12, 0.8, 0.85, 1.2),
            key_track: 0.5,
            lfo_rate: 5.5,
            lfo_pitch: 0.18,
            lfo_delay: 1.0,
            unison: 2,
            unison_detune: 8.0,
            stereo_spread: 0.7,
            vel_sens: 0.6,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn cs_strings() -> Instrument {
    ana(
        "CS Strings",
        0.4,
        Analog {
            osc_mix: 0.45,
            osc2_detune: 9.0,
            pulse_width: 0.45,
            lfo_rate: 0.5,
            lfo_pw: 0.2,
            filter: FilterType::LowPass,
            cutoff: 2600.0,
            resonance: 0.05,
            hpf: 250.0,
            amp_env: Adsr::new(0.9, 1.5, 0.9, 2.0),
            key_track: 0.4,
            unison: 2,
            unison_detune: 14.0,
            stereo_spread: 0.9,
            vel_sens: 0.3,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

/// Sines a fifth apart, cross-modulated: the CS-80's ring-modulated bell.
pub fn cs_ring_bell() -> Instrument {
    ana(
        "CS Ring Bell",
        0.45,
        Analog {
            osc2_semi: 7.0,
            osc_mix: 0.5,
            cross_mod: 0.6,
            filter: FilterType::Off,
            amp_env: Adsr::new(0.001, 2.5, 0.0, 2.0),
            vel_sens: 0.5,
            ..base(Wave::Sine, Wave::Sine)
        },
    )
}

/// A singing lead for gliding (Gxx) between notes; the vibrato comes in late.
pub fn cs_glide_lead() -> Instrument {
    ana(
        "CS Glide Lead",
        0.38,
        Analog {
            osc_mix: 0.4,
            osc2_detune: 6.0,
            cutoff: 1800.0,
            resonance: 0.25,
            filter_env_amount: 1.5,
            filter_env: Adsr::new(0.05, 0.6, 0.5, 0.4),
            amp_env: Adsr::new(0.02, 0.3, 0.9, 0.5),
            key_track: 0.5,
            lfo_rate: 5.8,
            lfo_pitch: 0.3,
            lfo_delay: 0.5,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn cs_vox_pad() -> Instrument {
    ana(
        "CS Vox Pad",
        0.3,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 10.0,
            filter: FilterType::Formant,
            vowel: 1.5,
            amp_env: Adsr::new(0.8, 1.5, 0.85, 1.8),
            lfo_rate: 5.0,
            lfo_pitch: 0.1,
            lfo_delay: 1.2,
            unison: 2,
            unison_detune: 10.0,
            stereo_spread: 0.8,
            vel_sens: 0.3,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

// ------------------------------------------------------------------------------- Mono/Poly

/// All four oscillators stacked on one note.
pub fn mp_unison_lead() -> Instrument {
    ana(
        "MP Unison Lead",
        0.34,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 7.0,
            cutoff: 2500.0,
            resonance: 0.2,
            drive: 0.2,
            filter_env_amount: 1.5,
            filter_env: Adsr::new(0.01, 0.5, 0.6, 0.3),
            amp_env: Adsr::new(0.005, 0.3, 0.9, 0.25),
            key_track: 0.5,
            unison: 2,
            unison_detune: 18.0,
            stereo_spread: 0.5,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// Hard sync with the slave's pitch swept down by the envelope.
pub fn mp_sync_lead() -> Instrument {
    ana(
        "MP Sync Lead",
        0.36,
        Analog {
            sync: true,
            osc_mix: 0.8,
            osc2_semi: 5.0,
            osc2_env: 24.0,
            cutoff: 3000.0,
            resonance: 0.15,
            filter_env_amount: 1.0,
            filter_env: Adsr::new(0.001, 0.9, 0.3, 0.4),
            amp_env: Adsr::new(0.004, 0.5, 0.85, 0.3),
            drive: 0.3,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// Cross-modulation: oscillator 1 bends oscillator 2's pitch at audio rate.
pub fn mp_xmod_lead() -> Instrument {
    ana(
        "MP X-Mod Lead",
        0.36,
        Analog {
            osc2_semi: 7.0,
            osc_mix: 0.6,
            cross_mod: 0.5,
            cutoff: 2400.0,
            resonance: 0.2,
            filter_env_amount: 1.2,
            filter_env: Adsr::new(0.005, 0.7, 0.4, 0.3),
            amp_env: Adsr::new(0.004, 0.4, 0.85, 0.3),
            ..base(Wave::Square, Wave::Saw)
        },
    )
}

pub fn mp_fat_bass() -> Instrument {
    ana(
        "MP Fat Bass",
        0.42,
        Analog {
            osc_mix: 0.45,
            osc2_semi: -12.0,
            cutoff: 350.0,
            resonance: 0.2,
            drive: 0.3,
            filter_env_amount: 2.5,
            filter_env: Adsr::new(0.001, 0.3, 0.25, 0.1),
            amp_env: Adsr::new(0.001, 0.4, 0.85, 0.08),
            key_track: 0.4,
            unison: 2,
            unison_detune: 10.0,
            vel_sens: 0.4,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn mp_arp_pluck() -> Instrument {
    ana(
        "MP Arp Pluck",
        0.55,
        Analog {
            osc_mix: 0.3,
            osc2_detune: 5.0,
            cutoff: 700.0,
            resonance: 0.3,
            filter_env_amount: 3.2,
            filter_env: Adsr::new(0.001, 0.16, 0.0, 0.12),
            amp_env: Adsr::new(0.001, 0.25, 0.0, 0.15),
            key_track: 0.6,
            vel_sens: 0.5,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

// ----------------------------------------------------------------------------------- OB-X

/// Fat detuned saws through the 12 dB filter: the arena-rock brass.
pub fn obx_brass() -> Instrument {
    ana(
        "OBX Brass",
        0.4,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 10.0,
            filter: FilterType::LowPass,
            cutoff: 800.0,
            resonance: 0.1,
            filter_env_amount: 2.4,
            filter_env: Adsr::new(0.03, 0.6, 0.5, 0.3),
            amp_env: Adsr::new(0.015, 0.4, 0.9, 0.3),
            key_track: 0.5,
            unison: 2,
            unison_detune: 9.0,
            stereo_spread: 0.7,
            vel_sens: 0.4,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn obx_stab() -> Instrument {
    ana(
        "OBX Stab",
        0.55,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 10.0,
            filter: FilterType::LowPass,
            cutoff: 900.0,
            resonance: 0.15,
            filter_env_amount: 2.8,
            filter_env: Adsr::new(0.005, 0.25, 0.2, 0.2),
            amp_env: Adsr::new(0.003, 0.35, 0.0, 0.2),
            key_track: 0.5,
            unison: 2,
            unison_detune: 9.0,
            stereo_spread: 0.7,
            vel_sens: 0.5,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn obx_sweep_pad() -> Instrument {
    ana(
        "OBX Sweep Pad",
        0.42,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 8.0,
            pulse_width: 0.45,
            lfo_rate: 0.4,
            lfo_pw: 0.3,
            filter: FilterType::LowPass,
            cutoff: 500.0,
            resonance: 0.3,
            filter_env_amount: 2.5,
            filter_env: Adsr::new(1.5, 3.0, 0.4, 2.0),
            amp_env: Adsr::new(0.8, 2.0, 0.9, 2.0),
            key_track: 0.4,
            unison: 2,
            unison_detune: 10.0,
            stereo_spread: 0.9,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

pub fn obx_lead() -> Instrument {
    ana(
        "OBX Lead",
        0.36,
        Analog {
            osc_mix: 0.45,
            osc2_semi: 12.0,
            osc2_detune: 6.0,
            filter: FilterType::LowPass,
            cutoff: 2000.0,
            resonance: 0.2,
            filter_env_amount: 1.2,
            filter_env: Adsr::new(0.01, 0.5, 0.6, 0.3),
            amp_env: Adsr::new(0.006, 0.3, 0.9, 0.35),
            key_track: 0.5,
            lfo_rate: 5.6,
            lfo_pitch: 0.2,
            lfo_delay: 0.6,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn obx_bass() -> Instrument {
    ana(
        "OBX Bass",
        0.45,
        Analog {
            osc_mix: 0.45,
            osc2_semi: -12.0,
            osc2_detune: 5.0,
            filter: FilterType::LowPass,
            cutoff: 400.0,
            resonance: 0.25,
            filter_env_amount: 2.2,
            filter_env: Adsr::new(0.001, 0.3, 0.3, 0.1),
            amp_env: Adsr::new(0.001, 0.4, 0.85, 0.1),
            key_track: 0.4,
            vel_sens: 0.4,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

// ----------------------------------------------------------------------------------- DX7

/// The tine electric piano: three carrier/modulator pairs (algorithm 5), one with a 14×
/// modulator for the bell-like strike that grows with velocity.
pub fn dx_tine_piano() -> Instrument {
    dx(
        "DX Tine Piano",
        0.6,
        5,
        0.15,
        [
            op(1.0, 0.0, 0.85, (0.001, 3.0, 0.0, 0.6), 0.3),
            op(1.0, 0.0, 0.3, (0.001, 2.0, 0.15, 0.5), 0.8),
            op(1.0, 4.0, 0.55, (0.001, 2.2, 0.0, 0.5), 0.4),
            op(14.0, 0.0, 0.22, (0.001, 0.25, 0.0, 0.2), 0.95),
            op(1.0, -4.0, 0.4, (0.001, 2.6, 0.0, 0.6), 0.4),
            op(1.0, 0.0, 0.25, (0.001, 1.2, 0.1, 0.4), 0.7),
        ],
    )
}

/// Two three-operator stacks (algorithm 3): a bright, percussive FM grand.
pub fn dx_grand() -> Instrument {
    dx(
        "DX Grand",
        0.62,
        3,
        0.2,
        [
            op(1.0, 0.0, 0.8, (0.001, 4.0, 0.0, 0.5), 0.4),
            op(1.0, 2.0, 0.45, (0.001, 1.8, 0.1, 0.4), 0.7),
            op(3.0, 0.0, 0.25, (0.001, 0.6, 0.0, 0.3), 0.8),
            op(2.0, 0.0, 0.45, (0.001, 2.5, 0.0, 0.5), 0.4),
            op(1.0, -3.0, 0.35, (0.001, 1.5, 0.05, 0.4), 0.7),
            op(5.0, 0.0, 0.2, (0.001, 0.3, 0.0, 0.2), 0.9),
        ],
    )
}

/// Inharmonic ratios on three pairs: long, clanging tubular bells.
pub fn dx_tubular_bells() -> Instrument {
    dx(
        "DX Tubular Bells",
        0.5,
        5,
        0.1,
        [
            op(1.0, 0.0, 0.8, (0.001, 5.0, 0.0, 2.5), 0.3),
            op(3.5, 0.0, 0.4, (0.001, 3.0, 0.0, 2.0), 0.6),
            op(2.0, 3.0, 0.45, (0.001, 3.5, 0.0, 2.0), 0.4),
            op(5.19, 0.0, 0.3, (0.001, 1.5, 0.0, 1.0), 0.6),
            op(4.0, 0.0, 0.25, (0.001, 1.0, 0.0, 0.8), 0.4),
            op(1.41, 0.0, 0.3, (0.001, 2.0, 0.0, 1.0), 0.5),
        ],
    )
}

/// One modulator with feedback driving three detuned carriers (algorithm 22): saw-like brass
/// that swells as the modulators open.
pub fn dx_brass() -> Instrument {
    dx(
        "DX Brass",
        0.45,
        22,
        0.45,
        [
            op(1.0, 0.0, 0.7, (0.04, 0.5, 0.85, 0.3), 0.3),
            op(1.0, 0.0, 0.45, (0.06, 0.4, 0.6, 0.3), 0.6),
            op(1.0, 6.0, 0.5, (0.04, 0.5, 0.85, 0.3), 0.3),
            op(1.0, -6.0, 0.5, (0.04, 0.5, 0.85, 0.3), 0.3),
            op(2.0, 0.0, 0.2, (0.04, 0.5, 0.85, 0.3), 0.3),
            op(1.0, 0.0, 0.4, (0.08, 0.5, 0.55, 0.3), 0.6),
        ],
    )
}

/// Three modulator branches into one carrier (algorithm 16): a punchy, woody synth bass.
pub fn dx_bass() -> Instrument {
    dx(
        "DX Bass",
        0.55,
        16,
        0.5,
        [
            op(1.0, 0.0, 0.9, (0.001, 1.2, 0.3, 0.1), 0.3),
            op(1.0, 0.0, 0.55, (0.001, 0.35, 0.15, 0.1), 0.6),
            op(1.5, 0.0, 0.3, (0.001, 0.15, 0.0, 0.1), 0.7),
            op(3.0, 0.0, 0.2, (0.001, 0.1, 0.0, 0.1), 0.7),
            op(1.0, 0.0, 0.3, (0.001, 0.6, 0.2, 0.1), 0.5),
            op(1.0, 0.0, 0.3, (0.001, 0.4, 0.1, 0.1), 0.5),
        ],
    )
}

/// Five detuned carriers fading in, one bright modulator (algorithm 31): a glassy pad.
pub fn dx_glass_pad() -> Instrument {
    dx(
        "DX Glass Pad",
        0.45,
        31,
        0.2,
        [
            op(1.0, 0.0, 0.5, (0.6, 2.0, 0.8, 1.5), 0.2),
            op(1.0, 7.0, 0.45, (0.6, 2.0, 0.8, 1.5), 0.2),
            op(2.0, -5.0, 0.3, (0.7, 2.5, 0.7, 1.5), 0.2),
            op(4.0, 3.0, 0.15, (0.9, 3.0, 0.5, 1.5), 0.2),
            op(1.0, 0.0, 0.4, (0.8, 2.0, 0.8, 1.5), 0.2),
            op(3.0, 0.0, 0.25, (1.2, 2.0, 0.6, 1.5), 0.3),
        ],
    )
}

/// Plucked: pairs with fast-decaying modulators for a harp-like attack.
pub fn dx_harp() -> Instrument {
    dx(
        "DX Harp",
        0.5,
        5,
        0.1,
        [
            op(1.0, 0.0, 0.8, (0.001, 2.0, 0.0, 0.8), 0.4),
            op(2.0, 0.0, 0.35, (0.001, 0.3, 0.0, 0.3), 0.8),
            op(1.0, 3.0, 0.4, (0.001, 1.6, 0.0, 0.8), 0.4),
            op(4.0, 0.0, 0.2, (0.001, 0.15, 0.0, 0.2), 0.8),
            op(2.0, -3.0, 0.2, (0.001, 1.0, 0.0, 0.6), 0.4),
            op(1.0, 0.0, 0.3, (0.001, 0.5, 0.0, 0.3), 0.7),
        ],
    )
}

// ------------------------------------------------------------------------------- Prophet-5

/// Poly-mod style: the filter envelope also sweeps oscillator 2, synced to oscillator 1.
pub fn p5_sync_brass() -> Instrument {
    ana(
        "P5 Sync Brass",
        0.36,
        Analog {
            sync: true,
            osc_mix: 0.6,
            osc2_semi: 0.0,
            osc2_env: 12.0,
            cutoff: 900.0,
            resonance: 0.15,
            filter_env_amount: 2.4,
            filter_env: Adsr::new(0.02, 0.6, 0.45, 0.3),
            amp_env: Adsr::new(0.01, 0.4, 0.85, 0.3),
            key_track: 0.5,
            vel_sens: 0.4,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn p5_poly_pad() -> Instrument {
    ana(
        "P5 Poly Pad",
        0.42,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 7.0,
            pulse_width: 0.4,
            cutoff: 1200.0,
            resonance: 0.2,
            filter_env_amount: 1.2,
            filter_env: Adsr::new(0.5, 2.0, 0.5, 1.2),
            amp_env: Adsr::new(0.4, 1.5, 0.9, 1.3),
            key_track: 0.5,
            lfo_rate: 4.8,
            lfo_pitch: 0.06,
            stereo_spread: 0.5,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

// ------------------------------------------------------------------------------- Minimoog

/// Three oscillators (two detuned saws and a square an octave down), the ladder filter
/// with a quick pluck: the bass every synth is measured against.
pub fn moog_bass() -> Instrument {
    ana(
        "Moog Bass",
        0.45,
        Analog {
            osc_mix: 0.4,
            osc2_semi: -12.0,
            osc2_detune: 4.0,
            sub_level: 0.2,
            cutoff: 300.0,
            resonance: 0.3,
            drive: 0.35,
            filter_env_amount: 2.6,
            filter_env: Adsr::new(0.001, 0.25, 0.2, 0.12),
            amp_env: Adsr::new(0.001, 0.35, 0.85, 0.1),
            key_track: 0.4,
            vel_sens: 0.4,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

/// Bright, driven, a touch of resonance and delayed vibrato: glide into notes with Gxx.
pub fn moog_lead() -> Instrument {
    ana(
        "Moog Lead",
        0.36,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 8.0,
            cutoff: 1600.0,
            resonance: 0.3,
            drive: 0.4,
            filter_env_amount: 1.8,
            filter_env: Adsr::new(0.01, 0.6, 0.5, 0.3),
            amp_env: Adsr::new(0.004, 0.3, 0.9, 0.3),
            key_track: 0.6,
            lfo_rate: 5.4,
            lfo_pitch: 0.2,
            lfo_delay: 0.6,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// Poly-mod: oscillator 2 bends oscillator 1 at audio rate, the envelope opens the filter.
pub fn p5_polymod_bell() -> Instrument {
    ana(
        "P5 Poly-Mod Bell",
        0.42,
        Analog {
            osc2_semi: 19.0,
            osc_mix: 0.3,
            cross_mod: 0.45,
            cutoff: 1400.0,
            resonance: 0.2,
            filter_env_amount: 2.0,
            filter_env: Adsr::new(0.001, 1.2, 0.1, 0.8),
            amp_env: Adsr::new(0.001, 2.0, 0.0, 1.2),
            key_track: 0.6,
            vel_sens: 0.5,
            ..base(Wave::Saw, Wave::Triangle)
        },
    )
}

pub fn p5_hollow_pluck() -> Instrument {
    ana(
        "P5 Hollow Pluck",
        0.48,
        Analog {
            osc_mix: 0.4,
            osc2_detune: 6.0,
            pulse_width: 0.3,
            cutoff: 800.0,
            resonance: 0.25,
            filter_env_amount: 2.6,
            filter_env: Adsr::new(0.001, 0.35, 0.1, 0.3),
            amp_env: Adsr::new(0.001, 0.9, 0.0, 0.4),
            key_track: 0.6,
            vel_sens: 0.5,
            ..base(Wave::Square, Wave::Saw)
        },
    )
}

/// A breathy triangle with the filter barely open: the Minimoog flute.
pub fn moog_flute() -> Instrument {
    ana(
        "Moog Flute Lead",
        0.45,
        Analog {
            osc_mix: 0.2,
            osc2_semi: 12.0,
            noise_level: 0.06,
            cutoff: 1800.0,
            resonance: 0.1,
            filter_env_amount: 0.6,
            filter_env: Adsr::new(0.06, 0.5, 0.7, 0.3),
            amp_env: Adsr::new(0.05, 0.3, 0.9, 0.3),
            key_track: 0.6,
            lfo_rate: 5.0,
            lfo_pitch: 0.15,
            lfo_delay: 0.5,
            ..base(Wave::Triangle, Wave::Triangle)
        },
    )
}

/// High resonance and a snapping envelope: the funky "wow" bass.
pub fn moog_funk_bass() -> Instrument {
    ana(
        "Moog Funk Bass",
        0.36,
        Analog {
            osc_mix: 0.5,
            osc2_semi: -12.0,
            pulse_width: 0.4,
            cutoff: 260.0,
            resonance: 0.6,
            drive: 0.3,
            filter_env_amount: 3.4,
            filter_env: Adsr::new(0.001, 0.18, 0.1, 0.1),
            amp_env: Adsr::new(0.001, 0.35, 0.8, 0.08),
            key_track: 0.4,
            vel_sens: 0.5,
            ..base(Wave::Square, Wave::Saw)
        },
    )
}

// --------------------------------------------------------------------------------- Polysix

/// The Polysix ensemble: a faster, deeper chorus than the Juno's.
const ENSEMBLE: f32 = 1.4;

pub fn polysix_brass() -> Instrument {
    ana(
        "Polysix Brass",
        0.45,
        Analog {
            osc_mix: 0.0,
            cutoff: 700.0,
            resonance: 0.1,
            filter_env_amount: 2.6,
            filter_env: Adsr::new(0.05, 0.6, 0.45, 0.35),
            amp_env: Adsr::new(0.02, 0.4, 0.85, 0.35),
            key_track: 0.5,
            vel_sens: 0.4,
            chorus: 0.7,
            chorus_rate: 0.4,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn polysix_strings() -> Instrument {
    ana(
        "Polysix Strings",
        0.42,
        Analog {
            osc_mix: 0.0,
            cutoff: 3000.0,
            resonance: 0.05,
            hpf: 200.0,
            key_track: 0.4,
            amp_env: Adsr::new(0.4, 1.0, 0.9, 1.2),
            vel_sens: 0.2,
            chorus: 1.0,
            chorus_rate: ENSEMBLE,
            phaser: 0.25,
            phaser_rate: 0.2,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// PWM through the Polysix's phaser.
pub fn polysix_pwm_pad() -> Instrument {
    ana(
        "Polysix PWM Pad",
        0.36,
        Analog {
            osc_mix: 0.0,
            pulse_width: 0.5,
            lfo_rate: 0.5,
            lfo_pw: 0.35,
            cutoff: 1500.0,
            resonance: 0.15,
            filter_env_amount: 1.0,
            filter_env: Adsr::new(0.6, 2.0, 0.6, 1.5),
            amp_env: Adsr::new(0.6, 1.0, 0.9, 1.5),
            vel_sens: 0.2,
            phaser: 0.6,
            phaser_rate: 0.15,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

pub fn polysix_pluck() -> Instrument {
    ana(
        "Polysix Pluck",
        0.58,
        Analog {
            osc_mix: 0.0,
            sub_level: 0.3,
            cutoff: 800.0,
            resonance: 0.2,
            filter_env_amount: 3.0,
            filter_env: Adsr::new(0.001, 0.25, 0.05, 0.2),
            amp_env: Adsr::new(0.001, 0.6, 0.0, 0.3),
            key_track: 0.6,
            vel_sens: 0.5,
            chorus: 0.8,
            chorus_rate: ENSEMBLE,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn polysix_bass() -> Instrument {
    ana(
        "Polysix Bass",
        0.34,
        Analog {
            osc_mix: 0.0,
            pulse_width: 0.4,
            sub_level: 0.5,
            cutoff: 350.0,
            resonance: 0.25,
            filter_env_amount: 2.2,
            filter_env: Adsr::new(0.001, 0.25, 0.2, 0.1),
            amp_env: Adsr::new(0.001, 0.4, 0.85, 0.08),
            key_track: 0.4,
            vel_sens: 0.4,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

// ---------------------------------------------------------------------------------- JX-8P

/// Two bright detuned saws, a filter that opens a little late, chorus: stadium fanfare brass.
pub fn jx_anthem_brass() -> Instrument {
    ana(
        "JX Anthem Brass",
        0.4,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 8.0,
            cutoff: 900.0,
            resonance: 0.1,
            filter_env_amount: 2.8,
            filter_env: Adsr::new(0.04, 0.8, 0.55, 0.4),
            amp_env: Adsr::new(0.02, 0.5, 0.9, 0.4),
            key_track: 0.5,
            vel_sens: 0.4,
            stereo_spread: 0.4,
            chorus: 1.0,
            chorus_rate: CHORUS_I,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// Pulse and saw a fifth apart for an edgy, horn-like stab.
pub fn jx_horn_stab() -> Instrument {
    ana(
        "JX Horn Stab",
        0.55,
        Analog {
            osc_mix: 0.35,
            osc2_semi: 12.0,
            pulse_width: 0.35,
            cutoff: 1100.0,
            resonance: 0.15,
            filter_env_amount: 2.4,
            filter_env: Adsr::new(0.01, 0.3, 0.2, 0.2),
            amp_env: Adsr::new(0.005, 0.4, 0.0, 0.25),
            key_track: 0.5,
            vel_sens: 0.5,
            chorus: 0.8,
            chorus_rate: CHORUS_I,
            ..base(Wave::Square, Wave::Saw)
        },
    )
}

pub fn jx_soft_pad() -> Instrument {
    ana(
        "JX Soft Pad",
        0.42,
        Analog {
            osc_mix: 0.5,
            osc2_detune: 7.0,
            cutoff: 1400.0,
            resonance: 0.05,
            hpf: 120.0,
            filter_env_amount: 0.8,
            filter_env: Adsr::new(1.0, 2.0, 0.6, 1.5),
            amp_env: Adsr::new(0.8, 1.5, 0.9, 1.8),
            key_track: 0.4,
            vel_sens: 0.2,
            chorus: 1.0,
            chorus_rate: CHORUS_II,
            ..base(Wave::Saw, Wave::Triangle)
        },
    )
}

/// Cross-mod "metal": a hard, ringing bell for leads and arpeggios.
pub fn jx_metal_bell() -> Instrument {
    ana(
        "JX Metal Bell",
        0.42,
        Analog {
            osc2_semi: 7.0,
            osc_mix: 0.4,
            cross_mod: 0.55,
            cutoff: 4000.0,
            resonance: 0.05,
            amp_env: Adsr::new(0.001, 1.8, 0.0, 1.0),
            vel_sens: 0.5,
            chorus: 0.6,
            chorus_rate: CHORUS_I,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

pub fn jx_sync_lead() -> Instrument {
    ana(
        "JX Sync Lead",
        0.46,
        Analog {
            sync: true,
            osc_mix: 0.7,
            osc2_semi: 12.0,
            osc2_env: 12.0,
            cutoff: 2800.0,
            resonance: 0.15,
            filter_env_amount: 1.0,
            filter_env: Adsr::new(0.001, 0.6, 0.3, 0.3),
            amp_env: Adsr::new(0.004, 0.4, 0.85, 0.3),
            lfo_rate: 5.5,
            lfo_pitch: 0.2,
            lfo_delay: 0.5,
            chorus: 0.5,
            chorus_rate: CHORUS_I,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn jx_bass() -> Instrument {
    ana(
        "JX Bass",
        0.42,
        Analog {
            osc_mix: 0.4,
            osc2_semi: -12.0,
            cutoff: 380.0,
            resonance: 0.2,
            filter_env_amount: 2.4,
            filter_env: Adsr::new(0.001, 0.25, 0.25, 0.1),
            amp_env: Adsr::new(0.001, 0.4, 0.85, 0.08),
            key_track: 0.4,
            vel_sens: 0.4,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

// ------------------------------------------------------------------------------ ARP Odyssey

/// A biting duophonic lead: 12 dB filter with plenty of resonance.
pub fn odyssey_lead() -> Instrument {
    ana(
        "Odyssey Lead",
        0.36,
        Analog {
            osc_mix: 0.45,
            osc2_detune: 10.0,
            pulse_width: 0.4,
            filter: FilterType::LowPass,
            cutoff: 1500.0,
            resonance: 0.45,
            filter_env_amount: 1.6,
            filter_env: Adsr::new(0.005, 0.4, 0.4, 0.3),
            amp_env: Adsr::new(0.003, 0.3, 0.9, 0.25),
            key_track: 0.6,
            lfo_rate: 6.0,
            lfo_pitch: 0.15,
            lfo_delay: 0.4,
            ..base(Wave::Saw, Wave::Square)
        },
    )
}

/// Sync swept by the LFO instead of the envelope: the Odyssey's wailing sync.
pub fn odyssey_sync_sweep() -> Instrument {
    ana(
        "Odyssey Sync Sweep",
        0.34,
        Analog {
            sync: true,
            osc_mix: 0.85,
            osc2_semi: 9.0,
            osc2_env: 10.0,
            cutoff: 2500.0,
            resonance: 0.2,
            filter_env: Adsr::new(0.3, 1.5, 0.5, 0.5),
            amp_env: Adsr::new(0.005, 0.4, 0.85, 0.3),
            lfo_rate: 0.8,
            lfo_pitch: 0.0,
            drive: 0.2,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// Squares a tritone apart, cross-modulated: the clangorous "ring mod" voice.
pub fn odyssey_ring() -> Instrument {
    ana(
        "Odyssey Ring Mod",
        0.42,
        Analog {
            osc2_semi: 6.0,
            osc_mix: 0.5,
            cross_mod: 0.7,
            filter: FilterType::LowPass,
            cutoff: 3000.0,
            resonance: 0.2,
            amp_env: Adsr::new(0.001, 1.2, 0.3, 0.6),
            vel_sens: 0.5,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

pub fn odyssey_bass() -> Instrument {
    ana(
        "Odyssey Bass",
        0.34,
        Analog {
            osc_mix: 0.0,
            pulse_width: 0.45,
            cutoff: 320.0,
            resonance: 0.5,
            filter_env_amount: 2.6,
            filter_env: Adsr::new(0.001, 0.2, 0.15, 0.1),
            amp_env: Adsr::new(0.001, 0.35, 0.85, 0.08),
            key_track: 0.4,
            vel_sens: 0.4,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

// ---------------------------------------------------------------------------------- Solina

/// Divide-down saws, no filter movement, and the ensemble shimmer: the string machine.
pub fn solina_strings() -> Instrument {
    ana(
        "Solina Strings",
        0.4,
        Analog {
            osc_mix: 0.0,
            cutoff: 5000.0,
            resonance: 0.0,
            hpf: 200.0,
            amp_env: Adsr::new(0.25, 0.5, 1.0, 0.9),
            lfo_rate: 6.0,
            lfo_pitch: 0.05,
            vel_sens: 0.0,
            chorus: 1.0,
            chorus_rate: 0.6,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn solina_cello() -> Instrument {
    ana(
        "Solina Cello",
        0.55,
        Analog {
            osc_mix: 0.5,
            osc2_semi: -12.0,
            cutoff: 1800.0,
            resonance: 0.0,
            amp_env: Adsr::new(0.3, 0.5, 1.0, 1.0),
            lfo_rate: 6.0,
            lfo_pitch: 0.05,
            vel_sens: 0.0,
            chorus: 1.0,
            chorus_rate: 0.6,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

pub fn solina_violin() -> Instrument {
    ana(
        "Solina Violin",
        0.5,
        Analog {
            osc_mix: 0.5,
            osc2_semi: 12.0,
            cutoff: 6000.0,
            resonance: 0.0,
            hpf: 400.0,
            amp_env: Adsr::new(0.2, 0.5, 1.0, 0.8),
            lfo_rate: 6.0,
            lfo_pitch: 0.06,
            vel_sens: 0.0,
            chorus: 1.0,
            chorus_rate: 0.6,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

// -------------------------------------------------------------------------------- PPG Wave

fn ppg(bank: u8, a: Analog) -> Analog {
    Analog {
        osc1: Wave::Table,
        osc2: Wave::Table,
        wavetable: bank,
        ..a
    }
}

/// The envelope sweeps through glassy waves on every note; the filter stays open.
pub fn ppg_glass_sweep() -> Instrument {
    ana(
        "PPG Glass Sweep",
        0.7,
        ppg(
            5,
            Analog {
                osc_mix: 0.3,
                osc2_semi: 12.0,
                osc2_detune: 5.0,
                wt_pos: 0.05,
                wt_env: 0.5,
                cutoff: 12000.0,
                resonance: 0.05,
                filter_env: Adsr::new(0.001, 1.2, 0.2, 0.8),
                amp_env: Adsr::new(0.005, 1.5, 0.4, 1.0),
                vel_sens: 0.4,
                ..base(Wave::Table, Wave::Table)
            },
        ),
    )
}

/// The glass sweep left to ring: a long, struck bell.
pub fn ppg_glass_bell() -> Instrument {
    let mut i = ppg_glass_sweep();
    i.name = "PPG Glass Bell".into();
    if let InstrumentKind::Analog(a) = &mut i.kind {
        a.amp_env = Adsr::new(0.005, 3.0, 0.0, 2.5);
    }
    i
}

/// The LFO drifts slowly through the vocal formants.
pub fn ppg_vocal_pad() -> Instrument {
    ana(
        "PPG Vocal Pad",
        0.55,
        ppg(
            2,
            Analog {
                osc_mix: 0.5,
                osc2_detune: 9.0,
                wt_pos: 0.35,
                wt_lfo: 0.3,
                lfo_rate: 0.25,
                cutoff: 4000.0,
                resonance: 0.05,
                amp_env: Adsr::new(0.6, 1.5, 0.85, 1.5),
                unison: 2,
                unison_detune: 8.0,
                stereo_spread: 0.8,
                vel_sens: 0.2,
                ..base(Wave::Table, Wave::Table)
            },
        ),
    )
}

pub fn ppg_harmonic_pluck() -> Instrument {
    ana(
        "PPG Harmonic Pluck",
        0.45,
        ppg(
            0,
            Analog {
                osc_mix: 0.0,
                wt_pos: 0.05,
                wt_env: 0.8,
                cutoff: 4000.0,
                resonance: 0.2,
                filter_env: Adsr::new(0.001, 0.3, 0.0, 0.3),
                amp_env: Adsr::new(0.001, 0.8, 0.0, 0.4),
                key_track: 0.5,
                vel_sens: 0.5,
                ..base(Wave::Table, Wave::Table)
            },
        ),
    )
}

/// Sync waves swept down by the envelope, with a sub underneath.
pub fn ppg_sync_bass() -> Instrument {
    ana(
        "PPG Sync Bass",
        0.42,
        ppg(
            3,
            Analog {
                osc_mix: 0.0,
                sub_level: 0.4,
                wt_pos: 0.0,
                wt_env: 0.6,
                cutoff: 2000.0,
                resonance: 0.1,
                filter_env: Adsr::new(0.001, 0.25, 0.0, 0.1),
                amp_env: Adsr::new(0.001, 0.4, 0.85, 0.08),
                vel_sens: 0.4,
                ..base(Wave::Table, Wave::Table)
            },
        ),
    )
}

pub fn ppg_organ_wave() -> Instrument {
    ana(
        "PPG Organ Wave",
        0.4,
        ppg(
            4,
            Analog {
                osc_mix: 0.0,
                wt_pos: 0.2,
                wt_lfo: 0.5,
                lfo_rate: 0.2,
                cutoff: 5000.0,
                resonance: 0.0,
                amp_env: Adsr::new(0.01, 0.5, 0.9, 0.4),
                vel_sens: 0.2,
                ..base(Wave::Table, Wave::Table)
            },
        ),
    )
}

/// The pulse waves, scanned slowly by a delayed LFO: a hollow, moving lead.
pub fn ppg_pulse_lead() -> Instrument {
    ana(
        "PPG Pulse Lead",
        0.5,
        ppg(
            1,
            Analog {
                osc_mix: 0.3,
                osc2_semi: 12.0,
                wt_pos: 0.3,
                wt_lfo: 0.25,
                lfo_rate: 4.5,
                lfo_delay: 0.5,
                cutoff: 3000.0,
                resonance: 0.15,
                filter_env_amount: 0.8,
                filter_env: Adsr::new(0.005, 0.5, 0.6, 0.3),
                amp_env: Adsr::new(0.005, 0.3, 0.9, 0.3),
                key_track: 0.5,
                ..base(Wave::Table, Wave::Table)
            },
        ),
    )
}

/// The arena fanfare: three unison saws with a saw an octave up, a snappy bright filter, a
/// touch of drive and full chorus. Cuts through anything.
pub fn jx_fanfare() -> Instrument {
    ana(
        "JX Fanfare",
        0.34,
        Analog {
            osc_mix: 0.35,
            osc2_semi: 12.0,
            osc2_detune: 6.0,
            cutoff: 1600.0,
            resonance: 0.15,
            filter_env_amount: 2.6,
            filter_env: Adsr::new(0.005, 0.5, 0.6, 0.35),
            amp_env: Adsr::new(0.004, 0.4, 0.92, 0.35),
            key_track: 0.5,
            unison: 3,
            unison_detune: 14.0,
            stereo_spread: 0.8,
            drive: 0.15,
            vel_sens: 0.3,
            chorus: 1.0,
            chorus_rate: CHORUS_I,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

// ------------------------------------------------------------------------------------- SID

/// A SID voice: one oscillator at a time, monophonic, so a new note cuts the last.
fn sid(name: &str, volume: f32, a: Analog) -> Instrument {
    Instrument {
        nna: Nna::Cut,
        ..ana(name, volume, a)
    }
}

/// The C64 lead: a bare pulse wave whose width sweeps slowly. Add vibrato with Hxy, as the
/// players did, rather than from the LFO.
pub fn sid_pwm_lead() -> Instrument {
    sid(
        "SID PWM Lead",
        0.3,
        Analog {
            osc_mix: 0.0,
            pulse_width: 0.4,
            lfo_rate: 0.7,
            lfo_pw: 0.3,
            filter: FilterType::Off,
            amp_env: Adsr::new(0.002, 0.25, 0.85, 0.12),
            vel_sens: 0.2,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

/// Sawtooth lead with its own delayed vibrato, a little filtered.
pub fn sid_saw_lead() -> Instrument {
    sid(
        "SID Saw Lead",
        0.42,
        Analog {
            osc_mix: 0.0,
            cutoff: 5000.0,
            resonance: 0.2,
            amp_env: Adsr::new(0.002, 0.3, 0.8, 0.15),
            lfo_rate: 6.5,
            lfo_pitch: 0.3,
            lfo_delay: 0.25,
            vel_sens: 0.2,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// Oscillator 3 hard-syncs the lead voice, the envelope sweeping it: a screaming lead.
pub fn sid_sync_lead() -> Instrument {
    sid(
        "SID Sync Lead",
        0.38,
        Analog {
            sync: true,
            osc_mix: 1.0,
            osc2_semi: 7.0,
            osc2_env: 14.0,
            filter: FilterType::Off,
            filter_env: Adsr::new(0.001, 0.35, 0.3, 0.2),
            amp_env: Adsr::new(0.002, 0.3, 0.85, 0.15),
            vel_sens: 0.2,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// The driving 16th-note bass: a narrow pulse through the resonant 12 dB low-pass, plucked
/// by the filter envelope.
pub fn sid_bass() -> Instrument {
    sid(
        "SID Bass",
        0.42,
        Analog {
            osc_mix: 0.0,
            pulse_width: 0.3,
            cutoff: 500.0,
            resonance: 0.45,
            filter_env_amount: 2.6,
            filter_env: Adsr::new(0.001, 0.14, 0.15, 0.06),
            amp_env: Adsr::new(0.001, 0.18, 0.55, 0.04),
            key_track: 0.3,
            vel_sens: 0.4,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

/// Sawtooth through a nearly self-oscillating filter: sweep it with Zxx.
pub fn sid_filter_bass() -> Instrument {
    sid(
        "SID Filter Bass",
        0.4,
        Analog {
            osc_mix: 0.0,
            cutoff: 350.0,
            resonance: 0.75,
            filter_env_amount: 1.8,
            filter_env: Adsr::new(0.001, 0.2, 0.2, 0.08),
            amp_env: Adsr::new(0.001, 0.2, 0.7, 0.05),
            key_track: 0.4,
            vel_sens: 0.3,
            ..base(Wave::Saw, Wave::Saw)
        },
    )
}

/// A steady square for chord arpeggios: one note plus Jxy, cycling through the chord at the
/// tick rate, the way the C64 played chords on one voice.
pub fn sid_arp() -> Instrument {
    sid(
        "SID Arp Chord",
        0.26,
        Analog {
            osc_mix: 0.0,
            pulse_width: 0.35,
            lfo_rate: 0.4,
            lfo_pw: 0.15,
            filter: FilterType::Off,
            amp_env: Adsr::new(0.001, 0.4, 0.75, 0.08),
            vel_sens: 0.2,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

/// Triangle ring-modulated by a voice a fifth and two octaves up: bells and gongs.
pub fn sid_ring_bell() -> Instrument {
    sid(
        "SID Ring Bell",
        0.4,
        Analog {
            osc_mix: 0.0,
            osc2_semi: 31.0,
            osc2_detune: 8.0,
            ring: 1.0,
            filter: FilterType::Off,
            amp_env: Adsr::new(0.001, 1.2, 0.0, 0.6),
            vel_sens: 0.3,
            ..base(Wave::Triangle, Wave::Square)
        },
    )
}

/// The C64 kick: a noise click, then a pulse diving in pitch.
pub fn sid_kick() -> Instrument {
    sid(
        "SID Kick",
        0.6,
        Analog {
            osc_mix: 0.0,
            pulse_width: 0.5,
            pitch_env_amount: 30.0,
            pitch_env_decay: 0.03,
            noise_level: 0.5,
            noise_decay: 0.012,
            cutoff: 1800.0,
            resonance: 0.1,
            amp_env: Adsr::new(0.0005, 0.16, 0.0, 0.05),
            key_track: 0.0,
            vel_sens: 0.3,
            ..base(Wave::Square, Wave::Square)
        },
    )
}

/// Snare: a burst of noise over a triangle that drops in pitch.
pub fn sid_snare() -> Instrument {
    sid(
        "SID Snare",
        0.45,
        Analog {
            osc_mix: 0.0,
            pitch_env_amount: 12.0,
            pitch_env_decay: 0.04,
            noise_level: 0.9,
            noise_decay: 0.2,
            filter: FilterType::Off,
            amp_env: Adsr::new(0.0005, 0.2, 0.0, 0.06),
            vel_sens: 0.3,
            ..base(Wave::Triangle, Wave::Triangle)
        },
    )
}

/// A short tick of high-passed noise.
pub fn sid_hat() -> Instrument {
    sid(
        "SID Hat",
        0.6,
        Analog {
            filter: FilterType::HighPass,
            cutoff: 7000.0,
            resonance: 0.1,
            key_track: 0.0,
            amp_env: Adsr::new(0.0005, 0.05, 0.0, 0.03),
            vel_sens: 0.4,
            ..base(Wave::Noise, Wave::Noise)
        },
    )
}

// ----------------------------------------------------------------------------- Subharchord

/// A Subharchord voice: osc 1 alone, with subharmonics at the given divisors and levels.
fn subh(divs: [u8; SUBHARMS], levels: [f32; SUBHARMS], a: Analog) -> Analog {
    Analog {
        osc_mix: 0.0,
        subharm_div: divs,
        subharm: levels,
        ..a
    }
}

/// The main tone with the undertone series under it, as an organ-like mixture.
pub fn sh_mixture() -> Instrument {
    ana(
        "Subharchord Mixture",
        0.26,
        subh(
            [2, 3, 4, 5],
            [0.6, 0.5, 0.35, 0.3],
            Analog {
                cutoff: 1800.0,
                resonance: 0.3,
                filter_env_amount: 0.8,
                filter_env: Adsr::new(0.05, 0.6, 0.5, 0.4),
                amp_env: Adsr::new(0.02, 0.5, 0.85, 0.4),
                ..base(Wave::Saw, Wave::Saw)
            },
        ),
    )
}

/// Narrow pulse with the third and fifth undertones through the formant filter, the vowel
/// drifting slowly: an unearthly choir.
pub fn sh_choir() -> Instrument {
    ana(
        "Subharchord Choir",
        0.32,
        subh(
            [3, 5, 2, 4],
            [0.6, 0.45, 0.0, 0.0],
            Analog {
                pulse_width: 0.3,
                filter: FilterType::Formant,
                vowel: 3.0,
                resonance: 0.5,
                lfo_rate: 0.2,
                lfo_cutoff: 0.6,
                amp_env: Adsr::new(0.35, 0.5, 0.9, 1.2),
                ..base(Wave::Square, Wave::Square)
            },
        ),
    )
}

/// Undertones 3, 5, 7 and 9 on a triangle, struck and left to ring: a strange, minor-
/// sounding bell.
pub fn sh_space_bell() -> Instrument {
    ana(
        "Subharchord Space Bell",
        0.34,
        subh(
            [3, 5, 7, 9],
            [0.7, 0.55, 0.45, 0.35],
            Analog {
                filter: FilterType::Off,
                amp_env: Adsr::new(0.001, 2.5, 0.0, 2.0),
                vel_sens: 0.4,
                ..base(Wave::Triangle, Wave::Triangle)
            },
        ),
    )
}

/// A dense undertone drone fading in, a resonant band-pass slowly sweeping through it.
pub fn sh_drone() -> Instrument {
    ana(
        "Subharchord Drone",
        0.3,
        subh(
            [2, 3, 4, 6],
            [0.7, 0.6, 0.5, 0.4],
            Analog {
                filter: FilterType::BandPass,
                cutoff: 700.0,
                resonance: 0.6,
                key_track: 0.3,
                lfo_rate: 0.07,
                lfo_cutoff: 1.5,
                amp_env: Adsr::new(1.5, 1.0, 1.0, 2.5),
                ..base(Wave::Saw, Wave::Saw)
            },
        ),
    )
}

/// Falling pitch and a band-pass opening and closing over seconds: the sound of a probe
/// leaving orbit in a 60s radio play.
pub fn sh_sweep() -> Instrument {
    ana(
        "Subharchord Sci-Fi Sweep",
        0.32,
        subh(
            [2, 3, 5, 7],
            [0.6, 0.5, 0.4, 0.35],
            Analog {
                pulse_width: 0.25,
                filter: FilterType::BandPass,
                cutoff: 300.0,
                resonance: 0.8,
                filter_env_amount: 3.5,
                filter_env: Adsr::new(0.8, 2.0, 0.2, 1.5),
                pitch_env_amount: 12.0,
                pitch_env_decay: 0.8,
                amp_env: Adsr::new(0.05, 1.0, 0.8, 1.5),
                ..base(Wave::Square, Wave::Square)
            },
        ),
    )
}

/// Sawtooth with its octave and twelfth below, plucked through the low-pass.
pub fn sh_bass() -> Instrument {
    ana(
        "Subharchord Bass",
        0.36,
        subh(
            [2, 3, 4, 5],
            [0.7, 0.4, 0.0, 0.0],
            Analog {
                cutoff: 450.0,
                resonance: 0.35,
                filter_env_amount: 2.2,
                filter_env: Adsr::new(0.002, 0.25, 0.2, 0.1),
                amp_env: Adsr::new(0.002, 0.4, 0.6, 0.12),
                key_track: 0.3,
                ..base(Wave::Saw, Wave::Saw)
            },
        ),
    )
}

/// A short, ringing blip through a narrow band-pass, like a station's interval signal.
pub fn sh_signal() -> Instrument {
    ana(
        "Subharchord Signal",
        0.7,
        subh(
            [3, 4, 5, 7],
            [0.5, 0.4, 0.35, 0.3],
            Analog {
                pulse_width: 0.4,
                filter: FilterType::BandPass,
                cutoff: 1400.0,
                resonance: 0.65,
                key_track: 0.6,
                amp_env: Adsr::new(0.001, 0.35, 0.0, 0.3),
                vel_sens: 0.3,
                ..base(Wave::Square, Wave::Square)
            },
        ),
    )
}
