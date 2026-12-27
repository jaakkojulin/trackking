//! AHDSR envelope used by every instrument type: attack, optional hold at full level, then
//! decay to sustain, and release.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Adsr {
    /// seconds
    pub attack: f32,
    /// seconds (time to fall ~99% of the way to sustain)
    pub decay: f32,
    /// level 0..1
    pub sustain: f32,
    /// seconds (time to fall ~99% of the way to zero)
    pub release: f32,
    /// seconds at full level after the attack, before the decay starts. With sustain 0 this
    /// makes a self-gating envelope (a gated snare without pattern note-cuts).
    #[serde(default)]
    pub hold: f32,
}

impl Adsr {
    pub const fn new(attack: f32, decay: f32, sustain: f32, release: f32) -> Self {
        Adsr {
            attack,
            decay,
            sustain,
            release,
            hold: 0.0,
        }
    }

    /// The same envelope with a hold stage after the attack.
    pub const fn with_hold(mut self, hold: f32) -> Self {
        self.hold = hold;
        self
    }
}

impl Default for Adsr {
    fn default() -> Self {
        Adsr::new(0.002, 0.2, 1.0, 0.1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Stage {
    #[default]
    Idle,
    Attack,
    Hold,
    Decay,
    Release,
}

/// Running envelope state.
#[derive(Clone, Copy, Debug, Default)]
pub struct Env {
    pub stage: Stage,
    pub level: f32,
    /// samples left in the hold stage
    hold_left: f32,
}

const SILENCE: f32 = 1.0e-4;

/// Coefficient for an exponential segment that covers ~99% of the distance in `time` seconds.
fn exp_coef(time: f32, sr: f32) -> f32 {
    let samples = (time.max(0.0005) * sr).max(1.0);
    (-4.6 / samples).exp()
}

impl Env {
    pub fn trigger(&mut self) {
        self.stage = Stage::Attack;
        self.hold_left = 0.0;
        // keep current level for legato-ish retrigger without clicks
    }

    pub fn release(&mut self) {
        if self.stage != Stage::Idle {
            self.stage = Stage::Release;
        }
    }

    #[cfg(test)]
    pub fn is_done(&self) -> bool {
        self.stage == Stage::Idle
    }

    /// Fill `out` with envelope values. Returns false once the envelope has finished.
    pub fn process(&mut self, a: &Adsr, sr: f32, out: &mut [f32]) -> bool {
        let att_inc = 1.0 / (a.attack.max(0.0005) * sr);
        let dec = exp_coef(a.decay, sr);
        let rel = exp_coef(a.release, sr);
        let sus = a.sustain.clamp(0.0, 1.0);
        for o in out.iter_mut() {
            match self.stage {
                Stage::Idle => self.level = 0.0,
                Stage::Attack => {
                    self.level += att_inc;
                    if self.level >= 1.0 {
                        self.level = 1.0;
                        self.hold_left = a.hold.max(0.0) * sr;
                        self.stage = if self.hold_left >= 1.0 {
                            Stage::Hold
                        } else {
                            Stage::Decay
                        };
                    }
                }
                Stage::Hold => {
                    self.hold_left -= 1.0;
                    if self.hold_left < 1.0 {
                        self.stage = Stage::Decay;
                    }
                }
                Stage::Decay => {
                    self.level = sus + (self.level - sus) * dec;
                    if sus <= SILENCE && self.level < SILENCE {
                        self.level = 0.0;
                        self.stage = Stage::Idle;
                    }
                }
                Stage::Release => {
                    self.level *= rel;
                    if self.level < SILENCE {
                        self.level = 0.0;
                        self.stage = Stage::Idle;
                    }
                }
            }
            *o = self.level;
        }
        self.stage != Stage::Idle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adsr_stages() {
        let a = Adsr::new(0.01, 0.1, 0.5, 0.1);
        let sr = 1000.0;
        let mut e = Env::default();
        e.trigger();
        let mut buf = vec![0.0; 10];
        e.process(&a, sr, &mut buf);
        assert!(
            (buf[9] - 1.0).abs() < 1e-3,
            "attack reaches peak in 10ms: {}",
            buf[9]
        );
        let mut buf = vec![0.0; 500];
        e.process(&a, sr, &mut buf);
        assert!((buf[499] - 0.5).abs() < 0.01, "decays to sustain");
        e.release();
        let mut buf = vec![0.0; 300];
        let alive = e.process(&a, sr, &mut buf);
        assert!(!alive && e.is_done(), "release finishes");
    }

    #[test]
    fn hold_keeps_full_level_then_gates() {
        // gate shape: 100 ms flat top, then a fast fall to silence with no note-off
        let a = Adsr::new(0.001, 0.02, 0.0, 0.05).with_hold(0.1);
        let mut e = Env::default();
        e.trigger();
        let mut buf = vec![0.0; 1000];
        let alive = e.process(&a, 1000.0, &mut buf);
        assert!(buf[5..100].iter().all(|&v| v == 1.0), "held at full level");
        assert!(buf[110] < 0.2, "falls quickly after the hold: {}", buf[110]);
        assert!(!alive && e.is_done(), "ends by itself");
    }

    #[test]
    fn zero_sustain_ends() {
        let a = Adsr::new(0.001, 0.05, 0.0, 0.1);
        let mut e = Env::default();
        e.trigger();
        let mut buf = vec![0.0; 2000];
        assert!(!e.process(&a, 1000.0, &mut buf));
    }
}
