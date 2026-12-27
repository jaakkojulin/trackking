//! Hand-tuned presets shared by the factory library and the demo songs.

use super::*;

pub fn analog_bass() -> Instrument {
    let a = Analog {
        osc1: Wave::Saw,
        osc2: Wave::Square,
        osc2_semi: -12.0,
        osc2_detune: 4.0,
        osc_mix: 0.4,
        sub_level: 0.3,
        cutoff: 300.0,
        resonance: 0.45,
        filter_env_amount: 3.5,
        key_track: 0.3,
        drive: 0.3,
        amp_env: Adsr::new(0.002, 0.4, 0.6, 0.08),
        filter_env: Adsr::new(0.001, 0.25, 0.1, 0.1),
        ..Default::default()
    };
    Instrument {
        volume: 0.8,
        ..Instrument::new("Analog Bass", InstrumentKind::Analog(a))
    }
}

pub fn fm_epiano() -> Instrument {
    let mut fm = Fm {
        algorithm: 4,
        feedback: 0.1,
        ops: Default::default(),
    };
    // tine
    fm.ops[0] = FmOp {
        ratio: 14.0,
        detune: 0.0,
        level: 0.25,
        env: Adsr::new(0.001, 0.25, 0.0, 0.2),
        vel_sens: 0.9,
    };
    fm.ops[1] = FmOp {
        ratio: 1.0,
        detune: 3.0,
        level: 0.45,
        env: Adsr::new(0.001, 1.2, 0.0, 0.4),
        vel_sens: 0.6,
    };
    // body
    fm.ops[2] = FmOp {
        ratio: 1.0,
        detune: -3.0,
        level: 0.25,
        env: Adsr::new(0.001, 1.5, 0.2, 0.4),
        vel_sens: 0.8,
    };
    fm.ops[3] = FmOp {
        ratio: 1.0,
        detune: 0.0,
        level: 0.8,
        env: Adsr::new(0.001, 2.5, 0.3, 0.5),
        vel_sens: 0.5,
    };
    Instrument::new("FM E.Piano", InstrumentKind::Fm(fm))
}

pub fn analog_pad() -> Instrument {
    let a = Analog {
        osc1: Wave::Saw,
        osc2: Wave::Saw,
        osc2_semi: 0.0,
        osc2_detune: 14.0,
        osc_mix: 0.5,
        cutoff: 1400.0,
        resonance: 0.2,
        filter_env_amount: 1.0,
        key_track: 0.4,
        amp_env: Adsr::new(0.6, 1.0, 0.8, 1.5),
        filter_env: Adsr::new(0.9, 1.5, 0.5, 1.5),
        lfo_rate: 0.3,
        lfo_cutoff: 0.5,
        vel_sens: 0.2,
        ..Default::default()
    };
    Instrument {
        volume: 0.55,
        ..Instrument::new("Analog Pad", InstrumentKind::Analog(a))
    }
}

pub fn fm_bell() -> Instrument {
    let mut fm = Fm {
        algorithm: 4,
        feedback: 0.0,
        ops: Default::default(),
    };
    fm.ops[0] = FmOp {
        ratio: 3.5,
        detune: 0.0,
        level: 0.6,
        env: Adsr::new(0.001, 2.0, 0.0, 1.0),
        vel_sens: 0.7,
    };
    fm.ops[1] = FmOp {
        ratio: 1.0,
        detune: 0.0,
        level: 0.7,
        env: Adsr::new(0.001, 3.0, 0.0, 1.5),
        vel_sens: 0.4,
    };
    fm.ops[2] = FmOp {
        ratio: 7.0,
        detune: 5.0,
        level: 0.3,
        env: Adsr::new(0.001, 0.8, 0.0, 0.5),
        vel_sens: 0.7,
    };
    fm.ops[3] = FmOp {
        ratio: 2.0,
        detune: 0.0,
        level: 0.4,
        env: Adsr::new(0.001, 1.8, 0.0, 1.0),
        vel_sens: 0.4,
    };
    Instrument {
        volume: 0.6,
        ..Instrument::new("FM Bell", InstrumentKind::Fm(fm))
    }
}

