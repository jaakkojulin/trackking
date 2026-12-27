//! Offline rendering of a whole song to WAV or FLAC, or export as a Csound score (see
//! `crate::csound`). Uses the same Engine as playback.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use anyhow::{Context, Result, anyhow};

use crate::engine::record::Recorder;
use crate::engine::{Engine, PlayMode};
use crate::song::Song;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Wav,
    Flac,
    /// A Csound .csd file (orchestra + score). `bits` sets the WAV that Csound writes.
    Csound,
}

impl Format {
    pub const ALL: [Format; 3] = [Format::Wav, Format::Flac, Format::Csound];

    pub fn from_path(p: &Path) -> Option<Format> {
        match p.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "wav" => Some(Format::Wav),
            "flac" => Some(Format::Flac),
            "csd" => Some(Format::Csound),
            _ => None,
        }
    }
    pub fn ext(self) -> &'static str {
        match self {
            Format::Wav => "wav",
            Format::Flac => "flac",
            Format::Csound => "csd",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Format::Wav => "WAV",
            Format::Flac => "FLAC",
            Format::Csound => "Csound (.csd)",
        }
    }
    /// Bit depths this format offers (32 = float).
    pub fn bit_depths(self) -> &'static [u16] {
        match self {
            Format::Flac => &[16, 24],
            Format::Wav | Format::Csound => &[16, 24, 32],
        }
    }
}

#[derive(Clone, Debug)]
pub struct ExportOptions {
    pub path: PathBuf,
    pub format: Format,
    /// 16 or 24 (WAV also supports 32 = float)
    pub bits: u16,
    pub sample_rate: u32,
    /// Seconds of tail rendered after the song ends (stops early on silence).
    pub max_tail: f32,
}

/// Progress in permille (0..=1000) and cancellation flag.
#[derive(Default)]
pub struct Progress {
    pub permille: AtomicU32,
    pub cancel: AtomicBool,
}

const MAX_SECONDS: f32 = 60.0 * 30.0;

pub fn render_song(
    song: Arc<Song>,
    sample_rate: u32,
    max_tail: f32,
    progress: &Progress,
) -> Result<Vec<f32>> {
    Ok(render(song, sample_rate, max_tail, progress, false)?.0)
}

/// Renders like `render_song` and also records every voice (for score export).
pub fn render_recorded(
    song: Arc<Song>,
    sample_rate: u32,
    max_tail: f32,
    progress: &Progress,
) -> Result<(Vec<f32>, Recorder)> {
    let (audio, rec) = render(song, sample_rate, max_tail, progress, true)?;
    Ok((audio, rec.unwrap_or_default()))
}

fn render(
    song: Arc<Song>,
    sample_rate: u32,
    max_tail: f32,
    progress: &Progress,
    record: bool,
) -> Result<(Vec<f32>, Option<Recorder>)> {
    let num_orders = song.orders.len().max(1);
    let mut engine = Engine::new(song, sample_rate as f32);
    if record {
        engine.recorder = Some(Box::default());
    }
    engine.stop_at_end = true;
    engine.play(PlayMode::Song, 0, 0);
    let chunk = 1024;
    let mut buf = vec![0.0f32; chunk * 2];
    let mut out: Vec<f32> = Vec::new();
    let max_frames = (MAX_SECONDS * sample_rate as f32) as usize;
    while !engine.ended && engine.mode() != PlayMode::Stopped {
        if progress.cancel.load(Ordering::Relaxed) {
            return Err(anyhow!("export cancelled"));
        }
        engine.render(&mut buf);
        out.extend_from_slice(&buf);
        let pm = (engine.order().min(num_orders) * 1000 / num_orders) as u32;
        progress.permille.store(pm.min(990), Ordering::Relaxed);
        if out.len() / 2 > max_frames {
            break;
        }
    }
    // Tail: release held notes and let them ring out, stop after sustained silence.
    engine.release_all();
    let tail_frames = (max_tail * sample_rate as f32) as usize;
    let mut rendered = 0;
    let mut quiet = 0;
    while rendered < tail_frames {
        engine.render(&mut buf);
        out.extend_from_slice(&buf);
        rendered += chunk;
        let peak = buf.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        if peak < 1.0e-4 && engine.active_voices() == 0 {
            quiet += chunk;
            if quiet > sample_rate as usize / 10 {
                break;
            }
        } else {
            quiet = 0;
        }
    }
    // Trim trailing silence.
    let mut end = out.len() / 2;
    while end > 0 && out[(end - 1) * 2].abs() < 1.0e-5 && out[(end - 1) * 2 + 1].abs() < 1.0e-5 {
        end -= 1;
    }
    out.truncate((end + sample_rate as usize / 50).min(out.len() / 2) * 2);
    progress.permille.store(1000, Ordering::Relaxed);
    let rec = engine.recorder.take().map(|mut r| {
        r.finish();
        *r
    });
    Ok((out, rec))
}

