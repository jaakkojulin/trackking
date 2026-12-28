//! Terminal UI rendering (Impulse Tracker layout, themable colours).

mod help;
mod instruments;
mod orders;
pub mod pattern;
mod settings;
pub mod theme;

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::symbols::Marker;
use ratatui::widgets::Widget;
use ratatui::widgets::canvas::{Canvas, Line as CLine};

use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use crate::app::{App, Hit, Modal, Screen, Zone};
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
    app.hits.borrow_mut().clear();
    app.modal_hits_from.set(0);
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
    // The full header (audio/MIDI status, scope, VU meters) needs about 140 columns; smaller
    // terminals get a three-line header with just the song and transport state.
    let compact = area.width < 140 || area.height < 32;
    let head_h = if compact { 6 } else { 8 };
    let header = Rect::new(0, 0, area.width, head_h);
    let body = Rect::new(0, head_h, area.width, area.height - head_h - 1);
    let footer = Rect::new(0, area.height - 1, area.width, 1);
    draw_title(f.buffer_mut(), app, area.width);
    if compact {
        draw_header_compact(f.buffer_mut(), app, header);
    } else {
        draw_header(f, app, header);
    }
    match app.screen {
        Screen::Pattern => pattern::draw(f.buffer_mut(), app, body),
        Screen::Instruments => instruments::draw(f, app, body),
        Screen::Orders => orders::draw(f.buffer_mut(), app, body),
        Screen::Settings => settings::draw(f.buffer_mut(), app, body),
        Screen::Help => help::draw(f.buffer_mut(), app, body),
    }
    draw_footer(f.buffer_mut(), app, footer);
    if app.modal.is_some() {
        app.modal_hits_from.set(app.hits.borrow().len());
        draw_modal(f.buffer_mut(), app, area);
    }
}

/// Title bar: theme name, neon-gradient title, version.
fn draw_title(buf: &mut Buffer, app: &App, width: u16) {
    let t = &app.theme;
    let area = Rect::new(0, 0, width, 1);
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
        &app.theme.name,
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
}

