//! Csound export: the song as one self-contained `.csd` file (orchestra, score and any samples).
//!
//! The score is what the engine actually played: the song is rendered once with the voice
//! recorder on (`engine::record`), so timing, effects, NNA, note cuts and voice stealing match
//! playback exactly. Each Trackking instrument becomes a Csound instrument with the same number,
//! generated from its settings with the same formulas as `engine::voice`. Envelopes, the note-cut
//! fade and FM feedback are ported sample for sample; oscillators and filters use Csound
//! opcodes of the same design (band-limited `vco2`, zero-delay-feedback state-variable filter),
//! so the result is very close but not bit-identical. The delay and reverb are the engine's
//! ping-pong delay and Freeverb, built from Csound delay lines.

use std::f32::consts::{FRAC_PI_4, PI, SQRT_2, TAU};
use std::fmt::Write as _;
use std::sync::Arc;

use anyhow::{Context, Result};
use base64::Engine as _;

use crate::engine::fx::FxSettings;
use crate::engine::record::{Recorder, VoiceRec};
use crate::export::{ExportOptions, Progress, render_recorded};
use crate::instrument::drum::Drum;
use crate::instrument::{
    Adsr, Analog, FM_OPS, FilterType, Fm, Instrument, InstrumentKind, LfoShape, LoopMode,
    MAX_UNISON, SUBHARMS, SampleInst, Wave, fm_route, wavetable,
};
use crate::song::Song;

/// Csound control period; matches the engine's analog-synth control rate (`voice::SUB`).
const KSMPS: usize = 16;
/// Values per automation row: frame (from note start), pitch, gain L, gain R, Zxx octaves.
const COLS: usize = 5;
/// Csound reads at most ~65 000 values from one score line, so automation is split into tables.
const TABLE_MAX: usize = 60_000;
const FIRST_TABLE: usize = 1000;
const DELAY_TABLE: usize = 999;
/// Wavetable bank `b` is table `WT_TABLE + b`.
const WT_TABLE: usize = 900;
/// Radians of phase modulation at modulator level 1.0 (`voice::FM_INDEX`).
const FM_INDEX: f32 = 5.0;
/// Engine reverb tuning (`engine::fx`).
const COMBS: [usize; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
const ALLPASSES: [usize; 4] = [556, 441, 341, 225];
const STEREO_SPREAD: usize = 23;

/// Render the song, then write it as a `.csd`. Returns the song length in seconds.
pub fn export(song: Arc<Song>, opts: &ExportOptions, progress: &Progress) -> Result<f32> {
    let (audio, rec) = render_recorded(song.clone(), opts.sample_rate, opts.max_tail, progress)?;
    let frames = audio.len() as u64 / 2;
    let wav = opts.path.with_extension("wav");
    let wav = wav
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "trackking.wav".into());
    let text = csd(&song, &rec, opts.sample_rate, frames, opts.bits, &wav)?;
    std::fs::write(&opts.path, text).with_context(|| format!("writing {}", opts.path.display()))?;
    Ok(frames as f32 / opts.sample_rate as f32)
}

/// A number for Csound source: shortest exact form, no NaN/inf.
fn n(x: f32) -> String {
    if !x.is_finite() || x.abs() < 1e-9 {
        "0".into()
    } else {
        format!("{x}")
    }
}

/// One-line, quote-free text for comments and strings.
fn clean(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() || c == '"' { ' ' } else { c })
        .collect()
}

fn sample_file(no: u8) -> String {
    format!("trackking-sample-{no:03}.wav")
}

/// The whole `.csd` text. `frames` is the rendered length; `out` the WAV Csound should write.
pub fn csd(
    song: &Song,
    rec: &Recorder,
    sr: u32,
    frames: u64,
    bits: u16,
    out: &str,
) -> Result<String> {
    let srf = sr as f32;
    let mut o = String::new();
    let fmt = match bits {
        16 => "-s",
        32 => "-f",
        _ => "-3",
    };
    let _ = writeln!(o, "<CsoundSynthesizer>\n<CsOptions>");
    let _ = writeln!(o, "-d -m0 --sample-accurate -W {fmt} -o \"{}\"", clean(out));
    let _ = writeln!(o, "</CsOptions>\n<CsInstruments>");
    let _ = writeln!(
        o,
        "; \"{}\", exported from Trackking {} (https://github.com/jaakkojulin/trackking).",
        clean(&song.name),
        env!("TRACKKING_VERSION")
    );
    let _ = writeln!(
        o,
        "; Render with:  csound <this file>   (writes {}).",
        clean(out)
    );
    o.push_str(HEADER_DOC);
    let _ = writeln!(o, "sr = {sr}\nksmps = {KSMPS}\nnchnls = 2\n0dbfs = 1\n");
    o.push_str(GLOBALS);
    for (i, inst) in song.instruments.iter().enumerate() {
        if let InstrumentKind::Sample(s) = &inst.kind
            && s.data.frames() > 0
        {
            let no = i + 1;
            let _ = writeln!(
                o,
                "giSmp{no} ftgen 0, 0, 0, -1, \"{}\", 0, 0, 0",
                sample_file(no as u8)
            );
        }
    }
    o.push('\n');
    o.push_str(UDOS);

    let mut used_delay = false;
    let mut used_reverb = false;
    for (i, inst) in song.instruments.iter().enumerate() {
        let no = (i + 1) as u8;
        let body = match &inst.kind {
            InstrumentKind::Analog(a) => Some(analog(a, srf)),
            InstrumentKind::Fm(f) => {
                let (prelude, body) = fm(no, f, srf);
                o.push_str(&prelude);
                Some(body)
            }
            InstrumentKind::Drum(d) => Some(drum(d, srf)),
            InstrumentKind::Sample(s) if s.data.frames() > 0 => Some(sample(no, s)),
            InstrumentKind::MidiOut(_) => {
                let _ = writeln!(
                    o,
                    "; instrument {no} \"{}\" sends MIDI; not exported\n",
                    clean(&inst.name)
                );
                None
            }
            _ => None,
        };
        let Some(body) = body else { continue };
        used_delay |= inst.delay_send > 0.0;
        used_reverb |= inst.reverb_send > 0.0;
        let _ = writeln!(
            o,
            "instr {no} ; {} ({})",
            clean(&inst.name),
            match inst.kind {
                InstrumentKind::Analog(_) => "analog",
                InstrumentKind::Fm(_) => "FM",
                InstrumentKind::Drum(_) => "drum",
                _ => "sample",
            }
        );
        o.push_str("  kpitch, kgl, kgr, kcut tkAuto p4, p5, p6\n");
        o.push_str(&body);
        o.push_str(&outputs(inst, srf));
        o.push_str("endin\n\n");
    }
    let fx = &song.fx;
    if used_delay {
        o.push_str(&delay(fx, srf, &rec.delay));
    }
    if used_reverb {
        o.push_str(&reverb(fx, srf));
    }
    let _ = writeln!(
        o,
        "instr 999 ; master: soft clip like the engine\n  outs tanh(gaMixL * {mv}), tanh(gaMixR * {mv})\n  \
         clear gaMixL, gaMixR, gaDelL, gaDelR, gaRevL, gaRevR\nendin\n",
        mv = n(song.mix_volume)
    );
    o.push_str("</CsInstruments>\n<CsScore>\n");
    score(&mut o, song, rec, srf, frames, used_delay, used_reverb);
    o.push_str("e\n</CsScore>\n");
    for (i, inst) in song.instruments.iter().enumerate() {
        if let InstrumentKind::Sample(s) = &inst.kind
            && s.data.frames() > 0
        {
            embed_sample(&mut o, (i + 1) as u8, s)?;
        }
    }
    o.push_str("</CsoundSynthesizer>\n");
    Ok(o)
}

const HEADER_DOC: &str = "\
; Each Trackking instrument is the Csound instrument with the same number. Score p-fields:
;   p4 automation table, p5 its first value, p6 rows. A row is: frame from note start, MIDI
;      pitch (slides, vibrato, arpeggio), gain left, gain right (volume, pan, mute), Zxx octaves
;   p7 velocity  p8 release frame (-1 = none)  p9 note-cut frame (-1 = none)
;   p10 noise seed  p11 sample start offset in frames
;   p12 LFO phase at the start (0..1)  p13 row length in seconds (tempo-synced LFOs)
; Instrument 900 is the ping-pong delay, 901 the reverb, 999 the master output.

";

const GLOBALS: &str = "\
gaMixL init 0
gaMixR init 0
gaDelL init 0
gaDelR init 0
gaRevL init 0
gaRevR init 0
giSine ftgen 0, 0, 65536, 10, 1
; vowel formants A E I O U (Hz)
giF1[] fillarray 730, 530, 270, 570, 300
giF2[] fillarray 1090, 1840, 2290, 840, 870
";

const UDOS: &str = "\
; Trackking's bitcrusher: resample by holding (irate = fraction of a held sample per sample, 1 =
; every sample), then quantize to steps of istep (0 = full resolution).
opcode tkCrush, aa, aaii
  aL, aR, istep, irate xin
  setksmps 1
  kacc init 1
  khl init 0
  khr init 0
  kacc += irate
  if kacc >= 1 then
    kacc -= 1
    khl = k(aL)
    khr = k(aR)
  endif
  if istep > 0 then
    aL = round(khl / istep) * istep
    aR = round(khr / istep) * istep
  else
    aL = khl
    aR = khr
  endif
  xout aL, aR
