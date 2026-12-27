//! Wavetables for the analog voice's `Table` oscillator, in the spirit of the PPG Wave: banks
//! of 64 single-cycle waves that the oscillator scans through (by a position the filter
//! envelope and LFO can move), interpolating between neighbours. The waves are built
//! additively at start-up, so nothing is stored in song files.

use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

/// Waves per bank.
pub const FRAMES: usize = 64;
/// Samples per wave.
pub const LEN: usize = 256;
/// Each wave is stored with its first sample repeated at the end, so interpolation never
/// has to wrap (the Csound export reads the same layout with `tablei`).
pub const STRIDE: usize = LEN + 1;
pub const BANK_LEN: usize = FRAMES * STRIDE;

pub const NAMES: [&str; 6] = ["Harmonic", "Pulse", "Vocal", "Sync", "Organ", "Glass"];

/// The highest harmonic in any wave (keeps the tables clean below about 1 kHz fundamentals).
const MAX_HARMONIC: usize = 64;

/// A bank's waves, `FRAMES` × `STRIDE` samples, each wave peaking at ±1.
pub fn bank(i: u8) -> &'static [f32] {
    static BANKS: OnceLock<Vec<Vec<f32>>> = OnceLock::new();
    let banks = BANKS.get_or_init(|| (0..NAMES.len()).map(build).collect());
    &banks[(i as usize).min(NAMES.len() - 1)]
}

/// The oscillator: `pos` 0..1 through the bank, `phase` 0..1 through the wave.
#[inline]
pub fn read(table: &[f32], pos: f32, phase: f32) -> f32 {
    let kf = pos.clamp(0.0, 1.0) * (FRAMES - 1) as f32;
    let f0 = (kf as usize).min(FRAMES - 2);
    let fr = kf - f0 as f32;
    let x = phase.clamp(0.0, 1.0) * LEN as f32;
    let i = (x as usize).min(LEN - 1);
    let t = x - i as f32;
    let a = f0 * STRIDE + i;
    let b = a + STRIDE;
    let s0 = table[a] + (table[a + 1] - table[a]) * t;
    let s1 = table[b] + (table[b + 1] - table[b]) * t;
    s0 + (s1 - s0) * fr
}

fn build(bank: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(BANK_LEN);
    for f in 0..FRAMES {
        let t = f as f64 / (FRAMES - 1) as f64;
        let wave = match bank {
            3 => sync_wave(t),
            _ => additive(|h| harmonic(bank, t, h)),
        };
        let peak = wave.iter().fold(0.0f64, |m, x| m.max(x.abs())).max(1e-9);
        out.extend(wave.iter().map(|x| (x / peak) as f32));
        out.push((wave[0] / peak) as f32);
    }
    out
}

/// Sums sine harmonics with the given amplitudes.
fn additive(amp: impl Fn(usize) -> f64) -> [f64; LEN] {
    let mut w = [0.0; LEN];
    for h in 1..=MAX_HARMONIC {
        let a = amp(h);
        if a.abs() < 1e-6 {
            continue;
        }
        for (i, s) in w.iter_mut().enumerate() {
            *s += a * (TAU * h as f64 * i as f64 / LEN as f64).sin();
        }
    }
    w
}

/// A fixed pseudo-random value in 0..1 for harmonic `h` of bank `seed`.
fn hash(seed: usize, h: usize) -> f64 {
    let mut x = (seed as u32).wrapping_mul(0x9E37_79B9) ^ (h as u32).wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x as f64 / u32::MAX as f64
}

fn bump(h: f64, centre: f64, width: f64) -> f64 {
    (-((h - centre) / width).powi(2)).exp()
}

/// Harmonic `h`'s amplitude in wave `t` (0..1 through the bank).
fn harmonic(bank: usize, t: f64, h: usize) -> f64 {
    let hf = h as f64;
    match bank {
        // sine, opening harmonic by harmonic into a bright saw
        0 => {
            let top = 1.0 + t * 47.0;
            if hf <= top.floor() {
                1.0 / hf
            } else if hf <= top.floor() + 1.0 {
                (top - top.floor()) / hf
            } else {
                0.0
            }
        }
        // a square narrowing to a thin pulse
        1 => {
            let w = 0.5 - 0.46 * t;
            (PI * hf * w).sin() / hf
        }
        // two formants sweeping up: dark vowels to bright ones
        2 => {
            let (c1, c2) = (2.0 + t * 8.0, 6.0 + t * 30.0);
            0.5 / (hf * hf) + bump(hf, c1, 1.2) + 0.6 * bump(hf, c2, 2.5) / hf.sqrt()
        }
        // drawbar-like harmonic sets fading in and out
        4 => {
            const BARS: [usize; 9] = [1, 2, 3, 4, 6, 8, 10, 12, 16];
            match BARS.iter().position(|&b| b == h) {
                Some(k) => {
                    let k = k as f64;
                    0.5 + 0.5 * (TAU * (t * (0.6 + k * 0.37) + k * 0.13)).cos()
                }
                None => 0.0,
            }
        }
        // glassy clusters of high harmonics moving up the spectrum
        _ => {
            let centre = 4.0 + t * 40.0;
            0.7 / (hf * hf) + hash(bank, h).powi(2) * bump(hf, centre, 8.0) * 1.2
        }
    }
}

/// A hard-synced saw: the slave's ratio rising from 1 to 8 through the bank.
fn sync_wave(t: f64) -> [f64; LEN] {
    let r = 1.0 + t * 7.0;
    let mut w = [0.0; LEN];
    for (i, s) in w.iter_mut().enumerate() {
        let x = i as f64 / LEN as f64;
        // fade the reset so the wave stays continuous at the cycle's end
        let window = (PI * x).sin().powf(0.25);
        *s = (2.0 * (x * r).fract() - 1.0) * window;
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banks_are_normalised_and_continuous() {
        for b in 0..NAMES.len() as u8 {
            let t = bank(b);
            assert_eq!(t.len(), BANK_LEN);
            for f in 0..FRAMES {
                let w = &t[f * STRIDE..(f + 1) * STRIDE];
                let peak = w.iter().fold(0.0f32, |m, x| m.max(x.abs()));
                assert!((peak - 1.0).abs() < 1e-4, "bank {b} wave {f} peak {peak}");
                assert_eq!(w[LEN], w[0]);
            }
            // reading between waves and samples stays in range
            for k in 0..1000 {
                let x = read(t, k as f32 / 999.0, (k * 7 % 1000) as f32 / 1000.0);
                assert!(x.abs() <= 1.0001);
            }
        }
    }
}
