//! F12 audio + MIDI device settings.

use std::sync::atomic::Ordering;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use super::{bevel, fill, hit, put};
use crate::app::{App, SettingItem, Zone};

pub fn draw(buf: &mut Buffer, app: &App, area: Rect) {
    let t = &app.theme;
    let r = bevel(buf, area, t, Some("Setup · audio & MIDI"));
    let inputs = app.midi.connected_inputs();
    let output = app.midi.connected_output();
    let h = r.height.saturating_sub(2) as usize;
    let top = app.settings_cursor.saturating_sub(h / 2);
    hit(
        app,
        Rect::new(
            r.x,
            r.y,
            r.width,
            app.settings_items.len().saturating_sub(top).min(h) as u16,
        ),
        Zone::Setting { top },
    );
    for (row, (i, item)) in app
        .settings_items
        .iter()
        .enumerate()
        .skip(top)
        .take(h)
        .enumerate()
    {
        let y = r.y + row as u16;
        let selected = i == app.settings_cursor;
        let style = if selected {
            t.cursor()
        } else {
            t.panel_style()
        };
        let check = |b: bool| if b { "[■]" } else { "[ ]" };
        let radio = |b: bool| if b { "(●)" } else { "( )" };
        let text = match item {
            SettingItem::Header(h) => {
                put(
                    buf,
                    r.x + 1,
                    y,
                    h,
                    Style::default()
                        .fg(t.accent)
                        .bg(t.panel)
                        .add_modifier(Modifier::BOLD),
                    r.right(),
                );
                continue;
            }
            SettingItem::Theme(ti) => {
                let entry = &app.themes[*ti];
                let p = &entry.palette;
                let text = format!(
                    "{} {:<22}{}",
                    radio(p.name == t.name),
                    p.name,
                    if entry.path.is_some() { "(own)" } else { "" }
                );
                fill(buf, Rect::new(r.x + 2, y, r.width - 4, 1), style);
                put(buf, r.x + 3, y, &text, style, r.right() - 2);
                // a strip of the theme's own colours
                let sx = r.x + 3 + 32;
                for (k, role) in [
                    "bg",
                    "panel",
                    "text",
                    "note",
                    "inst",
                    "vol",
                    "fx",
                    "accent",
                    "accent2",
                    "peak",
                    "cursor_bg",
                ]
                .iter()
                .enumerate()
                {
                    let x = sx + k as u16 * 2;
                    if x + 2 >= r.right() - 2 {
                        break;
                    }
                    let c = t.color(p.get(role).unwrap_or(crate::ui::theme::Rgb(0, 0, 0)));
                    put(
                        buf,
                        x,
                        y,
                        "██",
                        Style::default().fg(c).bg(t.panel),
                        r.right() - 2,
                    );
                }
                continue;
            }
            SettingItem::EditTheme => {
                "    Copy the current theme to a file to edit its colours…".to_string()
            }
            SettingItem::AudioDevice(None) => {
                format!("{} System default", radio(false))
            }
            SettingItem::AudioDevice(Some(d)) => format!(
                "{} {}",
                radio(app.audio.is_running() && app.audio.device_name == *d),
                d
            ),
            SettingItem::MidiIn(p) => format!("{} {}", check(inputs.contains(p)), p),
            SettingItem::MidiOut(None) => format!("{} None", radio(output.is_none())),
            SettingItem::MidiOut(Some(p)) => {
                format!("{} {}", radio(output.as_deref() == Some(p)), p)
            }
            SettingItem::MidiThru => format!(
                "{} Play incoming MIDI notes (current instrument)",
                check(app.midi_shared.thru.load(Ordering::Relaxed))
            ),
            SettingItem::MidiChannelMap => format!(
                "{} MIDI channel N plays instrument N (instead of current instrument)",
                check(app.midi_shared.channel_map.load(Ordering::Relaxed))
            ),
            SettingItem::MidiRecord => format!(
                "{} Record MIDI notes into the pattern in edit mode",
                check(app.midi_record)
            ),
        };
        fill(buf, Rect::new(r.x + 2, y, r.width - 4, 1), style);
        put(buf, r.x + 3, y, &text, style, r.right() - 2);
    }
    let virt = if app.midi.has_virtual_ports() {
        "Virtual ports \"trackking in\" / \"trackking out\" are always available to other apps."
    } else {
        ""
    };
    put(
        buf,
        r.x + 1,
        r.bottom() - 2,
        virt,
        Style::default().fg(t.dim).bg(t.panel),
        r.right(),
    );
    let err = app.audio.error.clone().unwrap_or_default();
    let line = if err.is_empty() {
        "↑↓ select · Enter/Space apply · r reload device lists and theme files".to_string()
    } else {
        format!("Audio error: {err}")
    };
    put(
        buf,
        r.x + 1,
        r.bottom() - 1,
        &line,
        Style::default()
            .fg(if err.is_empty() { t.dim } else { t.peak })
            .bg(t.panel),
        r.right(),
    );
}