endop

; Trackking's AHDSR envelope, sample for sample: linear attack, hold, exponential decay and
; release (99% of the way in the given time), released at frame igate.
opcode tkEnv, a, iiiiii
  iatt, idec, isus, irel, ihold, igate xin
  setksmps 1
  iinc = 1 / (max(iatt, 0.0005) * sr)
  idc = exp(-4.6 / max(max(idec, 0.0005) * sr, 1))
  irc = exp(-4.6 / max(max(irel, 0.0005) * sr, 1))
  isus limit isus, 0, 1
  kstage init 1
  klev init 0
  khold init 0
  kn init 0
  if igate >= 0 && kn == igate && kstage != 0 then
    kstage = 4
  endif
  if kstage == 1 then
    klev += iinc
    if klev >= 1 then
      klev = 1
      khold = max(ihold, 0) * sr
      kstage = (khold >= 1 ? 2 : 3)
    endif
  elseif kstage == 2 then
    khold -= 1
    if khold < 1 then
      kstage = 3
    endif
  elseif kstage == 3 then
    klev = isus + (klev - isus) * idc
    if isus <= 0.0001 && klev < 0.0001 then
      klev = 0
      kstage = 0
    endif
  elseif kstage == 4 then
    klev *= irc
    if klev < 0.0001 then
      klev = 0
      kstage = 0
    endif
  endif
  kn += 1
  xout a(klev)
endop

; Note cut: a 4 ms linear fade from frame ikill (-1 = never).
opcode tkKill, a, i
  ikill xin
  setksmps 1
  istep = 1 / (0.004 * sr)
  klev init 1
  kn init 0
  if ikill >= 0 && kn >= ikill then
    klev = max(klev - istep, 0)
  endif
  kn += 1
  xout a(klev)
endop

; Recorded control values: steps through the rows of table itab from value ibase.
opcode tkAuto, kkkk, iii
  itab, ibase, irows xin
  kidx init 0
  kpos init 0
  kgo = 1
  while kgo == 1 do
    kgo = 0
    if kidx + 1 < irows then
      knext table ibase + (kidx + 1) * 5, itab
      if knext < kpos + ksmps / 2 then
        kidx += 1
        kgo = 1
      endif
    endif
  od
  kb = ibase + kidx * 5
  kvp table kb + 1, itab
  kvl table kb + 2, itab
  kvr table kb + 3, itab
  kvc table kb + 4, itab
  kpos += ksmps
  xout kvp, kvl, kvr, kvc
endop

; FM operator 1 with self-feedback (average of its last two outputs), sample for sample.
opcode tkWt, a, aki
  ; wavetable oscillator: phase, position 0..1, table of 64 waves of 256 (+1 guard) samples
  aph, kpos, ifn xin
  kf = kpos * 63
  kf0 = min(int(kf), 62)
  kfr = kf - kf0
  aix = aph * 256
  a0 tablei aix + kf0 * 257, ifn
  a1 tablei aix + (kf0 + 1) * 257, ifn
  xout a0 + (a1 - a0) * kfr
endop

opcode tkFbOp, a, kiai
  kcps, ilvl, aenv, ifb xin
  setksmps 1
  kph init 0
  kf0 init 0
  kf1 init 0
  ke downsamp aenv
  ko = sin(kph * 6.283185307179586 + ifb * (kf0 + kf1) * 0.5) * ilvl * ke
  kf1 = kf0
  kf0 = ko
  kph = frac(kph + kcps / sr)
  xout a(ko)
endop

";

fn env(var: &str, e: &Adsr) -> String {
    format!(
        "  {var} tkEnv {}, {}, {}, {}, {}, p8\n",
        n(e.attack),
        n(e.decay),
        n(e.sustain),
        n(e.release),
        n(e.hold)
    )
}

/// Gains, note-cut fade, mix and sends. Expects `aL`, `aR` (the voice before gain and pan).
fn outputs(inst: &Instrument, sr: f32) -> String {
    let mut s = String::new();
    if let Some((step, rate)) = inst.crush(sr) {
        let _ = writeln!(s, "  aL, aR tkCrush aL, aR, {}, {}", n(step), n(rate));
    }
    // the engine ramps gain changes over a 64-frame block, starting from silence
    s.push_str(
        "  agl interp lineto(kgl, 64 / sr)\n  agr interp lineto(kgr, 64 / sr)\n  \
         afade linseg 0, 64 / sr, 1\n  akill tkKill p9\n  \
         aoL = aL * agl * afade * akill\n  aoR = aR * agr * afade * akill\n  \
         gaMixL += aoL\n  gaMixR += aoR\n",
    );
    if inst.delay_send > 0.0 {
        let d = n(inst.delay_send);
        let _ = writeln!(s, "  gaDelL += aoL * {d}\n  gaDelR += aoR * {d}");
    }
    if inst.reverb_send > 0.0 {
        let r = n(inst.reverb_send);
        let _ = writeln!(s, "  gaRevL += aoL * {r}\n  gaRevR += aoR * {r}");
    }
    s
}

/// Lines setting `var` to a waveform read from phase signal `aph` (0..1); not band-limited.
fn shape(var: &str, wave: Wave, aph: &str, seed: &str) -> String {
    match wave {
        Wave::Saw => format!("  {var} = 2 * {aph} - 1\n"),
        Wave::Square => format!("  {var} = limit((kpw - {aph}) * 1e9, -1, 1)\n"),
        Wave::Triangle => format!("  {var} = 4 * abs({aph} - 0.5) - 1\n"),
        Wave::Sine => format!("  {var} = sin({aph} * 6.283185307179586)\n"),
        Wave::Noise => format!("  {var} rand 1, {seed}, 1\n"),
        Wave::Table => format!("  {var} tkWt {aph}, kwp, iwt\n"),
    }
}

/// Lines setting `var` to a band-limited oscillator at k-rate frequency `cps`, start phase `ph`.
fn vco(var: &str, wave: Wave, cps: &str, ph: f32, seed: &str) -> String {
    match wave {
        // vco2's sawtooth falls; ours rises
        Wave::Saw => format!("  {var} vco2 -1, {cps}, 0, 0, {}\n", n(ph)),
        Wave::Square => format!("  {var} vco2 1, {cps}, 2, kpw, {}\n", n(ph)),
        // vco2's triangle starts at zero going up; ours starts at the top
        Wave::Triangle => format!("  {var} vco2 1, {cps}, 12, 0, {}\n", n((ph + 0.25).fract())),
        Wave::Sine => format!("  {var} oscili 1, {cps}, -1, {}\n", n(ph)),
        Wave::Noise => format!("  {var} rand 1, {seed}, 1\n"),
        Wave::Table => format!(
            "  {var}p phasor {cps}, {}\n  {var} tkWt {var}p, kwp, iwt\n",
            n(ph)
        ),
    }
}

/// Does this instrument read a wavetable?
fn uses_table(a: &Analog) -> bool {
    a.osc1 == Wave::Table || a.osc2 == Wave::Table
}

