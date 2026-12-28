//! F2 pattern editor.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use super::{fill, hit, put};
use crate::app::{App, Zone};
use crate::engine::PlayMode;
use crate::song::{Cell, NOTE_NONE, VOL_NONE, effect_char, note_name};

/// "C-5 01 64 A01" + separator
pub const CH_W: u16 = 14;
pub const ROWNUM_W: u16 = 4;

/// x offset of each sub-column within a channel and its width.
pub const COLS: [(u16, u16); 8] = [
    (0, 3),
    (4, 1),
    (5, 1),
    (7, 1),
    (8, 1),
    (10, 1),
    (11, 1),
    (12, 1),
];

pub fn draw(buf: &mut Buffer, app: &mut App, area: Rect) {
    let nch = app.song.channels;
    let visible_ch = ((area.width.saturating_sub(ROWNUM_W)) / CH_W).max(1) as usize;
    if app.cur_ch < app.ch_scroll {
        app.ch_scroll = app.cur_ch;
    }
    if app.cur_ch >= app.ch_scroll + visible_ch {
        app.ch_scroll = app.cur_ch + 1 - visible_ch;
    }
    app.ch_scroll = app.ch_scroll.min(nch.saturating_sub(visible_ch));
    let t = &app.theme;

    let Some(pat) = app.song.patterns.get(app.cur_pattern) else {
        return;
    };
    let rows = pat.rows;
    let playing = app.mon.mode != PlayMode::Stopped && app.mon.pattern == app.cur_pattern;
    let play_row = if playing { Some(app.mon.row) } else { None };

    // channel headers + per-channel VU
    let hdr = Style::default().fg(t.text).bg(t.panel);
    fill(
        buf,
        Rect::new(area.x, area.y, area.width, 2),
        Style::default().bg(t.panel),
    );
    put(
        buf,
        area.x,
        area.y,
        &format!("{:03}", app.cur_pattern),
        Style::default()
            .fg(t.accent)
            .bg(t.panel)
            .add_modifier(Modifier::BOLD),
        area.right(),
    );
    let shown_ch = visible_ch.min(nch.saturating_sub(app.ch_scroll)) as u16;
    hit(
        app,
        Rect::new(area.x, area.y, ROWNUM_W + shown_ch * CH_W, 2),
        Zone::ChannelHeader {
            ch_scroll: app.ch_scroll,
        },
    );
    for vc in 0..visible_ch {
        let ch = app.ch_scroll + vc;
        if ch >= nch {
            break;
        }
        let x = area.x + ROWNUM_W + vc as u16 * CH_W;
        let cs = &app.song.channel_settings[ch];
        let label = match (cs.name.as_str(), cs.mute) {
            ("", true) => format!(" Muted {:02}   ", ch + 1),
            ("", false) => format!(" Channel {:02} ", ch + 1),
            // a muted channel keeps its name, in the muted colour; from the column's edge, so
            // ten characters of the name fit
            (name, _) => format!("{:02} {name:<11}", ch + 1),
        };
        let style = if cs.mute {
            Style::default().fg(t.muted).bg(t.panel)
        } else if ch == app.cur_ch {
            Style::default()
                .fg(t.accent)
                .bg(t.panel)
                .add_modifier(Modifier::BOLD)
        } else {
            hdr
        };
        put(buf, x, area.y, &label, style, x + CH_W - 1);
        // VU
        let w = (CH_W - 2) as usize;
        let lvl = app.vu[ch];
        let db = 20.0 * lvl.max(1e-5).log10();
        let lit = (((db + 42.0) / 42.0).clamp(0.0, 1.0) * w as f32).round() as usize;
        for i in 0..w {
            let (s, c) = if i < lit && !cs.mute {
                ("▬", t.meter(i as f32 / w as f32))
            } else {
                ("─", t.edge_hi)
            };
            buf[(x + 1 + i as u16, area.y + 1)]
                .set_symbol(s)
                .set_style(Style::default().fg(c).bg(t.panel));
        }
    }

    let grid_y = area.y + 2;
    let grid_h = area.height.saturating_sub(2) as usize;
    let focus_row = app.cur_row;
    // keep the cursor centred like IT, but never scroll past the pattern edges
    let top = (focus_row as isize - grid_h as isize / 2)
        .clamp(0, (rows as isize - grid_h as isize).max(0));
    hit(
        app,
        Rect::new(
            area.x,
            grid_y,
            ROWNUM_W + shown_ch * CH_W,
            (grid_h as u16).min(rows.saturating_sub(top as usize) as u16),
        ),
        Zone::PatternGrid {
            top: top as usize,
            ch_scroll: app.ch_scroll,
        },
    );
    let sel = app.selection();
    let minor = app.song.highlight_minor.max(1);
    let major = app.song.highlight_major.max(1);

    for i in 0..grid_h {
        let r = top + i as isize;
        let y = grid_y + i as u16;
        if r < 0 || r >= rows as isize {
            continue;
        }
        let r = r as usize;
        let row_bg = if play_row == Some(r) {
            t.play_bg
        } else if r.is_multiple_of(major) {
            t.hl_major
        } else if r.is_multiple_of(minor) {
            t.hl_minor
        } else {
            t.bg
        };
        fill(
            buf,
            Rect::new(area.x, y, area.width, 1),
            Style::default().bg(row_bg),
        );
        let rn_style = if r == app.cur_row {
            Style::default()
                .fg(t.accent)
                .bg(row_bg)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(t.rownum).bg(row_bg)
        };
        put(buf, area.x, y, &format!("{r:03}"), rn_style, area.right());
        for vc in 0..visible_ch {
            let ch = app.ch_scroll + vc;
            if ch >= nch {
                break;
            }
            let x = area.x + ROWNUM_W + vc as u16 * CH_W;
            let cell = pat.cell(r, ch);
            let bg = if sel.is_some_and(|s| s.contains(ch, r)) {
                t.select_bg
            } else {
                row_bg
            };
            let muted = app.song.channel_settings[ch].mute;
            draw_cell(buf, app, x, y, &cell, bg, muted);
            buf[(x + CH_W - 1, y)]
                .set_symbol("│")
                .set_style(Style::default().fg(t.edge_hi).bg(row_bg));
            if r == app.cur_row && ch == app.cur_ch {
                let (ox, w) = COLS[app.cur_col];
                for dx in 0..w {
                    let c = &mut buf[(x + ox + dx, y)];
                    c.set_style(app.theme.cursor());
                }
            }
        }
    }
}

