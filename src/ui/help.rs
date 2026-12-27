//! F1 help screen.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use super::{bevel, put};
use crate::app::App;

const LEFT: &[(&str, &str)] = &[
    ("#", "Screens"),
    ("F1 F2 F3", "Help · Pattern · Instruments"),
    ("F4 / F11", "Order list & song settings"),
    ("F12", "Audio & MIDI setup"),
    ("#", "Transport"),
    ("F5 / ⇧F5", "Play song / from order cursor"),
    ("F6 / F7", "Play pattern / from cursor row"),
    ("F8", "Stop (+ MIDI panic)"),
    ("^P  ^L", "Play/stop song · loop pattern"),
    ("^F", "Toggle follow playback"),
    ("#", "Files"),
    ("^S  F10", "Save · Save as"),
    ("^O  F9", "Load song"),
    ("^E", "Export WAV / FLAC"),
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
    ("Zxx", "Filter cutoff / vowel offset (Z40 = neutral)"),
];

pub fn draw(buf: &mut Buffer, app: &App, area: Rect) {
    let t = &app.theme;
    let r = bevel(buf, area, t, Some("Help"));
    let half = r.width / 2;
    for (col, list) in [LEFT, RIGHT].iter().enumerate() {
        let x = r.x + 1 + col as u16 * half;
        let key_w = if col == 0 { 12 } else { 18 };
        for (i, (k, d)) in list.iter().enumerate() {
            let y = r.y + i as u16;
            if y >= r.bottom() {
                break;
            }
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
                    x + half,
                );
            } else {
                put(
                    buf,
                    x + 1,
                    y,
                    k,
                    Style::default().fg(t.accent2).bg(t.panel),
                    x + half,
                );
                put(buf, x + 1 + key_w, y, d, t.panel_style(), x + half - 1);
            }
        }
    }
    put(
        buf,
        r.x + 1,
        r.bottom() - 1,
        "macOS: enable \"Use Option as Meta\" for Alt keys; on laptops F-keys may need fn.",
        Style::default().fg(t.dim).bg(t.panel),
        r.right(),
    );
}