/// Position, play state, octave and step, as shown in both header layouts.
struct Transport {
    playing: bool,
    order: String,
    pattern: String,
    row: String,
    tempo: String,
    speed: String,
    state: (&'static str, ratatui::style::Color),
}

fn transport(app: &App) -> Transport {
    let m = &app.mon;
    let playing = m.mode != PlayMode::Stopped;
    let nord = app.song.orders.len();
    let (ord, pat, row) = if playing {
        (m.order, m.pattern, m.row)
    } else {
        (app.order_cursor, app.cur_pattern, app.cur_row)
    };
    let rows = app.song.patterns.get(pat).map(|p| p.rows).unwrap_or(64);
    Transport {
        playing,
        order: format!("{:03}/{:03}", ord, nord.saturating_sub(1)),
        pattern: format!("{pat:03}"),
        row: format!("{:03}/{:03}", row, rows - 1),
        tempo: format!("{:3}", if playing { m.tempo } else { app.song.tempo }),
        speed: format!("{:2}", if playing { m.speed } else { app.song.speed }),
        state: match m.mode {
            PlayMode::Stopped => ("STOP", app.theme.dim),
            PlayMode::Song => ("PLAY SONG", app.theme.accent2),
            PlayMode::Pattern => ("PLAY PATT", app.theme.accent2),
        },
    }
}

/// STOP/PLAY, EDIT, FOLLOW and the elapsed time on one line from `x`.
fn draw_state_line(buf: &mut Buffer, app: &App, tr: &Transport, x: u16, y: u16, mx: u16) {
    let t = &app.theme;
    put(
        buf,
        x,
        y,
        tr.state.0,
        Style::default()
            .fg(tr.state.1)
            .bg(t.panel)
            .add_modifier(Modifier::BOLD),
        mx,
    );
    if app.edit_mode {
        put(
            buf,
            x + 11,
            y,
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
            x + 18,
            y,
            "FOLLOW",
            Style::default().fg(t.accent2).bg(t.panel),
            mx,
        );
    }
    // elapsed play time; stays (dimmed) after stopping
    if tr.playing || app.mon.elapsed > 0.0 {
        put(
            buf,
            x + 26,
            y,
            &format_time(app.mon.elapsed),
            if tr.playing {
                t.value()
            } else {
                Style::default().fg(t.dim).bg(t.panel)
            },
            mx,
        );
    }
}

/// Song, instrument and file on the left; position, tempo and play state on the right.
fn draw_header_compact(buf: &mut Buffer, app: &App, area: Rect) {
    let t = &app.theme;
    let info = bevel(buf, Rect::new(0, 1, area.width, area.height - 1), t, None);
    let (lab, val, txt) = (t.label(), t.value(), t.panel_style());
    let mx = info.right();
    let col2 = info.right().saturating_sub(35).max(info.x + 30);
    let y = info.y;
    put(buf, info.x + 1, y, "Song", lab, mx);
    put(buf, info.x + 7, y, &app.song.name, val, col2 - 1);
    put(buf, info.x + 1, y + 1, "Instr", lab, mx);
    let iname = app
        .song
        .instrument(app.cur_inst)
        .map(|i| format!("{:02} {} {}", app.cur_inst, i.type_tag(), i.name))
        .unwrap_or_default();
    put(
        buf,
        info.x + 7,
        y + 1,
        &iname,
        Style::default().fg(t.inst).bg(t.panel),
        col2 - 1,
    );
    put(buf, info.x + 1, y + 2, "File", lab, mx);
    let file = app
        .path
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "(unsaved)".into());
    put(
        buf,
        info.x + 7,
        y + 2,
        &format!("{}{}", file, if app.dirty { " *" } else { "" }),
        txt,
        col2 - 1,
    );
    let tr = transport(app);
    for (dx, dy, s, style) in [
        (0, 0, "Order", lab),
        (6, 0, tr.order.as_str(), val),
        (14, 0, "Pat", lab),
        (18, 0, tr.pattern.as_str(), val),
        (22, 0, "Row", lab),
        (26, 0, tr.row.as_str(), val),
        (0, 1, "Tempo", lab),
        (6, 1, tr.tempo.as_str(), val),
        (10, 1, "Speed", lab),
        (16, 1, tr.speed.as_str(), val),
        (19, 1, "Oct", lab),
        (25, 1, "Step", lab),
    ] {
        put(buf, col2 + dx, y + dy, s, style, mx);
    }
    put(buf, col2 + 23, y + 1, &app.octave.to_string(), val, mx);
    put(buf, col2 + 30, y + 1, &app.edit_step.to_string(), val, mx);
    draw_state_line(buf, app, &tr, col2, y + 2, mx);
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let buf = f.buffer_mut();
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
    let tr = transport(app);
    put(buf, col2, y, "Order", lab, mx);
    put(buf, col2 + 7, y, &tr.order, val, mx);
    put(buf, col2 + 16, y, "Pattern", lab, mx);
    put(buf, col2 + 24, y, &tr.pattern, val, mx);
    put(buf, col2 + 29, y, "Row", lab, mx);
    put(buf, col2 + 33, y, &tr.row, val, mx);
    put(buf, col2, y + 1, "Tempo", lab, mx);
    put(buf, col2 + 7, y + 1, &tr.tempo, val, mx);
    put(buf, col2 + 16, y + 1, "Speed", lab, mx);
    put(buf, col2 + 24, y + 1, &tr.speed, val, mx);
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
    draw_state_line(buf, app, &tr, col2, y + 3, mx);

