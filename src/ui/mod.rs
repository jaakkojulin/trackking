//! Terminal UI rendering (Impulse Tracker layout, Miami Night colours).

mod help;
mod instruments;
mod orders;
mod pattern;
mod settings;
pub mod theme;

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::symbols::Marker;
use ratatui::widgets::Widget;
use ratatui::widgets::canvas::{Canvas, Line as CLine};

use crate::app::{App, Modal, Screen};
use crate::engine::PlayMode;
use theme::Theme;

pub fn put(buf: &mut Buffer, x: u16, y: u16, s: &str, style: Style, max_x: u16) {
    if x >= max_x || y >= buf.area.bottom() || x >= buf.area.right() {
        return;
    }
    let w = (max_x.min(buf.area.right()) - x) as usize;
    buf.set_stringn(x, y, s, w, style);
}

pub fn fill(buf: &mut Buffer, area: Rect, style: Style) {
    let area = area.intersection(buf.area);
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let c = &mut buf[(x, y)];
            c.set_symbol(" ");
            c.set_style(style);
        }
    }
}

/// IT-style raised panel: light top/left edge, dark bottom/right edge. Returns the inner area.
pub fn bevel(buf: &mut Buffer, area: Rect, t: &Theme, title: Option<&str>) -> Rect {
    let area = area.intersection(buf.area);
    if area.width < 3 || area.height < 3 {
        return Rect::default();
    }
    fill(buf, area, t.panel_style());
    let hi = Style::default().fg(t.edge_hi).bg(t.panel);
    let lo = Style::default().fg(t.edge_lo).bg(t.panel);
    let (l, r, top, bot) = (area.left(), area.right() - 1, area.top(), area.bottom() - 1);
    for x in l..=r {
        buf[(x, top)].set_symbol("▀").set_style(hi);
        buf[(x, bot)].set_symbol("▄").set_style(lo);
    }
    for y in top + 1..bot {
        buf[(l, y)].set_symbol("▌").set_style(hi);
        buf[(r, y)].set_symbol("▐").set_style(lo);
    }
    if let Some(title) = title {
        let s = format!(" {title} ");
        let x = l + 2;
        put(
            buf,
            x,
            top,
            &s,
            Style::default()
                .fg(t.panel)
                .bg(t.accent)
                .add_modifier(Modifier::BOLD),
            r,
        );
    }
    Rect::new(l + 1, top + 1, area.width - 2, area.height - 2)
}

