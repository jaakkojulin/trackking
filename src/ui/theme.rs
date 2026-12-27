//! Colour themes. A theme is a [`Palette`]: one RGB colour per named role. Several are built
//! in ("Miami Night", synthwave neon on deep navy, is the default) and users can add their own
//! as small text files (see [`Palette::parse`]). Truecolor when the terminal supports it,
//! otherwise the nearest xterm-256 colours.

use std::path::{Path, PathBuf};

use ratatui::style::{Color, Modifier, Style};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// Parses `#rrggbb`, `rrggbb` or `#rgb`.
    pub fn parse(s: &str) -> Option<Rgb> {
        let h = s.trim().trim_start_matches('#');
        let hex = |s: &str| u8::from_str_radix(s, 16).ok();
        match h.len() {
            6 => Some(Rgb(hex(&h[0..2])?, hex(&h[2..4])?, hex(&h[4..6])?)),
            3 => {
                let d = |i: usize| hex(&h[i..i + 1]).map(|v| v * 17);
                Some(Rgb(d(0)?, d(1)?, d(2)?))
            }
            _ => None,
        }
    }

    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

/// Colour roles, in file order, with what each one paints.
pub const ROLES: [(&str, &str); 24] = [
    ("bg", "screen background, pattern grid"),
    ("panel", "panel / box background, header and footer"),
    ("edge_hi", "light bevel edge, empty slider cells"),
    ("edge_lo", "dark bevel edge"),
    ("text", "body text"),
    ("dim", "hints, secondary text, empty cells"),
    ("note", "note column, values"),
    ("inst", "instrument column"),
    ("vol", "volume column"),
    ("fx", "effect column, labels"),
    ("rownum", "row numbers"),
    ("hl_minor", "every-beat row highlight"),
    (
        "hl_major",
        "every-bar row highlight, selected-but-unfocused items",
    ),
    ("play_bg", "playing row"),
    ("cursor_bg", "cursor / selected item background"),
    ("cursor_fg", "cursor / selected item text"),
    ("select_bg", "block selection"),
    ("accent", "titles, headers, active keys"),
    (
        "accent2",
        "second accent: active screen, file names, meters",
    ),
    ("peak", "meter peaks, status messages"),
    ("muted", "muted channels"),
    ("gradient_1", "title-bar / slider gradient start"),
    ("gradient_2", "gradient middle"),
    ("gradient_3", "gradient end"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub name: String,
    /// One colour per entry of [`ROLES`].
    pub colors: [Rgb; ROLES.len()],
}

const fn rgb(v: u32) -> Rgb {
    Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Built-in palettes, colours in [`ROLES`] order.
const BUILTIN: [(&str, [u32; ROLES.len()]); 6] = [
    (
        "Miami Night",
        [
            0x0d0221, 0x1a0b3d, 0x3d1f6e, 0x05010f, 0xc8b6ff, 0x4a3d66, 0x2de2e6, 0xff2a6d,
            0xff9e3d, 0xb967ff, 0x6b2d8f, 0x241052, 0x2e1466, 0x0f3b57, 0xff2a6d, 0x0d0221,
            0x4b1d78, 0xff2a6d, 0x2de2e6, 0xfdfd96, 0x4a3d66, 0xff2a6d, 0xb967ff, 0x2de2e6,
        ],
    ),
    (
        "DOS Blue",
        [
            0x000060, 0x0000a8, 0x5c5cff, 0x000030, 0xc0c0c0, 0x6c6cb8, 0xffff55, 0x55ffff,
            0x55ff55, 0xff8cff, 0x8c8cd8, 0x00007c, 0x10108c, 0x005c5c, 0xc0c0c0, 0x000060,
            0x3c3cb4, 0xffff55, 0x55ffff, 0xff7878, 0x7474c4, 0x55ffff, 0xc0c0c0, 0xffff55,
        ],
    ),
    (
        "Amber CRT",
        [
            0x0c0700, 0x1a1000, 0x4d3300, 0x050300, 0xffb000, 0x6b4a00, 0xffcc33, 0xff8c1a,
            0xffb84d, 0xe69500, 0x8a5c00, 0x1f1400, 0x2c1c00, 0x3d2600, 0xffb000, 0x0c0700,
            0x4d3300, 0xffaa00, 0xffd27a, 0xfff0c0, 0x7f5a00, 0xff8800, 0xffb000, 0xffe0a0,
        ],
    ),
    (
        "Green Phosphor",
        [
            0x020c04, 0x06180a, 0x1d4d26, 0x010502, 0x6cf08c, 0x2e6b3a, 0xa8ffbe, 0x33ff66,
            0x8cff9e, 0x4ccc6c, 0x2f8a45, 0x0a2010, 0x0f2a16, 0x12401e, 0x6cf08c, 0x020c04,
            0x1f5c2c, 0x33ff66, 0xb8ffc8, 0xeaffef, 0x285a32, 0x1aa640, 0x33ff66, 0xc8ffd4,
        ],
    ),
    (
        "Arctic",
        [
            0x1e222a, 0x2e3440, 0x4c566a, 0x15181e, 0xd8dee9, 0x616e88, 0x88c0d0, 0xd47f87,
            0xebcb8b, 0xc4a0bd, 0x5e81ac, 0x323946, 0x3b4252, 0x2e4a5a, 0x88c0d0, 0x1e222a,
            0x434c5e, 0x81a1c1, 0x8fbcbb, 0xebcb8b, 0x6f7890, 0x5e81ac, 0x88c0d0, 0xa3be8c,
        ],
    ),
    (
        "Paper",
        [
            0xf4f1ea, 0xe8e3d6, 0xffffff, 0xb5ae9c, 0x2b2b2b, 0x8f8873, 0x1f5fa8, 0xb3261e,
            0xa85a00, 0x6b3fa0, 0x8a8370, 0xece6d8, 0xe0d8c4, 0xcfe3f0, 0x1f5fa8, 0xffffff,
            0xd6cbe8, 0xb3261e, 0x146270, 0x8a5600, 0x9a937f, 0xb3261e, 0x6b3fa0, 0x1f5fa8,
        ],
    ),
];

pub const DEFAULT_THEME: &str = "Miami Night";

impl Palette {
    pub fn builtin() -> Vec<Palette> {
        BUILTIN
            .iter()
            .map(|(name, c)| Palette {
                name: name.to_string(),
                colors: c.map(rgb),
            })
            .collect()
    }

    pub fn default_palette() -> Palette {
        Self::builtin().remove(0)
    }

    pub fn get(&self, role: &str) -> Option<Rgb> {
        ROLES
            .iter()
            .position(|(r, _)| *r == role)
            .map(|i| self.colors[i])
    }

    /// Parses a theme file:
    ///
    /// ```text
    /// # comments start with '#' at the beginning of a line
    /// name = My Theme
    /// base = Miami Night      (optional: start from this theme, then override)
    /// bg = #0d0221
    /// accent = #ff2a6d
    /// ```
    ///
    /// Roles not mentioned keep the base theme's colours. `known` resolves `base`.
    /// Returns the palette and any warnings (unknown keys, bad colours).
    pub fn parse(text: &str, known: &[Palette]) -> Result<(Palette, Vec<String>), String> {
        let mut pairs = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                return Err(format!("line {}: expected `role = #rrggbb`", n + 1));
            };
            pairs.push((n + 1, k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
        let name = pairs
            .iter()
            .find(|(_, k, _)| k == "name")
            .map(|(_, _, v)| v.clone())
            .filter(|v| !v.is_empty())
            .ok_or("missing `name = …`")?;
        let mut warnings = Vec::new();
        let mut p = match pairs.iter().find(|(_, k, _)| k == "base") {
            Some((n, _, b)) => match known.iter().find(|t| t.name.eq_ignore_ascii_case(b)) {
                Some(t) => t.clone(),
                None => {
                    warnings.push(format!("line {n}: unknown base theme {b:?}"));
                    Self::default_palette()
                }
            },
            None => Self::default_palette(),
        };
        p.name = name;
        for (n, k, v) in &pairs {
            if k == "name" || k == "base" {
                continue;
            }
            // allow a trailing comment after the colour
            let v = v.split_whitespace().next().unwrap_or("");
            match (ROLES.iter().position(|(r, _)| r == k), Rgb::parse(v)) {
                (Some(i), Some(c)) => p.colors[i] = c,
                (Some(_), None) => warnings.push(format!("line {n}: bad colour {v:?} for {k}")),
                (None, _) => warnings.push(format!("line {n}: unknown role {k:?}")),
            }
        }
        Ok((p, warnings))
    }

    /// Theme-file text for this palette, with every role spelled out and explained.
    pub fn to_file(&self) -> String {
        let mut s = format!(
            "# Trackking colour theme. Edit the colours (#rrggbb), save, then press r in the\n\
             # Setup screen (F12) to reload. Roles left out keep the `base` theme's colours.\n\
             name = {}\n",
            self.name
        );
        for ((role, what), c) in ROLES.iter().zip(self.colors) {
            s += &format!("{:<11}= {}    # {what}\n", role, c.hex());
        }
        s
    }
}

/// A theme on offer: built in, or loaded from a file in the user's themes folder.
#[derive(Clone, Debug)]
pub struct ThemeEntry {
    pub palette: Palette,
    pub path: Option<PathBuf>,
}

/// Folder for user theme files (`*.theme`).
pub fn themes_dir() -> PathBuf {
    crate::config::config_dir().join("themes")
}

/// Built-in themes followed by the user's, sorted by name. A user theme with a built-in's name
/// replaces it. Returns load problems as messages.
pub fn available(dir: &Path) -> (Vec<ThemeEntry>, Vec<String>) {
    let builtin = Palette::builtin();
    let mut out: Vec<ThemeEntry> = builtin
        .iter()
        .map(|p| ThemeEntry {
            palette: p.clone(),
            path: None,
        })
        .collect();
    let mut problems = Vec::new();
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|e| e == "theme"))
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    for path in files {
        let fname = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let parsed = std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|t| Palette::parse(&t, &builtin));
        match parsed {
            Ok((p, warnings)) => {
                problems.extend(warnings.into_iter().map(|w| format!("{fname}: {w}")));
                let entry = ThemeEntry {
                    palette: p,
                    path: Some(path),
                };
                match out
                    .iter_mut()
                    .find(|e| e.palette.name.eq_ignore_ascii_case(&entry.palette.name))
                {
                    Some(existing) => *existing = entry,
                    None => out.push(entry),
                }
            }
            Err(e) => problems.push(format!("{fname}: {e}")),
        }
    }
    (out, problems)
}

