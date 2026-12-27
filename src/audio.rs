//! Real-time audio output via cpal (CoreAudio on macOS; ALSA/PipeWire/JACK on Linux).

use std::sync::{Arc, Mutex};
use std::time::Instant;

use anyhow::{Context, Result, anyhow};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SizedSample, StreamConfig};

use crate::engine::{Engine, Monitor};

pub const PREFERRED_BUFFER: u32 = 256;

pub struct Audio {
    stream: Option<cpal::Stream>,
    pub engine: Arc<Mutex<Engine>>,
    pub monitor: Arc<Mutex<Monitor>>,
    pub device_name: String,
    pub sample_rate: u32,
    pub buffer_frames: Option<u32>,
    pub host_name: String,
    pub error: Option<String>,
}

pub fn host() -> cpal::Host {
    #[cfg(all(target_os = "linux", feature = "pipewire"))]
    if let Ok(h) = cpal::host_from_id(cpal::HostId::PipeWire) {
        return h;
    }
    #[cfg(all(target_os = "linux", feature = "jack"))]
    if let Ok(h) = cpal::host_from_id(cpal::HostId::Jack) {
        return h;
    }
    cpal::default_host()
}

fn device_label(d: &cpal::Device) -> String {
    d.description()
        .map(|x| x.name().to_string())
        .unwrap_or_else(|_| d.to_string())
}

pub fn output_device_names() -> Vec<String> {
    host()
        .output_devices()
        .map(|ds| ds.map(|d| device_label(&d)).collect())
        .unwrap_or_default()
}

impl Audio {
    pub fn new(engine: Arc<Mutex<Engine>>) -> Self {
        Audio {
            stream: None,
            engine,
            monitor: Arc::new(Mutex::new(Monitor::default())),
            device_name: String::from("(none)"),
            sample_rate: 48000,
            buffer_frames: None,
            host_name: String::new(),
            error: None,
        }
    }

    pub fn is_running(&self) -> bool {
        self.stream.is_some()
    }

    /// (Re)start output on the named device, or the default device.
    pub fn start(&mut self, device: Option<&str>) -> Result<()> {
        self.stream = None;
        let host = host();
        self.host_name = format!("{:?}", host.id());
        let dev = match device {
            Some(name) => host
                .output_devices()?
                .find(|d| device_label(d) == name)
                .ok_or_else(|| anyhow!("output device '{name}' not found"))?,
            None => host
                .default_output_device()
                .ok_or_else(|| anyhow!("no default output device"))?,
        };
        let supported = dev
            .default_output_config()
            .context("querying output config")?;
        let format = supported.sample_format();
        let mut config: StreamConfig = supported.config();
        if let cpal::SupportedBufferSize::Range { min, max } = supported.buffer_size()
            && *min <= PREFERRED_BUFFER
            && *max >= PREFERRED_BUFFER
        {
            config.buffer_size = cpal::BufferSize::Fixed(PREFERRED_BUFFER);
        }
        self.sample_rate = config.sample_rate;
        self.engine
            .lock()
            .unwrap()
            .set_sample_rate(config.sample_rate as f32);

        use cpal::SampleFormat as SF;
        let stream = match format {
            SF::F32 => self.build::<f32>(&dev, &config),
            SF::F64 => self.build::<f64>(&dev, &config),
            SF::I16 => self.build::<i16>(&dev, &config),
            SF::I32 => self.build::<i32>(&dev, &config),
            SF::U16 => self.build::<u16>(&dev, &config),
            SF::U8 => self.build::<u8>(&dev, &config),
            SF::I8 => self.build::<i8>(&dev, &config),
            other => Err(anyhow!("unsupported sample format {other}")),
        };
        let stream = match stream {
            Ok(s) => s,
            Err(e) if matches!(config.buffer_size, cpal::BufferSize::Fixed(_)) => {
                // Some backends advertise a range they then refuse; fall back to default.
                let _ = e;
                config.buffer_size = cpal::BufferSize::Default;
                match format {
                    SF::F32 => self.build::<f32>(&dev, &config),
                    SF::I16 => self.build::<i16>(&dev, &config),
                    SF::I32 => self.build::<i32>(&dev, &config),
                    _ => self.build::<f32>(&dev, &config),
                }?
            }
            Err(e) => return Err(e),
        };
        stream.play().context("starting stream")?;
        self.buffer_frames = stream.buffer_size().ok();
        self.device_name = device_label(&dev);
        self.stream = Some(stream);
        self.error = None;
        Ok(())
    }

    fn build<T>(&self, dev: &cpal::Device, config: &StreamConfig) -> Result<cpal::Stream>
    where
        T: SizedSample + FromSample<f32>,
    {
        let channels = config.channels as usize;
        let sr = config.sample_rate as f32;
        let engine = self.engine.clone();
        let monitor = self.monitor.clone();
        // Pre-allocated scratch: 8192 stereo frames per chunk.
        let mut scratch = vec![0.0f32; 8192 * 2];
        let callback = move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            let start = Instant::now();
            let frames = data.len() / channels.max(1);
            let mut done = 0;
            let mut eng = engine.try_lock().ok();
            while done < frames {
                let n = (frames - done).min(8192);
                let buf = &mut scratch[..n * 2];
                match eng.as_mut() {
                    Some(e) => e.render(buf),
                    None => buf.fill(0.0),
                }
                for f in 0..n {
                    let frame = &mut data[(done + f) * channels..(done + f + 1) * channels];
                    for (c, s) in frame.iter_mut().enumerate() {
                        let v = if c < 2 { buf[f * 2 + c] } else { 0.0 };
                        *s = T::from_sample(v);
                    }
                }
                done += n;
            }
            if let Some(e) = eng.as_mut()
                && let Ok(mut m) = monitor.try_lock()
            {
                e.fill_monitor(&mut m);
                let budget = frames as f32 / sr;
                let load = start.elapsed().as_secs_f32() / budget.max(1e-6);
                m.load = m.load * 0.9 + load * 0.1;
            }
        };
        let err_fn = |_err: cpal::Error| {};
        let stream = dev
            .build_output_stream(*config, callback, err_fn, None)
            .context("building output stream")?;
        Ok(stream)
    }
}
