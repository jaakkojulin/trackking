//! A single sounding voice. All per-instrument DSP lives here; no allocation.

use std::f32::consts::{FRAC_PI_4, PI, SQRT_2, TAU};

use crate::instrument::drum::Drum;
use crate::instrument::envelope::Env;
use crate::instrument::{
    Analog, FM_OPS, FilterType, Fm, Instrument, InstrumentKind, LoopMode, MAX_UNISON, SUBHARMS,
    SampleInst, Wave, fm_route, midi_to_hz,
};

pub const BLOCK: usize = 64;
const SUB: usize = 16;
/// Corner of the one-pole that smooths LFO → amplitude, so a square gate doesn't click.
pub const AMP_LFO_SMOOTH_HZ: f32 = 150.0;
/// Chorus delay-line length per channel: holds the longest sweep (5.35 ms) at 96 kHz.
const CHORUS_LEN: usize = 1024;
/// Chorus sweep, as on the Juno: centre delay and swing, in milliseconds.
pub const CHORUS_CENTRE_MS: f32 = 3.5;
pub const CHORUS_SWING_MS: f32 = 1.85;

/// Stereo chorus delay lines; zeroed with the voice, never reallocated.
#[derive(Clone)]
struct ChorusBuf([[f32; CHORUS_LEN]; 2]);

impl Default for ChorusBuf {
    fn default() -> Self {
        ChorusBuf([[0.0; CHORUS_LEN]; 2])
    }
}
/// Radians of phase modulation at modulator level 1.0.
const FM_INDEX: f32 = 5.0;

#[derive(Clone, Default)]
pub struct Voice {
    pub active: bool,
    /// 1-based instrument number
    pub inst: u8,
    /// tracker channel, or usize::MAX for live notes
    pub channel: usize,
    pub live_key: u32,
    /// true while this is the voice a tracker channel is currently controlling
    pub foreground: bool,
    pub age: u64,
    /// MIDI pitch including slides/vibrato (set by the sequencer)
    pub pitch: f32,
    pub velocity: f32,
    pub released: bool,
    /// tracker-side gain (cell vol × channel vol × global) and pan, applied with ramps
    pub gain: f32,
    pub pan: f32,
    /// Bitcrusher: held sample per channel and the resampling accumulator
    crush_hold: [f32; 2],
    crush_acc: f32,
    /// Frames of silence before the voice starts sounding (swing's fraction of a tick)
    pub wait: u32,
    /// Glide: semitones still to slide (added to `pitch`) and the slide speed in semitones/s.
    pub glide: f32,
    pub glide_rate: f32,
    /// Filter cutoff offset in octaves from the Zxx effect.
    pub cutoff_oct: f32,
    pub cur_l: f32,
    pub cur_r: f32,
    /// de-click fade-out in progress
    pub killing: bool,
    kill_level: f32,
    /// MIDI note sent for MidiOut instruments: (channel, note)
    pub midi_note: Option<(u8, u8)>,
    amp: Env,
    fenv: Env,
    op_env: [Env; FM_OPS],
    // sample state
    pub pos: f64,
    backwards: bool,
    // analog state
    phase1: [f32; MAX_UNISON],
    phase2: [f32; MAX_UNISON],
    phase_sub: f32,
    /// subharmonic phases per unison voice
    phase_subh: [[f32; SUBHARMS]; MAX_UNISON],
    noise: u32,
    /// filter state per channel (L, R) and stage: [ic1, ic2]
    filt: [[[f32; 2]; 2]; 2],
    /// LFO phase, 0..1 (the engine sets it at note start when the LFO doesn't retrigger)
    pub lfo_phase: f32,
    /// sample & hold level and its generator
    lfo_held: f32,
    lfo_rng: u32,
    /// smoothed LFO → amplitude gain
    lfo_gain: f32,
    /// Length of a pattern row in seconds, for tempo-synced LFOs (set by the engine)
    pub row_secs: f32,
    time: f32,
    /// phaser all-pass states per channel, feedback memory, sweep phase
    phaser: [[f32; 6]; 2],
    phaser_fb: [f32; 2],
    phaser_phase: f32,
    /// one-pole high-pass state per channel: (last input, last output)
    hp: [(f32, f32); 2],
    chorus: ChorusBuf,
    chorus_pos: usize,
    chorus_phase: f32,
    // fm state
    fm_phase: [f32; FM_OPS],
    fb: [f32; 2],
    drum: DrumState,
}

/// The drum synth's running state.
#[derive(Clone, Default)]
struct DrumState {
    /// samples since the note started
    n: u64,
    /// sample at which a note-off arrived
    released_at: Option<u64>,
    body: [f32; 4],
    metal: [f32; 6],
    /// noise band-pass and metal high-pass filter states
    bp: [f32; 2],
    hp: [f32; 2],
    /// Zxx low-pass state (frozen while the filter is open)
    lp: [f32; 2],
    click_noise: u32,
}

#[inline]
fn poly_blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

#[inline]
fn xorshift(state: &mut u32) -> f32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    (x as f32 / u32::MAX as f32) * 2.0 - 1.0
}

#[inline]
fn osc(wave: Wave, t: f32, dt: f32, pw: f32, wt: (&[f32], f32), noise: &mut u32) -> f32 {
    match wave {
        Wave::Saw => 2.0 * t - 1.0 - poly_blep(t, dt),
        Wave::Square => {
            let mut v = if t < pw { 1.0 } else { -1.0 };
            v += poly_blep(t, dt);
            let t2 = t - pw + if t < pw { 1.0 } else { 0.0 };
            v -= poly_blep(t2, dt);
            v
        }
        Wave::Triangle => 4.0 * (t - 0.5).abs() - 1.0,
        Wave::Sine => (t * TAU).sin(),
        Wave::Noise => xorshift(noise),
        Wave::Table => crate::instrument::wavetable::read(wt.0, wt.1, t),
    }
}

#[inline]
fn wrap(p: &mut f32, inc: f32) {
    *p += inc;
    if *p >= 1.0 {
        *p -= p.floor();
    }
}

