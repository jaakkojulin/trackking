//! F1 help screen.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use super::{bevel, hit, put};
use crate::app::{App, Zone};

const LEFT: &[(&str, &str)] = &[
    ("#", "Screens"),
    ("F1 F2 F3", "Help · Pattern · Instruments"),
    ("F4 / F11", "Order list & song settings"),
    ("F12", "Setup: themes, audio, MIDI"),
    ("#", "Transport"),
    ("F5 / ⇧F5", "Play song / from order cursor (P)"),
    ("F6 / F7", "Play pattern / from cursor row"),
    ("F8", "Stop (+ MIDI panic)"),
    ("^P  ^L", "Play/pause song · loop pattern"),
    ("^◂ ^▸  { }", "Skip to previous · next order"),
    ("^F", "Toggle follow playback"),
    ("#", "Files"),
    ("^S  F10", "Save · Save as"),
    ("^O  F9", "Load song"),
    ("^E", "Export WAV / FLAC / Csound"),
    ("^N  ^Q", "New song · Quit"),
    ("^Z  ^Y", "Undo · Redo"),
    ("#", "Instruments (F3)"),
    ("Tab", "Switch list / parameters"),
    ("◂ ▸  ⇧", "Adjust value, Shift = coarse"),
    ("^L", "Load sample into slot"),
    ("^D  Del", "Duplicate · Clear slot"),
    ("^B", "Preset picker (any screen)"),
    ("^W", "Save instrument as user preset"),
    ("#", "Mouse"),
    ("Click/drag", "Cursor · block select · sliders"),
    ("Wheel  ⇧", "Scroll · nudge value · channels"),
    ("Right-clk", "Mute channel (⇧ = solo)"),
    ("Dbl-click", "Open · use · apply"),
];

const RIGHT: &[(&str, &str)] = &[
    ("#", "Pattern editor (F2)"),
    ("Z S X … M", "Notes, lower octave"),
    ("Q 2 W … P", "Notes, upper octave"),
    ("1  `", "Note cut ^^^ · Note off ==="),
    (".", "Clear field"),
    ("* /", "Octave up / down"),
    ("< >  [ ]", "Previous / next instrument"),
    ("+ -", "Next / previous pattern"),
    ("Space", "Toggle edit mode"),
    ("Enter", "Pick instrument from cell"),
    ("Ins Del  ⌫", "Insert / delete row · clear & up"),
    ("Tab ⇧Tab", "Next / previous channel"),
    ("⇧ + arrows", "Select block"),
    ("Alt-B Alt-E Alt-L", "Mark block start/end · channel"),
    ("^C ^X ^V", "Copy · Cut · Paste (also Alt-C/Z/P)"),
    ("Alt-Q Alt-A", "Transpose ±1 (⇧ = octave)"),
    ("Alt/^ F9 F10", "Mute · Solo channel"),
    ("#", "Effects"),
    ("A B C D", "Speed · Jump · Break · Vol slide"),
    ("E F G H J", "Pitch ↓ ↑ · Porta · Vibrato · Arp"),
    (
        "M O Q T V X",
        "ChVol · Offset · Retrig · Tempo · GVol · Pan",
    ),
    ("SCx SDx SEx S8x", "Cut · Delay · Row delay · Pan"),
    ("Zxx", "Filter cutoff / vowel; drums: low-pass < Z40"),
];

pub fn draw(buf: &mut Buffer, app: &App, area: Rect) {
    let t = &app.theme;
    let r = bevel(buf, area, t, Some("Help"));
    hit(app, r, Zone::Help);
    // two columns when they fit, otherwise one; either way it scrolls when it is too long
    let one: Vec<(&str, &str)> = LEFT.iter().chain(RIGHT).copied().collect();
    let cols: Vec<&[(&str, &str)]> = if r.width >= 120 {
        vec![LEFT, RIGHT]
    } else {
        vec![&one]
    };
    let rows = r.height.saturating_sub(1) as usize;
    let longest = cols.iter().map(|c| c.len()).max().unwrap_or(0);
    let top = app.help_scroll.get().min(longest.saturating_sub(rows));
    app.help_scroll.set(top);
    let col_w = r.width / cols.len() as u16;
    for (col, list) in cols.iter().enumerate() {
        let x = r.x + 1 + col as u16 * col_w;
        let key_w = if cols.len() == 2 && col == 0 { 12 } else { 18 };
        for (i, (k, d)) in list.iter().skip(top).take(rows).enumerate() {
            let y = r.y + i as u16;
            if *k == "#" {
                put(
                    buf,
                    x,
                    y,
                    d,
                    Style::default()
                        .fg(t.accent)
                        .bg(t.panel)
                        .add_modifier(Modifier::BOLD),
                    x + col_w,
                );
            } else {
                put(
                    buf,
                    x + 1,
                    y,
                    k,
                    Style::default().fg(t.accent2).bg(t.panel),
                    x + col_w,
                );
                put(buf, x + 1 + key_w, y, d, t.panel_style(), x + col_w - 1);
            }
        }
    }
    let more = longest > rows;
    let note = if more {
        "↑↓ PgUp PgDn scroll · macOS: \"Use Option as Meta\" for Alt keys"
    } else {
        "macOS: enable \"Use Option as Meta\" for Alt keys; on laptops F-keys may need fn."
    };
    put(
        buf,
        r.x + 1,
        r.bottom() - 1,
        note,
        Style::default().fg(t.dim).bg(t.panel),
        r.right(),
    );
}