fn analog(a: &Analog, sr: f32) -> String {
    let mut s = String::new();
    let nyq = sr * 0.45;
    let fmax = n(0.49 * sr);
    let vs = a.vel_sens;
    let _ = writeln!(s, "  ivel = {} + {} * p7", n(1.0 - vs), n(vs));
    s.push_str(&env("aenv", &a.amp_env));
    let table = uses_table(a);
    let use_fenv = a.filter_env_amount != 0.0 || a.osc2_env != 0.0 || (table && a.wt_env != 0.0);
    if use_fenv {
        s.push_str(&env("afenv", &a.filter_env));
        s.push_str("  kfenv downsamp afenv\n");
    }
    let use_lfo = a.uses_lfo();
    // time since the note started, at the start of each control period
    let noise_burst = a.noise_level > 0.0 && a.noise_decay > 0.0;
    let need_time = a.pitch_env_amount != 0.0 || (use_lfo && a.lfo_delay > 0.0) || noise_burst;
    if need_time {
        s.push_str("  ktime init 0\n");
    }
    if use_lfo {
        let rows = crate::instrument::LFO_SYNC
            .get(a.lfo_sync as usize)
            .map_or(0.0, |x| x.1);
        let hz = if rows > 0.0 {
            format!("1 / ({} * p13)", n(rows))
        } else {
            n(a.lfo_rate)
        };
        // the engine reads the shape at the phase, then advances it (as phasor does)
        let _ = writeln!(s, "  klph phasor {hz}, p12");
        let shape = match a.lfo_shape {
            LfoShape::Sine => "sin(klph * 6.283185307179586)".to_string(),
            LfoShape::Triangle => "1 - 4 * abs(frac(klph + 0.25) - 0.5)".to_string(),
            LfoShape::SawUp => "2 * klph - 1".to_string(),
            LfoShape::SawDown => "1 - 2 * klph".to_string(),
            LfoShape::Square => "(klph < 0.5 ? 1 : -1)".to_string(),
            LfoShape::SampleHold => {
                s.push_str(
                    "  kheld init random:i(-1, 1)\n  klprev init 0\n  \
                     if klph < klprev then\n    kheld random -1, 1\n  endif\n  klprev = klph\n",
                );
                "kheld".to_string()
            }
        };
        let _ = writeln!(s, "  klfo = {shape}");
        if a.lfo_delay > 0.0 {
            let _ = writeln!(s, "  klfo = klfo * min(ktime / {}, 1)", n(a.lfo_delay));
        }
    }
    let mut kp = String::from("kpitch");
    if a.pitch_env_amount != 0.0 {
        let _ = writeln!(
            s,
            "  kpenv = {} * exp(-ktime / {})",
            n(a.pitch_env_amount),
            n(a.pitch_env_decay.max(0.001))
        );
        kp.push_str(" + kpenv");
    }
    if noise_burst {
        let _ = writeln!(
            s,
            "  knoise = {} * exp(-6.907755 * ktime / {})",
            n(a.noise_level),
            n(a.noise_decay)
        );
    }
    if need_time {
        s.push_str("  ktime += ksmps / sr\n");
    }
    if use_lfo && a.lfo_pitch != 0.0 {
        let _ = write!(kp, " + klfo * {}", n(a.lfo_pitch));
    }
    let _ = writeln!(s, "  kp = {kp}");
    let mut kp2 = format!("kp + {}", n(a.osc2_semi + a.osc2_detune / 100.0));
    if use_fenv && a.osc2_env != 0.0 {
        let _ = write!(kp2, " + {} * kfenv", n(a.osc2_env));
    }
    let _ = writeln!(s, "  kp2 = {kp2}");
    let pw_lfo = if use_lfo && a.lfo_pw != 0.0 {
        format!(" + klfo * {}", n(a.lfo_pw))
    } else {
        String::new()
    };
    let _ = writeln!(s, "  kpw limit {}{pw_lfo}, 0.05, 0.95", n(a.pulse_width));
    if table {
        let mut kwp = n(a.wt_pos);
        if use_fenv && a.wt_env != 0.0 {
            let _ = write!(kwp, " + {} * kfenv", n(a.wt_env));
        }
        if use_lfo && a.wt_lfo != 0.0 {
            let _ = write!(kwp, " + {} * klfo", n(a.wt_lfo));
        }
        let _ = writeln!(
            s,
            "  kwp limit {kwp}, 0, 1\n  iwt = {}",
            WT_TABLE + a.wavetable.min(wavetable::NAMES.len() as u8 - 1) as usize
        );
    }

    // unison layout, as in the engine
    let uni = (a.unison as usize).clamp(1, MAX_UNISON);
    let stereo = uni > 1 && a.stereo_spread > 0.0;
    let mut det = [0.0f32; MAX_UNISON];
    let mut gl = [1.0f32; MAX_UNISON];
    let mut gr = [1.0f32; MAX_UNISON];
    if uni > 1 {
        let norm = 1.0 / (uni as f32).sqrt();
        for k in 0..uni {
            let t = k as f32 / (uni - 1) as f32 * 2.0 - 1.0;
            det[k] = t * a.unison_detune / 200.0;
            let angle = (t * a.stereo_spread.clamp(0.0, 1.0) + 1.0) * FRAC_PI_4;
            gl[k] = angle.cos() * SQRT_2 * norm;
            gr[k] = angle.sin() * SQRT_2 * norm;
        }
    }
    let xmod = a.cross_mod.clamp(0.0, 1.0) * 4.0;
    let need1 = a.osc_mix < 1.0;
    let need2 = a.osc_mix > 0.0 || xmod > 0.0;
    let mut sum_l = Vec::new();
    let mut sum_r = Vec::new();
    for k in 0..uni {
        let ph1 = (k as f32 * 0.379).fract();
        let ph2 = if a.sync {
            ph1
        } else {
            (k as f32 * 0.613 + 0.25).fract()
        };
        let seed1 = format!("frac(p10 + {})", n(0.137 * k as f32));
        let seed2 = format!("frac(p10 + {})", n(0.137 * k as f32 + 0.071));
        let cps1 = format!("min(cpsmidinn(kp + {}), {fmax})", n(det[k]));
        let cps2 = format!("min(cpsmidinn(kp2 + {}), {fmax})", n(det[k]));
        if xmod > 0.0 || a.sync {
            // phase-driven oscillators: audio-rate cross-mod and hard sync need them
            if xmod > 0.0 {
                // osc2 as the modulator (when synced too, an unsynced copy modulates)
                s.push_str(&vco(&format!("am{k}"), a.osc2, &cps2, ph2, &seed2));
                let _ = writeln!(
                    s,
                    "  acps{k} = limit({cps1} * (1 + {} * am{k}), -{fmax}, {fmax})",
                    n(xmod)
                );
            } else {
                let _ = writeln!(s, "  acps{k} = a({cps1})");
            }
            if a.sync {
                let _ = writeln!(
                    s,
                    "  aph1_{k}, async{k} syncphasor acps{k}, a(0), {}",
                    n(ph1)
                );
                if need1 {
                    s.push_str(&shape(
                        &format!("a1_{k}"),
                        a.osc1,
                        &format!("aph1_{k}"),
                        &seed1,
                    ));
                }
                if a.osc_mix > 0.0 {
                    let _ = writeln!(
                        s,
                        "  aph2_{k}, aign{k} syncphasor {cps2}, async{k}, {}",
                        n(ph2)
                    );
                    s.push_str(&shape(
                        &format!("a2_{k}"),
                        a.osc2,
                        &format!("aph2_{k}"),
                        &seed2,
                    ));
                }
            } else {
                let _ = writeln!(s, "  aph1_{k} phasor acps{k}, {}", n(ph1));
                if need1 {
                    s.push_str(&shape(
                        &format!("a1_{k}"),
                        a.osc1,
                        &format!("aph1_{k}"),
                        &seed1,
                    ));
                }
                if a.osc_mix > 0.0 {
                    let _ = writeln!(s, "  a2_{k} = am{k}");
                }
            }
        } else {
            if need1 {
                s.push_str(&vco(&format!("a1_{k}"), a.osc1, &cps1, ph1, &seed1));
            }
            if need2 {
                s.push_str(&vco(&format!("a2_{k}"), a.osc2, &cps2, ph2, &seed2));
            }
        }
        if need1 && a.ring > 0.0 {
            let r = a.ring.clamp(0.0, 1.0);
            if !(a.sync && a.osc_mix > 0.0) {
                if a.sync {
                    let _ = writeln!(
                        s,
                        "  aph2_{k}, aign{k} syncphasor {cps2}, async{k}, {}",
                        n(ph2)
                    );
                } else {
                    let _ = writeln!(s, "  aph2_{k} phasor {cps2}, {}", n(ph2));
                }
            }
            // +1 for the first half of osc2's cycle, -1 for the second
            let _ = writeln!(
                s,
                "  a1_{k} = a1_{k} * ({} + {} * limit((0.5 - aph2_{k}) * 1e9, -1, 1))",
                n(1.0 - r),
                n(r)
            );
        }
        let mut v = Vec::new();
        // subharmonics: osc 1's wave at its frequency over a whole number, from osc 1's
        // (cross-modulated) rate when that is audio-rate
        if a.osc1 != Wave::Noise {
            for j in 0..SUBHARMS {
                if a.subharm[j] <= 0.0 {
                    continue;
                }
                let div = a.subharm_div[j].max(1) as f32;
                let var = format!("ash{k}_{j}");
                if xmod > 0.0 || a.sync {
                    let _ = writeln!(
                        s,
                        "  aphs{k}_{j} phasor acps{k} / {}, {}",
                        n(div),
                        n(ph1 / div)
                    );
                    s.push_str(&shape(&var, a.osc1, &format!("aphs{k}_{j}"), &seed1));
                } else {
                    s.push_str(&vco(
                        &var,
                        a.osc1,
                        &format!("{cps1} / {}", n(div)),
                        ph1 / div,
                        &seed1,
                    ));
                }
                v.push(format!("{var} * {}", n(a.subharm[j])));
            }
        }
        if need1 {
            v.push(format!("a1_{k} * {}", n(1.0 - a.osc_mix)));
        }
        if a.osc_mix > 0.0 {
            v.push(format!("a2_{k} * {}", n(a.osc_mix)));
        }
        if v.is_empty() {
            v.push("0".into());
        }
        let _ = writeln!(s, "  av{k} = {}", v.join(" + "));
        sum_l.push(format!("av{k} * {}", n(gl[k])));
        sum_r.push(format!("av{k} * {}", n(gr[k])));
    }
    let _ = writeln!(s, "  axl = {}", sum_l.join(" + "));
    if stereo {
        let _ = writeln!(s, "  axr = {}", sum_r.join(" + "));
    }
    let mut common = Vec::new();
    if a.sub_level != 0.0 {
        let _ = writeln!(
            s,
            "  asub vco2 1, min(cpsmidinn(kp + {}), {fmax}) * 0.5, 2, 0.5",
            n(det[0])
        );
        common.push(format!("asub * {}", n(a.sub_level)));
    }
    if a.noise_level > 0.0 {
        s.push_str("  anoise rand 1, p10, 1\n");
        if noise_burst {
            common.push("anoise * knoise".into());
        } else {
            common.push(format!("anoise * {}", n(a.noise_level)));
        }
    }
    if !common.is_empty() {
        let c = common.join(" + ");
        let _ = writeln!(s, "  axl = axl + {c}");
        if stereo {
            let _ = writeln!(s, "  axr = axr + {c}");
        }
    }
    if a.drive > 0.0 {
        let drive = 1.0 + a.drive * 6.0;
        let norm = 1.0 / drive.tanh().max(0.1);
        let _ = writeln!(s, "  axl = tanh(axl * {}) * {}", n(drive), n(norm));
        if stereo {
            let _ = writeln!(s, "  axr = tanh(axr * {}) * {}", n(drive), n(norm));
        }
    }

    // filter
    if a.filter != FilterType::Off {
        let mut m = Vec::new();
        if use_fenv && a.filter_env_amount != 0.0 {
            m.push(format!("{} * kfenv", n(a.filter_env_amount)));
        }
        if use_lfo && a.lfo_cutoff != 0.0 {
            m.push(format!("klfo * {}", n(a.lfo_cutoff)));
        }
        m.push("kcut".into());
        let _ = writeln!(s, "  kmod = {}", m.join(" + "));
        if a.filter == FilterType::Formant {
            let _ = writeln!(
                s,
                "  kv limit {} + kmod, 0, 4\n  ki = min(int(kv), 3)\n  kt = kv - ki\n  \
                 kf1 = exp(log(giF1[ki]) * (1 - kt) + log(giF1[ki + 1]) * kt)\n  \
                 kf2 = exp(log(giF2[ki]) * (1 - kt) + log(giF2[ki + 1]) * kt)\n  \
                 kf2g limit kf2 / 800, 0.8, 3\n  kf1 limit kf1, 20, {nyq}\n  kf2 limit kf2, 20, {nyq}",
                n(a.vowel),
                nyq = n(nyq)
            );
        } else {
            let _ = writeln!(
                s,
                "  kfc limit {} * 2 ^ (kmod + {} * (kpitch - 60) / 12), 20, {}",
                n(a.cutoff),
                n(a.key_track),
                n(nyq)
            );
        }
    }
    let q = 1.0 / (2.0 - 1.98 * a.resonance.clamp(0.0, 1.0));
    let qf = 1.0 / (0.5 - 0.4 * a.resonance.clamp(0.0, 1.0));
    let filt = |out: &str, inp: &str| -> String {
        match a.filter {
            FilterType::Off => format!("  {out} = {inp}\n"),
            FilterType::LowPass => format!("  {out} zdf_2pole {inp}, kfc, {}, 0\n", n(q)),
            FilterType::HighPass => format!("  {out} zdf_2pole {inp}, kfc, {}, 1\n", n(q)),
            FilterType::BandPass => format!("  {out} zdf_2pole {inp}, kfc, {}, 3\n", n(q)),
            FilterType::LowPass24 => format!(
                "  {out}s zdf_2pole {inp}, kfc, 0.7071067811865476, 0\n  \
                 {out} zdf_2pole {out}s, kfc, {}, 0\n",
                n(q)
            ),
            FilterType::Formant => format!(
                "  {out}a zdf_2pole {inp}, kf1, {q}, 3\n  {out}b zdf_2pole {inp}, kf2, {q}, 3\n  \
                 {out} = ({out}a + {out}b * kf2g) * 1.4\n",
                q = n(qf)
            ),
        }
    };
    s.push_str(&filt("ayl", "axl"));
    if stereo {
        s.push_str(&filt("ayr", "axr"));
    } else {
        s.push_str("  ayr = ayl\n");
    }
    if a.hpf > 20.5 {
        let c = 1.0 / (1.0 + TAU * a.hpf.min(nyq) / sr);
        for ch in ["ayl", "ayr"] {
            let _ = writeln!(s, "  {ch} biquad {ch}, {c}, -{c}, 0, 1, -{c}, 0", c = n(c));
        }
    }
    if a.phaser > 0.0 {
        let d = a.phaser.min(1.0);
        let _ = writeln!(s, "  kphz phasor {}", n(a.phaser_rate));
        for (c, ch) in ["ayl", "ayr"].iter().enumerate() {
            let _ = writeln!(
                s,
                "  kpf{c} = min(250 * 2 ^ ((sin((kphz + {off}) * 6.283185307179586) * 0.5 + 0.5) * 3.8), {nyq})\n  \
                 aph{c} phaser1 {ch}, kpf{c}, 6, {fb}\n  {ch} = {ch} * {dry} + aph{c} * {wet}",
                off = c as f32 * 0.25,
                nyq = n(nyq),
                fb = n(0.45 * d),
                dry = n(1.0 - 0.5 * d),
                wet = n(0.5 * d)
            );
        }
    }
    if a.chorus > 0.0 {
        // Juno-style: triangle-swept delays, the right side swept the opposite way
        let m = a.chorus.min(1.0);
        let _ = writeln!(s, "  kchp phasor {}", n(a.chorus_rate));
        for (c, ch) in ["ayl", "ayr"].iter().enumerate() {
            let _ = writeln!(
                s,
                "  kcd{c} = {centre} + {swing} * (1 - 4 * abs(frac(kchp + {off}) - 0.5))\n  \
                 acw{c} vdelay {ch}, a(kcd{c}), 10\n  {ch} = {ch} * {dry} + acw{c} * {wet}",
                centre = n(crate::engine::voice::CHORUS_CENTRE_MS),
                swing = n(crate::engine::voice::CHORUS_SWING_MS),
                off = n(c as f32 * 0.5),
                dry = n(1.0 - 0.5 * m),
                wet = n(0.5 * m)
            );
        }
    }
    s.push_str("  aamp = aenv * ivel * 0.5\n");
    if use_lfo && a.lfo_amp > 0.0 {
        let _ = writeln!(
            s,
            "  algain upsamp 1 - {} * (1 - klfo) * 0.5\n  algain tone algain, {}\n  aamp = aamp * algain",
            n(a.lfo_amp.clamp(0.0, 1.0)),
            n(crate::engine::voice::AMP_LFO_SMOOTH_HZ)
        );
    }
    s.push_str("  aL = ayl * aamp\n  aR = ayr * aamp\n");
    s
}

