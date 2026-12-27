//! Sample instruments and audio file loading.

use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};

use super::Adsr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LoopMode {
    #[default]
    Off,
    Forward,
    PingPong,
}

impl LoopMode {
    pub const ALL: [LoopMode; 3] = [LoopMode::Off, LoopMode::Forward, LoopMode::PingPong];
    pub const NAMES: [&'static str; 3] = ["Off", "Forward", "Ping-pong"];
    pub fn index(self) -> usize {
        LoopMode::ALL.iter().position(|m| *m == self).unwrap_or(0)
    }
}

/// Raw PCM data, interleaved f32. Shared via Arc so song snapshots are cheap to clone.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SampleData {
    pub channels: u8,
    pub rate: u32,
    #[serde(with = "b64_f32")]
    pub data: Arc<Vec<f32>>,
}

impl Default for SampleData {
    fn default() -> Self {
        SampleData {
            channels: 1,
            rate: 44100,
            data: Arc::new(Vec::new()),
        }
    }
}

impl SampleData {
    pub fn frames(&self) -> usize {
        self.data.len() / self.channels.max(1) as usize
    }

    /// Mono value of a frame (for display).
    pub fn mono(&self, frame: usize) -> f32 {
        let ch = self.channels.max(1) as usize;
        let i = frame * ch;
        if i + ch > self.data.len() {
            return 0.0;
        }
        self.data[i..i + ch].iter().sum::<f32>() / ch as f32
    }
}

mod b64_f32 {
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;
    use serde::{Deserialize, Deserializer, Serializer};
    use std::sync::Arc;

    pub fn serialize<S: Serializer>(data: &Arc<Vec<f32>>, s: S) -> Result<S::Ok, S::Error> {
        let mut bytes = Vec::with_capacity(data.len() * 4);
        for v in data.iter() {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        s.serialize_str(&STANDARD.encode(bytes))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Arc<Vec<f32>>, D::Error> {
        let s = String::deserialize(d)?;
        let bytes = STANDARD
            .decode(s.as_bytes())
            .map_err(serde::de::Error::custom)?;
        let v = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect();
        Ok(Arc::new(v))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SampleInst {
    pub data: SampleData,
    /// MIDI note at which the sample plays at its native rate.
    pub base_note: u8,
    /// cents
    pub finetune: f32,
    pub loop_mode: LoopMode,
    pub loop_start: usize,
    pub loop_end: usize,
    pub env: Adsr,
    pub source: String,
}

impl Default for SampleInst {
    fn default() -> Self {
        SampleInst {
            data: SampleData::default(),
            base_note: 60,
            finetune: 0.0,
            loop_mode: LoopMode::Off,
            loop_start: 0,
            loop_end: 0,
            env: Adsr::new(0.001, 1.0, 1.0, 0.05),
            source: String::new(),
        }
    }
}

impl SampleInst {
    pub fn from_data(data: SampleData, source: &str) -> Self {
        let frames = data.frames();
        SampleInst {
            data,
            loop_end: frames,
            source: source.into(),
            ..Default::default()
        }
    }
}

/// Decode any audio file symphonia understands (WAV, FLAC, OGG, MP3, AIFF, ...) to f32 PCM.
pub fn load_audio_file(path: &Path) -> Result<SampleData> {
    use symphonia::core::codecs::audio::AudioDecoderOptions;
    use symphonia::core::errors::Error;
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::formats::TrackType;
    use symphonia::core::formats::probe::Hint;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;

    let file = std::fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| anyhow!("unsupported audio file: {e}"))?;
    let track = format
        .default_track(TrackType::Audio)
        .ok_or_else(|| anyhow!("no audio track"))?;
    let track_id = track.id;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or_else(|| anyhow!("no audio codec parameters"))?;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default())
        .map_err(|e| anyhow!("no decoder: {e}"))?;

    let mut out: Vec<f32> = Vec::new();
    let mut tmp: Vec<f32> = Vec::new();
    let mut channels = 1usize;
    let mut rate = 44100u32;
    loop {
        let packet = match format.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => break,
            Err(Error::IoError(_)) => break,
            Err(e) => return Err(anyhow!("read error: {e}")),
        };
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(buf) => {
                channels = buf.spec().channels().count().max(1);
                rate = buf.spec().rate();
                tmp.resize(buf.samples_interleaved(), 0.0);
                buf.copy_to_slice_interleaved(&mut tmp);
                out.extend_from_slice(&tmp);
            }
            Err(Error::DecodeError(_)) => continue,
            Err(e) => return Err(anyhow!("decode error: {e}")),
        }
    }
    if out.is_empty() {
        return Err(anyhow!("file contains no audio"));
    }
    // Down-mix anything wider than stereo.
    if channels > 2 {
        let frames = out.len() / channels;
        let mut st = Vec::with_capacity(frames * 2);
        for f in 0..frames {
            let fr = &out[f * channels..(f + 1) * channels];
            st.push(fr[0]);
            st.push(fr[1]);
        }
        out = st;
        channels = 2;
    }
    Ok(SampleData {
        channels: channels as u8,
        rate,
        data: Arc::new(out),
    })
}