#[inline]
fn hermite(xm1: f32, x0: f32, x1: f32, x2: f32, t: f32) -> f32 {
    let c = (x1 - xm1) * 0.5;
    let v = x0 - x1;
    let w = c + v;
    let a = w + v + (x2 - x0) * 0.5;
    let b = w + a;
    (((a * t) - b) * t + c) * t + x0
}

/// Filter coefficients for one TPT state-variable stage: (a1, a2, a3, k).
type SvfCoef = (f32, f32, f32, f32);

/// One step of a Simper/TPT state-variable filter; returns (low, band, high).
#[inline]
fn svf(st: &mut [f32; 2], x: f32, (a1, a2, a3, k): SvfCoef) -> (f32, f32, f32) {
    let v3 = x - st[1];
    let v1 = a1 * st[0] + a2 * v3;
    let v2 = st[1] + a2 * st[0] + a3 * v3;
    st[0] = 2.0 * v1 - st[0];
    st[1] = 2.0 * v2 - st[1];
    (v2, v1, x - k * v1 - v2)
}

#[inline]
fn filter_sample(
    st: &mut [[f32; 2]; 2],
    mode: FilterType,
    x: f32,
    pre: SvfCoef,
    main: SvfCoef,
    f2_gain: f32,
) -> f32 {
    match mode {
        FilterType::Off => x,
        FilterType::LowPass => svf(&mut st[0], x, main).0,
        FilterType::HighPass => svf(&mut st[0], x, main).2,
        FilterType::BandPass => svf(&mut st[0], x, main).1 * main.3,
        FilterType::LowPass24 => {
            let y = svf(&mut st[0], x, pre).0;
            svf(&mut st[1], y, main).0
        }
        // pre = first formant, main = second formant
        FilterType::Formant => {
            let f1 = svf(&mut st[0], x, pre).1 * pre.3;
            let f2 = svf(&mut st[1], x, main).1 * main.3;
            (f1 + f2 * f2_gain) * 1.4
        }
    }
}

/// First two formant frequencies (Hz) of the vowels A E I O U.
const FORMANTS: [(f32, f32); 5] = [
    (730.0, 1090.0),
    (530.0, 1840.0),
    (270.0, 2290.0),
    (570.0, 840.0),
    (300.0, 870.0),
];

/// Formants at a fractional vowel position, interpolated on a log-frequency scale.
fn formants(v: f32) -> (f32, f32) {
    let v = v.clamp(0.0, 4.0);
    let i = (v as usize).min(3);
    let t = v - i as f32;
    let (a, b) = (FORMANTS[i], FORMANTS[i + 1]);
    let lerp = |x: f32, y: f32| (x.ln() * (1.0 - t) + y.ln() * t).exp();
    (lerp(a.0, b.0), lerp(a.1, b.1))
}

impl Voice {
    pub fn start(
        &mut self,
        inst_no: u8,
        inst: &Instrument,
        channel: usize,
        pitch: f32,
        velocity: f32,
        age: u64,
    ) {
        let seed = self.noise;
        let row_secs = self.row_secs;
        *self = Voice::default();
        // 125 BPM at speed 6 until the engine says otherwise
        self.row_secs = if row_secs > 0.0 { row_secs } else { 0.12 };
        self.lfo_rng = 0x2545_F491 ^ (age as u32).wrapping_mul(2654435761);
        if self.lfo_rng == 0 {
            self.lfo_rng = 1;
        }
        self.lfo_held = xorshift(&mut self.lfo_rng);
        // the bitcrusher takes the first sample at once
        self.crush_acc = 1.0;
        self.noise = if seed == 0 {
            0x9E37_79B9 ^ (age as u32).wrapping_mul(2654435761)
        } else {
            seed
        };
        if self.noise == 0 {
            self.noise = 1;
        }
        self.active = true;
        self.inst = inst_no;
        self.channel = channel;
        self.age = age;
        self.pitch = pitch;
        self.velocity = velocity;
        self.foreground = true;
        self.gain = 1.0;
        self.amp.trigger();
        self.fenv.trigger();
        for e in &mut self.op_env {
            e.trigger();
        }
        if let InstrumentKind::Analog(a) = &inst.kind {
            // Spread unison start phases so stacked voices don't phase-cancel. Voice 0 starts
            // at zero so single sine/triangle oscillators (kicks, toms) begin without a click.
            for k in 0..MAX_UNISON {
                self.phase1[k] = (k as f32 * 0.379).fract();
                self.phase2[k] = (k as f32 * 0.613 + 0.25).fract();
                for (j, ph) in self.phase_subh[k].iter_mut().enumerate() {
                    *ph = self.phase1[k] / a.subharm_div[j].max(1) as f32;
                }
            }
            if a.sync {
                self.phase2 = self.phase1;
            }
        }
    }

    pub fn release(&mut self) {
        self.released = true;
        self.amp.release();
        self.fenv.release();
        for e in &mut self.op_env {
            e.release();
        }
    }

    /// Fast fade to silence (note cut / voice stealing).
    pub fn kill(&mut self) {
        if !self.killing {
            self.killing = true;
            self.kill_level = 1.0;
        }
    }

    /// Render into stereo buffers (overwrites). Returns false when the voice has finished.
    /// Starts a slide from `from` semitones away towards the note, taking `secs`.
    pub fn glide_from(&mut self, from: f32, secs: f32) {
        self.glide = if secs > 0.0 { from } else { 0.0 };
        self.glide_rate = self.glide.abs() / secs.max(1e-4);
    }

    /// The pitch this block sounds at: the note plus what remains of a glide.
    pub fn sounding_pitch(&self) -> f32 {
        self.pitch + self.glide
    }

    pub fn render(&mut self, inst: &Instrument, sr: f32, l: &mut [f32], r: &mut [f32]) -> bool {
        let n = l.len().min(BLOCK);
        // swing: silent until the note's true start, nothing moving
        let w = (self.wait as usize).min(n);
        if w > 0 {
            self.wait -= w as u32;
            l[..w].fill(0.0);
            r[..w].fill(0.0);
            if w == n {
                return true;
            }
            return self.render_sounding(inst, sr, &mut l[w..n], &mut r[w..n]);
        }
        self.render_sounding(inst, sr, l, r)
    }