/// A drum: the engine's drum synth, component by component (see `instrument::drum`).
fn drum(d: &Drum, sr: f32) -> String {
    use crate::instrument::drum::{CLICK_TAU, DECAY_60DB, METAL_RATIOS};
    let nyq = sr * 0.45;
    let fmax = n(0.49 * sr);
    let rate = |decay: f32| n(DECAY_60DB / decay.max(0.001));
    let mut s = String::new();
    let _ = writeln!(
        s,
        "  ivel = {} + {} * p7\n  atm linseg 0, 36000, 36000\n  ktm downsamp atm",
        n(1.0 - d.vel_sens),
        n(d.vel_sens)
    );
    let _ = writeln!(
        s,
        "  kf = {} * 2 ^ (({} * (kpitch - 60) + {} * exp(-ktm / {})) / 12)",
        n(d.tone),
        n(d.key_track),
        n(d.bend),
        n(d.bend_decay.max(0.001))
    );
    let mut parts = Vec::new();
    for (m, mode) in d.modes.iter().enumerate() {
        if mode.level > 0.0 {
            let _ = writeln!(
                s,
                "  abp{m} phasor min(kf * {}, {fmax})\n  \
                 ab{m} = sin(abp{m} * 6.283185307179586) * {} * exp(-atm * {})",
                n(mode.ratio),
                n(mode.level),
                rate(mode.decay)
            );
            parts.push(format!("ab{m}"));
        }
    }
    if d.noise > 0.0 {
        let _ = writeln!(
            s,
            "  anz rand 1, p10, 1\n  anb zdf_2pole anz, {}, {}, 3\n  anb = anb * {} * exp(-atm * {})",
            n(d.noise_freq.clamp(20.0, nyq)),
            n(1.0 / d.noise_k()),
            n(d.noise),
            rate(d.noise_decay)
        );
        parts.push("anb".into());
    }
    if d.metal > 0.0 {
        let mut sum = Vec::new();
        for (k, r) in METAL_RATIOS.iter().enumerate() {
            let _ = writeln!(
                s,
                "  amt{k} vco2 1, {}, 2, 0.5",
                n((d.metal_freq * r).min(0.49 * sr))
            );
            sum.push(format!("amt{k}"));
        }
        let _ = writeln!(
            s,
            "  amh zdf_2pole ({}) / 6, {}, 0.7071067811865476, 1\n  amh = amh * {} * exp(-atm * {})",
            sum.join(" + "),
            n(d.metal_hpf.clamp(20.0, nyq)),
            n(d.metal),
            rate(d.metal_decay)
        );
        parts.push("amh".into());
    }
    if d.click > 0.0 {
        let _ = writeln!(
            s,
            "  acl rand 1, frac(p10 + 0.5), 1\n  acl = acl * {} * exp(-atm / {})",
            n(d.click),
            n(CLICK_TAU)
        );
        parts.push("acl".into());
    }
    if parts.is_empty() {
        parts.push("a(0)".into());
    }
    let _ = writeln!(s, "  ay = {}", parts.join(" + "));
    if d.drive > 0.0 {
        let dr = 1.0 + d.drive * 4.0;
        let _ = writeln!(s, "  ay = tanh(ay * {}) * {}", n(dr), n(1.0 / dr.tanh()));
    }
    if d.choke > 0.0 {
        // p8: the note-off, in frames from the start (-1 = none)
        let _ = writeln!(
            s,
            "  ichk = (p8 >= 0 ? 1 : 0)\n  ay = ay * exp(-ichk * {} * limit(atm * sr - p8, 0, 1e12) / sr)",
            rate(d.choke)
        );
    }
    // Zxx: a low-pass below Z40, its state held while open, as in the engine
    let _ = writeln!(
        s,
        "  if kcut < 0 then\n    ay zdf_2pole ay, limit({} * 2 ^ ({} * kcut), 20, {}), 0.7071067811865476, 0\n  endif",
        n(crate::instrument::drum::DRUM_Z_OPEN),
        n(crate::instrument::drum::DRUM_Z_SLOPE),
        n(nyq)
    );
    s.push_str("  aL = ay * ivel * 0.5\n  aR = aL\n");
    s
}

