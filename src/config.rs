//! Where Trackking keeps its own files, and the small preferences file.
//!
//! The folder is `~/Library/Application Support/trackking` on macOS and
//! `$XDG_CONFIG_HOME/trackking` (default `~/.config/trackking`) elsewhere;
//! `TRACKKING_CONFIG` overrides it.

use std::path::{Path, PathBuf};

pub fn config_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("TRACKKING_CONFIG") {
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
    base.join("trackking")
}

/// Remembered between runs. Stored as `key = value` lines in `settings.conf`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prefs {
    pub theme: Option<String>,
}

impl Prefs {
    pub fn path() -> PathBuf {
        config_dir().join("settings.conf")
    }

    pub fn load() -> Prefs {
        Self::load_from(&Self::path())
    }

    pub fn load_from(path: &Path) -> Prefs {
        let mut p = Prefs::default();
        let Ok(text) = std::fs::read_to_string(path) else {
            return p;
        };
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim();
                if k.trim() == "theme" && !v.is_empty() {
                    p.theme = Some(v.to_string());
                }
            }
        }
        p
    }

    pub fn save(&self) -> std::io::Result<()> {
        self.save_to(&Self::path())
    }

    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut s = String::from("# Trackking settings (written by the app)\n");
        if let Some(t) = &self.theme {
            s += &format!("theme = {t}\n");
        }
        std::fs::write(path, s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefs_round_trip() {
        let path = std::env::temp_dir()
            .join(format!("tkk-prefs-{}", std::process::id()))
            .join("settings.conf");
        assert_eq!(Prefs::load_from(&path), Prefs::default(), "missing file");
        let p = Prefs {
            theme: Some("Amber CRT".into()),
        };
        p.save_to(&path).unwrap();
        assert_eq!(Prefs::load_from(&path), p);
        std::fs::remove_dir_all(path.parent().unwrap()).ok();
    }
}