pub fn kick() -> Instrument {
    let a = Analog {
        osc1: Wave::Sine,
        osc2: Wave::Triangle,
        osc_mix: 0.15,
        filter: FilterType::Off,
        pitch_env_amount: 40.0,
        pitch_env_decay: 0.045,
        amp_env: Adsr::new(0.0005, 0.35, 0.0, 0.08),
        drive: 0.4,
        key_track: 0.0,
        vel_sens: 0.6,
        ..Default::default()
    };
    Instrument {
        volume: 1.0,
        nna: Nna::Cut,
        ..Instrument::new("Synth Kick", InstrumentKind::Analog(a))
    }
}

pub fn snare() -> Instrument {
    let a = Analog {
        osc1: Wave::Triangle,
        osc2: Wave::Noise,
        osc_mix: 0.75,
        filter: FilterType::HighPass,
        cutoff: 600.0,
        resonance: 0.1,
        filter_env_amount: 0.0,
        key_track: 0.0,
        pitch_env_amount: 12.0,
        pitch_env_decay: 0.02,
        amp_env: Adsr::new(0.0005, 0.18, 0.0, 0.08),
        vel_sens: 0.7,
        ..Default::default()
    };
    Instrument {
        volume: 0.7,
        nna: Nna::Cut,
        ..Instrument::new("Synth Snare", InstrumentKind::Analog(a))
    }
}

pub fn hihat() -> Instrument {
    let a = Analog {
        osc1: Wave::Noise,
        osc2: Wave::Noise,
        filter: FilterType::HighPass,
        cutoff: 7000.0,
        resonance: 0.3,
        filter_env_amount: 0.0,
        key_track: 0.0,
        amp_env: Adsr::new(0.0005, 0.06, 0.0, 0.04),
        vel_sens: 0.8,
        ..Default::default()
    };
    Instrument {
        volume: 0.35,
        nna: Nna::Cut,
        ..Instrument::new("Synth Hat", InstrumentKind::Analog(a))
    }
}

pub fn analog_lead() -> Instrument {
    let a = Analog {
        osc1: Wave::Square,
        osc2: Wave::Saw,
        osc2_semi: 12.0,
        osc2_detune: -5.0,
        osc_mix: 0.3,
        pulse_width: 0.3,
        cutoff: 1800.0,
        resonance: 0.35,
        filter_env_amount: 1.5,
        amp_env: Adsr::new(0.01, 0.3, 0.8, 0.25),
        filter_env: Adsr::new(0.01, 0.3, 0.4, 0.3),
        lfo_rate: 5.5,
        lfo_pitch: 0.12,
        lfo_pw: 0.15,
        ..Default::default()
    };
    Instrument {
        volume: 0.5,
        ..Instrument::new("Analog Lead", InstrumentKind::Analog(a))
    }
}

pub fn fm_bass() -> Instrument {
    let mut fm = Fm {
        algorithm: 4,
        feedback: 0.35,
        ops: Default::default(),
    };
    fm.ops[0] = FmOp {
        ratio: 1.0,
        detune: 0.0,
        level: 0.55,
        env: Adsr::new(0.001, 0.3, 0.2, 0.1),
        vel_sens: 0.6,
    };
    fm.ops[1] = FmOp {
        ratio: 0.5,
        detune: 0.0,
        level: 0.9,
        env: Adsr::new(0.001, 0.8, 0.6, 0.08),
        vel_sens: 0.3,
    };
    fm.ops[2] = FmOp {
        ratio: 3.0,
        detune: 0.0,
        level: 0.3,
        env: Adsr::new(0.001, 0.15, 0.0, 0.1),
        vel_sens: 0.6,
    };
    fm.ops[3] = FmOp {
        ratio: 1.0,
        detune: 0.0,
        level: 0.5,
        env: Adsr::new(0.001, 0.6, 0.4, 0.08),
        vel_sens: 0.3,
    };
    Instrument {
        volume: 0.75,
        ..Instrument::new("FM Bass", InstrumentKind::Fm(fm))
    }
}