pub fn draw(f: &mut Frame, app: &mut App) {
    let area = f.area();
    let base = app.theme.base();
    fill(f.buffer_mut(), area, base);
    if area.width < 60 || area.height < 20 {
        put(
            f.buffer_mut(),
            0,
            0,
            "Terminal too small (need 60×20)",
            base,
            area.width,
        );
        return;
    }
    let header = Rect::new(0, 0, area.width, 8);
    let body = Rect::new(0, 8, area.width, area.height - 9);
    let footer = Rect::new(0, area.height - 1, area.width, 1);
    draw_header(f, app, header);
    match app.screen {
        Screen::Pattern => pattern::draw(f.buffer_mut(), app, body),
        Screen::Instruments => instruments::draw(f, app, body),
        Screen::Orders => orders::draw(f.buffer_mut(), app, body),
        Screen::Settings => settings::draw(f.buffer_mut(), app, body),
        Screen::Help => help::draw(f.buffer_mut(), app, body),
    }
    draw_footer(f.buffer_mut(), app, footer);
    if app.modal.is_some() {
        draw_modal(f.buffer_mut(), app, area);
    }
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let buf = f.buffer_mut();
    // title bar with neon gradient
    fill(
        buf,
        Rect::new(0, 0, area.width, 1),
        Style::default().bg(t.panel),
    );
    let title = "░▒▓ T R A C K K I N G ▓▒░";
    let n = title.chars().count();
    let x0 = area.width.saturating_sub(n as u16) / 2;
    for (i, ch) in title.chars().enumerate() {
        let c = t.gradient(i as f32 / (n - 1) as f32);
        let mut s = [0u8; 4];
        buf[(x0 + i as u16, 0)]
            .set_symbol(ch.encode_utf8(&mut s))
            .set_style(
                Style::default()
                    .fg(c)
                    .bg(t.panel)
                    .add_modifier(Modifier::BOLD),
            );
    }
    put(
        buf,
        1,
        0,
        "Miami Night",
        Style::default().fg(t.dim).bg(t.panel),
        area.width,
    );
    let ver = concat!("v", env!("TRACKKING_VERSION"));
    put(
        buf,
        area.width - ver.len() as u16 - 1,
        0,
        ver,
        Style::default().fg(t.dim).bg(t.panel),
        area.width,
    );

    let scope_w = 42.min(area.width / 3);
    let info = bevel(buf, Rect::new(0, 1, area.width - scope_w, 7), t, None);
    let scope_box = bevel(buf, Rect::new(area.width - scope_w, 1, scope_w, 7), t, None);

    let lab = t.label();
    let val = t.value();
    let txt = t.panel_style();
    let mx = info.right();
    let col2 = info.x + info.width / 2;
    let y = info.y;
    let m = &app.mon;

    put(buf, info.x + 1, y, "Song", lab, mx);
    put(buf, info.x + 8, y, &app.song.name, val, col2 - 1);
    let file = app
        .path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "(unsaved)".into());
    put(buf, info.x + 1, y + 1, "File", lab, mx);
    put(
        buf,
        info.x + 8,
        y + 1,
        &format!("{}{}", file, if app.dirty { " *" } else { "" }),
        txt,
        col2 - 1,
    );
    put(buf, info.x + 1, y + 2, "Instr", lab, mx);
    let inst = app.song.instrument(app.cur_inst);
    let iname = inst
        .map(|i| format!("{:02} {} {}", app.cur_inst, i.type_tag(), i.name))
        .unwrap_or_default();
    put(
        buf,
        info.x + 8,
        y + 2,
        &iname,
        Style::default().fg(t.inst).bg(t.panel),
        col2 - 1,
    );
    put(buf, info.x + 1, y + 3, "Audio", lab, mx);
    let audio = if app.audio.is_running() {
        format!(
            "{} · {} Hz · {} · CPU {:>3.0}%",
            app.audio.device_name,
            app.audio.sample_rate,
            app.audio
                .buffer_frames
                .map(|b| format!("{b} fr"))
                .unwrap_or_else(|| "auto".into()),
            m.load * 100.0
        )
    } else {
        "not running — F12 to choose a device".into()
    };
    put(buf, info.x + 8, y + 3, &audio, txt, mx);
    put(buf, info.x + 1, y + 4, "MIDI", lab, mx);
    let ins = app.midi.connected_inputs();
    let midi = format!(
        "in: {}  out: {}{}",
        if ins.is_empty() {
            "none".to_string()
        } else {
            ins.join(", ")
        },
        app.midi.connected_output().unwrap_or_else(|| "none".into()),
        if app.midi.has_virtual_ports() {
            "  (+virtual ports)"
        } else {
            ""
        }
    );
    put(buf, info.x + 8, y + 4, &midi, txt, mx);

    // column 2: position
    let playing = m.mode != PlayMode::Stopped;
    let nord = app.song.orders.len();
    let (ord, pat, row) = if playing {
        (m.order, m.pattern, m.row)
    } else {
        (app.order_cursor, app.cur_pattern, app.cur_row)
    };
    let rows = app.song.patterns.get(pat).map(|p| p.rows).unwrap_or(64);
    put(buf, col2, y, "Order", lab, mx);
    put(
        buf,
        col2 + 7,
        y,
        &format!("{:03}/{:03}", ord, nord.saturating_sub(1)),
        val,
        mx,
    );
    put(buf, col2 + 16, y, "Pattern", lab, mx);
    put(buf, col2 + 24, y, &format!("{pat:03}"), val, mx);
    put(buf, col2 + 29, y, "Row", lab, mx);
    put(
        buf,
        col2 + 33,
        y,
        &format!("{:03}/{:03}", row, rows - 1),
        val,
        mx,
    );
    put(buf, col2, y + 1, "Tempo", lab, mx);
    put(
        buf,
        col2 + 7,
        y + 1,
        &format!("{:3}", if playing { m.tempo } else { app.song.tempo }),
        val,
        mx,
    );
    put(buf, col2 + 16, y + 1, "Speed", lab, mx);
    put(
        buf,
        col2 + 24,
        y + 1,
        &format!("{:2}", if playing { m.speed } else { app.song.speed }),
        val,
        mx,
    );
    put(buf, col2 + 29, y + 1, "Vox", lab, mx);
    put(buf, col2 + 33, y + 1, &format!("{:3}", m.voices), val, mx);
    put(buf, col2, y + 2, "Octave", lab, mx);
    put(buf, col2 + 7, y + 2, &format!("{}", app.octave), val, mx);
    put(buf, col2 + 16, y + 2, "Step", lab, mx);
    put(
        buf,
        col2 + 24,
        y + 2,
        &format!("{}", app.edit_step),
        val,
        mx,
    );
    let state = match m.mode {
        PlayMode::Stopped => ("STOP", t.dim),
        PlayMode::Song => ("PLAY SONG", t.cyan),
        PlayMode::Pattern => ("PLAY PATT", t.cyan),
    };
    put(
        buf,
        col2,
        y + 3,
        state.0,
        Style::default()
            .fg(state.1)
            .bg(t.panel)
            .add_modifier(Modifier::BOLD),
        mx,
    );
    if app.edit_mode {
        put(
            buf,
            col2 + 11,
            y + 3,
            " EDIT ",
            Style::default()
                .fg(t.panel)
                .bg(t.accent)
                .add_modifier(Modifier::BOLD),
            mx,
        );
    }
    if app.follow {
        put(
            buf,
            col2 + 18,
            y + 3,
            "FOLLOW",
            Style::default().fg(t.cyan).bg(t.panel),
            mx,
        );
    }

    // scope + master VU
    let scope_area = Rect::new(
        scope_box.x,
        scope_box.y,
        scope_box.width,
        scope_box.height.saturating_sub(2),
    );
    let pts: Vec<f32> = m.scope.to_vec();
    let (cyan, pink, yellow) = (t.cyan, t.accent, t.yellow);
    let w = scope_area.width as usize * 2;
    Canvas::default()
        .background_color(t.panel)
        .marker(Marker::Braille)
        .x_bounds([0.0, w as f64])
        .y_bounds([-1.0, 1.0])
        .paint(move |ctx| {
            let step = pts.len() as f64 / w as f64;
            let mut prev = (0.0, pts[0] as f64);
            for i in 1..w {
                let v = pts[((i as f64 * step) as usize).min(pts.len() - 1)] as f64;
                let a = v.abs();
                let color = if a > 0.9 {
                    yellow
                } else if a > 0.5 {
                    pink
                } else {
                    cyan
                };
                ctx.draw(&CLine {
                    x1: prev.0,
                    y1: prev.1,
                    x2: i as f64,
                    y2: v,
                    color,
                });
                prev = (i as f64, v);
            }
        })
        .render(scope_area, buf);
    let vu_y = scope_box.bottom() - 2;
    for (i, lvl) in app.vu_master.iter().enumerate() {
        draw_meter(
            buf,
            t,
            scope_box.x,
            vu_y + i as u16,
            scope_box.width,
            *lvl,
            if i == 0 { "L" } else { "R" },
        );
    }
}

