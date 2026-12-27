//! `.tkk` song files: RON text, zstd-compressed. Sample data is embedded as base64.
//! Plain `.ron` files (the same text, uncompressed) load and save too; `convert` turns one into
//! the other for inspection and hand editing.

use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use super::Song;

const FORMAT: &str = "trackking";
/// Song format version. 2: FM instruments have six operators (version 1 files, with four,
/// still load); analog instruments gained chorus, LFO delay and wavetables; drum instruments.
/// Older Trackking (0.2.x) reads only version 1.
const VERSION: u32 = 2;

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
    write_text(&text, path)
}

fn is_ron(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ron"))
}

/// Writes song text: plain for `.ron` paths, zstd-compressed otherwise. Atomic (temp + rename).
fn write_text(text: &str, path: &Path) -> Result<()> {
    let data = if is_ron(path) {
        text.as_bytes().to_vec()
    } else {
        zstd::encode_all(text.as_bytes(), 9).context("compressing")?
    };
    let tmp = path.with_extension("tkk.tmp");
    std::fs::write(&tmp, data).with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

/// The RON text of a song file, decompressed if it is compressed.
pub fn read_text(path: &Path) -> Result<String> {
    let raw = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let raw = if raw.starts_with(&[0x28, 0xB5, 0x2F, 0xFD]) {
        zstd::decode_all(&raw[..]).context("decompressing")?
    } else {
        raw
    };
    String::from_utf8(raw).context("song file is not UTF-8 text")
}

pub fn load(path: &Path) -> Result<Song> {
    parse(&read_text(path)?)
}

/// Converts between `.tkk` and plain RON. The text is kept as it is (comments and formatting
/// survive), but it must parse as a song, so a broken hand edit is never packed. `out` is
/// written plain when it ends in `.ron`, compressed otherwise; `-` prints the RON text.
pub fn convert(input: &Path, out: &Path) -> Result<()> {
    let text = read_text(input)?;
    parse(&text).with_context(|| format!("{} is not a valid song", input.display()))?;
    if out.as_os_str() == "-" {
        print!("{text}");
        return Ok(());
    }
    write_text(&text, out)
}

fn parse(text: &str) -> Result<Song> {
    // the header first: a song from a newer version may not parse as this version's Song,
    // and saying so beats a parse error
    let header: FileHeader<serde::de::IgnoredAny> =
        ron::from_str(text).context("not a trackking song")?;
    if header.format != FORMAT {
        bail!("not a trackking song");
    }
    if header.version > VERSION {
        bail!(
            "this song was saved by a newer Trackking (song format v{}; this version reads up \
             to v{VERSION}): update Trackking to open it",
            header.version
        );
    }
    let file: FileHeader<Song> = ron::from_str(text).context("parsing song")?;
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

        // .tkk -> .ron (plain text) -> .tkk, and a broken edit is refused
        let ron_path = dir.join("rt.ron");
        convert(&path, &ron_path).unwrap();
        let text = std::fs::read_to_string(&ron_path).unwrap();
        assert!(text.starts_with("(") && text.contains("Biscayne Nights"));
        let edited = text.replace("Biscayne Nights", "Edited By Hand");
        std::fs::write(&ron_path, &edited).unwrap();
        let packed = dir.join("rt2.tkk");
        convert(&ron_path, &packed).unwrap();
        assert!(
            std::fs::read(&packed)
                .unwrap()
                .starts_with(&[0x28, 0xB5, 0x2F, 0xFD])
        );
        assert_eq!(load(&packed).unwrap().name, "Edited By Hand");
        assert_eq!(read_text(&packed).unwrap(), edited, "text kept as written");
        std::fs::write(&ron_path, &edited[..edited.len() / 2]).unwrap();
        assert!(convert(&ron_path, &dir.join("bad.tkk")).is_err());
        assert!(!dir.join("bad.tkk").exists());
        // a song from a newer version is reported as such, even if it would not parse
        let future = text.replacen("version: 2", "version: 99", 1).replacen(
            "name:",
            "unknown_new_field: [1, 2], name:",
            1,
        );
        let err = format!("{:#}", parse(&future).unwrap_err());
        assert!(
            err.contains("newer Trackking") && err.contains("v99"),
            "{err}"
        );
        // saving to a .ron path writes plain text
        save(&song, &ron_path).unwrap();
        assert!(
            std::fs::read_to_string(&ron_path)
                .unwrap()
                .contains("format:")
        );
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
