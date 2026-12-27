//! F4/F11 order list + song settings.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use super::{bevel, fill, hit, put};
use crate::app::{App, Focus, Zone};
use crate::engine::PlayMode;
use crate::song::{ORDER_END, ORDER_SKIP};

pub fn draw(buf: &mut Buffer, app: &App, area: Rect) {
    let t = &app.theme;
    let list = bevel(
        buf,
        Rect::new(area.x, area.y, 24, area.height),
        t,
        Some("Order list"),
    );
    let n = app.song.orders.len();
    let h = list.height as usize;
    let top = app.order_cursor.saturating_sub(h / 2);
    let playing_order = (app.mon.mode == PlayMode::Song).then_some(app.mon.order);
    hit(
        app,
        Rect::new(
            list.x,
            list.y,
            list.width,
            (n + 1).saturating_sub(top).min(h) as u16,
        ),
        Zone::OrderList { top },
    );
    for row in 0..h {
        let i = top + row;
        if i > n {
            break;
        }
        let y = list.y + row as u16;
        let selected = i == app.order_cursor;
        let style = if selected && app.order_focus == Focus::Left {
            t.cursor()
        } else if playing_order == Some(i) {
            Style::default().fg(t.accent2).bg(t.play_bg)
        } else {
            t.panel_style()
        };
        fill(buf, Rect::new(list.x, y, list.width, 1), style);
        put(
            buf,
            list.x + 1,
            y,
            &format!("{i:03}"),
            if selected {
                style
            } else {
                Style::default().fg(t.rownum).bg(t.panel)
            },
            list.right(),
        );
        let v = match app.song.orders.get(i) {
            None => "   ".to_string(),
            Some(&ORDER_SKIP) => "+++".to_string(),
            Some(&ORDER_END) => "---".to_string(),
            Some(&p) => format!("{p:03}"),
        };
        put(
            buf,
            list.x + 6,
            y,
            &v,
            if selected { style } else { t.value() },
            list.right(),
        );
        if let Some(&p) = app.song.orders.get(i)
            && (p as usize) < app.song.patterns.len()
            && app.song.patterns[p as usize].is_empty()
        {
            put(
                buf,
                list.x + 11,
                y,
                "empty",
                Style::default()
                    .fg(t.dim)
                    .bg(if selected { t.cursor_bg } else { t.panel }),
                list.right(),
            );
        }
    }

    let r = bevel(
        buf,
        Rect::new(area.x + 24, area.y, area.width - 24, area.height),
        t,
        Some("Song settings"),
    );
    let help: [&str; 4] = if r.width >= 80 {
        [
            "Order list: digits = pattern number, ◂▸ ±1, + = skip (+++), - = end (---)",
            "Ins/Del insert/delete, n = next unused pattern, Enter = edit pattern",
            "Tab switches panel · settings: ◂▸ adjust, Shift = ×10, Enter edits name",
            "Channel volume/pan apply to the pattern cursor's channel",
        ]
    } else {
        [
            "Orders: digits pattern · ◂▸ ±1 · + skip · - end",
            "Ins/Del insert/delete · n next unused · Enter edit",
            "Tab panel · ◂▸ adjust, ⇧ ×10 · Enter edits name",
            "Channel vol/pan: the pattern cursor's channel",
        ]
    };
    let fields = App::SONG_FIELDS.len();
    let inner = r.height.saturating_sub(1) as usize;
    // the key notes only when everything fits; otherwise the field list scrolls
    let show_help = inner >= fields + 1 + help.len();
    let rows = inner.min(fields);
    let top = app
        .song_field
        .saturating_sub(rows.saturating_sub(1))
        .min(fields - rows);
    hit(
        app,
        Rect::new(r.x, r.y + 1, r.width, rows as u16),
        Zone::SongField {
            top,
            value_x: r.x + 20,
        },
    );
    for (i, name) in App::SONG_FIELDS.iter().enumerate().skip(top).take(rows) {
        let y = r.y + 1 + (i - top) as u16;
        let selected = i == app.song_field && app.order_focus == Focus::Right;
        put(
            buf,
            r.x + 2,
            y,
            &format!("{name:<16}"),
            if selected { t.cursor() } else { t.label() },
            r.right(),
        );
        let v = app.song_field_value(i);
        let shown = if i == 0 { v } else { format!("◂ {v} ▸") };
        put(buf, r.x + 20, y, &shown, t.value(), r.right());
    }
    if top > 0 {
        put(buf, r.right() - 2, r.y + 1, "↑", t.label(), r.right());
    }
    if top + rows < fields {
        put(
            buf,
            r.right() - 2,
            r.y + rows as u16,
            "↓",
            t.label(),
            r.right(),
        );
    }
    for (i, h) in help.iter().enumerate().filter(|_| show_help) {
        let y = r.bottom().saturating_sub(help.len() as u16 - i as u16);
        put(
            buf,
            r.x + 2,
            y,
            h,
            Style::default().fg(t.dim).bg(t.panel),
            r.right(),
        );
    }
}