pub fn midi_out() -> Instrument {
    Instrument::new("MIDI Out ch1", InstrumentKind::MidiOut(MidiOut::default()))
}

/// The single instrument a new song starts with: a simple, general-purpose synth.
pub fn init_synth() -> Instrument {
    let a = Analog {
        osc1: Wave::Saw,
        osc2: Wave::Square,
        osc2_detune: 6.0,
        osc_mix: 0.4,
        cutoff: 2500.0,
        resonance: 0.15,
        filter_env_amount: 1.0,
        amp_env: Adsr::new(0.004, 0.3, 0.75, 0.25),
        filter_env: Adsr::new(0.004, 0.4, 0.4, 0.25),
        ..Default::default()
    };
    Instrument {
        volume: 0.6,
        ..Instrument::new("Init Synth", InstrumentKind::Analog(a))
    }
}

// ---------------------------------------------------------------------------------------------
// 1980s cinematic set (featured in examples/cinematic1986.tkk)

/// DX7 "E.PIANO 1"-style electric piano squeezed into 4 operators: a bright high-ratio tine
/// stack and a warm 1:1 body stack, with the two carriers detuned against each other for the
/// characteristic DX chorus shimmer. Velocity mostly drives brightness.
pub fn dx_piano() -> Instrument {
    let mut fm = Fm {
        algorithm: 4,
        feedback: 0.12,
        ops: Default::default(),
    };
    // tine: 14:1 modulator with a fast decay gives the metallic "tink"
    fm.ops[0] = FmOp {
        ratio: 14.0,
        detune: 0.0,
        level: 0.36,
        env: Adsr::new(0.0008, 0.22, 0.0, 0.15),
        vel_sens: 0.95,
    };
    fm.ops[1] = FmOp {
        ratio: 1.0,
        detune: -7.0,
        level: 0.55,
        env: Adsr::new(0.0008, 1.6, 0.0, 0.45),
        vel_sens: 0.45,
    };
    // body: 1:1 modulator whose decay mellows the tone as the note rings
    fm.ops[2] = FmOp {
        ratio: 1.0,
        detune: 0.0,
        level: 0.32,
        env: Adsr::new(0.0008, 1.4, 0.12, 0.5),
        vel_sens: 0.85,
    };
    fm.ops[3] = FmOp {
        ratio: 1.0,
        detune: 7.0,
        level: 0.85,
        env: Adsr::new(0.0008, 3.2, 0.22, 0.6),
        vel_sens: 0.35,
    };
    Instrument {
        volume: 0.75,
        ..Instrument::new("DX Piano", InstrumentKind::Fm(fm))
    }
}

pub fn cinema_strings() -> Instrument {
    let a = Analog {
        osc1: Wave::Saw,
        osc2: Wave::Saw,
        osc2_detune: 17.0,
        osc_mix: 0.5,
        cutoff: 2400.0,
        resonance: 0.12,
        filter_env_amount: 0.6,
        key_track: 0.5,
        amp_env: Adsr::new(1.1, 1.5, 0.85, 2.4),
        filter_env: Adsr::new(1.5, 2.0, 0.6, 2.4),
        lfo_rate: 5.2,
        lfo_pitch: 0.06,
        lfo_cutoff: 0.15,
        vel_sens: 0.2,
        ..Default::default()
    };
    Instrument {
        volume: 0.42,
        ..Instrument::new("Cinema Strings", InstrumentKind::Analog(a))
    }
}

pub fn sub_bass() -> Instrument {
    let a = Analog {
        osc1: Wave::Saw,
        osc2: Wave::Sine,
        osc2_semi: -12.0,
        osc_mix: 0.55,
        sub_level: 0.35,
        cutoff: 260.0,
        resonance: 0.15,
        filter_env_amount: 1.2,
        key_track: 0.2,
        amp_env: Adsr::new(0.01, 0.8, 0.85, 0.35),
        filter_env: Adsr::new(0.005, 0.5, 0.3, 0.3),
        vel_sens: 0.3,
        ..Default::default()
    };
    Instrument {
        volume: 0.7,
        ..Instrument::new("Sub Bass", InstrumentKind::Analog(a))
    }
}