fn draw_cell(
    buf: &mut Buffer,
    app: &App,
    x: u16,
    y: u16,
    c: &Cell,
    bg: ratatui::style::Color,
    muted: bool,
) {
    let t = &app.theme;
    let dim = Style::default().fg(t.dim).bg(bg);
    let pick = |col| {
        if muted {
            Style::default().fg(t.muted).bg(bg)
        } else {
            Style::default().fg(col).bg(bg)
        }
    };
    let mx = x + super::pattern::CH_W;
    if c.note == NOTE_NONE {
        put(buf, x, y, "···", dim, mx);
    } else {
        put(
            buf,
            x,
            y,
            &note_name(c.note),
            pick(t.note).add_modifier(Modifier::BOLD),
            mx,
        );
    }
    if c.instrument == 0 {
        put(buf, x + 4, y, "··", dim, mx);
    } else {
        put(
            buf,
            x + 4,
            y,
            &format!("{:02}", c.instrument),
            pick(t.inst),
            mx,
        );
    }
    if c.volume == VOL_NONE {
        put(buf, x + 7, y, "··", dim, mx);
    } else {
        put(buf, x + 7, y, &format!("{:02}", c.volume), pick(t.vol), mx);
    }
    if c.effect == 0 && c.param == 0 {
        put(buf, x + 10, y, "···", dim, mx);
    } else {
        put(
            buf,
            x + 10,
            y,
            &format!("{}{:02X}", effect_char(c.effect), c.param),
            pick(t.fx),
            mx,
        );
    }
}