    // scope + master VU
    let scope_area = Rect::new(
        scope_box.x,
        scope_box.y,
        scope_box.width,
        scope_box.height.saturating_sub(2),
    );
    let pts: Vec<f32> = m.scope.to_vec();
    let (cyan, pink, yellow) = (t.accent2, t.accent, t.peak);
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
                .bg(if active { t.accent2 } else { t.accent }),
            area.right(),
        );
        let fkey = match scr {
            Screen::Help => 1,
            Screen::Pattern => 2,
            Screen::Instruments => 3,
            Screen::Orders => 4,
            Screen::Settings => 12,
        };
        hit(
            app,
            Rect::new(x, area.y, (k.len() + label.len()) as u16, 1),
            key_zone(KeyCode::F(fkey)),
        );
        x += k.len() as u16;
        let s = format!("{label} ");
        put(
            buf,
            x,
            area.y,
            &s,
            Style::default()
                .fg(if active { t.accent2 } else { t.text })
                .bg(t.panel),
            area.right(),
        );
        x += s.len() as u16;
    }
    let ctrl = |c| Zone::Key(KeyCode::Char(c), KeyModifiers::CONTROL);
    let all = [
        ("F5 Play", key_zone(KeyCode::F(5))),
        ("F6 Pat", key_zone(KeyCode::F(6))),
        ("F8 Stop", key_zone(KeyCode::F(8))),
        ("^S Save", ctrl('s')),
        ("^E Export", ctrl('e')),
        ("^Q Quit", ctrl('q')),
    ];
    // as many shortcut hints as fit whole, leaving room for a status message
    let msg_w = app
        .message
        .as_ref()
        .map_or(0, |(m, _)| m.chars().count() as u16 + 2);
    let room = area.right().saturating_sub(x + 1 + msg_w) as usize;
    let mut extra = String::new();
    let mut shown = Vec::new();
    for (label, zone) in all {
        let len = extra.chars().count() + usize::from(!extra.is_empty()) + label.chars().count();
        if len > room {
            break;
        }
        if !extra.is_empty() {
            extra.push(' ');
        }
        extra.push_str(label);
        shown.push((label, zone));
    }
    hint(
        buf,
        app,
        x + 1,
        area.y,
        &extra,
        Style::default().fg(t.dim).bg(t.panel),
        area.right(),
        &shown,
    );
    x += extra.chars().count() as u16 + 2;
    if let Some((m, _)) = &app.message {
        let w = m.chars().count() as u16;
        let mx = area.right().saturating_sub(w + 1).max(x);
        put(
            buf,
            mx,
            area.y,
            m,
            Style::default()
                .fg(t.peak)
                .bg(t.panel)
                .add_modifier(Modifier::BOLD),
            area.right(),
        );
    }
}

/// `mm:ss`, or `h:mm:ss` past an hour.
pub fn format_time(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{:02}:{:02}", s / 60, s % 60)
    }
}

/// Records a clickable region for this frame (see `App::on_mouse`).
pub fn hit(app: &App, rect: Rect, zone: Zone) {
    if rect.width > 0 && rect.height > 0 {
        app.hits.borrow_mut().push(Hit { rect, zone });
    }
}

fn key_zone(code: KeyCode) -> Zone {
    Zone::Key(code, KeyModifiers::NONE)
}