    fn render_sounding(
        &mut self,
        inst: &Instrument,
        sr: f32,
        l: &mut [f32],
        r: &mut [f32],
    ) -> bool {
        let n = l.len().min(BLOCK);
        // glide: the whole block sounds at one pitch, then the slide moves on
        let note = self.pitch;
        self.pitch += self.glide;
        let alive = self.render_kind(inst, sr, n, l, r);
        self.pitch = note;
        if self.glide != 0.0 {
            let step = self.glide_rate * n as f32 / sr;
            self.glide = if self.glide.abs() <= step {
                0.0
            } else {
                self.glide - step * self.glide.signum()
            };
        }
        alive
    }

    fn render_kind(
        &mut self,
        inst: &Instrument,
        sr: f32,
        n: usize,
        l: &mut [f32],
        r: &mut [f32],
    ) -> bool {
        let alive = match &inst.kind {
            InstrumentKind::Sample(s) => self.render_sample(s, sr, &mut l[..n], &mut r[..n]),
            InstrumentKind::Analog(a) => self.render_analog(a, sr, &mut l[..n], &mut r[..n]),
            InstrumentKind::Fm(f) => {
                let ok = self.render_fm(f, sr, &mut l[..n]);
                r[..n].copy_from_slice(&l[..n]);
                ok
            }
            InstrumentKind::Drum(d) => {
                let ok = self.render_drum(d, sr, &mut l[..n]);
                r[..n].copy_from_slice(&l[..n]);
                ok
            }
            InstrumentKind::MidiOut(_) => {
                l[..n].fill(0.0);
                r[..n].fill(0.0);
                !self.released && !self.killing
            }
            InstrumentKind::Empty => false,
        };
        if let Some((step, rate)) = inst.crush(sr) {
            for i in 0..n {
                self.crush_acc += rate;
                if self.crush_acc >= 1.0 {
                    self.crush_acc -= 1.0;
                    self.crush_hold = [l[i], r[i]];
                }
                let q = |x: f32| {
                    if step > 0.0 {
                        (x / step).round() * step
                    } else {
                        x
                    }
                };
                l[i] = q(self.crush_hold[0]);
                r[i] = q(self.crush_hold[1]);
            }
        }
        if self.killing {
            let step = 1.0 / (0.004 * sr);
            for i in 0..n {
                self.kill_level = (self.kill_level - step).max(0.0);
                l[i] *= self.kill_level;
                r[i] *= self.kill_level;
            }
            if self.kill_level <= 0.0 {
                return false;
            }
        }
        alive
    }

    fn render_sample(&mut self, s: &SampleInst, sr: f32, l: &mut [f32], r: &mut [f32]) -> bool {
        let n = l.len();
        let frames = s.data.frames();
        if frames == 0 {
            return false;
        }
        let mut env = [0.0f32; BLOCK];
        let env_alive = self.amp.process(&s.env, sr, &mut env[..n]);
        let ratio = s.data.rate as f64 / sr as f64
            * (((self.pitch - s.base_note as f32) + s.finetune / 100.0) as f64 / 12.0).exp2();
        let ch = s.data.channels.max(1) as usize;
        let data = &s.data.data[..];
        let (ls, le) = match s.loop_mode {
            LoopMode::Off => (0usize, frames),
            _ => {
                let le = s.loop_end.clamp(1, frames);
                let ls = s.loop_start.min(le.saturating_sub(1));
                (ls, le)
            }
        };
        let looping = s.loop_mode != LoopMode::Off && le > ls + 1;
        let fetch = |i: isize, c: usize| -> f32 {
            if i < 0 || i as usize >= frames {
                0.0
            } else {
                data[i as usize * ch + c.min(ch - 1)]
            }
        };
        let mut ended = false;
        for i in 0..n {
            if ended {
                l[i] = 0.0;
                r[i] = 0.0;
                continue;
            }
            let ip = self.pos.floor() as isize;
            let t = (self.pos - ip as f64) as f32;
            let vl = hermite(
                fetch(ip - 1, 0),
                fetch(ip, 0),
                fetch(ip + 1, 0),
                fetch(ip + 2, 0),
                t,
            );
            let vr = if ch > 1 {
                hermite(
                    fetch(ip - 1, 1),
                    fetch(ip, 1),
                    fetch(ip + 1, 1),
                    fetch(ip + 2, 1),
                    t,
                )
            } else {
                vl
            };
            l[i] = vl * env[i];
            r[i] = vr * env[i];
            if self.backwards {
                self.pos -= ratio;
                if self.pos < ls as f64 {
                    self.pos = 2.0 * ls as f64 - self.pos;
                    self.backwards = false;
                }
            } else {
                self.pos += ratio;
                if looping && self.pos >= le as f64 {
                    match s.loop_mode {
                        LoopMode::PingPong => {
                            self.pos = 2.0 * le as f64 - self.pos - 1.0;
                            self.backwards = true;
                        }
                        _ => {
                            let len = (le - ls) as f64;
                            while self.pos >= le as f64 {
                                self.pos -= len;
                            }
                        }
                    }
                } else if !looping && self.pos >= frames as f64 {
                    ended = true;
                }
            }
        }
        env_alive && !ended
    }