pub struct Theme {
    pub name: String,
    pub truecolor: bool,
    pub bg: Color,
    pub panel: Color,
    pub edge_hi: Color,
    pub edge_lo: Color,
    pub text: Color,
    pub dim: Color,
    pub note: Color,
    pub inst: Color,
    pub vol: Color,
    pub fx: Color,
    pub rownum: Color,
    pub hl_minor: Color,
    pub hl_major: Color,
    pub play_bg: Color,
    pub cursor_bg: Color,
    pub cursor_fg: Color,
    pub select_bg: Color,
    pub accent: Color,
    pub accent2: Color,
    pub peak: Color,
    pub muted: Color,
    gradient: [Rgb; 3],
}

fn detect_truecolor() -> bool {
    match std::env::var("COLORTERM") {
        Ok(v) => v.contains("truecolor") || v.contains("24bit"),
        Err(_) => {
            // macOS Terminal.app does not support truecolor; iTerm2/WezTerm/kitty/Ghostty do.
            matches!(
                std::env::var("TERM_PROGRAM").as_deref(),
                Ok("iTerm.app") | Ok("WezTerm") | Ok("ghostty") | Ok("vscode")
            ) || std::env::var("KITTY_WINDOW_ID").is_ok()
        }
    }
}

/// Nearest colour in the xterm 256-colour palette (6×6×6 cube + grey ramp).
pub fn nearest_256(c: Rgb) -> u8 {
    const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    let idx = |v: u8| -> usize {
        LEVELS
            .iter()
            .enumerate()
            .min_by_key(|(_, l)| (**l as i32 - v as i32).abs())
            .map(|(i, _)| i)
            .unwrap_or(0)
    };
    let (r, g, b) = (idx(c.0), idx(c.1), idx(c.2));
    let cube = 16 + 36 * r + 6 * g + b;
    let cube_rgb = (LEVELS[r], LEVELS[g], LEVELS[b]);
    let avg = (c.0 as u32 + c.1 as u32 + c.2 as u32) / 3;
    let gi = ((avg.saturating_sub(8)) / 10).min(23);
    let gv = (8 + gi * 10) as u8;
    let dist = |a: (u8, u8, u8)| {
        let d = |x: u8, y: u8| (x as i32 - y as i32).pow(2);
        d(a.0, c.0) + d(a.1, c.1) + d(a.2, c.2)
    };
    if dist((gv, gv, gv)) < dist(cube_rgb) {
        232 + gi as u8
    } else {
        cube as u8
    }
}

