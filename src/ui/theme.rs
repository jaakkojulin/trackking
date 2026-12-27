//! "Miami Night" palette: synthwave neon on deep navy. Truecolor when available,
//! otherwise nearest xterm-256 colours.

use ratatui::style::{Color, Modifier, Style};

#[derive(Clone, Copy)]
pub struct Rgb(pub u8, pub u8, pub u8);

const BG: Rgb = Rgb(0x0d, 0x02, 0x21);
const PANEL: Rgb = Rgb(0x1a, 0x0b, 0x3d);
const EDGE_HI: Rgb = Rgb(0x3d, 0x1f, 0x6e);
const EDGE_LO: Rgb = Rgb(0x05, 0x01, 0x0f);
const TEXT: Rgb = Rgb(0xc8, 0xb6, 0xff);
const DIM: Rgb = Rgb(0x4a, 0x3d, 0x66);
const CYAN: Rgb = Rgb(0x2d, 0xe2, 0xe6);
const PINK: Rgb = Rgb(0xff, 0x2a, 0x6d);
const ORANGE: Rgb = Rgb(0xff, 0x9e, 0x3d);
const PURPLE: Rgb = Rgb(0xb9, 0x67, 0xff);
const ROWNUM: Rgb = Rgb(0x6b, 0x2d, 0x8f);
const HL_MINOR: Rgb = Rgb(0x24, 0x10, 0x52);
const HL_MAJOR: Rgb = Rgb(0x2e, 0x14, 0x66);
const PLAY: Rgb = Rgb(0x0f, 0x3b, 0x57);
const YELLOW: Rgb = Rgb(0xfd, 0xfd, 0x96);
const SELECT: Rgb = Rgb(0x4b, 0x1d, 0x78);

pub struct Theme {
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
    pub cyan: Color,
    pub yellow: Color,
    pub muted: Color,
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
        let tc = detect_truecolor();
        let c = |x: Rgb| {
            if tc {
                Color::Rgb(x.0, x.1, x.2)
            } else {
                Color::Indexed(nearest_256(x))
            }
        };
        Theme {
            truecolor: tc,
            bg: c(BG),
            panel: c(PANEL),
            edge_hi: c(EDGE_HI),
            edge_lo: c(EDGE_LO),
            text: c(TEXT),
            dim: c(DIM),
            note: c(CYAN),
            inst: c(PINK),
            vol: c(ORANGE),
            fx: c(PURPLE),
            rownum: c(ROWNUM),
            hl_minor: c(HL_MINOR),
            hl_major: c(HL_MAJOR),
            play_bg: c(PLAY),
            cursor_bg: c(PINK),
            cursor_fg: c(BG),
            select_bg: c(SELECT),
            accent: c(PINK),
            cyan: c(CYAN),
            yellow: c(YELLOW),
            muted: c(DIM),
        }
    }

    pub fn color(&self, x: Rgb) -> Color {
        if self.truecolor {
            Color::Rgb(x.0, x.1, x.2)
        } else {
            Color::Indexed(nearest_256(x))
        }
    }

    /// Pink → purple → cyan gradient used for the title bar.
    pub fn gradient(&self, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let (a, b, u) = if t < 0.5 {
            (PINK, PURPLE, t * 2.0)
        } else {
            (PURPLE, CYAN, (t - 0.5) * 2.0)
        };
        let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * u).round() as u8;
        self.color(Rgb(l(a.0, b.0), l(a.1, b.1), l(a.2, b.2)))
    }

    /// Meter colour: cyan → pink → yellow at peak.
    pub fn meter(&self, t: f32) -> Color {
        if t < 0.6 {
            self.cyan
        } else if t < 0.9 {
            self.accent
        } else {
            self.yellow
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