/// An FM instrument's body, and the opcode it needs first (if any): DX7 algorithms 4 and 6
/// feed back through a chain of operators, which needs its own sample-by-sample loop.
fn fm(no: u8, f: &Fm, sr: f32) -> (String, String) {
    let route = fm_route(f.algorithm);
    let mut s = String::from("  kcps = cpsmidinn(kpitch)\n");
    let fmax = n(0.49 * sr);
    for &k in route.order {
        let op = &f.ops[k];
        s.push_str(&env(&format!("ae{k}"), &op.env));
        let _ = writeln!(
            s,
            "  ilv{k} = {} * ({} + {} * p7)\n  kc{k} = min(kcps * {}, {fmax})",
            n(op.level),
            n(1.0 - op.vel_sens),
            n(op.vel_sens),
            n(op.ratio * (op.detune / 1200.0).exp2())
        );
    }
    let fb = f.feedback > 0.0;
    let mut done = [false; FM_OPS];
    let mut prelude = String::new();
    if fb && route.fb_from != route.fb_to {
        // the chain from the operator fed back into, down to the one whose output feeds back
        let mut chain = vec![route.fb_to];
        while *chain.last().unwrap() != route.fb_from {
            let last = *chain.last().unwrap();
            let next = (0..FM_OPS)
                .find(|&k| route.mods[k] >> last & 1 == 1)
                .expect("feedback chain is connected");
            chain.push(next);
        }
        prelude = fm_loop(no, &chain, &route.mods);
        let outs: Vec<String> = chain.iter().map(|k| format!("ao{k}")).collect();
        let list = |p: &str| chain.iter().map(|k| format!("{p}{k}")).collect::<Vec<_>>();
        let _ = writeln!(
            s,
            "  {} tkFmLoop{no} {}, {}, {}, {}",
            outs.join(", "),
            list("kc").join(", "),
            list("ilv").join(", "),
            list("ae").join(", "),
            n(f.feedback * PI)
        );
        for &k in &chain {
            done[k] = true;
        }
    }
    for &k in route.order {
        if done[k] {
            continue;
        }
        if fb && k == route.fb_to {
            // self-feedback; the DX7 never modulates its feedback operator from elsewhere
            let _ = writeln!(
                s,
                "  ao{k} tkFbOp kc{k}, ilv{k}, ae{k}, {}",
                n(f.feedback * PI)
            );
            continue;
        }
        let m: Vec<String> = route.modulators(k).map(|j| format!("ao{j}")).collect();
        let m = match m.len() {
            0 => String::new(),
            1 => m[0].clone(),
            _ => format!("({})", m.join(" + ")),
        };
        s.push_str(&fm_op(k, &m));
    }
    let y: Vec<String> = route
        .order
        .iter()
        .filter(|&&k| route.is_carrier(k))
        .map(|k| format!("ao{k}"))
        .collect();
    let norm = 1.0 / (route.carrier_count() as f32).sqrt() * 0.5;
    let _ = writeln!(s, "  aL = ({}) * {}\n  aR = aL", y.join(" + "), n(norm));
    (prelude, s)
}

/// A sample-by-sample opcode for a feedback loop through `chain` (top operator first): each
/// operator modulates the next, and the last one's output feeds back into the first.
fn fm_loop(no: u8, chain: &[usize], mods: &[u8; FM_OPS]) -> String {
    let len = chain.len();
    let list = |p: &str| chain.iter().map(|k| format!("{p}{k}")).collect::<Vec<_>>();
    let mut s = format!(
        "opcode tkFmLoop{no}, {}, {}{}{}i\n  {}, {}, {}, ifb xin\n  setksmps 1\n  kf0 init 0\n  kf1 init 0\n",
        "a".repeat(len),
        "k".repeat(len),
        "i".repeat(len),
        "a".repeat(len),
        list("kc").join(", "),
        list("il").join(", "),
        list("ae").join(", "),
    );
    for &k in chain {
        let _ = writeln!(s, "  kph{k} init 0\n  ke{k} downsamp ae{k}");
    }
    for (i, &k) in chain.iter().enumerate() {
        let m = if i == 0 {
            "ifb * (kf0 + kf1) * 0.5".to_string()
        } else {
            debug_assert!(mods[k] >> chain[i - 1] & 1 == 1);
            format!("ko{} * {}", chain[i - 1], n(FM_INDEX))
        };
        let _ = writeln!(
            s,
            "  ko{k} = sin(kph{k} * 6.283185307179586 + {m}) * il{k} * ke{k}"
        );
    }
    let _ = writeln!(s, "  kf1 = kf0\n  kf0 = ko{}", chain[len - 1]);
    for &k in chain {
        let _ = writeln!(s, "  kph{k} = frac(kph{k} + kc{k} / sr)");
    }
    let outs: Vec<String> = chain.iter().map(|k| format!("a(ko{k})")).collect();
    let _ = writeln!(s, "  xout {}\nendop\n", outs.join(", "));
    s
}

/// Operator `k` phase-modulated by signal `modulator` (empty = none).
fn fm_op(k: usize, modulator: &str) -> String {
    let index = if modulator.is_empty() {
        format!("aph{k}")
    } else {
        format!("aph{k} + {modulator} * {}", n(FM_INDEX / TAU))
    };
    format!(
        "  aph{k} phasor kc{k}\n  ao{k} tablei {index}, giSine, 1, 0, 1\n  ao{k} = ao{k} * ilv{k} * ae{k}\n"
    )
}

fn sample(no: u8, smp: &SampleInst) -> String {
    let frames = smp.data.frames();
    let (mode, ls, le) = match smp.loop_mode {
        LoopMode::Off => (0, 0, 0),
        m => {
            let le = smp.loop_end.clamp(1, frames);
            let ls = smp.loop_start.min(le.saturating_sub(1));
            if le > ls + 1 {
                (if m == LoopMode::PingPong { 2 } else { 1 }, ls, le)
            } else {
                (0, 0, 0)
            }
        }
    };
    let mut s = env("aenv", &smp.env);
    let _ = writeln!(
        s,
        "  kratio = 2 ^ ((kpitch - {}) / 12)",
        n(smp.base_note as f32 - smp.finetune / 100.0)
    );
    let outs = if smp.data.channels > 1 {
        "aL, aR"
    } else {
        "aL"
    };
    let _ = writeln!(
        s,
        "  {outs} loscilx 1, kratio, giSmp{no}, 4, 1, p11, {mode}, {ls}, {le}"
    );
    if smp.data.channels <= 1 {
        s.push_str("  aR = aL\n");
    }
    s.push_str("  aL = aL * aenv\n  aR = aR * aenv\n");
    s
}

fn delay(fx: &FxSettings, sr: f32, times: &[(u64, f32)]) -> String {
    let mut s = String::from("instr 900 ; ping-pong delay, tempo-synced\n");
    let kd = if times.len() > 1 {
        // delay time follows tempo and speed changes: table of (frame, samples)
        let _ = writeln!(
            s,
            "  kidx init 0\n  kpos init 0\n  kgo = 1\n  while kgo == 1 do\n    kgo = 0\n    \
             if kidx + 1 < {cnt} then\n      knext table (kidx + 1) * 2, {DELAY_TABLE}\n      \
             if knext < kpos + ksmps / 2 then\n        kidx += 1\n        kgo = 1\n      endif\n    \
             endif\n  od\n  kdel table kidx * 2 + 1, {DELAY_TABLE}\n  kpos += ksmps",
            cnt = times.len()
        );
        "kdel".to_string()
    } else {
        n(times.first().map_or(1.0, |t| t.1))
    };
    let len = (sr * 4.0) as usize;
    let fb = fx.delay_feedback.clamp(0.0, 0.95);
    let a = 0.05 + 0.95 * fx.delay_tone.clamp(0.0, 1.0);
    let _ = writeln!(
        s,
        "  kd limit int({kd}), 1, {len}\n  abufl delayr 4.01\n  ayl deltapn kd\n  \
         abufr delayr 4.01\n  ayr deltapn kd\n  \
         alpl biquad ayl, {a}, 0, 0, 1, {am1}, 0\n  alpr biquad ayr, {a}, 0, 0, 1, {am1}, 0\n  \
         delayw (gaDelL + gaDelR) * 0.5 + alpr * {fb}\n  delayw alpl * {fb}\n  \
         gaMixL += ayl * {lvl}\n  gaMixR += ayr * {lvl}\nendin\n",
        a = n(a),
        am1 = n(a - 1.0),
        fb = n(fb),
        lvl = n(fx.delay_level)
    );
    s
}

