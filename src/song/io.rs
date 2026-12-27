//! `.tkk` song files: RON text, zstd-compressed. Sample data is embedded as base64.

use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use super::Song;

const FORMAT: &str = "trackking";
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct FileHeader<S> {
    format: String,
    version: u32,
    song: S,
}

pub fn save(song: &Song, path: &Path) -> Result<()> {
    let file = FileHeader {
        format: FORMAT.into(),
        version: VERSION,
        song,
    };
    let text = ron::ser::to_string_pretty(
        &file,
        ron::ser::PrettyConfig::default().compact_arrays(true),
    )
    .context("serialising song")?;
    let data = zstd::encode_all(text.as_bytes(), 9).context("compressing")?;
    let tmp = path.with_extension("tkk.tmp");
    std::fs::write(&tmp, data).with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

pub fn load(path: &Path) -> Result<Song> {
    let raw = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    // Accept both compressed and plain RON files.
    let text = if raw.starts_with(&[0x28, 0xB5, 0x2F, 0xFD]) {
        String::from_utf8(zstd::decode_all(&raw[..]).context("decompressing")?)?
    } else {
        String::from_utf8(raw)?
    };
    let file: FileHeader<Song> = ron::from_str(&text).context("parsing song")?;
    if file.format != FORMAT {
        bail!("not a trackking song");
    }
    if file.version > VERSION {
        bail!(
            "song was saved by a newer version (format v{})",
            file.version
        );
    }
    let mut song = file.song;
    song.sanitize();
    Ok(song)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instrument::{Instrument, InstrumentKind, SampleData, SampleInst};
    use std::sync::Arc;

    #[test]
    fn round_trip() {
        let mut song = super::super::biscaynenights::demo_song();
        let data = SampleData {
            channels: 1,
            rate: 22050,
            data: Arc::new(vec![0.0, 0.5, -0.25, 1.0]),
        };
        song.instruments.push(Instrument::new(
            "smp",
            InstrumentKind::Sample(SampleInst::from_data(data, "x.wav")),
        ));
        let dir = std::env::temp_dir().join(format!("tkk-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("rt.tkk");
        save(&song, &path).unwrap();
        let back = load(&path).unwrap();
        assert_eq!(back.name, song.name);
        assert_eq!(back.orders, song.orders);
        assert_eq!(back.patterns.len(), song.patterns.len());
        assert_eq!(back.patterns[0].data, song.patterns[0].data);
        match &back.instruments.last().unwrap().kind {
            InstrumentKind::Sample(s) => assert_eq!(*s.data.data, vec![0.0, 0.5, -0.25, 1.0]),
            _ => panic!("sample lost"),
        }
        std::fs::remove_dir_all(dir).ok();
    }
}
