//! Send effects: tempo-synced stereo ping-pong delay and a Freeverb-style reverb.
//! All buffers are allocated up front (in `new`), never in `process`.

use serde::{Deserialize, Serialize};

/// Song-level effect settings. Instruments feed them through their send levels.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct FxSettings {
    /// Delay time in pattern rows (follows tempo and speed).
    pub delay_rows: f32,
    /// 0..0.95
    pub delay_feedback: f32,
    /// 0 = dark (dub), 1 = bright
    pub delay_tone: f32,
    /// Return level of the delay.
    pub delay_level: f32,
    /// 0..1 room size
    pub reverb_size: f32,
    /// 0..1 high-frequency damping
    pub reverb_damp: f32,
    /// Return level of the reverb.
    pub reverb_level: f32,
    /// Sidechain duck: each note of this instrument (1-based, 0 = off) lowers instruments with a
    /// "Duck" amount, which then recover over `duck_release` seconds.
    pub duck_source: u8,
    pub duck_release: f32,
}

/// Rise time of the duck envelope, in seconds.
pub const DUCK_ATTACK: f32 = 0.005;

/// The duck envelope (0..1) `t` seconds after a trigger that found it at `from`: a short rise to
/// full, then a smooth return to zero over `release` seconds.
pub fn duck_env(t: f32, from: f32, release: f32) -> f32 {
    if t < DUCK_ATTACK {
        from + (1.0 - from) * t / DUCK_ATTACK
    } else {
        let u = (t - DUCK_ATTACK) / release.max(0.01);
        if u < 1.0 { (1.0 - u) * (1.0 - u) } else { 0.0 }
    }
}

impl Default for FxSettings {
    fn default() -> Self {
        FxSettings {
            delay_rows: 3.0,
            delay_feedback: 0.4,
            delay_tone: 0.6,
            delay_level: 0.8,
            reverb_size: 0.7,
            reverb_damp: 0.4,
            reverb_level: 0.8,
            duck_source: 0,
            duck_release: 0.3,
        }
    }
}

/// Longest delay the buffer can hold, in seconds.
const MAX_DELAY_SECS: f32 = 4.0;

pub struct Delay {
    buf: [Vec<f32>; 2],
    pos: usize,
    lp: [f32; 2],
}

impl Delay {
    pub fn new(sr: f32) -> Self {
        let len = (sr * MAX_DELAY_SECS) as usize + 1;
        Delay {
            buf: [vec![0.0; len], vec![0.0; len]],
            pos: 0,
            lp: [0.0; 2],
        }
    }

    /// Ping-pong: the left input echoes right, then left, and so on. Adds output into `out`.
    pub fn process(
        &mut self,
        fx: &FxSettings,
        delay_samples: f32,
        inp: (&[f32], &[f32]),
        out: (&mut [f32], &mut [f32]),
    ) {
        let len = self.buf[0].len();
        let d = (delay_samples as usize).clamp(1, len - 1);
        let fb = fx.delay_feedback.clamp(0.0, 0.95);
        // one-pole low-pass in the feedback path
        let a = 0.05 + 0.95 * fx.delay_tone.clamp(0.0, 1.0);
        let lvl = fx.delay_level;
        for i in 0..inp.0.len() {
            let rd = (self.pos + len - d) % len;
            let (yl, yr) = (self.buf[0][rd], self.buf[1][rd]);
            self.lp[0] += a * (yl - self.lp[0]);
            self.lp[1] += a * (yr - self.lp[1]);
            // cross-feed for ping-pong; mono-sum the input into the left side
            self.buf[0][self.pos] = (inp.0[i] + inp.1[i]) * 0.5 + self.lp[1] * fb;
            self.buf[1][self.pos] = self.lp[0] * fb;
            out.0[i] += yl * lvl;
            out.1[i] += yr * lvl;
            self.pos = (self.pos + 1) % len;
        }
        if !self.lp[0].is_finite() || !self.lp[1].is_finite() {
            self.clear();
        }
    }

    pub fn clear(&mut self) {
        for b in &mut self.buf {
            b.iter_mut().for_each(|x| *x = 0.0);
        }
        self.lp = [0.0; 2];
    }
}

struct Comb {
    buf: Vec<f32>,
    pos: usize,
    store: f32,
}

impl Comb {
    #[inline]
    fn tick(&mut self, x: f32, feedback: f32, damp: f32) -> f32 {
        let y = self.buf[self.pos];
        self.store = y * (1.0 - damp) + self.store * damp;
        self.buf[self.pos] = x + self.store * feedback;
        self.pos = (self.pos + 1) % self.buf.len();
        y
    }
}