    fn render_analog(&mut self, a: &Analog, sr: f32, l: &mut [f32], r: &mut [f32]) -> bool {
        let n = l.len();
        let mut env = [0.0f32; BLOCK];
        let mut fenv = [0.0f32; BLOCK];
        let alive = self.amp.process(&a.amp_env, sr, &mut env[..n]);
        self.fenv.process(&a.filter_env, sr, &mut fenv[..n]);
        let vel = 1.0 - a.vel_sens + a.vel_sens * self.velocity;
        let drive = 1.0 + a.drive * 6.0;
        let wt_bank = crate::instrument::wavetable::bank(a.wavetable);
        let drive_norm = 1.0 / drive.tanh().max(0.1);
        let nyq = sr * 0.45;

        // Unison layout: symmetric detune offsets and constant-power pan positions.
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

        let phase_on = a.phaser > 0.0;
        let chorus_on = a.chorus > 0.0;
        let chorus_mix = a.chorus.min(1.0);
        let hp_on = a.hpf > 20.5;
        let hp_a = 1.0 / (1.0 + TAU * a.hpf.min(nyq) / sr);
        // cross-mod index: osc2 swings osc1's frequency by up to ±4× at full depth
        let xmod = a.cross_mod.clamp(0.0, 1.0) * 4.0;
        let ring = a.ring.clamp(0.0, 1.0);
        // subharmonics in use: (index, divisor, level)
        let mut subh = [(0usize, 1.0f32, 0.0f32); SUBHARMS];
        let mut n_subh = 0;
        if a.osc1 != Wave::Noise {
            for j in 0..SUBHARMS {
                if a.subharm[j] > 0.0 {
                    subh[n_subh] = (j, a.subharm_div[j].max(1) as f32, a.subharm[j]);
                    n_subh += 1;
                }
            }
        }
        let lfo_hz = a.lfo_hz(self.row_secs);
        let amp_lfo = a.lfo_amp.clamp(0.0, 1.0);
        // one-pole smoothing of the LFO → amplitude gain (Csound's `tone` at 150 Hz)
        let (g1, g2) = {
            let b = 2.0 - (TAU * AMP_LFO_SMOOTH_HZ / sr).cos();
            let c2 = b - (b * b - 1.0).sqrt();
            (1.0 - c2, c2)
        };
        let mut i = 0;
        while i < n {
            let end = (i + SUB).min(n);
            // phaser all-pass coefficients for this sub-block: quadrature sweeps, 250 Hz–3.5 kHz
            let mut ap = [0.0f32; 2];
            if phase_on {
                for (c, coefficient) in ap.iter_mut().enumerate() {
                    let s = ((self.phaser_phase + c as f32 * 0.25) * TAU).sin() * 0.5 + 0.5;
                    let f = (250.0 * (s * 3.8).exp2()).min(nyq);
                    let t = (PI * f / sr).tan();
                    *coefficient = (t - 1.0) / (t + 1.0);
                }
                wrap(
                    &mut self.phaser_phase,
                    a.phaser_rate * (end - i) as f32 / sr,
                );
            }
            // chorus delays for this sub-block: a triangle sweep, the right side inverted
            let mut cd = [0.0f32; 2];
            if chorus_on {
                for (c, d) in cd.iter_mut().enumerate() {
                    let ph = (self.chorus_phase + c as f32 * 0.5).fract();
                    let tri = 1.0 - 4.0 * (ph - 0.5).abs();
                    *d = (CHORUS_CENTRE_MS + CHORUS_SWING_MS * tri) * sr / 1000.0;
                }
                wrap(
                    &mut self.chorus_phase,
                    a.chorus_rate * (end - i) as f32 / sr,
                );
            }
            // control-rate values for this sub-block
            let mut lfo = a.lfo_shape.value(self.lfo_phase, self.lfo_held);
            if a.lfo_delay > 0.0 {
                lfo *= (self.time / a.lfo_delay).min(1.0);
            }
            self.lfo_phase += lfo_hz * (end - i) as f32 / sr;
            if self.lfo_phase >= 1.0 {
                self.lfo_phase -= self.lfo_phase.floor();
                self.lfo_held = xorshift(&mut self.lfo_rng);
            }
            let amp_target = 1.0 - amp_lfo * (1.0 - lfo) * 0.5;
            let pitch_env = a.pitch_env_amount * (-self.time / a.pitch_env_decay.max(0.001)).exp();
            let noise_gain = if a.noise_decay > 0.0 {
                a.noise_level
                    * (-crate::instrument::drum::DECAY_60DB * self.time / a.noise_decay).exp()
            } else {
                a.noise_level
            };
            let pitch = self.pitch + pitch_env + lfo * a.lfo_pitch;
            let p2 = pitch + a.osc2_semi + a.osc2_detune / 100.0 + a.osc2_env * fenv[i];
            let mut dt1 = [0.0f32; MAX_UNISON];
            let mut dt2 = [0.0f32; MAX_UNISON];
            for k in 0..uni {
                dt1[k] = (midi_to_hz(pitch + det[k]) / sr).min(0.49);
                dt2[k] = (midi_to_hz(p2 + det[k]) / sr).min(0.49);
            }
            let dt_sub = dt1[0] * 0.5;
            let pw = (a.pulse_width + lfo * a.lfo_pw).clamp(0.05, 0.95);
            let wt = (
                wt_bank,
                (a.wt_pos + a.wt_env * fenv[i] + a.wt_lfo * lfo).clamp(0.0, 1.0),
            );
            let modulation = a.filter_env_amount * fenv[i] + lfo * a.lfo_cutoff + self.cutoff_oct;
            let oct = modulation + a.key_track * (self.pitch - 60.0) / 12.0;
            let coef_at = |fc: f32, k: f32| {
                let g = (PI * fc.clamp(20.0, nyq) / sr).tan();
                let a1 = 1.0 / (1.0 + g * (g + k));
                (a1, g * a1, g * g * a1, k)
            };
            let mut f2_gain = 0.0;
            let (c_pre, c_main) = if a.filter == FilterType::Formant {
                // modulation moves through the vowels (one octave = one vowel); resonance narrows
                let (f1, f2) = formants(a.vowel + modulation);
                let k = 0.5 - 0.4 * a.resonance.clamp(0.0, 1.0);
                // pre-emphasis: oscillator harmonics fall with frequency, so lift the upper
                // formant or the vowels that differ mainly in F2 (A, E, I) blur together
                f2_gain = (f2 / 800.0).clamp(0.8, 3.0);
                (coef_at(f1, k), coef_at(f2, k))
            } else {
                let fc = a.cutoff * oct.exp2();
                let k_res = 2.0 - 1.98 * a.resonance.clamp(0.0, 1.0);
                // first stage of the 24 dB mode stays near-Butterworth; resonance lives in stage 2
                (coef_at(fc, std::f32::consts::SQRT_2), coef_at(fc, k_res))
            };
            for j in i..end {
                let (mut xl, mut xr) = (0.0f32, 0.0f32);
                for k in 0..uni {
                    let o2 = osc(a.osc2, self.phase2[k], dt2[k], pw, wt, &mut self.noise);
                    // cross-mod: osc2 bends osc1's rate (through zero at high depth)
                    let d1 = if xmod > 0.0 {
                        (dt1[k] * (1.0 + xmod * o2)).clamp(-0.49, 0.49)
                    } else {
                        dt1[k]
                    };
                    let mut o1 = osc(a.osc1, self.phase1[k], d1.abs(), pw, wt, &mut self.noise);
                    if ring > 0.0 {
                        // the SID's ring mod: osc1 flips sign with osc2's square
                        let sign = if self.phase2[k] < 0.5 { 1.0 } else { -1.0 };
                        o1 *= 1.0 - ring + ring * sign;
                    }
                    self.phase1[k] += d1;
                    let wrapped = self.phase1[k] >= 1.0;
                    if wrapped {
                        self.phase1[k] -= 1.0;
                    } else if self.phase1[k] < 0.0 {
                        self.phase1[k] += 1.0;
                    }
                    if a.sync && wrapped {
                        // hard sync: restart osc2 in step with osc1's cycle
                        self.phase2[k] = (self.phase1[k] * dt2[k] / dt1[k]).fract();
                    } else {
                        wrap(&mut self.phase2[k], dt2[k]);
                    }
                    let mut v = o1 * (1.0 - a.osc_mix) + o2 * a.osc_mix;
                    for &(j, div, level) in &subh[..n_subh] {
                        // divided from osc 1's (possibly cross-modulated) rate
                        let ph = &mut self.phase_subh[k][j];
                        let ds = d1 / div;
                        v += osc(a.osc1, *ph, ds.abs(), pw, wt, &mut self.noise) * level;
                        *ph += ds;
                        if *ph >= 1.0 {
                            *ph -= 1.0;
                        } else if *ph < 0.0 {
                            *ph += 1.0;
                        }
                    }
                    xl += v * gl[k];
                    xr += v * gr[k];
                }
                let sub = if self.phase_sub < 0.5 { 1.0 } else { -1.0 };
                wrap(&mut self.phase_sub, dt_sub);
                let mut common = sub * a.sub_level;
                if a.noise_level > 0.0 {
                    common += xorshift(&mut self.noise) * noise_gain;
                }
                xl += common;
                xr += common;
                if a.drive > 0.0 {
                    xl = (xl * drive).tanh() * drive_norm;
                    xr = (xr * drive).tanh() * drive_norm;
                }
                let yl = filter_sample(&mut self.filt[0], a.filter, xl, c_pre, c_main, f2_gain);
                let mut yl = yl;
                let mut yr = if stereo {
                    filter_sample(&mut self.filt[1], a.filter, xr, c_pre, c_main, f2_gain)
                } else {
                    yl
                };
                if hp_on {
                    for (c, y) in [&mut yl, &mut yr].into_iter().enumerate() {
                        let (px, py) = self.hp[c];
                        let o = hp_a * (py + *y - px);
                        self.hp[c] = (*y, o);
                        *y = o;
                    }
                }
                if phase_on {
                    let d = a.phaser.min(1.0);
                    for (c, y) in [&mut yl, &mut yr].into_iter().enumerate() {
                        let mut x = *y + self.phaser_fb[c] * 0.45 * d;
                        for z in self.phaser[c].iter_mut() {
                            let o = ap[c] * x + *z;
                            *z = x - ap[c] * o;
                            x = o;
                        }
                        self.phaser_fb[c] = x;
                        *y = *y * (1.0 - 0.5 * d) + x * 0.5 * d;
                    }
                }
                if chorus_on {
                    let pos = self.chorus_pos;
                    for (c, y) in [&mut yl, &mut yr].into_iter().enumerate() {
                        let buf = &mut self.chorus.0[c];
                        buf[pos] = *y;
                        // linear interpolation `cd` samples back
                        let back = pos as f32 + CHORUS_LEN as f32 - cd[c];
                        let i0 = back.floor();
                        let t = back - i0;
                        let i0 = i0 as usize % CHORUS_LEN;
                        let wet = buf[i0] + (buf[(i0 + 1) % CHORUS_LEN] - buf[i0]) * t;
                        *y = *y * (1.0 - 0.5 * chorus_mix) + wet * 0.5 * chorus_mix;
                    }
                    self.chorus_pos = (pos + 1) % CHORUS_LEN;
                }
                let mut amp = env[j] * vel * 0.5;
                if amp_lfo > 0.0 {
                    self.lfo_gain = g1 * amp_target + g2 * self.lfo_gain;
                    amp *= self.lfo_gain;
                }
                l[j] = yl * amp;
                r[j] = yr * amp;
            }
            self.time += (end - i) as f32 / sr;
            i = end;
        }
        if self.filt.iter().flatten().flatten().any(|v| !v.is_finite())
            || self.phaser.iter().flatten().any(|v| !v.is_finite())
        {
            self.filt = Default::default();
            self.phaser = Default::default();
            self.phaser_fb = [0.0; 2];
        }
        if self
            .hp
            .iter()
            .any(|(x, y)| !x.is_finite() || !y.is_finite())
        {
            self.hp = [(0.0, 0.0); 2];
        }
        alive
    }