/// Horizontal level meter with a dB-ish scale.
pub fn draw_meter(
    buf: &mut Buffer,
    t: &Theme,
    x: u16,
    y: u16,
    width: u16,
    level: f32,
    label: &str,
) {
    put(
        buf,
        x,
        y,
        label,
        Style::default().fg(t.dim).bg(t.panel),
        x + width,
    );
    let w = width.saturating_sub(2) as usize;
    let db = 20.0 * level.max(1e-5).log10();
    let frac = ((db + 48.0) / 48.0).clamp(0.0, 1.0);
    let lit = (frac * w as f32).round() as usize;
    for i in 0..w {
        let pos = i as f32 / w as f32;
        let (sym, fg) = if i < lit {
            ("■", t.meter(pos))
        } else {
            ("·", t.edge_hi)
        };
        buf[(x + 2 + i as u16, y)]
            .set_symbol(sym)
            .set_style(Style::default().fg(fg).bg(t.panel));
    }
}

fn draw_footer(buf: &mut Buffer, app: &App, area: Rect) {
    let t = &app.theme;
    fill(buf, area, Style::default().bg(t.panel));
    let keys: [(&str, &str, Screen); 5] = [
        ("F1", "Help", Screen::Help),
        ("F2", "Pattern", Screen::Pattern),
        ("F3", "Instr", Screen::Instruments),
        ("F4", "Song", Screen::Orders),
        ("F12", "Setup", Screen::Settings),
    ];
    let mut x = 0u16;
    for (k, label, scr) in keys {
        let active = app.screen == scr;
        put(
            buf,
            x,
            area.y,
            k,
            Style::default()
                .fg(t.panel)
                .bg(if active { t.cyan } else { t.accent }),
            area.right(),
        );
        x += k.len() as u16;
        let s = format!("{label} ");
        put(
            buf,
            x,
            area.y,
            &s,
            Style::default()
                .fg(if active { t.cyan } else { t.text })
                .bg(t.panel),
            area.right(),
        );
        x += s.len() as u16;
    }
    let extra = "F5 Play F6 Pat F8 Stop ^S Save ^E Export ^Q Quit";
    put(
        buf,
        x + 1,
        area.y,
        extra,
        Style::default().fg(t.dim).bg(t.panel),
        area.right(),
    );
    x += extra.len() as u16 + 2;
    if let Some((m, _)) = &app.message {
        let w = m.chars().count() as u16;
        let mx = area.right().saturating_sub(w + 1).max(x);
        put(
            buf,
            mx,
            area.y,
            m,
            Style::default()
                .fg(t.yellow)
                .bg(t.panel)
                .add_modifier(Modifier::BOLD),
            area.right(),
        );
    }
}

fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    )
}

fn draw_modal(buf: &mut Buffer, app: &App, area: Rect) {
    let t = &app.theme;
    let Some(modal) = &app.modal else { return };
    let txt = t.panel_style();
    let sel = t.cursor();
    match modal {
        Modal::ConfirmQuit => {
            let r = bevel(buf, centered(area, 50, 5), t, Some("Quit"));
            put(
                buf,
                r.x + 1,
                r.y + 1,
                "Song has unsaved changes.",
                txt,
                r.right(),
            );
            put(
                buf,
                r.x + 1,
                r.y + 2,
                "Y = quit   S = save & quit   any key = cancel",
                t.label(),
                r.right(),
            );
        }
        Modal::ConfirmNew => {
            let r = bevel(buf, centered(area, 50, 5), t, Some("New song"));
            put(
                buf,
                r.x + 1,
                r.y + 1,
                "Discard the current song and start fresh?",
                txt,
                r.right(),
            );
            put(
                buf,
                r.x + 1,
                r.y + 2,
                "Y = yes   any key = cancel",
                t.label(),
                r.right(),
            );
        }
        Modal::Prompt(p) => {
            let r = bevel(buf, centered(area, 64, 5), t, Some(&p.title));
            fill(
                buf,
                Rect::new(r.x + 1, r.y + 1, r.width - 2, 1),
                Style::default().bg(t.bg),
            );
            let s = format!("{}▏", p.text);
            let w = (r.width - 3) as usize;
            let shown: String = if s.chars().count() > w {
                s.chars().skip(s.chars().count() - w).collect()
            } else {
                s
            };
            put(
                buf,
                r.x + 1,
                r.y + 1,
                &shown,
                Style::default().fg(t.cyan).bg(t.bg),
                r.right() - 1,
            );
            put(
                buf,
                r.x + 1,
                r.y + 2,
                "Enter = OK   Esc = cancel   ^U = clear",
                t.label(),
                r.right(),
            );
        }
        Modal::Picker(p) => {
            let title = format!("Presets → instrument {:02}", p.slot + 1);
            let r = bevel(
                buf,
                centered(area, 76, area.height.saturating_sub(4).min(30)),
                t,
                Some(&title),
            );
            let cats = crate::app::Picker::categories();
            let dim = Style::default().fg(t.dim).bg(t.panel);
            for (i, c) in cats.iter().enumerate() {
                let y = r.y + 1 + i as u16;
                if y >= r.bottom() - 2 {
                    break;
                }
                let st = if i == p.cat {
                    Style::default()
                        .fg(t.accent)
                        .bg(t.hl_major)
                        .add_modifier(Modifier::BOLD)
                } else {
                    t.label()
                };
                fill(buf, Rect::new(r.x + 1, y, 20, 1), st);
                put(buf, r.x + 2, y, c, st, r.x + 21);
            }
            let names = p.names();
            let lx = r.x + 23;
            let list_h = r.height.saturating_sub(4) as usize;
            let top = p
                .cursor
                .saturating_sub(list_h / 2)
                .min(names.len().saturating_sub(list_h));
            if names.is_empty() {
                let msg = if p.is_user() {
                    "No user presets yet: Ctrl-W saves the current instrument"
                } else {
                    "(empty)"
                };
                put(buf, lx, r.y + 1, msg, dim, r.right() - 1);
            }
            for (i, n) in names.iter().enumerate().skip(top).take(list_h) {
                let y = r.y + 1 + (i - top) as u16;
                let st = if i == p.cursor {
                    sel
                } else {
                    Style::default().fg(t.cyan).bg(t.panel)
                };
                fill(buf, Rect::new(lx, y, 26, 1), st);
                put(buf, lx + 1, y, n, st, lx + 26);
            }
            // details of the auditioned instrument
            let inst = &app.song.instruments[p.slot];
            let dx = lx + 28;
            let kind = crate::instrument::InstrumentKind::TYPE_NAMES[inst.kind.type_index()];
            put(buf, dx, r.y + 1, kind, t.value(), r.right() - 1);
            let extra = match &inst.kind {
                crate::instrument::InstrumentKind::Analog(a) => {
                    let w = crate::instrument::Wave::NAMES;
                    let mut v = vec![format!("{} + {}", w[a.osc1.index()], w[a.osc2.index()])];
                    v.push(crate::instrument::FilterType::NAMES[a.filter.index()].to_string());
                    if a.unison > 1 {
                        v.push(format!("{} voice unison", a.unison));
                    }
                    if a.sync {
                        v.push("hard sync".into());
                    }
                    v
                }
                crate::instrument::InstrumentKind::Fm(f) => {
                    vec![format!("algorithm {}", f.algorithm + 1)]
                }
                _ => vec![],
            };
            for (i, e) in extra.iter().enumerate() {
                put(buf, dx, r.y + 2 + i as u16, e, t.label(), r.right() - 1);
            }
            let sends = format!(
                "delay {:.0}% · reverb {:.0}%",
                inst.delay_send * 100.0,
                inst.reverb_send * 100.0
            );
            put(buf, dx, r.y + 7, &sends, dim, r.right() - 1);
            put(
                buf,
                dx,
                r.y + 9,
                "Play keys to audition",
                dim,
                r.right() - 1,
            );
            put(
                buf,
                dx,
                r.y + 10,
                &format!("octave {}  (* / change)", app.octave),
                dim,
                r.right() - 1,
            );
            if p.is_user() {
                put(buf, dx, r.y + 12, "Folder:", dim, r.right() - 1);
                let d = crate::instrument::library::dir().display().to_string();
                for (i, chunk) in d
                    .as_bytes()
                    .chunks((r.right() - dx - 1) as usize)
                    .enumerate()
                    .take(4)
                {
                    put(
                        buf,
                        dx,
                        r.y + 13 + i as u16,
                        &String::from_utf8_lossy(chunk),
                        dim,
                        r.right() - 1,
                    );
                }
            }
            put(
                buf,
                r.x + 1,
                r.bottom() - 1,
                "◂▸ category · ▴▾ preset · Enter use · Esc cancel · ^W saves user preset",
                dim,
                r.right(),
            );
        }
        Modal::Browser(b) => {
            let title = match b.purpose {
                crate::app::BrowseFor::Song => "Load song".to_string(),
                crate::app::BrowseFor::Sample(i) => {
                    format!("Load sample into instrument {:02}", i + 1)
                }
            };
            let r = bevel(buf, centered(area, 72, area.height - 4), t, Some(&title));
            put(
                buf,
                r.x + 1,
                r.y,
                &b.dir.display().to_string(),
                t.label(),
                r.right(),
            );
            let list_h = r.height.saturating_sub(3) as usize;
            let top = b
                .cursor
                .saturating_sub(list_h / 2)
                .min(b.entries.len().saturating_sub(list_h));
            for (i, (name, is_dir)) in b.entries.iter().enumerate().skip(top).take(list_h) {
                let y = r.y + 1 + (i - top) as u16;
                let label = if *is_dir {
                    format!("{name}/")
                } else {
                    name.clone()
                };
                let style = if i == b.cursor {
                    sel
                } else if *is_dir {
                    Style::default().fg(t.fx).bg(t.panel)
                } else {
                    Style::default().fg(t.cyan).bg(t.panel)
                };
                fill(buf, Rect::new(r.x + 1, y, r.width - 2, 1), style);
                put(buf, r.x + 2, y, &label, style, r.right() - 1);
            }
            put(
                buf,
                r.x + 1,
                r.bottom() - 1,
                "Enter open · Backspace up · ~ home · letter jump · Esc cancel",
                Style::default().fg(t.dim).bg(t.panel),
                r.right(),
            );
        }
        Modal::Export(d) => {
            let r = bevel(buf, centered(area, 60, 10), t, Some("Export audio"));
            let fields = [
                (
                    "Format",
                    match d.format {
                        crate::export::Format::Wav => "WAV".to_string(),
                        crate::export::Format::Flac => "FLAC".to_string(),
                    },
                ),
                (
                    "Bit depth",
                    if d.bits == 32 {
                        "32-bit float".into()
                    } else {
                        format!("{}-bit", d.bits)
                    },
                ),
                ("Sample rate", format!("{} Hz", d.rate)),
                ("File name", format!("{}.{}", d.name, d.format.ext())),
            ];
            for (i, (l, v)) in fields.iter().enumerate() {
                let y = r.y + 1 + i as u16;
                put(buf, r.x + 2, y, l, t.label(), r.right());
                let style = if d.field == i { sel } else { t.value() };
                let shown = if i < 3 {
                    format!("◂ {v} ▸")
                } else {
                    format!("{v}▏")
                };
                put(buf, r.x + 16, y, &shown, style, r.right() - 1);
            }
            put(
                buf,
                r.x + 2,
                r.y + 6,
                &format!("Folder: {}", app.last_dir.display()),
                Style::default().fg(t.dim).bg(t.panel),
                r.right(),
            );
            put(
                buf,
                r.x + 2,
                r.y + 7,
                "↑↓ field · ◂▸ change · type name · Enter export · Esc",
                t.label(),
                r.right(),
            );
        }
        Modal::Exporting(job) => {
            let r = bevel(buf, centered(area, 60, 6), t, Some("Exporting"));
            put(
                buf,
                r.x + 1,
                r.y + 1,
                &job.path.display().to_string(),
                txt,
                r.right(),
            );
            let pm = job
                .progress
                .permille
                .load(std::sync::atomic::Ordering::Relaxed) as f32
                / 1000.0;
            let w = (r.width - 4) as usize;
            let lit = (pm * w as f32) as usize;
            for i in 0..w {
                let (s, c) = if i < lit {
                    ("█", t.gradient(i as f32 / w as f32))
                } else {
                    ("░", t.edge_hi)
                };
                buf[(r.x + 2 + i as u16, r.y + 2)]
                    .set_symbol(s)
                    .set_style(Style::default().fg(c).bg(t.panel));
            }
            put(
                buf,
                r.x + 1,
                r.y + 3,
                &format!("{:.0}%   Esc = cancel", pm * 100.0),
                t.label(),
                r.right(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use crate::app::{self, Screen};

    fn dump(term: &Terminal<TestBackend>) -> String {
        let buf = term.backend().buffer();
        let mut s = String::new();
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                s.push_str(buf[(x, y)].symbol());
            }
            s.push('\n');
        }
        s
    }

    /// Renders every screen; run with `--nocapture` to eyeball the layout.
    #[test]
    fn render_all_screens() {
        let mut app = app::build(crate::song::biscaynenights::demo_song(), None);
        let mut term = Terminal::new(TestBackend::new(150, 46)).unwrap();
        let key = |c| KeyEvent::new(c, KeyModifiers::NONE);
        for (screen, keys) in [
            (
                Screen::Pattern,
                vec![KeyCode::Down, KeyCode::Right, KeyCode::Right],
            ),
            (
                Screen::Instruments,
                vec![KeyCode::Down, KeyCode::Tab, KeyCode::Down],
            ),
            (Screen::Orders, vec![]),
            (Screen::Settings, vec![]),
            (Screen::Help, vec![]),
        ] {
            app.screen = screen;
            if screen == Screen::Settings {
                app.refresh_settings();
            }
            for k in keys {
                app.on_key(key(k));
            }
            app.tick();
            term.draw(|f| super::draw(f, &mut app)).unwrap();
            let text = dump(&term);
            assert!(text.contains("T R A C K K I N G"));
            println!("===== {screen:?} =====\n{text}");
        }
    }

    #[test]
    fn preset_picker_auditions_cancels_and_picks() {
        let empty = std::env::temp_dir().join(format!("tkk-no-presets-{}", std::process::id()));
        // SAFETY: the only test that sets this variable; the library tests pass explicit paths.
        unsafe { std::env::set_var("TRACKKING_PRESETS", &empty) };
        let mut app = app::build(crate::song::Song::new(), None);
        let mut term = Terminal::new(TestBackend::new(150, 46)).unwrap();
        let ctrl = |c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL);
        let key = |c| KeyEvent::new(c, KeyModifiers::NONE);
        assert_eq!(app.song.instruments[0].name, "Init Synth");
        // opens on the current preset's category (Init); → User (empty) → Keys
        app.on_key(ctrl('b'));
        app.on_key(key(KeyCode::Right));
        assert_eq!(
            app.song.instruments[0].name, "Init Synth",
            "empty category keeps original"
        );
        app.on_key(key(KeyCode::Right));
        assert!(matches!(app.modal, Some(crate::app::Modal::Picker(_))));
        assert_eq!(
            app.song.instruments[0].name, "DX Piano",
            "auditioned in place"
        );
        app.on_key(key(KeyCode::Down));
        term.draw(|f| super::draw(f, &mut app)).unwrap();
        let text = dump(&term);
        assert!(text.contains("Presets") && text.contains("Rhythm Composer"));
        println!("{text}");
        app.on_key(key(KeyCode::Esc));
        assert_eq!(app.song.instruments[0].name, "Init Synth", "Esc restores");
        assert!(!app.dirty);
        // pick: from Init, Right ×10 wraps around through User to Rhythm Composer
        app.on_key(ctrl('b'));
        for _ in 0..10 {
            app.on_key(key(KeyCode::Right));
        }
        app.on_key(key(KeyCode::Down));
        app.on_key(key(KeyCode::Enter));
        assert!(app.modal.is_none());
        assert_eq!(app.song.instruments[0].name, "909 Kick");
        assert!(app.dirty);
        app.on_key(ctrl('z'));
        assert_eq!(app.song.instruments[0].name, "Init Synth", "one undo step");
    }
}