impl Theme {
    pub fn miami_night() -> Self {
        Self::from_palette(&Palette::default_palette())
    }

    pub fn from_palette(p: &Palette) -> Self {
        Self::with_truecolor(p, detect_truecolor())
    }

    pub fn with_truecolor(p: &Palette, truecolor: bool) -> Self {
        let c = |role: &str| {
            let x = p.get(role).expect("known role");
            if truecolor {
                Color::Rgb(x.0, x.1, x.2)
            } else {
                Color::Indexed(nearest_256(x))
            }
        };
        Theme {
            name: p.name.clone(),
            truecolor,
            bg: c("bg"),
            panel: c("panel"),
            edge_hi: c("edge_hi"),
            edge_lo: c("edge_lo"),
            text: c("text"),
            dim: c("dim"),
            note: c("note"),
            inst: c("inst"),
            vol: c("vol"),
            fx: c("fx"),
            rownum: c("rownum"),
            hl_minor: c("hl_minor"),
            hl_major: c("hl_major"),
            play_bg: c("play_bg"),
            cursor_bg: c("cursor_bg"),
            cursor_fg: c("cursor_fg"),
            select_bg: c("select_bg"),
            accent: c("accent"),
            accent2: c("accent2"),
            peak: c("peak"),
            muted: c("muted"),
            gradient: [
                p.get("gradient_1").unwrap(),
                p.get("gradient_2").unwrap(),
                p.get("gradient_3").unwrap(),
            ],
        }
    }