/// Draws a one-line hint and makes the named parts of it clickable.
#[allow(clippy::too_many_arguments)]
fn hint(
    buf: &mut Buffer,
    app: &App,
    x: u16,
    y: u16,
    text: &str,
    style: Style,
    max_x: u16,
    buttons: &[(&str, Zone)],
) {
    put(buf, x, y, text, style, max_x);
    for (part, zone) in buttons {
        if let Some(byte) = text.find(part) {
            let bx = x + text[..byte].chars().count() as u16;
            let w = (part.chars().count() as u16).min(max_x.saturating_sub(bx));
            hit(app, Rect::new(bx, y, w, 1), *zone);
        }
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
            let b = centered(area, 50, 5);
            hit(app, b, Zone::ModalBox);
            let r = bevel(buf, b, t, Some("Quit"));
            put(
                buf,
                r.x + 1,
                r.y + 1,
                "Song has unsaved changes.",
                txt,
                r.right(),
            );
            hint(
                buf,
                app,
                r.x + 1,
                r.y + 2,
                "Y = quit   S = save & quit   any key = cancel",
                t.label(),
                r.right(),
                &[
                    ("Y = quit", key_zone(KeyCode::Char('y'))),
                    ("S = save & quit", key_zone(KeyCode::Char('s'))),
                    ("any key = cancel", key_zone(KeyCode::Esc)),
                ],
            );
        }
        Modal::ConfirmNew => {
            let b = centered(area, 50, 5);
            hit(app, b, Zone::ModalBox);
            let r = bevel(buf, b, t, Some("New song"));
            put(
                buf,
                r.x + 1,
                r.y + 1,
                "Discard the current song and start fresh?",
                txt,
                r.right(),
            );
            hint(
                buf,
                app,
                r.x + 1,
                r.y + 2,
                "Y = yes   any key = cancel",
                t.label(),
                r.right(),
                &[
                    ("Y = yes", key_zone(KeyCode::Char('y'))),
                    ("any key = cancel", key_zone(KeyCode::Esc)),
                ],
            );
        }
        Modal::Prompt(p) => {
            let b = centered(area, 64, 5);
            hit(app, b, Zone::ModalBox);
            let r = bevel(buf, b, t, Some(&p.title));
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
                Style::default().fg(t.accent2).bg(t.bg),
                r.right() - 1,
            );
            hint(
                buf,
                app,
                r.x + 1,
                r.y + 2,
                "Enter = OK   Esc = cancel   ^U = clear",
                t.label(),
                r.right(),
                &[
                    ("Enter = OK", key_zone(KeyCode::Enter)),
                    ("Esc = cancel", key_zone(KeyCode::Esc)),
                    (
                        "^U = clear",
                        Zone::Key(KeyCode::Char('u'), KeyModifiers::CONTROL),
                    ),
                ],
            );
        }
        Modal::Picker(p) => {
            let title = format!("Presets → instrument {:02}", p.slot + 1);
            let b = centered(area, 76, area.height.saturating_sub(4).min(30));
            hit(app, b, Zone::ModalBox);
            let r = bevel(buf, b, t, Some(&title));
            let groups = crate::app::Picker::groups();
            let cats = crate::app::Picker::categories();
            let rows = p.rows();
            let dim = Style::default().fg(t.dim).bg(t.panel);
            let cats_h = (rows.len() as u16).min(r.height.saturating_sub(3));
            // keep the current category in view, with ▴/▾ when the column is cut off
            let at = rows
                .iter()
                .position(|row| *row == crate::app::PickerRow::Cat(p.cat))
                .unwrap_or(0);
            let cat_top = at
                .saturating_sub(cats_h as usize / 2)
                .min(rows.len().saturating_sub(cats_h as usize));
            hit(
                app,
                Rect::new(r.x + 1, r.y + 1, 20, cats_h),
                Zone::PickerCats { top: cat_top },
            );
            let open = crate::app::Picker::group_of(p.cat);
            for (i, row) in rows.iter().enumerate().skip(cat_top).take(cats_h as usize) {
                let y = r.y + 1 + (i - cat_top) as u16;
                let (text, st) = match *row {
                    crate::app::PickerRow::Group(g) => {
                        let mark = if g == open { "▾" } else { "▸" };
                        let st = Style::default()
                            .fg(t.accent2)
                            .bg(t.panel)
                            .add_modifier(Modifier::BOLD);
                        (format!("{mark} {}", groups[g].0), st)
                    }
                    crate::app::PickerRow::Cat(c) => {
                        let st = if c == p.cat {
                            Style::default()
                                .fg(t.accent)
                                .bg(t.hl_major)
                                .add_modifier(Modifier::BOLD)
                        } else {
                            t.label()
                        };
                        (format!(" {}", cats[c]), st)
                    }
                };
                fill(buf, Rect::new(r.x + 1, y, 20, 1), st);
                put(buf, r.x + 2, y, &text, st, r.x + 20);
                let more = (i == cat_top && cat_top > 0)
                    || (i + 1 == cat_top + cats_h as usize && i + 1 < rows.len());
                if more {
                    let arrow = if i == cat_top { "▴" } else { "▾" };
                    put(buf, r.x + 20, y, arrow, dim, r.x + 21);
                }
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
            let shown = names.len().saturating_sub(top).min(list_h) as u16;
            hit(
                app,
                Rect::new(lx, r.y + 1, 26, shown),
                Zone::PickerList { top },
            );
            for (i, n) in names.iter().enumerate().skip(top).take(list_h) {
                let y = r.y + 1 + (i - top) as u16;
                let st = if i == p.cursor {
                    sel
                } else {
                    Style::default().fg(t.accent2).bg(t.panel)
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
                    vec![
                        crate::instrument::FM_ALGORITHMS[(f.algorithm as usize)
                            .min(crate::instrument::FM_ALGORITHMS.len() - 1)]
                        .to_string(),
                    ]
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
            hint(
                buf,
                app,
                r.x + 1,
                r.bottom() - 1,
                "◂▸ category · PgUp/Dn group · ▴▾ preset · Enter use · Esc cancel",
                dim,
                r.right(),
                &[
                    ("Enter use", key_zone(KeyCode::Enter)),
                    ("Esc cancel", key_zone(KeyCode::Esc)),
                ],
            );
        }
        Modal::Browser(b) => {
            let title = match b.purpose {
                crate::app::BrowseFor::Song => "Load song".to_string(),
                crate::app::BrowseFor::Sample(i) => {
                    format!("Load sample into instrument {:02}", i + 1)
                }
            };
            let b2 = centered(area, 72, area.height - 4);
            hit(app, b2, Zone::ModalBox);
            let r = bevel(buf, b2, t, Some(&title));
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
            let shown = b.entries.len().saturating_sub(top).min(list_h) as u16;
            hit(
                app,
                Rect::new(r.x + 1, r.y + 1, r.width.saturating_sub(2), shown),
                Zone::BrowserList { top },
            );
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
                    Style::default().fg(t.accent2).bg(t.panel)
                };
                fill(buf, Rect::new(r.x + 1, y, r.width - 2, 1), style);
                put(buf, r.x + 2, y, &label, style, r.right() - 1);
            }
            hint(
                buf,
                app,
                r.x + 1,
                r.bottom() - 1,
                "Enter open · Backspace up · ~ home · letter jump · Esc cancel",
                Style::default().fg(t.dim).bg(t.panel),
                r.right(),
                &[
                    ("Enter open", key_zone(KeyCode::Enter)),
                    ("Backspace up", key_zone(KeyCode::Backspace)),
                    ("~ home", key_zone(KeyCode::Char('~'))),
                    ("Esc cancel", key_zone(KeyCode::Esc)),
                ],
            );
        }
        Modal::Export(d) => {
            let b = centered(area, 60, 10);
            hit(app, b, Zone::ModalBox);
            let r = bevel(buf, b, t, Some("Export"));
            hit(
                app,
                Rect::new(r.x + 1, r.y + 1, r.width.saturating_sub(2), 4),
                Zone::ExportField { value_x: r.x + 16 },
            );
            let fields = [
                ("Format", d.format.name().to_string()),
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
            if d.format == crate::export::Format::Csound {
                put(
                    buf,
                    r.x + 2,
                    r.y + 5,
                    "Orchestra + score; bit depth is for Csound's WAV",
                    Style::default().fg(t.dim).bg(t.panel),
                    r.right(),
                );
            }
            put(
                buf,
                r.x + 2,
                r.y + 6,
                &format!("Folder: {}", app.last_dir.display()),
                Style::default().fg(t.dim).bg(t.panel),
                r.right(),
            );
            hint(
                buf,
                app,
                r.x + 2,
                r.y + 7,
                "↑↓ field · ◂▸ change · type name · Enter export · Esc",
                t.label(),
                r.right(),
                &[
                    ("Enter export", key_zone(KeyCode::Enter)),
                    ("Esc", key_zone(KeyCode::Esc)),
                ],
            );
        }
        Modal::Exporting(job) => {
            let b = centered(area, 60, 6);
            hit(app, b, Zone::ModalBox);
            let r = bevel(buf, b, t, Some("Exporting"));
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
            hint(
                buf,
                app,
                r.x + 1,
                r.y + 3,
                &format!("{:.0}%   Esc = cancel", pm * 100.0),
                t.label(),
                r.right(),
                &[("Esc = cancel", key_zone(KeyCode::Esc))],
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

    /// Renders every screen at a roomy and at the smallest supported size (80×24); run with
    /// `--nocapture` to eyeball the layouts.
    #[test]
    fn render_all_screens() {
        render_all_screens_at(150, 46);
        render_all_screens_at(80, 24);
    }

    fn render_all_screens_at(w: u16, h: u16) {
        let mut app = app::build(crate::song::biscaynenights::demo_song(), None);
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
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
            println!("===== {screen:?} {w}x{h} =====\n{text}");
        }
        app.screen = Screen::Pattern;
        for (name, k) in [
            (
                "Export",
                KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL),
            ),
            (
                "Presets",
                KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL),
            ),
        ] {
            app.on_key(k);
            term.draw(|f| super::draw(f, &mut app)).unwrap();
            println!("===== {name} dialog {w}x{h} =====\n{}", dump(&term));
            app.on_key(key(KeyCode::Esc));
        }
    }

    /// A channel named in the song settings (F4) shows its name over its column.
    #[test]
    fn channel_names_show_in_the_pattern_header() {
        let mut app = app::build(crate::song::Song::new(), None);
        let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let key = |c| KeyEvent::new(c, KeyModifiers::NONE);
        app.screen = Screen::Orders;
        app.order_focus = app::Focus::Right;
        app.song_field = 26;
        app.on_key(key(KeyCode::Enter));
        for c in "Kick".chars() {
            app.on_key(key(KeyCode::Char(c)));
        }
        app.on_key(key(KeyCode::Enter));
        assert_eq!(app.song.channel_settings[0].name, "Kick");
        app.screen = Screen::Pattern;
        term.draw(|f| super::draw(f, &mut app)).unwrap();
        let text = dump(&term);
        assert!(
            text.contains("01 Kick ") && text.contains("Channel 02"),
            "{text}"
        );
        // ten characters of a name fit
        app.song.channel_settings[1].name = "Supersaw 1".into();
        term.draw(|f| super::draw(f, &mut app)).unwrap();
        assert!(dump(&term).contains("02 Supersaw 1"));
    }

    /// At 80x24 the grouped column scrolls to keep a category deep in Classic Synths in view.
    #[test]
    fn preset_picker_fits_80x24() {
        let mut song = crate::song::Song::new();
        song.instruments[0] = crate::instrument::classic::sh_bass();
        let mut app = app::build(song, None);
        let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
        app.on_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL));
        term.draw(|f| super::draw(f, &mut app)).unwrap();
        let text = dump(&term);
        println!("{text}");
        assert!(text.contains("Subharchord Style") && text.contains("Subharchord Bass"));
        assert!(text.contains("PgUp/Dn group"));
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
        assert!(text.contains("Presets") && text.contains("▾ Sounds"));
        assert!(text.contains("▸ Drum Machines") && !text.contains("Rhythm Composer"));
        // DX Grand is at home in DX7 Style and also listed under Keys
        let Some(crate::app::Modal::Picker(p)) = &app.modal else {
            panic!("picker open")
        };
        assert!(p.names().iter().any(|n| n == "DX Grand"));
        println!("{text}");
        app.on_key(key(KeyCode::Esc));
        assert_eq!(app.song.instruments[0].name, "Init Synth", "Esc restores");
        assert!(!app.dirty);
        // pick: from Init, PgDn wraps to Sounds, PgDn again to Drum Machines, ▸ ×3 to
        // Rhythm Composer
        app.on_key(ctrl('b'));
        app.on_key(key(KeyCode::PageDown));
        app.on_key(key(KeyCode::PageDown));
        for _ in 0..3 {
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

    fn mouse(app: &mut app::App, kind: ratatui::crossterm::event::MouseEventKind, x: u16, y: u16) {
        app.on_mouse(ratatui::crossterm::event::MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        });
    }

    fn find_hit(app: &app::App, f: impl Fn(&crate::app::Zone) -> bool) -> crate::app::Hit {
        *app.hits
            .borrow()
            .iter()
            .rev()
            .find(|h| f(&h.zone))
            .expect("zone drawn")
    }

    #[test]
    fn mouse_drives_pattern_instruments_picker_and_dialogs() {
        use crate::app::Zone;
        use ratatui::crossterm::event::{MouseButton, MouseEventKind as M};
        let (down, up) = (M::Down(MouseButton::Left), M::Up(MouseButton::Left));
        let mut app = app::build(crate::song::biscaynenights::demo_song(), None);
        let mut term = Terminal::new(TestBackend::new(150, 46)).unwrap();
        let mut draw = |app: &mut app::App| {
            term.draw(|f| super::draw(f, app)).unwrap();
        };

        // pattern: click a cell, drag a block, wheel, right-click mutes
        draw(&mut app);
        let g = find_hit(&app, |z| matches!(z, Zone::PatternGrid { .. })).rect;
        let cell_x =
            |ch: u16, off: u16| g.x + super::pattern::ROWNUM_W + ch * super::pattern::CH_W + off;
        mouse(&mut app, down, cell_x(2, 5), g.y + 5);
        assert_eq!((app.cur_ch, app.cur_row, app.cur_col), (2, 5, 2));
        mouse(&mut app, M::Drag(MouseButton::Left), cell_x(3, 1), g.y + 9);
        mouse(&mut app, up, cell_x(3, 1), g.y + 9);
        let sel = app.selection().expect("block selected");
        assert_eq!((sel.ch0, sel.row0, sel.ch1, sel.row1), (2, 5, 3, 9));
        draw(&mut app);
        mouse(&mut app, M::ScrollDown, cell_x(3, 1), g.y + 9);
        assert_eq!(app.cur_row, 11);
        let muted = app.song.channel_settings[0].mute;
        let h = find_hit(&app, |z| matches!(z, Zone::ChannelHeader { .. })).rect;
        mouse(
            &mut app,
            M::Down(MouseButton::Right),
            h.x + super::pattern::ROWNUM_W + 3,
            h.y,
        );
        assert_ne!(app.song.channel_settings[0].mute, muted);
        assert_eq!(app.cur_ch, 0);

        // footer switches screens
        let f3 = find_hit(&app, |z| *z == Zone::Key(KeyCode::F(3), KeyModifiers::NONE)).rect;
        mouse(&mut app, down, f3.x + 1, f3.y);
        assert_eq!(app.screen, Screen::Instruments);

        // instruments: pick from the list, drag a slider, undo it
        draw(&mut app);
        let l = find_hit(&app, |z| matches!(z, Zone::InstList { .. })).rect;
        mouse(&mut app, down, l.x + 5, l.y + 3);
        mouse(&mut app, up, l.x + 5, l.y + 3);
        assert_eq!(app.cur_inst, 4);
        draw(&mut app);
        let ph = find_hit(&app, |z| matches!(z, Zone::Param { .. }));
        let Zone::Param {
            top,
            slider_x,
            slider_w,
        } = ph.zone
        else {
            unreachable!()
        };
        let inst = app.song.instruments[3].clone();
        let params = crate::instrument::params::params_for(&inst);
        let row = (top..params.len())
            .find(|&i| params[i].fraction(&inst).is_some_and(|f| f < 0.9))
            .expect("a slider param");
        let py = ph.rect.y + (row - top) as u16;
        mouse(&mut app, down, slider_x + slider_w - 1, py);
        assert_eq!(app.param_cursor, row);
        let f = |a: &app::App| params[row].fraction(&a.song.instruments[3]).unwrap();
        assert!(
            (f(&app) - 1.0).abs() < 0.02,
            "clicked the slider's end: {}",
            f(&app)
        );
        mouse(&mut app, M::Drag(MouseButton::Left), slider_x, py);
        assert!(f(&app) < 0.02, "dragged to the start: {}", f(&app));
        mouse(&mut app, up, slider_x, py);
        app.on_key(KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL));
        assert_eq!(
            params[row].display(&app.song.instruments[3]),
            params[row].display(&inst),
            "a click-and-drag is one undo step"
        );

        // double-click an instrument opens the preset picker; click a category and a preset
        let empty = std::env::temp_dir().join(format!("tkk-no-presets-m{}", std::process::id()));
        // SAFETY: tests in this module set it to an empty dir, so concurrent writes agree
        unsafe { std::env::set_var("TRACKKING_PRESETS", &empty) };
        draw(&mut app);
        mouse(&mut app, down, l.x + 5, l.y);
        mouse(&mut app, down, l.x + 5, l.y);
        assert!(matches!(app.modal, Some(app::Modal::Picker(_))));
        assert_eq!(app.cur_inst, 1);
        let original = app.song.instruments[0].name.clone();
        draw(&mut app);
        // clicking a closed group's header opens it on its first category
        let h = find_hit(&app, |z| matches!(z, Zone::PickerCats { .. }));
        let Zone::PickerCats { top } = h.zone else {
            unreachable!()
        };
        let Some(app::Modal::Picker(p)) = &app.modal else {
            panic!("picker open")
        };
        let rows = p.rows();
        let (dy, g) = rows
            .iter()
            .enumerate()
            .skip(top)
            .find_map(|(i, r)| match r {
                app::PickerRow::Group(g) if *g != app::Picker::group_of(p.cat) => Some((i, *g)),
                _ => None,
            })
            .expect("a closed group in view");
        let first = app::Picker::groups()[g].1[0];
        mouse(&mut app, down, h.rect.x + 2, h.rect.y + (dy - top) as u16);
        draw(&mut app);
        let pl = find_hit(&app, |z| matches!(z, Zone::PickerList { .. })).rect;
        mouse(&mut app, down, pl.x + 2, pl.y + 2);
        let Some(app::Modal::Picker(p)) = &app.modal else {
            panic!("picker open")
        };
        assert_eq!(app::Picker::categories()[p.cat], first);
        assert_eq!(p.cursor, 2);
        assert_eq!(app.song.instruments[0].name, p.names()[2], "auditioned");
        // a click outside the dialog cancels it
        mouse(&mut app, down, 0, 0);
        assert!(app.modal.is_none());
        assert_eq!(app.song.instruments[0].name, original);

        // dialog buttons
        app.dirty = true;
        app.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL));
        draw(&mut app);
        let cancel = find_hit(&app, |z| *z == Zone::Key(KeyCode::Esc, KeyModifiers::NONE)).rect;
        mouse(&mut app, down, cancel.x, cancel.y);
        assert!(app.modal.is_none() && !app.quit);
    }

    #[test]
    fn themes_switch_save_and_reload_from_setup() {
        use crate::app::SettingItem;
        let cfg = std::env::temp_dir().join(format!("tkk-config-{}", std::process::id()));
        // SAFETY: the only test that sets TRACKKING_CONFIG
        unsafe { std::env::set_var("TRACKKING_CONFIG", &cfg) };
        let mut app = app::build(crate::song::Song::new(), None);
        app.init_theme(None);
        assert_eq!(app.theme.name, "Miami Night");
        app.screen = Screen::Settings;
        app.refresh_settings();
        let key = |c| KeyEvent::new(c, KeyModifiers::NONE);
        app.settings_cursor = app
            .settings_items
            .iter()
            .position(|it| {
                matches!(it, SettingItem::Theme(i) if app.themes[*i].palette.name == "Amber CRT")
            })
            .unwrap();
        app.on_key(key(KeyCode::Enter));
        assert_eq!(app.theme.name, "Amber CRT");
        let saved = std::fs::read_to_string(cfg.join("settings.conf")).unwrap();
        assert!(saved.contains("theme = Amber CRT"), "{saved}");

        // copy to an editable file, edit it, reload with r
        app.settings_cursor = app
            .settings_items
            .iter()
            .position(|it| matches!(it, SettingItem::EditTheme))
            .unwrap();
        app.on_key(key(KeyCode::Enter));
        assert_eq!(app.theme.name, "Amber CRT custom");
        let file = cfg.join("themes").join("Amber_CRT_custom.theme");
        let text = std::fs::read_to_string(&file).unwrap();
        std::fs::write(
            &file,
            text.replace("accent     = #ffaa00", "accent = #00ff00"),
        )
        .unwrap();
        app.on_key(key(KeyCode::Char('r')));
        assert_eq!(
            app.theme.accent,
            app.theme.color(super::theme::Rgb(0, 255, 0))
        );

        let mut term = Terminal::new(TestBackend::new(150, 46)).unwrap();
        term.draw(|f| super::draw(f, &mut app)).unwrap();
        let text = dump(&term);
        assert!(
            text.contains("Amber CRT custom") && text.contains("(own)") && text.contains("Paper")
        );
        // a fresh start picks the saved theme
        let mut again = app::build(crate::song::Song::new(), None);
        again.init_theme(None);
        assert_eq!(again.theme.name, "Amber CRT custom");
        std::fs::remove_dir_all(&cfg).ok();
    }

    #[test]
    fn header_shows_elapsed_time() {
        let mut app = app::build(crate::song::Song::new(), None);
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        app.mon.mode = crate::engine::PlayMode::Song;
        app.mon.elapsed = 83.4;
        term.draw(|f| super::draw(f, &mut app)).unwrap();
        let text = dump(&term);
        let line = text.lines().find(|l| l.contains("PLAY SONG")).unwrap();
        println!("{line}");
        assert!(line.contains("01:23"), "{line}");
    }
}
