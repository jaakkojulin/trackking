//! F3 instrument list + parameter editor with envelope / waveform display.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::symbols::Marker;
use ratatui::widgets::Widget;
use ratatui::widgets::canvas::{Canvas, Line as CLine};

use super::{bevel, fill, hit, put};
use crate::app::{App, Focus, Zone};
use crate::instrument::params::params_for;
use crate::instrument::{Adsr, FM_ALGORITHMS, InstrumentKind};
use crate::song::MAX_INSTRUMENTS;

pub fn draw(f: &mut Frame, app: &mut App, area: Rect) {
    let t = &app.theme;
    let buf = f.buffer_mut();
    let list_w = 34.min(area.width / 2);
    let list = bevel(
        buf,
        Rect::new(area.x, area.y, list_w, area.height),
        t,
        Some("Instruments"),
    );
    let idx = (app.cur_inst.max(1) - 1) as usize;

    // list
    let h = list.height as usize;
    let top = idx
        .saturating_sub(h / 2)
        .min(MAX_INSTRUMENTS.saturating_sub(h));
    hit(
        app,
        Rect::new(list.x, list.y, list.width, list.height),
        Zone::InstList { top },
    );
    for (row, i) in (top..MAX_INSTRUMENTS).take(h).enumerate() {
        let y = list.y + row as u16;
        let inst = &app.song.instruments[i];
        let selected = i == idx;
        let style = if selected && app.inst_focus == Focus::Left {
            t.cursor()
        } else if selected {
            Style::default().fg(t.accent).bg(t.hl_major)
        } else {
            t.panel_style()
        };
        fill(buf, Rect::new(list.x, y, list.width, 1), style);
        put(
            buf,
            list.x + 1,
            y,
            &format!("{:02}", i + 1),
            if selected {
                style
            } else {
                Style::default().fg(t.rownum).bg(t.panel)
            },
            list.right(),
        );
        let tag_style = if selected {
            style
        } else {
            Style::default().fg(tag_color(t, &inst.kind)).bg(t.panel)
        };
        put(buf, list.x + 4, y, inst.type_tag(), tag_style, list.right());
        put(buf, list.x + 8, y, &inst.name, style, list.right());
    }

    // params
    let right = Rect::new(area.x + list_w, area.y, area.width - list_w, area.height);
    let graph_h = 10.min(right.height / 2);
    let pbox = bevel(
        buf,
        Rect::new(right.x, right.y, right.width, right.height - graph_h),
        t,
        Some(&format!("Instrument {:02}", idx + 1)),
    );
    let inst = &app.song.instruments[idx];
    let params = params_for(inst);
    app.param_cursor = app.param_cursor.min(params.len().saturating_sub(1));
    let t = &app.theme;
    let ph = pbox.height as usize;
    let ptop = app
        .param_cursor
        .saturating_sub(ph.saturating_sub(1) / 2)
        .min(params.len().saturating_sub(ph));
    let label_w = 15u16;
    let slider_w = pbox.width.saturating_sub(label_w + 18).min(30);
    hit(
        app,
        Rect::new(
            pbox.x,
            pbox.y,
            pbox.width,
            params.len().saturating_sub(ptop).min(ph) as u16,
        ),
        Zone::Param {
            top: ptop,
            slider_x: pbox.x + 1 + label_w,
            slider_w,
        },
    );
    for (row, (i, p)) in params.iter().enumerate().skip(ptop).take(ph).enumerate() {
        let y = pbox.y + row as u16;
        let selected = i == app.param_cursor && app.inst_focus == Focus::Right;
        let lstyle = if selected { t.cursor() } else { t.label() };
        put(
            buf,
            pbox.x + 1,
            y,
            &format!("{:<w$}", p.label, w = label_w as usize - 1),
            lstyle,
            pbox.right(),
        );
        let vx = pbox.x + 1 + label_w;
        if let Some(fr) = p.fraction(inst) {
            let lit = (fr.clamp(0.0, 1.0) * slider_w as f32).round() as u16;
            for k in 0..slider_w {
                let (s, c) = if k < lit {
                    ("▰", t.gradient(k as f32 / slider_w.max(1) as f32))
                } else {
                    ("▱", t.edge_hi)
                };
                buf[(vx + k, y)]
                    .set_symbol(s)
                    .set_style(Style::default().fg(c).bg(t.panel));
            }
            put(
                buf,
                vx + slider_w + 1,
                y,
                &p.display(inst),
                t.value(),
                pbox.right(),
            );
        } else {
            put(
                buf,
                vx,
                y,
                &format!("◂ {} ▸", p.display(inst)),
                t.value(),
                pbox.right(),
            );
        }
    }
    if params.len() > ph {
        put(
            buf,
            pbox.right() - 6,
            pbox.bottom() - 1,
            &format!("{}/{}", app.param_cursor + 1, params.len()),
            Style::default().fg(t.dim).bg(t.panel),
            pbox.right(),
        );
    }

    // graph
    let gbox_area = Rect::new(right.x, right.bottom() - graph_h, right.width, graph_h);
    let (title, env): (String, Option<Adsr>) = match &inst.kind {
        InstrumentKind::Sample(s) => (
            format!(
                "Waveform · {} frames · {} Hz · {}",
                s.data.frames(),
                s.data.rate,
                if s.data.channels > 1 {
                    "stereo"
                } else {
                    "mono"
                }
            ),
            None,
        ),
        InstrumentKind::Analog(a) => ("Amp envelope".into(), Some(a.amp_env)),
        InstrumentKind::Fm(fm) => {
            let op = app
                .param_cursor
                .saturating_sub(crate::instrument::params::FM_OP_START)
                / 8;
            let op = op.min(crate::instrument::FM_OPS - 1);
            (
                format!(
                    "Op{} envelope · {}",
                    op + 1,
                    FM_ALGORITHMS[(fm.algorithm as usize).min(FM_ALGORITHMS.len() - 1)]
                ),
                Some(fm.ops[op].env),
            )
        }
        InstrumentKind::Drum(_) => (
            "Drum · body partials, noise, metal bank, click".into(),
            None,
        ),
        InstrumentKind::MidiOut(_) => (
            "MIDI output — notes are sent to the port chosen in F12".into(),
            None,
        ),
        InstrumentKind::Empty => (
            "Empty slot — change Type, or ^L to load a sample".into(),
            None,
        ),
    };
    let g = bevel(buf, gbox_area, t, Some(&title));
    let (pink, cyan, purple) = (t.accent, t.accent2, t.fx);
    if let Some(e) = env {
        // segment widths on a compressed time scale
        let w = |s: f32| (1.0 + s * 8.0).ln() as f64 + 0.05;
        let (a0, d, r) = (w(e.attack), w(e.decay), w(e.release));
        // the hold stage is drawn as a flat top after the attack
        let peak = if e.hold > 0.0 { w(e.hold) } else { 0.0 };
        let a = a0 + peak;
        let hold = (a + d + r) * 0.3;
        let total = a + d + hold + r;
        let s = e.sustain as f64;
        Canvas::default()
            .background_color(t.panel)
            .marker(Marker::Braille)
            .x_bounds([0.0, total])
            .y_bounds([0.0, 1.05])
            .paint(move |ctx| {
                ctx.draw(&CLine {
                    x1: 0.0,
                    y1: 0.0,
                    x2: a0,
                    y2: 1.0,
                    color: pink,
                });
                if peak > 0.0 {
                    ctx.draw(&CLine {
                        x1: a0,
                        y1: 1.0,
                        x2: a,
                        y2: 1.0,
                        color: pink,
                    });
                }
                ctx.draw(&CLine {
                    x1: a,
                    y1: 1.0,
                    x2: a + d,
                    y2: s,
                    color: purple,
                });
                ctx.draw(&CLine {
                    x1: a + d,
                    y1: s,
                    x2: a + d + hold,
                    y2: s,
                    color: cyan,
                });
                ctx.draw(&CLine {
                    x1: a + d + hold,
                    y1: s,
                    x2: total,
                    y2: 0.0,
                    color: pink,
                });
            })
            .render(g, buf);
    } else if let InstrumentKind::Sample(s) = &inst.kind {
        let frames = s.data.frames();
        if frames > 0 {
            let cols = g.width as usize * 2;
            let mut peaks = Vec::with_capacity(cols);
            for c in 0..cols {
                let a = c * frames / cols;
                let b = ((c + 1) * frames / cols).max(a + 1).min(frames);
                let stride = ((b - a) / 64).max(1);
                let (mut lo, mut hi) = (0.0f32, 0.0f32);
                for fr in (a..b).step_by(stride) {
                    let v = s.data.mono(fr);
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
                peaks.push((lo, hi));
            }
            let loop_marks = if s.loop_mode != crate::instrument::LoopMode::Off {
                Some((
                    s.loop_start as f64 / frames as f64 * cols as f64,
                    s.loop_end as f64 / frames as f64 * cols as f64,
                ))
            } else {
                None
            };
            Canvas::default()
                .background_color(t.panel)
                .marker(Marker::Braille)
                .x_bounds([0.0, cols as f64])
                .y_bounds([-1.0, 1.0])
                .paint(move |ctx| {
                    for (i, (lo, hi)) in peaks.iter().enumerate() {
                        ctx.draw(&CLine {
                            x1: i as f64,
                            y1: *lo as f64,
                            x2: i as f64,
                            y2: *hi as f64,
                            color: cyan,
                        });
                    }
                    if let Some((ls, le)) = loop_marks {
                        ctx.draw(&CLine {
                            x1: ls,
                            y1: -1.0,
                            x2: ls,
                            y2: 1.0,
                            color: pink,
                        });
                        ctx.draw(&CLine {
                            x1: le,
                            y1: -1.0,
                            x2: le,
                            y2: 1.0,
                            color: pink,
                        });
                    }
                })
                .render(g, buf);
        }
    } else {
        let help = "Tab: list/params  ↑↓ select  ◂▸ adjust (Shift = coarse)  piano keys: preview";
        put(
            buf,
            g.x + 1,
            g.y + 1,
            help,
            Style::default().fg(t.dim).bg(t.panel),
            g.right(),
        );
    }
    let hint = if gbox_area.width >= 96 {
        "Tab focus · ◂▸ adjust (⇧ coarse) · Enter rename/load · ^L load sample · ^D dup · Del clear"
    } else if gbox_area.width >= 54 {
        "Tab focus · ◂▸ adjust · Enter rename · ^L sample"
    } else {
        "Tab focus · ◂▸ adjust · Enter rename"
    };
    put(
        buf,
        gbox_area.x + 2,
        gbox_area.bottom() - 1,
        hint,
        Style::default()
            .fg(t.dim)
            .bg(t.panel)
            .add_modifier(Modifier::ITALIC),
        gbox_area.right() - 1,
    );
}

fn tag_color(t: &super::theme::Theme, k: &InstrumentKind) -> ratatui::style::Color {
    match k {
        InstrumentKind::Empty => t.dim,
        InstrumentKind::Sample(_) => t.vol,
        InstrumentKind::Analog(_) => t.accent2,
        InstrumentKind::Fm(_) => t.fx,
        InstrumentKind::Drum(_) => t.note,
        InstrumentKind::MidiOut(_) => t.peak,
    }
}