fn dither_quantize(x: f32, bits: u16, rng: &mut u32) -> i32 {
    let max = ((1i64 << (bits - 1)) - 1) as f32;
    // TPDF dither of ±1 LSB
    let mut r = || {
        *rng ^= *rng << 13;
        *rng ^= *rng >> 17;
        *rng ^= *rng << 5;
        *rng as f32 / u32::MAX as f32
    };
    let d = r() - r();
    ((x.clamp(-1.0, 1.0) * max) + d)
        .round()
        .clamp(-max - 1.0, max) as i32
}

pub fn write_file(samples: &[f32], opts: &ExportOptions) -> Result<()> {
    let mut rng = 0x1234_5678u32;
    match opts.format {
        Format::Wav => {
            let float = opts.bits == 32;
            let spec = hound::WavSpec {
                channels: 2,
                sample_rate: opts.sample_rate,
                bits_per_sample: opts.bits,
                sample_format: if float {
                    hound::SampleFormat::Float
                } else {
                    hound::SampleFormat::Int
                },
            };
            let mut w = hound::WavWriter::create(&opts.path, spec)
                .with_context(|| format!("creating {}", opts.path.display()))?;
            for &s in samples {
                if float {
                    w.write_sample(s)?;
                } else {
                    w.write_sample(dither_quantize(s, opts.bits, &mut rng))?;
                }
            }
            w.finalize()?;
        }
        Format::Csound => return Err(anyhow!("Csound export writes a score, not audio")),
        Format::Flac => {
            use flacenc::component::BitRepr;
            use flacenc::error::Verify;
            let bits = if opts.bits >= 24 { 24 } else { 16 };
            let mut ints: Vec<i32> = samples
                .iter()
                .map(|&s| dither_quantize(s, bits, &mut rng))
                .collect();
            let config = flacenc::config::Encoder::default()
                .into_verified()
                .map_err(|e| anyhow!("flac config: {e:?}"))?;
            // flacenc reports a short final block as STREAMINFO min_block_size, which makes
            // decoders treat the stream as variable-blocksize and reject it. Pad with silence
            // to a whole number of blocks so every frame has the same size.
            let block = config.block_size * 2;
            ints.resize(ints.len().div_ceil(block).max(1) * block, 0);
            let source = flacenc::source::MemSource::from_samples(
                &ints,
                2,
                bits as usize,
                opts.sample_rate as usize,
            );
            let stream = flacenc::encode_with_fixed_block_size(&config, source, config.block_size)
                .map_err(|e| anyhow!("flac encode: {e:?}"))?;
            let mut sink = flacenc::bitsink::ByteSink::new();
            stream
                .write(&mut sink)
                .map_err(|e| anyhow!("flac write: {e:?}"))?;
            std::fs::write(&opts.path, sink.as_slice())
                .with_context(|| format!("writing {}", opts.path.display()))?;
        }
    }
    Ok(())
}

/// Render and write. Returns duration in seconds.
pub fn export(song: Arc<Song>, opts: &ExportOptions, progress: &Progress) -> Result<f32> {
    if opts.format == Format::Csound {
        return crate::csound::export(song, opts, progress);
    }
    let samples = render_song(song, opts.sample_rate, opts.max_tail, progress)?;
    write_file(&samples, opts)?;
    Ok(samples.len() as f32 / 2.0 / opts.sample_rate as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn short_song() -> Arc<Song> {
        let mut s = crate::song::biscaynenights::demo_song();
        s.orders = vec![1, crate::song::ORDER_END];
        Arc::new(s)
    }

    #[test]
    fn wav_and_flac_round_trip() {
        let dir = std::env::temp_dir().join(format!("tkk-export-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = Progress::default();
        let samples = render_song(short_song(), 44100, 2.0, &p).unwrap();
        let secs = samples.len() as f32 / 2.0 / 44100.0;
        // one 64-row pattern at 112 BPM speed 6 ≈ 8.6 s plus tail
        assert!(secs > 8.0 && secs < 11.0, "length {secs}");
        let rms = (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt();
        assert!(rms > 0.02, "rms {rms}");

        let wav = ExportOptions {
            path: dir.join("t.wav"),
            format: Format::Wav,
            bits: 24,
            sample_rate: 44100,
            max_tail: 2.0,
        };
        write_file(&samples, &wav).unwrap();
        let r = hound::WavReader::open(&wav.path).unwrap();
        assert_eq!(r.spec().bits_per_sample, 24);
        assert_eq!(r.len() as usize, samples.len());

        let flac = ExportOptions {
            path: dir.join("t.flac"),
            format: Format::Flac,
            bits: 16,
            ..wav.clone()
        };
        write_file(&samples, &flac).unwrap();
        let back = crate::instrument::sample::load_audio_file(&flac.path).unwrap();
        assert_eq!(back.channels, 2);
        assert_eq!(back.rate, 44100);
        assert!(back.frames() >= samples.len() / 2 && back.frames() < samples.len() / 2 + 4096);
        let err = back
            .data
            .iter()
            .zip(&samples)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max);
        assert!(err < 0.001, "flac decode mismatch {err}");
        std::fs::remove_dir_all(dir).ok();
    }
}