fn reverb(fx: &FxSettings, sr: f32) -> String {
    let feedback = n(0.7 + 0.28 * fx.reverb_size.clamp(0.0, 1.0));
    let damp = 0.4 * fx.reverb_damp.clamp(0.0, 1.0);
    let scale = sr / 44100.0;
    let mut s = format!(
        "instr 901 ; Freeverb (Jezar's design, as in the engine)\n  ain = (gaRevL + gaRevR) * {}\n",
        n(0.015 * fx.reverb_level)
    );
    for (ch, spread) in [("l", 0), ("r", STEREO_SPREAD)] {
        let _ = writeln!(s, "  acc{ch} = 0");
        for (i, c) in COMBS.iter().enumerate() {
            let len = (((c + spread) as f32) * scale) as usize + 1;
            let _ = writeln!(
                s,
                "  ab{ch}{i} delayr {}\n  ac{ch}{i} deltapn {len}\n  \
                 as{ch}{i} biquad ac{ch}{i}, {}, 0, 0, 1, -{}, 0\n  \
                 delayw ain + as{ch}{i} * {feedback}\n  acc{ch} += ac{ch}{i}",
                n((len + 2 * KSMPS) as f32 / sr),
                n(1.0 - damp),
                n(damp)
            );
        }
        for (i, c) in ALLPASSES.iter().enumerate() {
            let len = (((c + spread) as f32) * scale) as usize + 1;
            let _ = writeln!(
                s,
                "  aq{ch}{i} delayr {}\n  ap{ch}{i} deltapn {len}\n  \
                 delayw acc{ch} + ap{ch}{i} * 0.5\n  acc{ch} = ap{ch}{i} - acc{ch}",
                n((len + 2 * KSMPS) as f32 / sr)
            );
        }
    }
    s.push_str("  gaMixL += accl\n  gaMixR += accr\nendin\n\n");
    s
}

/// Whether a recorded voice is worth a score line (audible instrument, nonzero gain).
fn exported(song: &Song, v: &VoiceRec) -> bool {
    let audible = match song.instrument(v.inst).map(|i| &i.kind) {
        Some(InstrumentKind::Analog(_) | InstrumentKind::Fm(_) | InstrumentKind::Drum(_)) => true,
        Some(InstrumentKind::Sample(s)) => s.data.frames() > 0,
        _ => false,
    };
    audible && v.end > v.start && v.points.iter().any(|p| p.gain_l != 0.0 || p.gain_r != 0.0)
}

fn score(
    o: &mut String,
    song: &Song,
    rec: &Recorder,
    sr: f32,
    frames: u64,
    used_delay: bool,
    used_reverb: bool,
) {
    // automation tables: whole voices only, never split across tables
    let mut tables: Vec<Vec<f32>> = vec![Vec::new()];
    let mut place = Vec::new();
    for v in rec
        .voices
        .iter()
        .filter(|v| exported(song, v) && v.start < frames.max(1))
    {
        let need = v.points.len() * COLS;
        if !tables.last().unwrap().is_empty() && tables.last().unwrap().len() + need > TABLE_MAX {
            tables.push(Vec::new());
        }
        let ti = tables.len() - 1;
        let t = &mut tables[ti];
        place.push((v, ti, t.len()));
        for p in &v.points {
            t.extend([
                (p.frame - v.start) as f32,
                p.pitch,
                p.gain_l,
                p.gain_r,
                p.cutoff_oct,
            ]);
        }
    }
    let _ = writeln!(o, "; automation: {} voices", place.len());
    for (i, t) in tables.iter().enumerate().filter(|(_, t)| !t.is_empty()) {
        let _ = write!(o, "f {} 0 -{} -2", FIRST_TABLE + i, t.len());
        for (j, x) in t.iter().enumerate() {
            o.push_str(if j % COLS == 0 { "  " } else { " " });
            o.push_str(&n(*x));
        }
        o.push('\n');
    }
    // wavetable banks the instruments read
    let mut banks: Vec<u8> = song
        .instruments
        .iter()
        .filter_map(|i| match &i.kind {
            InstrumentKind::Analog(a) if uses_table(a) => {
                Some(a.wavetable.min(wavetable::NAMES.len() as u8 - 1))
            }
            _ => None,
        })
        .collect();
    banks.sort_unstable();
    banks.dedup();
    for b in banks {
        let t = wavetable::bank(b);
        let _ = write!(
            o,
            "; wavetable {}\nf {} 0 -{} -2",
            wavetable::NAMES[b as usize],
            WT_TABLE + b as usize,
            t.len()
        );
        for (j, x) in t.iter().enumerate() {
            o.push_str(if j % COLS == 0 { "  " } else { " " });
            o.push_str(&n(*x));
        }
        o.push('\n');
    }
    if used_delay && rec.delay.len() > 1 {
        let _ = write!(o, "f {DELAY_TABLE} 0 -{} -2", rec.delay.len() * 2);
        for (f, d) in &rec.delay {
            let _ = write!(o, "  {f} {}", n(*d));
        }
        o.push('\n');
    }
    o.push_str(
        ";  inst start dur table first rows velocity release cut seed offset lfo-phase row-secs\n",
    );
    // the render ends where the engine's did (trailing silence trimmed); nothing audible is cut
    let end = frames.max(1);
    let secs = |f: u64| format!("{:.9}", f as f64 / sr as f64);
    for (v, t, base) in place {
        if v.start >= end {
            continue;
        }
        let stop = v.end.min(end);
        let rel = |f: Option<u64>| f.map_or(-1i64, |f| f.saturating_sub(v.start) as i64);
        let seed = ((v.age as f64 * 0.618_033_988_75).fract() * 0.998 + 0.001) as f32;
        let _ = writeln!(
            o,
            "i {} {} {} {} {} {} {} {} {} {} {} {} {}",
            v.inst,
            secs(v.start),
            secs(stop - v.start),
            FIRST_TABLE + t,
            base,
            v.points.len(),
            n(v.velocity),
            rel(v.release),
            rel(v.kill),
            n(seed),
            v.offset.floor() as u64,
            n(v.lfo_phase),
            n(v.row_secs)
        );
    }
    let total = secs(end);
    if used_delay {
        let _ = writeln!(o, "i 900 0 {total}");
    }
    if used_reverb {
        let _ = writeln!(o, "i 901 0 {total}");
    }
    let _ = writeln!(o, "i 999 0 {total}");
}

