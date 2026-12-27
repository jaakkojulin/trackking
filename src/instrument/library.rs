//! User preset library: one `.tki` file per instrument (zstd-compressed RON, samples embedded).
//!
//! Location: `~/Library/Application Support/trackking/presets` on macOS,
//! `$XDG_CONFIG_HOME/trackking/presets` (default `~/.config/...`) elsewhere.
//! `TRACKKING_PRESETS` overrides it.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use super::Instrument;

const FORMAT: &str = "trackking-instrument";
const VERSION: u32 = 1;
pub const EXT: &str = "tki";

#[derive(Serialize, Deserialize)]
struct PresetFile<I> {
    format: String,
    version: u32,
    instrument: I,
}

pub struct UserPreset {
    pub name: String,
    pub path: PathBuf,
}

pub fn dir() -> PathBuf {
    if let Some(d) = std::env::var_os("TRACKKING_PRESETS") {
        return PathBuf::from(d);
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let base = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"))
    };
    base.join("trackking").join("presets")
}

fn file_stem(name: &str) -> String {
    let s: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || " -_.()".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    if s.is_empty() { "preset".into() } else { s }
}

/// All user presets, sorted by name. A missing folder is just an empty library.
pub fn list() -> Vec<UserPreset> {
    list_in(&dir())
}

fn list_in(d: &Path) -> Vec<UserPreset> {
    let mut v: Vec<UserPreset> = std::fs::read_dir(d)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some(EXT))
        .map(|path| UserPreset {
            name: path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            path,
        })
        .collect();
    v.sort_by_key(|p| p.name.to_lowercase());
    v
}

/// Save under `name`; returns the path and whether an existing preset was replaced.
pub fn save(inst: &Instrument, name: &str) -> Result<(PathBuf, bool)> {
    save_in(&dir(), inst, name)
}

fn save_in(d: &Path, inst: &Instrument, name: &str) -> Result<(PathBuf, bool)> {
    std::fs::create_dir_all(d).with_context(|| format!("creating {}", d.display()))?;
    let path = d.join(format!("{}.{EXT}", file_stem(name)));
    let existed = path.exists();
    let mut inst = inst.clone();
    inst.name = name.trim().chars().take(24).collect();
    let file = PresetFile {
        format: FORMAT.into(),
        version: VERSION,
        instrument: &inst,
    };
    let text = ron::ser::to_string_pretty(&file, ron::ser::PrettyConfig::default())
        .context("serialising preset")?;
    let data = zstd::encode_all(text.as_bytes(), 9)?;
    std::fs::write(&path, data).with_context(|| format!("writing {}", path.display()))?;
    Ok((path, existed))
}

pub fn load(path: &Path) -> Result<Instrument> {
    let raw = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let text = if raw.starts_with(&[0x28, 0xB5, 0x2F, 0xFD]) {
        String::from_utf8(zstd::decode_all(&raw[..])?)?
    } else {
        String::from_utf8(raw)?
    };
    let file: PresetFile<Instrument> = ron::from_str(&text).context("parsing preset")?;
    if file.format != FORMAT {
        bail!("not a trackking instrument preset");
    }
    if file.version > VERSION {
        bail!("preset was saved by a newer version");
    }
    Ok(file.instrument)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_list_load() {
        let tmp = std::env::temp_dir().join(format!("tkk-presets-{}", std::process::id()));
        // SAFETY: only this test touches TRACKKING_PRESETS.
        unsafe { std::env::set_var("TRACKKING_PRESETS", &tmp) };
        let inst = crate::instrument::presets::dx_piano();
        let (path, existed) = save(&inst, "My DX / Piano").unwrap();
        assert!(!existed && path.exists());
        assert!(
            save(&inst, "My DX / Piano").unwrap().1,
            "second save overwrites"
        );
        let names: Vec<String> = list().into_iter().map(|p| p.name).collect();
        assert_eq!(names, vec!["My DX _ Piano"]);
        let back = load(&path).unwrap();
        assert_eq!(back.name, "My DX / Piano");
        assert!(matches!(
            back.kind,
            crate::instrument::InstrumentKind::Fm(_)
        ));
        std::fs::remove_dir_all(tmp).ok();
    }
}