    pub fn color(&self, x: Rgb) -> Color {
        if self.truecolor {
            Color::Rgb(x.0, x.1, x.2)
        } else {
            Color::Indexed(nearest_256(x))
        }
    }

    /// Three-stop gradient used for the title bar and sliders.
    pub fn gradient(&self, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let [g1, g2, g3] = self.gradient;
        let (a, b, u) = if t < 0.5 {
            (g1, g2, t * 2.0)
        } else {
            (g2, g3, (t - 0.5) * 2.0)
        };
        let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * u).round() as u8;
        self.color(Rgb(l(a.0, b.0), l(a.1, b.1), l(a.2, b.2)))
    }

    /// Meter colour: accent2 → accent → peak.
    pub fn meter(&self, t: f32) -> Color {
        if t < 0.6 {
            self.accent2
        } else if t < 0.9 {
            self.accent
        } else {
            self.peak
        }
    }

    pub fn base(&self) -> Style {
        Style::default().fg(self.text).bg(self.bg)
    }
    pub fn panel_style(&self) -> Style {
        Style::default().fg(self.text).bg(self.panel)
    }
    pub fn label(&self) -> Style {
        Style::default().fg(self.fx).bg(self.panel)
    }
    pub fn value(&self) -> Style {
        Style::default()
            .fg(self.note)
            .bg(self.panel)
            .add_modifier(Modifier::BOLD)
    }
    pub fn cursor(&self) -> Style {
        Style::default()
            .fg(self.cursor_fg)
            .bg(self.cursor_bg)
            .add_modifier(Modifier::BOLD)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn miami_night_is_unchanged() {
        let p = Palette::default_palette();
        assert_eq!(p.name, DEFAULT_THEME);
        assert_eq!(p.get("bg"), Some(Rgb(0x0d, 0x02, 0x21)));
        assert_eq!(p.get("cursor_bg"), Some(Rgb(0xff, 0x2a, 0x6d)));
        assert_eq!(p.get("gradient_3"), Some(Rgb(0x2d, 0xe2, 0xe6)));
    }

    #[test]
    fn theme_files_round_trip_and_inherit() {
        let builtin = Palette::builtin();
        for p in &builtin {
            let (back, warnings) = Palette::parse(&p.to_file(), &builtin).unwrap();
            assert!(warnings.is_empty(), "{warnings:?}");
            assert_eq!(&back, p);
        }
        let text =
            "# mine\nname = Mine\nbase = arctic\naccent = #f0a\nbogus = #000000\nbg = nope\n";
        let (p, warnings) = Palette::parse(text, &builtin).unwrap();
        assert_eq!(p.name, "Mine");
        assert_eq!(p.get("accent"), Some(Rgb(0xff, 0x00, 0xaa)));
        assert_eq!(p.get("note"), builtin[4].get("note"), "inherits Arctic");
        assert_eq!(p.get("bg"), builtin[4].get("bg"), "bad colour keeps base");
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert!(
            Palette::parse("bg = #000000", &builtin).is_err(),
            "needs a name"
        );
    }

    #[test]
    fn user_themes_load_and_override() {
        let dir = std::env::temp_dir().join(format!("tkk-themes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.theme"), "name = Neon Mint\nbase = Paper\n").unwrap();
        std::fs::write(dir.join("b.theme"), "name = Arctic\nbg = #000000\n").unwrap();
        std::fs::write(dir.join("c.theme"), "nothing here\n").unwrap();
        let (themes, problems) = available(&dir);
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(themes.len(), BUILTIN.len() + 1);
        let arctic = themes.iter().find(|t| t.palette.name == "Arctic").unwrap();
        assert!(arctic.path.is_some(), "user file replaces the built-in");
        assert_eq!(arctic.palette.get("bg"), Some(Rgb(0, 0, 0)));
        assert_eq!(problems.len(), 1, "{problems:?}");
    }
}