/// A sample as a float WAV, base64-encoded inside the .csd (Csound unpacks it on load).
fn embed_sample(o: &mut String, no: u8, s: &SampleInst) -> Result<()> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    {
        let spec = hound::WavSpec {
            channels: s.data.channels.clamp(1, 2) as u16,
            sample_rate: s.data.rate,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let mut w = hound::WavWriter::new(&mut bytes, spec)?;
        let ch = s.data.channels.max(1) as usize;
        for frame in s.data.data.chunks(ch) {
            for v in frame.iter().take(ch.min(2)) {
                w.write_sample(*v)?;
            }
        }
        w.finalize()?;
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes.into_inner());
    let _ = writeln!(o, "<CsFileB filename=\"{}\">", sample_file(no));
    for chunk in b64.as_bytes().chunks(76) {
        o.push_str(std::str::from_utf8(chunk).unwrap_or_default());
        o.push('\n');
    }
    o.push_str("</CsFileB>\n");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instrument::sample::SampleData;
    use crate::song::{Cell, NOTE_OFF, ORDER_END};

    const SR: u32 = 48000;

    /// One instrument playing: a note, a second note with vibrato, note-off, an arpeggio with a
    /// Zxx filter move and a volume change, note-off, then the song ends (pattern break).
    fn song_for(inst: Instrument) -> Song {
        let mut s = Song::new();
        s.instruments = vec![inst];
        s.orders = vec![0, ORDER_END];
        let p = s.pattern_mut(0);
        let mut put = |row: usize, cell: Cell| *p.cell_mut(row, 0).unwrap() = cell;
        let note = |note: u8| Cell {
            note,
            instrument: 1,
            ..Default::default()
        };
        put(0, note(60));
        put(
            8,
            Cell {
                effect: 8,
                param: 0x46,
                ..note(64)
            },
        ); // H: vibrato
        put(
            16,
            Cell {
                note: NOTE_OFF,
                ..Default::default()
            },
        );
        put(
            20,
            Cell {
                effect: 10,
                param: 0x47,
                ..note(55)
            },
        ); // J: arpeggio
        put(
            24,
            Cell {
                effect: 26,
                param: 0x30,
                volume: 40,
                ..Default::default()
            },
        ); // Z, volume
        put(
            30,
            Cell {
                note: NOTE_OFF,
                ..Default::default()
            },
        );
        put(
            40,
            Cell {
                effect: 3,
                ..Default::default()
            },
        ); // C: break -> end
        s
    }

    fn csound_available() -> bool {
        std::process::Command::new("csound")
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
    }

    /// Renders `song` with the engine and with Csound; returns (engine, csound) interleaved.
    fn both(song: Song, dir: &std::path::Path, tag: &str) -> (Vec<f32>, Vec<f32>) {
        let song = Arc::new(song);
        let p = Progress::default();
        let (audio, rec) = render_recorded(song.clone(), SR, 4.0, &p).unwrap();
        let wav = format!("{tag}.wav");
        let text = csd(&song, &rec, SR, audio.len() as u64 / 2, 32, &wav).unwrap();
        let path = dir.join(format!("{tag}.csd"));
        std::fs::write(&path, text).unwrap();
        let out = std::process::Command::new("csound")
            .arg(&path)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{tag}: csound failed\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let cs: Vec<f32> = hound::WavReader::open(dir.join(&wav))
            .unwrap()
            .samples::<f32>()
            .map(Result::unwrap)
            .collect();
        (audio, cs)
    }

    /// Energy in dB overall, below ~250 Hz, and above ~2 kHz (one-pole splits).
    fn profile(x: &[f32]) -> [f32; 3] {
        let lp = |fc: f32| {
            let a = 1.0 - (-TAU * fc / SR as f32).exp();
            let mut y = 0.0f32;
            x.chunks(2)
                .map(|f| {
                    y += a * ((f[0] + f[1]) * 0.5 - y);
                    ((f[0] + f[1]) * 0.5, y)
                })
                .collect::<Vec<_>>()
        };
        let db = |e: f64| (10.0 * (e / x.len() as f64 + 1e-20).log10()) as f32;
        let all: f64 = x.iter().map(|v| (*v as f64).powi(2)).sum();
        let low: f64 = lp(250.0)
            .iter()
            .map(|(_, l)| (*l as f64).powi(2) * 2.0)
            .sum();
        let high: f64 = lp(2000.0)
            .iter()
            .map(|(m, l)| ((m - l) as f64).powi(2) * 2.0)
            .sum();
        [db(all), db(low), db(high)]
    }

    #[test]
    fn csd_lists_every_voice_and_embeds_samples() {
        let mut smp = SampleInst::from_data(
            SampleData {
                channels: 1,
                rate: 44100,
                data: Arc::new((0..4410).map(|i| (i as f32 * 0.0627).sin()).collect()),
            },
            "sine.wav",
        );
        smp.loop_mode = LoopMode::Forward;
        let mut song = song_for(Instrument::new("sine", InstrumentKind::Sample(smp)));
        song.instruments.push(crate::instrument::presets::fm_bell());
        song.instruments.push(Instrument::new(
            "ext",
            InstrumentKind::MidiOut(Default::default()),
        ));
        let p = Progress::default();
        let (audio, rec) = render_recorded(Arc::new(song.clone()), SR, 2.0, &p).unwrap();
        assert_eq!(rec.voices.len(), 3, "three notes played");
        assert!(
            rec.voices
                .iter()
                .all(|v| v.end > v.start && v.end != u64::MAX)
        );
        assert!(
            rec.voices[0].release.is_some(),
            "first note released by the second"
        );
        let text = csd(&song, &rec, SR, audio.len() as u64 / 2, 24, "t.wav").unwrap();
        assert_eq!(text.lines().filter(|l| l.starts_with("i 1 ")).count(), 3);
        for needle in [
            "instr 1 ; sine (sample)",
            "instr 2 ; FM Bell (FM)",
            "sends MIDI; not exported",
            "giSmp1 ftgen 0, 0, 0, -1, \"trackking-sample-001.wav\"",
            "<CsFileB filename=\"trackking-sample-001.wav\">",
            "-W -3 -o \"t.wav\"",
            "i 999 0 ",
        ] {
            assert!(text.contains(needle), "missing {needle:?}");
        }
        assert!(
            !text.contains("instr 3"),
            "MIDI instruments have no Csound instrument"
        );
    }

    /// Every factory preset through the engine and through Csound: levels and spectral balance
    /// must agree. Needs `csound` on PATH (skipped otherwise); takes a few minutes.
    #[test]
    #[ignore]
    fn presets_sound_the_same_in_csound() {
        if !csound_available() {
            eprintln!("csound not found; skipping");
            return;
        }
        let dir = std::env::temp_dir().join(format!("tkk-csound-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut worst = Vec::new();
        for (i, p) in crate::instrument::factory::factory()
            .into_iter()
            .enumerate()
        {
            let name = p.instrument.name.clone();
            let (a, b) = both(song_for(p.instrument), &dir, &format!("p{i}"));
            let (pa, pb) = (profile(&a), profile(&b));
            let d: Vec<f32> = (0..3)
                .map(|k| {
                    if pa[k] < pa[0] - 40.0 {
                        0.0
                    } else {
                        pb[k] - pa[k]
                    }
                })
                .collect();
            println!(
                "{name:24} level {:+6.2} dB  low {:+6.2}  high {:+6.2}   ({:.1} dB)",
                d[0], d[1], d[2], pa[0]
            );
            worst.push((d.iter().fold(0.0f32, |m, x| m.max(x.abs())), name, d));
        }
        worst.sort_by(|x, y| y.0.total_cmp(&x.0));
        println!("largest differences: {:?}", &worst[..5]);
        for (m, name, d) in &worst {
            assert!(d[0].abs() < 1.0, "{name}: level differs by {:.2} dB", d[0]);
            assert!(*m < 2.0, "{name}: spectral balance differs: {d:?}");
        }
        std::fs::remove_dir_all(dir).ok();
    }

    /// Every LFO shape, free and tempo-synced, to cutoff, pitch and amplitude (a trance gate),
    /// retriggered and following the song position.
    #[test]
    #[ignore]
    fn lfo_shapes_and_sync_sound_the_same_in_csound() {
        if !csound_available() {
            eprintln!("csound not found; skipping");
            return;
        }
        let dir = std::env::temp_dir().join(format!("tkk-csound-lfo-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut worst = 0.0f32;
        for (k, shape) in LfoShape::ALL.into_iter().enumerate() {
            for (sync, retrig) in [(0u8, true), (6, true), (3, false)] {
                let a = Analog {
                    lfo_shape: shape,
                    lfo_sync: sync,
                    lfo_retrig: retrig,
                    lfo_rate: 3.0,
                    lfo_cutoff: 1.5,
                    lfo_pitch: 0.2,
                    lfo_amp: 0.9,
                    amp_env: Adsr::new(0.005, 0.3, 0.8, 0.2),
                    ..Default::default()
                };
                let tag = format!("lfo{k}-{sync}-{retrig}");
                let inst = Instrument::new(&tag, InstrumentKind::Analog(a));
                let (x, y) = both(song_for(inst), &dir, &tag);
                let (px, py) = (profile(&x), profile(&y));
                let d: Vec<f32> = (0..3).map(|i| py[i] - px[i]).collect();
                println!(
                    "{:14} sync {sync:2} retrig {retrig:5}: level {:+.2} low {:+.2} high {:+.2}",
                    LfoShape::NAMES[k],
                    d[0],
                    d[1],
                    d[2]
                );
                // sample & hold draws different random levels in Csound
                if shape != LfoShape::SampleHold {
                    worst = d.iter().fold(worst, |m, v| m.max(v.abs()));
                }
            }
        }
        std::fs::remove_dir_all(dir).ok();
        assert!(worst < 1.0, "LFO differs by {worst:.2} dB");
    }

    /// Glide and legato reach Csound as pitch automation.
    #[test]
    #[ignore]
    fn glide_and_legato_sound_the_same_in_csound() {
        if !csound_available() {
            eprintln!("csound not found; skipping");
            return;
        }
        let dir = std::env::temp_dir().join(format!("tkk-csound-glide-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (k, base) in [
            crate::instrument::presets::analog_lead(),
            crate::instrument::presets::fm_bass(),
        ]
        .into_iter()
        .enumerate()
        {
            for legato in [false, true] {
                let inst = Instrument {
                    glide: 0.15,
                    legato,
                    nna: crate::instrument::Nna::Cut,
                    ..base.clone()
                };
                let tag = format!("glide{k}-{legato}");
                let (x, y) = both(song_for(inst), &dir, &tag);
                let (px, py) = (profile(&x), profile(&y));
                let d: Vec<f32> = (0..3).map(|i| py[i] - px[i]).collect();
                println!(
                    "{tag}: level {:+.2} low {:+.2} high {:+.2}",
                    d[0], d[1], d[2]
                );
                assert!(d.iter().all(|v| v.abs() < 1.0), "{tag}: {d:?}");
            }
        }
        std::fs::remove_dir_all(dir).ok();
    }

    /// The bitcrusher on a synth, an FM and a drum instrument.
    #[test]
    #[ignore]
    fn bitcrusher_sounds_the_same_in_csound() {
        if !csound_available() {
            eprintln!("csound not found; skipping");
            return;
        }
        let dir = std::env::temp_dir().join(format!("tkk-csound-crush-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let insts = [
            crate::instrument::presets::analog_lead(),
            crate::instrument::presets::fm_epiano(),
            crate::instrument::factory::snare_909(),
        ];
        for (k, base) in insts.into_iter().enumerate() {
            for (bits, rate) in [
                (6u8, 8000.0),
                (16, 3000.0),
                (4, crate::instrument::CRUSH_OFF),
            ] {
                let inst = Instrument {
                    crush_bits: bits,
                    crush_rate: rate,
                    ..base.clone()
                };
                let tag = format!("crush{k}-{bits}-{rate}");
                let (x, y) = both(song_for(inst), &dir, &tag);
                let (px, py) = (profile(&x), profile(&y));
                let d: Vec<f32> = (0..3).map(|i| py[i] - px[i]).collect();
                println!(
                    "{tag}: level {:+.2} low {:+.2} high {:+.2}",
                    d[0], d[1], d[2]
                );
                assert!(d.iter().all(|v| v.abs() < 1.0), "{tag}: {d:?}");
            }
        }
        std::fs::remove_dir_all(dir).ok();
    }

    /// Zxx filtering drums: open, half-closed, closed, and closing while a hit rings.
    #[test]
    #[ignore]
    fn drum_filter_sounds_the_same_in_csound() {
        if !csound_available() {
            eprintln!("csound not found; skipping");
            return;
        }
        let dir = std::env::temp_dir().join(format!("tkk-csound-dz-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let insts = [
            crate::instrument::house::conga(),
            crate::instrument::house::open_hat(),
            crate::instrument::house::hat(),
        ];
        for (k, inst) in insts.into_iter().enumerate() {
            assert!(matches!(inst.kind, InstrumentKind::Drum(_)));
            for (tag, zs) in [
                ("open", [0x40, 0x40]),
                ("half", [0x20, 0x20]),
                ("shut", [0x00, 0x00]),
                ("move", [0x40, 0x08]),
            ] {
                let mut s = Song::new();
                s.instruments = vec![inst.clone()];
                s.orders = vec![0, ORDER_END];
                let p = s.pattern_mut(0);
                for row in [0, 12] {
                    *p.cell_mut(row, 0).unwrap() = Cell {
                        note: 60,
                        instrument: 1,
                        effect: 26,
                        param: zs[0],
                        ..Default::default()
                    };
                    // the second value arrives two rows into the hit
                    *p.cell_mut(row + 2, 0).unwrap() = Cell {
                        effect: 26,
                        param: zs[1],
                        ..Default::default()
                    };
                }
                *p.cell_mut(24, 0).unwrap() = Cell {
                    effect: 3,
                    ..Default::default()
                };
                let tag = format!("dz{k}-{tag}");
                let (x, y) = both(s, &dir, &tag);
                let (px, py) = (profile(&x), profile(&y));
                let d: Vec<f32> = (0..3).map(|i| py[i] - px[i]).collect();
                println!(
                    "{tag}: level {:+.2} low {:+.2} high {:+.2}   ({:.1} dB)",
                    d[0], d[1], d[2], px[0]
                );
                if px[0] > -60.0 {
                    assert!(d.iter().all(|v| v.abs() < 0.75), "{tag}: {d:?}");
                } else {
                    // closed down to a whisper of filtered noise: the two noise sources
                    // differ, so only the level is compared
                    assert!(d[0].abs() < 2.0, "{tag}: {d:?}");
                }
            }
        }
        std::fs::remove_dir_all(dir).ok();
    }

    /// Swing and lag reach Csound as the voices' start times.
    #[test]
    #[ignore]
    fn swing_and_lag_sound_the_same_in_csound() {
        if !csound_available() {
            eprintln!("csound not found; skipping");
            return;
        }
        let dir = std::env::temp_dir().join(format!("tkk-csound-swing-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // each player alone: 60% swing on channel 1, 10 ms lag on channel 3
        for (keep, want) in [(0usize, [0, 144, 240, 384]), (2, [10, 130, 250, 370])] {
            let mut song = crate::engine::tests::swung_song();
            let p = song.pattern_mut(0);
            for row in 0..8 {
                for ch in (0..3).filter(|c| *c != keep) {
                    *p.cell_mut(row, ch).unwrap() = Cell::default();
                }
            }
            let tag = format!("swing{keep}");
            let (x, y) = both(song, &dir, &tag);
            let (px, py) = (profile(&x), profile(&y));
            let d: Vec<f32> = (0..3).map(|i| py[i] - px[i]).collect();
            println!(
                "{tag}: level {:+.2} low {:+.2} high {:+.2}",
                d[0], d[1], d[2]
            );
            assert!(d.iter().all(|v| v.abs() < 1.0), "{d:?}");
            // onsets to the millisecond (the hat's noise differs after them)
            let onsets = |z: &[f32]| -> Vec<usize> {
                let env: Vec<f32> = z
                    .chunks(96)
                    .map(|c| c.iter().fold(0.0f32, |m, v| m.max(v.abs())))
                    .collect();
                (0..env.len())
                    .filter(|&i| env[i] > 0.02 && (i == 0 || env[i - 1] < 0.01))
                    .collect()
            };
            let (ox, oy) = (onsets(&x), onsets(&y));
            println!("{tag} onsets (ms): {ox:?}");
            assert_eq!(ox[..4], want, "engine");
            assert_eq!(ox, oy, "csound");
        }
        std::fs::remove_dir_all(dir).ok();
    }

    /// The sidechain duck reaches Csound as gain automation.
    #[test]
    #[ignore]
    fn sidechain_duck_sounds_the_same_in_csound() {
        if !csound_available() {
            eprintln!("csound not found; skipping");
            return;
        }
        let dir = std::env::temp_dir().join(format!("tkk-csound-duck-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (x, y) = both(crate::engine::tests::ducked_song(0.8), &dir, "duck");
        let (px, py) = (profile(&x), profile(&y));
        let d: Vec<f32> = (0..3).map(|i| py[i] - px[i]).collect();
        println!(
            "duck: level {:+.2} low {:+.2} high {:+.2}",
            d[0], d[1], d[2]
        );
        assert!(d.iter().all(|v| v.abs() < 1.0), "{d:?}");
        std::fs::remove_dir_all(dir).ok();
    }

    /// All 40 FM algorithms, with feedback, through the engine and through Csound.
    #[test]
    #[ignore]
    fn fm_algorithms_sound_the_same_in_csound() {
        if !csound_available() {
            eprintln!("csound not found; skipping");
            return;
        }
        let dir = std::env::temp_dir().join(format!("tkk-csound-fm-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        use crate::instrument::factory::op;
        let ops = [
            op(1.0, 0.0, 0.8, (0.002, 0.8, 0.5, 0.3), 0.5),
            op(2.0, 3.0, 0.5, (0.002, 0.4, 0.3, 0.3), 0.6),
            op(1.0, -4.0, 0.6, (0.01, 1.0, 0.6, 0.3), 0.4),
            op(3.0, 0.0, 0.4, (0.002, 0.3, 0.2, 0.3), 0.7),
            op(0.5, 2.0, 0.5, (0.05, 0.6, 0.7, 0.3), 0.3),
            op(7.0, 0.0, 0.3, (0.002, 0.2, 0.1, 0.3), 0.8),
        ];
        let mut worst = 0.0f32;
        for alg in 0..crate::instrument::FM_ALGORITHMS.len() as u8 {
            let inst = crate::instrument::factory::fm("alg", 0.5, alg, 0.6, ops.clone());
            let (a, b) = both(song_for(inst), &dir, &format!("a{alg}"));
            let (pa, pb) = (profile(&a), profile(&b));
            let d: Vec<f32> = (0..3).map(|k| pb[k] - pa[k]).collect();
            println!(
                "{:28} level {:+6.2} dB  low {:+6.2}  high {:+6.2}",
                crate::instrument::FM_ALGORITHMS[alg as usize],
                d[0],
                d[1],
                d[2]
            );
            assert!(d[0].abs() < 1.0, "algorithm {alg}: level differs: {d:?}");
            assert!(d.iter().all(|x| x.abs() < 2.0), "algorithm {alg}: {d:?}");
            worst = worst.max(d.iter().fold(0.0f32, |m, x| m.max(x.abs())));
        }
        println!("largest difference {worst:.2} dB");
        std::fs::remove_dir_all(dir).ok();
    }

    /// Sample playback: pitch (including a sample rate other than the output's), loop and a
    /// stereo ping-pong loop.
    #[test]
    #[ignore]
    fn samples_play_at_the_same_pitch_in_csound() {
        if !csound_available() {
            eprintln!("csound not found; skipping");
            return;
        }
        let dir = std::env::temp_dir().join(format!("tkk-csound-smp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // 220 Hz at 44.1 kHz, base note A3: notes play at their own pitch
        let sine: Vec<f32> = (0..22050)
            .map(|i| (i as f32 * TAU * 220.0 / 44100.0).sin() * 0.8)
            .collect();
        for (tag, channels, mode) in [
            ("mono-loop", 1u8, LoopMode::Forward),
            ("stereo-pingpong", 2, LoopMode::PingPong),
            ("mono-oneshot", 1, LoopMode::Off),
        ] {
            let data: Vec<f32> = sine
                .iter()
                .flat_map(|v| std::iter::repeat_n(*v, channels as usize))
                .collect();
            let mut smp = SampleInst::from_data(
                SampleData {
                    channels,
                    rate: 44100,
                    data: Arc::new(data),
                },
                "sine.wav",
            );
            smp.base_note = 57;
            smp.loop_mode = mode;
            smp.loop_start = 2205;
            smp.env = Adsr::new(0.002, 0.1, 1.0, 0.2);
            let (a, b) = both(
                song_for(Instrument::new(tag, InstrumentKind::Sample(smp))),
                &dir,
                tag,
            );
            // zero crossings of the left channel over the first note (C4 = 261.6 Hz)
            let zc = |x: &[f32]| {
                // 0.25 s from just after the attack, before the one-shot sample runs out
                let l: Vec<f32> = x.chunks(2).map(|f| f[0]).skip(2000).take(12000).collect();
                l.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f32 / 0.25
            };
            let (fa, fb) = (zc(&a), zc(&b));
            let (pa, pb) = (profile(&a), profile(&b));
            println!(
                "{tag}: engine {fa:.1} Hz csound {fb:.1} Hz, level {:.2} vs {:.2} dB",
                pa[0], pb[0]
            );
            // cell note 60 is MIDI 59 (B3): 220 Hz × 2^(2/12)
            assert!(
                (fa - 246.9).abs() < 3.0 && (fb - fa).abs() < 3.0,
                "{tag}: pitch {fa} / {fb}"
            );
            assert!(
                (pa[0] - pb[0]).abs() < 1.0,
                "{tag}: level {} / {}",
                pa[0],
                pb[0]
            );
        }
        std::fs::remove_dir_all(dir).ok();
    }
}