    fn render_drum(&mut self, d: &Drum, sr: f32, out: &mut [f32]) -> bool {
        use crate::instrument::drum::{CLICK_TAU, DECAY_60DB, METAL_RATIOS};
        let nyq = sr * 0.45;
        let coef = |fc: f32, k: f32| -> SvfCoef {
            let g = (PI * fc.clamp(20.0, nyq) / sr).tan();
            let a1 = 1.0 / (1.0 + g * (g + k));
            (a1, g * a1, g * g * a1, k)
        };
        let bp = coef(d.noise_freq, d.noise_k());
        let hp = coef(d.metal_hpf, std::f32::consts::SQRT_2);
        let lp = crate::instrument::drum::drum_z_cutoff(self.cutoff_oct)
            .map(|fc| coef(fc, std::f32::consts::SQRT_2));
        let vel = 1.0 - d.vel_sens + d.vel_sens * self.velocity;
        let drive = 1.0 + d.drive * 4.0;
        let drive_norm = 1.0 / drive.tanh();
        let st = &mut self.drum;
        if st.click_noise == 0 {
            st.click_noise = self.noise.rotate_left(16) | 1;
        }
        if self.released && st.released_at.is_none() {
            st.released_at = Some(st.n);
        }
        let rate = |decay: f32| DECAY_60DB / (decay.max(0.001) * sr);
        let body_rate = d.modes.map(|m| rate(m.decay));
        let (noise_rate, metal_rate) = (rate(d.noise_decay), rate(d.metal_decay));
        let click_rate = 1.0 / (CLICK_TAU * sr);
        let choke_rate = if d.choke > 0.0 { rate(d.choke) } else { 0.0 };
        let metal_inc = METAL_RATIOS.map(|r| (d.metal_freq * r / sr).min(0.49));
        let mut i = 0;
        while i < out.len() {
            let end = (i + SUB).min(out.len());
            // the body's pitch, at control rate
            let t = st.n as f32 / sr;
            let bend = d.bend * (-t / d.bend_decay.max(0.001)).exp();
            let f = d.tone * ((d.key_track * (self.pitch - 60.0) + bend) / 12.0).exp2();
            let inc = d.modes.map(|m| (f * m.ratio / sr).min(0.49));
            for y in &mut out[i..end] {
                let k = st.n as f32;
                let mut v = 0.0;
                for (m, mode) in d.modes.iter().enumerate() {
                    if mode.level > 0.0 {
                        v += (st.body[m] * TAU).sin() * mode.level * (-body_rate[m] * k).exp();
                        wrap(&mut st.body[m], inc[m]);
                    }
                }
                if d.noise > 0.0 {
                    let x = xorshift(&mut self.noise);
                    let b = svf(&mut st.bp, x, bp).1 * bp.3;
                    v += b * d.noise * (-noise_rate * k).exp();
                }
                if d.metal > 0.0 {
                    let mut m = 0.0;
                    for (p, &dt) in st.metal.iter_mut().zip(&metal_inc) {
                        m += osc(Wave::Square, *p, dt, 0.5, (&[], 0.0), &mut 0);
                        wrap(p, dt);
                    }
                    let h = svf(&mut st.hp, m / 6.0, hp).2;
                    v += h * d.metal * (-metal_rate * k).exp();
                }
                if d.click > 0.0 {
                    v += xorshift(&mut st.click_noise) * d.click * (-click_rate * k).exp();
                }
                if d.drive > 0.0 {
                    v = (v * drive).tanh() * drive_norm;
                }
                if let Some(r) = st.released_at
                    && choke_rate > 0.0
                {
                    v *= (-choke_rate * (k - r as f32).max(0.0)).exp();
                }
                if let Some(c) = lp {
                    v = svf(&mut st.lp, v, c).0;
                }
                *y = v * vel * 0.5;
                st.n += 1;
            }
            i = end;
        }
        // still audible: the loudest component's envelope above -80 dB
        let k = st.n as f32;
        let mut level: f32 = d
            .modes
            .iter()
            .zip(body_rate)
            .map(|(m, r)| m.level * (-r * k).exp())
            .fold(0.0, f32::max);
        level = level
            .max(d.noise * (-noise_rate * k).exp())
            .max(d.metal * (-metal_rate * k).exp())
            .max(d.click * (-click_rate * k).exp());
        if let Some(r) = st.released_at
            && choke_rate > 0.0
        {
            level *= (-choke_rate * (k - r as f32)).exp();
        }
        if st.bp.iter().chain(&st.hp).any(|x| !x.is_finite()) {
            st.bp = [0.0; 2];
            st.hp = [0.0; 2];
        }
        level > 1e-4
    }