struct Allpass {
    buf: Vec<f32>,
    pos: usize,
}

impl Allpass {
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let b = self.buf[self.pos];
        let y = b - x;
        self.buf[self.pos] = x + b * 0.5;
        self.pos = (self.pos + 1) % self.buf.len();
        y
    }
}

const COMBS: [usize; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
const ALLPASSES: [usize; 4] = [556, 441, 341, 225];
const STEREO_SPREAD: usize = 23;

/// Freeverb (Jezar's public-domain design), tuned for any sample rate.
pub struct Reverb {
    combs: [Vec<Comb>; 2],
    allpasses: [Vec<Allpass>; 2],
}

impl Reverb {
    pub fn new(sr: f32) -> Self {
        let scale = sr / 44100.0;
        let mk = |spread: usize| {
            let combs = COMBS
                .iter()
                .map(|&n| Comb {
                    buf: vec![0.0; (((n + spread) as f32) * scale) as usize + 1],
                    pos: 0,
                    store: 0.0,
                })
                .collect();
            let aps = ALLPASSES
                .iter()
                .map(|&n| Allpass {
                    buf: vec![0.0; (((n + spread) as f32) * scale) as usize + 1],
                    pos: 0,
                })
                .collect();
            (combs, aps)
        };
        let (cl, al) = mk(0);
        let (cr, ar) = mk(STEREO_SPREAD);
        Reverb {
            combs: [cl, cr],
            allpasses: [al, ar],
        }
    }

    /// Adds the wet signal into `out`.
    pub fn process(
        &mut self,
        fx: &FxSettings,
        inp: (&[f32], &[f32]),
        out: (&mut [f32], &mut [f32]),
    ) {
        let feedback = 0.7 + 0.28 * fx.reverb_size.clamp(0.0, 1.0);
        let damp = 0.4 * fx.reverb_damp.clamp(0.0, 1.0);
        let gain = 0.015 * fx.reverb_level;
        for i in 0..inp.0.len() {
            let x = (inp.0[i] + inp.1[i]) * gain;
            for ch in 0..2 {
                let mut acc = 0.0;
                for c in self.combs[ch].iter_mut() {
                    acc += c.tick(x, feedback, damp);
                }
                for a in self.allpasses[ch].iter_mut() {
                    acc = a.tick(acc);
                }
                if ch == 0 {
                    out.0[i] += acc;
                } else {
                    out.1[i] += acc;
                }
            }
        }
    }

    pub fn clear(&mut self) {
        for side in self.combs.iter_mut() {
            for c in side.iter_mut() {
                c.buf.iter_mut().for_each(|x| *x = 0.0);
                c.store = 0.0;
            }
        }
        for side in self.allpasses.iter_mut() {
            for a in side.iter_mut() {
                a.buf.iter_mut().for_each(|x| *x = 0.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delay_echoes_after_delay_time() {
        let fx = FxSettings {
            delay_feedback: 0.5,
            delay_tone: 1.0,
            delay_level: 1.0,
            ..Default::default()
        };
        let mut d = Delay::new(1000.0);
        let mut inl = vec![0.0; 64];
        inl[0] = 1.0;
        let inr = vec![0.0; 64];
        let (mut ol, mut or) = (vec![0.0; 64], vec![0.0; 64]);
        d.process(&fx, 10.0, (&inl, &inr), (&mut ol, &mut or));
        assert!(ol[..10].iter().all(|x| *x == 0.0));
        assert!(ol[10] > 0.4, "first echo on the left: {}", ol[10]);
        assert!(or[20] > 0.1, "second echo ping-pongs right: {}", or[20]);
    }

    #[test]
    fn reverb_tail_decays() {
        let fx = FxSettings::default();
        let mut r = Reverb::new(48000.0);
        let mut inl = vec![0.0; 48000];
        inl[0] = 1.0;
        let inr = vec![0.0; 48000];
        let (mut ol, mut or) = (vec![0.0; 48000], vec![0.0; 48000]);
        r.process(&fx, (&inl, &inr), (&mut ol, &mut or));
        let early: f32 = ol[2000..6000].iter().map(|x| x * x).sum();
        let late: f32 = ol[40000..44000].iter().map(|x| x * x).sum();
        assert!(
            early > 0.0 && late < early * 0.5,
            "early {early} late {late}"
        );
        assert!(ol.iter().chain(&or).all(|x| x.is_finite() && x.abs() < 1.0));
    }
}
