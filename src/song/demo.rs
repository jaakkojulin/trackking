//! Helpers shared by the example-song generators (test-only), and a check for notes left hanging.

use super::*;

/// Note value from a pitch class (0 = C) and octave.
pub(super) fn n(pc: u8, oct: u8) -> u8 {
    oct * 12 + pc + 1
}

fn fx(c: u8) -> u8 {
    c - b'A' + 1
}

pub(super) fn put(p: &mut Pattern, row: usize, ch: usize, note: u8, inst: u8, vol: u8) {
    if let Some(c) = p.cell_mut(row, ch) {
        c.note = note;
        c.instrument = inst;
        c.volume = vol;
    }
}

/// Cut the note on `ch` `rows` rows after `row` (if that cell is free). Use this for gates
/// longer than a row: SCx only cuts within the current row (x below the speed).
pub(super) fn gate(p: &mut Pattern, row: usize, ch: usize, rows: usize) {
    let r = row + rows;
    if r < p.rows && p.cell(r, ch).note == NOTE_NONE {
        put(p, r, ch, NOTE_CUT, 0, VOL_NONE);
    }
}

pub(super) fn put_fx(p: &mut Pattern, row: usize, ch: usize, effect: u8, param: u8) {
    if let Some(c) = p.cell_mut(row, ch) {
        c.effect = fx(effect);
        c.param = param;
    }
}

/// Does this instrument keep sounding while a note is held?
fn sustains(inst: &crate::instrument::Instrument) -> bool {
    use crate::instrument::{InstrumentKind, fm_route};
    match &inst.kind {
        InstrumentKind::Analog(a) => a.amp_env.sustain > 0.01,
        InstrumentKind::Fm(f) => {
            let r = fm_route(f.algorithm);
            r.order
                .iter()
                .any(|&k| r.is_carrier(k) && f.ops[k].env.sustain > 0.01)
        }
        InstrumentKind::Sample(_) | InstrumentKind::MidiOut(_) => true,
        InstrumentKind::Drum(_) => false,
        InstrumentKind::Empty => false,
    }
}

/// Notes that keep sustaining through a whole pattern in which their channel plays nothing:
/// a part that dropped out of the arrangement without being released.
/// Returns "order N, channel C: instrument I held since order M".
pub(super) fn notes_left_hanging(s: &Song) -> Vec<String> {
    let mut held: Vec<Option<(u8, usize)>> = vec![None; s.channels];
    let mut last_inst = vec![0u8; s.channels];
    let mut out = Vec::new();
    for (o, &pat) in s.orders.iter().enumerate() {
        if pat == ORDER_END {
            break;
        }
        let Some(p) = s.patterns.get(pat as usize) else {
            continue;
        };
        for (ch, slot) in held.iter_mut().enumerate() {
            let mut any = false;
            for row in 0..p.rows {
                let c = p.cell(row, ch);
                if c.instrument != 0 {
                    last_inst[ch] = c.instrument;
                }
                // SCx only cuts when x falls inside the row (below the speed)
                let cut = c.effect == fx(b'S') && c.param >> 4 == 0xC && (c.param & 0x0F) < s.speed;
                if (1..=NOTE_MAX).contains(&c.note) {
                    any = true;
                    *slot = (!cut).then_some((last_inst[ch], o));
                } else if c.note > NOTE_MAX {
                    any = true;
                    *slot = None;
                }
            }
            if !any
                && let Some((inst, since)) = *slot
                && s.instrument(inst).is_some_and(sustains)
            {
                out.push(format!(
                    "order {o}, channel {}: instrument {inst} held since order {since}",
                    ch + 1
                ));
            }
        }
    }
    out
}

/// Channels an example holds across whole patterns on purpose (drones), by file name.
pub(super) fn held_on_purpose(name: &str) -> &'static [usize] {
    match name {
        "driftglass" => super::driftglass::HELD,
        "stahlwerk" => super::stahlwerk::HELD,
        _ => &[],
    }
}

/// `notes_left_hanging`, leaving out the channels that hold their notes on purpose.
pub(super) fn notes_left_hanging_except(s: &Song, held: &[usize]) -> Vec<String> {
    let held: Vec<String> = held
        .iter()
        .map(|ch| format!("channel {}:", ch + 1))
        .collect();
    notes_left_hanging(s)
        .into_iter()
        .filter(|h| !held.iter().any(|c| h.contains(c.as_str())))
        .collect()
}

/// Note-off at row 0 for every channel that plays nothing in a pattern, so parts that drop
/// out of the arrangement stop instead of droning on.
pub(super) fn release_idle_channels(s: &mut Song) {
    for p in &mut s.patterns {
        for ch in 0..p.channels {
            let idle = (0..p.rows).all(|r| p.cell(r, ch).note == NOTE_NONE);
            if idle && let Some(c) = p.cell_mut(0, ch) {
                c.note = NOTE_OFF;
            }
        }
    }
}