pub fn tubular_bell() -> Instrument {
    let mut fm = Fm {
        algorithm: 4,
        feedback: 0.0,
        ops: Default::default(),
    };
    fm.ops[0] = FmOp {
        ratio: 3.5,
        detune: 0.0,
        level: 0.5,
        env: Adsr::new(0.001, 4.0, 0.0, 2.5),
        vel_sens: 0.6,
    };
    fm.ops[1] = FmOp {
        ratio: 1.0,
        detune: 0.0,
        level: 0.6,
        env: Adsr::new(0.001, 6.0, 0.0, 3.0),
        vel_sens: 0.3,
    };
    fm.ops[2] = FmOp {
        ratio: 5.19,
        detune: 0.0,
        level: 0.25,
        env: Adsr::new(0.001, 1.5, 0.0, 1.0),
        vel_sens: 0.6,
    };
    fm.ops[3] = FmOp {
        ratio: 2.0,
        detune: 3.0,
        level: 0.35,
        env: Adsr::new(0.001, 5.0, 0.0, 3.0),
        vel_sens: 0.3,
    };
    Instrument {
        volume: 0.5,
        pan: 0.25,
        ..Instrument::new("Tubular Bell", InstrumentKind::Fm(fm))
    }
}

pub fn big_tom() -> Instrument {
    let a = Analog {
        osc1: Wave::Sine,
        osc2: Wave::Noise,
        osc_mix: 0.08,
        filter: FilterType::LowPass,
        cutoff: 900.0,
        resonance: 0.0,
        filter_env_amount: 1.5,
        key_track: 0.6,
        pitch_env_amount: 10.0,
        pitch_env_decay: 0.09,
        amp_env: Adsr::new(0.0005, 0.7, 0.0, 0.2),
        filter_env: Adsr::new(0.0005, 0.15, 0.0, 0.1),
        drive: 0.35,
        vel_sens: 0.5,
        ..Default::default()
    };
    Instrument {
        volume: 0.9,
        nna: Nna::Cut,
        ..Instrument::new("Big Tom", InstrumentKind::Analog(a))
    }
}

/// Gated-reverb style snare: a fat, sustained burst that is chopped off with a note cut.
pub fn gated_snare() -> Instrument {
    let a = Analog {
        osc1: Wave::Triangle,
        osc2: Wave::Noise,
        osc_mix: 0.82,
        filter: FilterType::LowPass,
        cutoff: 5500.0,
        resonance: 0.05,
        filter_env_amount: 0.8,
        key_track: 0.0,
        pitch_env_amount: 14.0,
        pitch_env_decay: 0.03,
        // self-gating: a flat 0.2 s burst, then a fast drop — no pattern note-cut needed
        amp_env: Adsr::new(0.0005, 0.04, 0.0, 0.03).with_hold(0.2),
        filter_env: Adsr::new(0.0005, 0.2, 0.3, 0.05),
        drive: 0.5,
        vel_sens: 0.6,
        ..Default::default()
    };
    Instrument {
        volume: 0.45,
        nna: Nna::Cut,
        ..Instrument::new("Gated Snare", InstrumentKind::Analog(a))
    }
}

pub fn synth_brass() -> Instrument {
    let a = Analog {
        osc1: Wave::Saw,
        osc2: Wave::Saw,
        osc2_detune: 9.0,
        osc_mix: 0.5,
        cutoff: 650.0,
        resonance: 0.2,
        filter_env_amount: 3.2,
        key_track: 0.5,
        amp_env: Adsr::new(0.025, 0.5, 0.65, 0.35),
        filter_env: Adsr::new(0.06, 0.45, 0.35, 0.4),
        lfo_rate: 5.5,
        lfo_pitch: 0.04,
        vel_sens: 0.5,
        ..Default::default()
    };
    Instrument {
        volume: 0.45,
        ..Instrument::new("Synth Brass", InstrumentKind::Analog(a))
    }
}