    fn render_fm(&mut self, f: &Fm, sr: f32, out: &mut [f32]) -> bool {
        let n = out.len();
        let route = fm_route(f.algorithm);
        let mut envs = [[0.0f32; BLOCK]; FM_OPS];
        let mut alive = false;
        for &k in route.order {
            let a = self.op_env[k].process(&f.ops[k].env, sr, &mut envs[k][..n]);
            if route.is_carrier(k) && a {
                alive = true;
            }
        }
        let base = midi_to_hz(self.pitch);
        let mut inc = [0.0f32; FM_OPS];
        let mut lvl = [0.0f32; FM_OPS];
        // each operator's modulators, as a short list
        let mut mods = [[0usize; FM_OPS]; FM_OPS];
        let mut n_mods = [0usize; FM_OPS];
        for &k in route.order {
            let op = &f.ops[k];
            inc[k] = (base * op.ratio * (op.detune / 1200.0).exp2() / sr).min(0.49);
            lvl[k] = op.level * (1.0 - op.vel_sens + op.vel_sens * self.velocity);
            for j in route.modulators(k) {
                mods[k][n_mods[k]] = j;
                n_mods[k] += 1;
            }
        }
        let norm = 1.0 / (route.carrier_count() as f32).sqrt();
        let fb_amt = f.feedback * PI;
        for i in 0..n {
            let mut o = [0.0f32; FM_OPS];
            let mut y = 0.0;
            for &k in route.order {
                let mut m = 0.0;
                for &j in &mods[k][..n_mods[k]] {
                    m += o[j];
                }
                m *= FM_INDEX;
                if k == route.fb_to {
                    m += fb_amt * (self.fb[0] + self.fb[1]) * 0.5;
                }
                o[k] = (self.fm_phase[k] * TAU + m).sin() * lvl[k] * envs[k][i];
                if route.is_carrier(k) {
                    y += o[k];
                }
            }
            self.fb[1] = self.fb[0];
            self.fb[0] = o[route.fb_from];
            out[i] = y * norm * 0.5;
            for &k in route.order {
                wrap(&mut self.fm_phase[k], inc[k]);
            }
        }
        alive
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instrument::presets;
    use crate::instrument::{Adsr, Analog};

    /// RMS of a mono-summed analog voice over consecutive windows of `win` seconds.
    fn window_rms(inst: &Instrument, row_secs: f32, win: f32, count: usize) -> Vec<f32> {
        let sr = 48000.0;
        let mut v = Voice {
            row_secs,
            ..Voice::default()
        };
        v.start(1, inst, 0, 60.0, 1.0, 1);
        let per = (win * sr) as usize;
        let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
        let mut out = Vec::new();
        let (mut sum, mut got) = (0.0f32, 0usize);
        while out.len() < count {
            v.render(inst, sr, &mut l, &mut r);
            for x in l {
                sum += x * x;
                got += 1;
                if got == per {
                    out.push((sum / per as f32).sqrt());
                    (sum, got) = (0.0, 0);
                }
            }
        }
        out.truncate(count);
        out
    }

    #[test]
    fn bitcrusher_holds_and_quantizes() {
        let sr = 48000.0;
        let inst = Instrument {
            crush_bits: 3,
            crush_rate: 4000.0,
            ..presets::analog_lead()
        };
        let mut v = Voice::default();
        v.start(1, &inst, 0, 60.0, 1.0, 1);
        let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
        let mut out = Vec::new();
        for _ in 0..40 {
            v.render(&inst, sr, &mut l, &mut r);
            out.extend_from_slice(&l);
        }
        let step = 2.0 / 8.0;
        assert!(
            out.iter()
                .all(|x| ((x / step).round() * step - x).abs() < 1e-6)
        );
        assert!(out.iter().any(|x| *x != 0.0), "audible");
        // 48 kHz held at 4 kHz: values change at most every 12 samples
        let changes: Vec<usize> = (1..out.len()).filter(|&i| out[i] != out[i - 1]).collect();
        assert!(changes.windows(2).all(|w| w[1] - w[0] >= 12), "{changes:?}");
        // defaults leave the sound alone
        assert!(presets::analog_pad().crush(sr).is_none());
    }

    #[test]
    fn zxx_closes_a_low_pass_on_drums() {
        let sr = 48000.0;
        let inst = crate::instrument::house::clap();
        assert!(matches!(inst.kind, InstrumentKind::Drum(_)));
        let render = |oct: f32| {
            let mut v = Voice::default();
            v.start(1, &inst, 0, 60.0, 1.0, 1);
            v.cutoff_oct = oct;
            let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
            let mut out = Vec::new();
            for _ in 0..60 {
                v.render(&inst, sr, &mut l, &mut r);
                out.extend_from_slice(&l);
            }
            out
        };
        // energy, and energy of the first difference (weighted towards the highs)
        let measure = |x: &[f32]| {
            let e: f32 = x.iter().map(|v| v * v).sum();
            let h: f32 = x.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
            (e, h)
        };
        let open = render(0.0);
        let mut plain = Voice::default();
        plain.start(1, &inst, 0, 60.0, 1.0, 1);
        let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
        let mut reference = Vec::new();
        for _ in 0..60 {
            plain.render(&inst, sr, &mut l, &mut r);
            reference.extend_from_slice(&l);
        }
        assert_eq!(open, reference, "Z40 leaves a drum alone");
        let (eo, ho) = measure(&open);
        let (eh, hh) = measure(&render(-2.0));
        let (ec, hc) = measure(&render(-4.0));
        assert!(hh < ho * 0.5 && hc < hh * 0.1, "highs: {ho} {hh} {hc}");
        assert!(ec < eh && eh < eo && ec > 0.0, "level: {eo} {eh} {ec}");
    }

    #[test]
    fn synced_square_lfo_gates_on_the_row_grid() {
        let gate = |sync: u8| {
            let a = Analog {
                lfo_shape: crate::instrument::LfoShape::Square,
                lfo_sync: sync,
                lfo_amp: 1.0,
                amp_env: Adsr::new(0.001, 0.1, 1.0, 0.1),
                ..Default::default()
            };
            Instrument::new("gate", InstrumentKind::Analog(a))
        };
        // 1/8 = two rows: open for the first row, shut for the second
        let w = window_rms(&gate(6), 0.1, 0.1, 6);
        for k in [0, 2, 4] {
            assert!(w[k] > 5.0 * w[k + 1], "row {k} {w:?}");
        }
        // at half the row length the gate runs twice as fast
        let w = window_rms(&gate(6), 0.05, 0.05, 4);
        assert!(w[0] > 5.0 * w[1] && w[2] > 5.0 * w[3], "{w:?}");
        // unsynced it runs at lfo_rate (5 Hz): open for 0.1 s, then shut
        let w = window_rms(&gate(0), 0.5, 0.1, 2);
        assert!(w[0] > 5.0 * w[1], "{w:?}");
    }

    fn render_secs(inst: &Instrument, secs: f32) -> (f32, f32) {
        let sr = 48000.0;
        let mut v = Voice::default();
        v.start(1, inst, 0, 60.0, 1.0, 1);
        let mut l = [0.0; BLOCK];
        let mut r = [0.0; BLOCK];
        let mut peak = 0.0f32;
        let mut sum = 0.0f32;
        let blocks = (secs * sr / BLOCK as f32) as usize;
        for _ in 0..blocks {
            v.render(inst, sr, &mut l, &mut r);
            for s in l {
                assert!(s.is_finite());
                peak = peak.max(s.abs());
                sum += s * s;
            }
        }
        (peak, (sum / (blocks * BLOCK) as f32).sqrt())
    }

    #[test]
    fn all_fm_algorithms_bounded_and_audible() {
        for alg in 0..crate::instrument::FM_ALGORITHMS.len() as u8 {
            let mut inst = presets::fm_bell();
            if let InstrumentKind::Fm(f) = &mut inst.kind {
                f.algorithm = alg;
                f.feedback = 0.8;
            }
            let (peak, rms) = render_secs(&inst, 0.3);
            assert!(peak < 2.0, "alg {alg} peak {peak}");
            assert!(rms > 0.001, "alg {alg} silent");
        }
    }

    /// Brightness = RMS of first difference / RMS (rises with high-frequency content).
    fn brightness(inst: &Instrument, vel: f32, from: f32, len: f32) -> f32 {
        let sr = 48000.0;
        let mut v = Voice::default();
        v.start(1, inst, 0, 60.0, vel, 1);
        let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
        let (mut e, mut d, mut prev) = (0.0f32, 0.0f32, 0.0f32);
        let start = (from * sr) as usize / BLOCK;
        let end = ((from + len) * sr) as usize / BLOCK;
        for b in 0..end {
            v.render(inst, sr, &mut l, &mut r);
            if b >= start {
                for s in l {
                    e += s * s;
                    d += (s - prev) * (s - prev);
                    prev = s;
                }
            } else {
                prev = l[BLOCK - 1];
            }
        }
        (d / e.max(1e-12)).sqrt()
    }

    #[test]
    fn dx_piano_brightness_follows_velocity_and_decays() {
        let p = presets::dx_piano();
        let soft = brightness(&p, 0.3, 0.0, 0.05);
        let hard = brightness(&p, 1.0, 0.0, 0.05);
        let late = brightness(&p, 1.0, 1.0, 0.2);
        println!("dx piano brightness: soft {soft:.3} hard {hard:.3} hard@1s {late:.3}");
        assert!(
            hard > soft * 1.3,
            "velocity should brighten: {soft} vs {hard}"
        );
        assert!(
            late < hard * 0.6,
            "tone should mellow as it rings: {hard} vs {late}"
        );
    }

    /// The formant filter must actually change timbre between vowels: "I" (F2 ≈ 2.3 kHz) is
    /// much brighter than "O" (F2 ≈ 840 Hz) on the same note.
    #[test]
    fn formant_vowels_differ() {
        let brightness_at = |vowel: f32| {
            let mut inst = crate::instrument::factory::robot_voice();
            if let InstrumentKind::Analog(a) = &mut inst.kind {
                a.vowel = vowel;
            }
            let mut v = Voice::default();
            v.start(1, &inst, 0, 48.0, 0.8, 1);
            let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
            let (mut diff, mut energy, mut prev) = (0.0f32, 0.0f32, 0.0f32);
            for _ in 0..200 {
                v.render(&inst, 48000.0, &mut l, &mut r);
                for &x in &l {
                    diff += (x - prev) * (x - prev);
                    energy += x * x;
                    prev = x;
                }
            }
            assert!(energy > 1.0, "vowel {vowel} is silent");
            diff / energy
        };
        let (i, o) = (brightness_at(2.0), brightness_at(3.0));
        println!("brightness I {i:.4} O {o:.4}");
        assert!(i > o * 2.0, "I {i} should be much brighter than O {o}");
    }

    /// Renders ~0.5 s of a low sine patch (65 Hz) with the given tweak; returns
    /// (brightness = mean squared slope / energy, total energy).
    fn analog_probe(tweak: impl Fn(&mut Analog)) -> (f32, f32) {
        let mut a = Analog {
            osc1: crate::instrument::Wave::Sine,
            osc2: crate::instrument::Wave::Sine,
            osc_mix: 0.0,
            osc2_semi: 7.0,
            filter: crate::instrument::FilterType::Off,
            amp_env: crate::instrument::Adsr::new(0.001, 0.1, 1.0, 0.1),
            ..Default::default()
        };
        tweak(&mut a);
        let inst = Instrument {
            kind: InstrumentKind::Analog(a),
            ..Default::default()
        };
        let mut v = Voice::default();
        v.start(1, &inst, 0, 36.0, 1.0, 1);
        let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
        let (mut diff, mut energy, mut prev) = (0.0f32, 0.0f32, 0.0);
        for _ in 0..200 {
            v.render(&inst, 48000.0, &mut l, &mut r);
            for &x in &l {
                assert!(x.is_finite() && x.abs() < 4.0);
                diff += (x - prev) * (x - prev);
                energy += x * x;
                prev = x;
            }
        }
        assert!(energy > 0.1, "silent");
        (diff / energy, energy)
    }

    #[test]
    fn cross_mod_adds_partials_and_high_pass_removes_lows() {
        let (plain, plain_e) = analog_probe(|_| {});
        let (xmod, _) = analog_probe(|a| a.cross_mod = 0.6);
        let (_, hp_e) = analog_probe(|a| a.hpf = 400.0);
        println!("brightness plain {plain:.5} xmod {xmod:.5}; energy {plain_e:.1} hp {hp_e:.1}");
        assert!(xmod > plain * 2.5, "cross-mod should add bright sidebands");
        assert!(
            hp_e < plain_e * 0.1,
            "a 400 Hz high-pass should cut a 65 Hz sine"
        );
    }

    /// A subharmonic at divisor 3 puts a partial at a third of the note's frequency, and the
    /// wave repeats every three of the note's periods.
    #[test]
    fn subharmonic_divides_the_frequency() {
        let render = |level: f32| {
            let inst = Instrument {
                kind: InstrumentKind::Analog(Analog {
                    osc1: crate::instrument::Wave::Sine,
                    osc_mix: 0.0,
                    filter: crate::instrument::FilterType::Off,
                    amp_env: crate::instrument::Adsr::new(0.001, 0.1, 1.0, 0.1),
                    subharm_div: [3, 2, 2, 2],
                    subharm: [level, 0.0, 0.0, 0.0],
                    ..Default::default()
                }),
                ..Default::default()
            };
            let mut v = Voice::default();
            // A2, 110 Hz: the third subharmonic is at 36.67 Hz
            v.start(1, &inst, 0, 45.0, 1.0, 1);
            let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
            let mut out = Vec::new();
            for _ in 0..1500 {
                v.render(&inst, 48000.0, &mut l, &mut r);
                out.extend_from_slice(&l);
            }
            out
        };
        // magnitude of one frequency over the second half (past the attack)
        let mag = |x: &[f32], f: f32| {
            let x = &x[x.len() / 2..];
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (i, &s) in x.iter().enumerate() {
                let w = std::f64::consts::TAU * f as f64 * i as f64 / 48000.0;
                re += s as f64 * w.cos();
                im += s as f64 * w.sin();
            }
            (re * re + im * im).sqrt() / x.len() as f64
        };
        let f = 110.0f32;
        let plain = render(0.0);
        let with = render(1.0);
        let (p3, w3, w1) = (mag(&plain, f / 3.0), mag(&with, f / 3.0), mag(&with, f));
        println!("f/3 without {p3:.4}, with {w3:.4}; f {w1:.4}");
        assert!(p3 < 0.01 && w3 > 0.2, "no partial at f/3");
        assert!(w1 > 0.2, "the main tone stays");
        // locked: the sum repeats after three periods of the main tone
        let period3 = (3.0 * 48000.0 / f).round() as usize;
        let a = &with[48000..48000 + 2000];
        let b = &with[48000 + period3..48000 + period3 + 2000];
        let err: f32 = a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f32>() / 2000.0;
        assert!(err < 0.02, "not periodic over three cycles: {err}");
    }
}