/// Name the channels: each entry names the channels from its own up to the next entry's (or
/// the last channel), numbered when there are several ("Pad 1", "Pad 2").
pub(super) fn name_channels(s: &mut Song, names: &[(usize, &str)]) {
    let mut sorted = names.to_vec();
    sorted.sort_by_key(|&(ch, _)| ch);
    for (k, &(from, name)) in sorted.iter().enumerate() {
        let to = sorted.get(k + 1).map_or(s.channels, |&(ch, _)| ch);
        for (i, ch) in (from..to).enumerate() {
            s.channel_settings[ch].name = if to - from > 1 {
                format!("{name} {}", i + 1)
            } else {
                name.to_string()
            };
        }
    }
}

/// Every example song, by its file name in `examples/` (without `.tkk`).
pub fn examples() -> Vec<(&'static str, super::Song)> {
    vec![
        ("biscaynenights", super::biscaynenights::demo_song()),
        ("chromehorizon", super::chromehorizon::demo_song()),
        ("cinematic1986", super::cinematic1986::demo_song()),
        ("warehouse303", super::warehouse303::demo_song()),
        ("neonrain", super::neonrain::demo_song()),
        ("magneticshore", super::magneticshore::demo_song()),
        ("gridcity", super::gridcity::demo_song()),
        ("polarorbit", super::polarorbit::demo_song()),
        ("concretebloom", super::concretebloom::demo_song()),
        ("driftglass", super::driftglass::demo_song()),
        ("faultlines", super::faultlines::demo_song()),
        ("harbourlights", super::harbourlights::demo_song()),
        ("launchwindow", super::launchwindow::demo_song()),
        ("nightcarriage", super::nightcarriage::demo_song()),
        ("zeropage", super::zeropage::demo_song()),
        ("funkstille", super::funkstille::demo_song()),
        ("sarabande", super::sarabande::demo_song()),
        ("sarabandegrave", super::sarabandegrave::demo_song()),
        ("sarabande87", super::sarabande87::demo_song()),
        ("preussensgloria", super::preussensgloria::demo_song()),
        ("zuckerwatte", super::zuckerwatte::demo_song()),
        ("notteinfinita", super::notteinfinita::demo_song()),
        ("basementhours", super::basementhours::demo_song()),
        ("lucent", super::lucent::demo_song()),
        ("stahlwerk", super::stahlwerk::demo_song()),
        ("tidallock", super::tidallock::demo_song()),
        ("underpass", super::underpass::demo_song()),
        ("undertow", super::undertow::demo_song()),
    ]
}

#[cfg(test)]
mod tests {
    /// Rewrites `examples/*.tkk` from the song modules.
    /// Run with: cargo test regenerate_examples -- --ignored
    #[test]
    #[ignore]
    fn regenerate_examples() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
        for (name, song) in super::examples() {
            crate::song::io::save(&song, &dir.join(format!("{name}.tkk"))).unwrap();
        }
    }

    #[test]
    fn no_notes_left_hanging_in_examples() {
        let mut all = Vec::new();
        for (name, s) in &super::examples() {
            for h in super::notes_left_hanging_except(s, super::held_on_purpose(name)) {
                all.push(format!("{name}: {h}"));
            }
        }
        assert!(all.is_empty(), "{}", all.join("\n"));
    }
}

#[cfg(test)]
mod preset_tests {
    use crate::instrument::{Instrument, InstrumentKind, factory::factory};

    /// An instrument as it sounds: everything but how a song mixes it (its sends and duck).
    fn sound(i: &Instrument) -> String {
        let mut i = i.clone();
        (i.delay_send, i.reverb_send, i.duck) = (0.0, 0.0, 0.0);
        ron::to_string(&i).unwrap()
    }

    /// The example songs show the presets as they are: an instrument in a committed
    /// `examples/*.tkk` that carries a factory preset's name must sound exactly like it (only
    /// its sends and duck may differ). A song's own instruments need names of their own.
    /// Fails when a preset changes until the examples are regenerated
    /// (cargo test regenerate_examples -- --ignored), or when a song edits a preset's sound
    /// but keeps its name.
    #[test]
    fn examples_use_the_presets_as_they_are() {
        let lib = factory();
        let mut bad = Vec::new();
        for (name, _) in super::examples() {
            let path = format!("{}/examples/{name}.tkk", env!("CARGO_MANIFEST_DIR"));
            let song = super::super::io::load(std::path::Path::new(&path)).unwrap();
            for inst in &song.instruments {
                if matches!(inst.kind, InstrumentKind::Empty) {
                    continue;
                }
                if let Some(p) = lib.iter().find(|p| p.instrument.name == inst.name)
                    && sound(&p.instrument) != sound(inst)
                {
                    bad.push(format!("{name}: \"{}\" differs from the preset", inst.name));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
