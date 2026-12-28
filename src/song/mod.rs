//! Song data model: patterns, cells, order list, channel settings, instruments.

#[cfg(test)]
pub mod basementhours;
#[cfg(test)]
pub mod biscaynenights;
#[cfg(test)]
pub mod chromehorizon;
#[cfg(test)]
pub mod cinematic1986;
#[cfg(test)]
pub mod concretebloom;
#[cfg(test)]
pub mod demo;
#[cfg(test)]
pub mod driftglass;
#[cfg(test)]
pub mod faultlines;
#[cfg(test)]
pub mod funkstille;
#[cfg(test)]
pub mod gridcity;
#[cfg(test)]
pub mod harbourlights;
pub mod io;
#[cfg(test)]
pub mod launchwindow;
#[cfg(test)]
pub mod lucent;
#[cfg(test)]
pub mod magneticshore;
#[cfg(test)]
pub mod neonrain;
#[cfg(test)]
pub mod nightcarriage;
#[cfg(test)]
pub mod notteinfinita;
#[cfg(test)]
pub mod polarorbit;
#[cfg(test)]
pub mod preussensgloria;
#[cfg(test)]
pub mod sarabande;
#[cfg(test)]
pub mod sarabande87;
#[cfg(test)]
pub mod sarabandegrave;
#[cfg(test)]
pub mod stahlwerk;
#[cfg(test)]
pub mod tidallock;
#[cfg(test)]
pub mod underpass;
#[cfg(test)]
pub mod undertow;
#[cfg(test)]
pub mod warehouse303;
#[cfg(test)]
pub mod zeropage;
#[cfg(test)]
pub mod zuckerwatte;

use serde::{Deserialize, Serialize};

use crate::instrument::Instrument;

pub const MAX_CHANNELS: usize = 64;
pub const MAX_ROWS: usize = 256;
pub const MAX_PATTERNS: usize = 200;
pub const MAX_INSTRUMENTS: usize = 99;

/// Note values stored in a cell. 0 = empty, 1..=120 = C-0..B-9 (MIDI note = value - 1).
pub const NOTE_NONE: u8 = 0;
pub const NOTE_MAX: u8 = 120;
pub const NOTE_FADE: u8 = 253;
pub const NOTE_CUT: u8 = 254;
pub const NOTE_OFF: u8 = 255;
/// Volume column "empty".
pub const VOL_NONE: u8 = 255;

/// Order list markers.
pub const ORDER_SKIP: u16 = 0xFFFE;
pub const ORDER_END: u16 = 0xFFFF;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub note: u8,
    pub instrument: u8,
    pub volume: u8,
    /// Effect letter as 1..=26 (A..Z), 0 = none.
    pub effect: u8,
    pub param: u8,
}

impl Default for Cell {
    fn default() -> Self {
        Cell {
            note: NOTE_NONE,
            instrument: 0,
            volume: VOL_NONE,
            effect: 0,
            param: 0,
        }
    }
}

impl Cell {
    pub fn is_empty(&self) -> bool {
        *self == Cell::default()
    }
}

pub const NOTE_NAMES: [&str; 12] = [
    "C-", "C#", "D-", "D#", "E-", "F-", "F#", "G-", "G#", "A-", "A#", "B-",
];

pub fn note_name(note: u8) -> String {
    match note {
        NOTE_NONE => "...".into(),
        NOTE_OFF => "===".into(),
        NOTE_CUT => "^^^".into(),
        NOTE_FADE => "~~~".into(),
        n if n <= NOTE_MAX => {
            let v = n - 1;
            format!("{}{}", NOTE_NAMES[(v % 12) as usize], v / 12)
        }
        _ => "???".into(),
    }
}

pub fn effect_char(effect: u8) -> char {
    if effect == 0 {
        '.'
    } else {
        (b'A' + effect - 1) as char
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pattern {
    pub rows: usize,
    pub channels: usize,
    #[serde(with = "sparse_cells")]
    pub data: Vec<Cell>,
}

impl Pattern {
    pub fn new(rows: usize, channels: usize) -> Self {
        Pattern {
            rows,
            channels,
            data: vec![Cell::default(); rows * channels],
        }
    }

    pub fn cell(&self, row: usize, ch: usize) -> Cell {
        if row < self.rows && ch < self.channels {
            self.data[row * self.channels + ch]
        } else {
            Cell::default()
        }
    }

    pub fn cell_mut(&mut self, row: usize, ch: usize) -> Option<&mut Cell> {
        if row < self.rows && ch < self.channels {
            Some(&mut self.data[row * self.channels + ch])
        } else {
            None
        }
    }

    /// Resize keeping existing content.
    pub fn resize(&mut self, rows: usize, channels: usize) {
        let mut data = vec![Cell::default(); rows * channels];
        for r in 0..rows.min(self.rows) {
            for c in 0..channels.min(self.channels) {
                data[r * channels + c] = self.data[r * self.channels + c];
            }
        }
        self.rows = rows;
        self.channels = channels;
        self.data = data;
    }

    pub fn is_empty(&self) -> bool {
        self.data.iter().all(|c| c.is_empty())
    }
}

/// Patterns are stored sparsely on disk: only non-empty cells, as (index, cell).
mod sparse_cells {
    use super::Cell;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Serialize, Deserialize)]
    struct Sparse {
        len: usize,
        cells: Vec<(usize, Cell)>,
    }

    pub fn serialize<S: Serializer>(data: &[Cell], s: S) -> Result<S::Ok, S::Error> {
        let cells = data
            .iter()
            .enumerate()
            .filter(|(_, c)| !c.is_empty())
            .map(|(i, c)| (i, *c))
            .collect();
        Sparse {
            len: data.len(),
            cells,
        }
        .serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Cell>, D::Error> {
        let sp = Sparse::deserialize(d)?;
        let mut v = vec![Cell::default(); sp.len];
        for (i, c) in sp.cells {
            if i < v.len() {
                v[i] = c;
            }
        }
        Ok(v)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelSettings {
    /// 0..=64
    pub volume: u8,
    /// -1.0 (left) ..= 1.0 (right)
    pub pan: f32,
    pub mute: bool,
    /// How much of the song's swing this channel's player uses, 0..1.
    pub swing: f32,
    /// How far behind the beat this player sits, in milliseconds (0..30).
    pub lag_ms: f32,
    /// What the channel plays ("Kick", "Lead"); empty shows "Channel NN".
    pub name: String,
}

impl Default for ChannelSettings {
    fn default() -> Self {
        ChannelSettings {
            volume: 64,
            pan: 0.0,
            mute: false,
            swing: 1.0,
            lag_ms: 0.0,
            name: String::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Song {
    pub name: String,
    pub tempo: u8,
    pub speed: u8,
    /// 0..=128
    pub global_volume: u8,
    /// Master mix gain (linear).
    pub mix_volume: f32,
    pub channels: usize,
    pub highlight_minor: usize,
    pub highlight_major: usize,
    pub orders: Vec<u16>,
    pub patterns: Vec<Pattern>,
    pub channel_settings: Vec<ChannelSettings>,
    pub instruments: Vec<Instrument>,
    /// Send effects (delay + reverb). Defaulted for songs saved before effects existed.
    #[serde(default)]
    pub fx: crate::engine::fx::FxSettings,
    /// Swing, 0.5 (straight) to 0.75: where the off-beat of each pair of `swing_rows`-row steps
    /// falls. Only instruments with `swing` on follow it.
    #[serde(default = "straight")]
    pub swing: f32,
    #[serde(default = "one_row")]
    pub swing_rows: u8,
}

fn straight() -> f32 {
    0.5
}

fn one_row() -> u8 {
    1
}

impl Song {
    /// How many ticks late a cell on `row` of channel `ch` plays: the channel's share of the
    /// swing on off-beat rows, plus its lag. Capped below a row, so the cell still plays in
    /// its own row.
    pub fn late_ticks(&self, row: usize, ch: usize, speed: u8, tempo: u8) -> f32 {
        let Some(c) = self.channel_settings.get(ch) else {
            return 0.0;
        };
        let unit = self.swing_rows.clamp(1, 2) as usize;
        let mut ticks = 0.0;
        if self.swing > 0.5 && row % (2 * unit) == unit {
            let rows = (2.0 * self.swing.min(0.75) - 1.0) * unit as f32;
            ticks += rows * c.swing.clamp(0.0, 1.0) * speed as f32;
        }
        // a tick lasts 2.5 / tempo seconds
        ticks += c.lag_ms.clamp(0.0, 30.0) / 1000.0 * tempo.max(32) as f32 / 2.5;
        ticks.min(speed as f32 - 0.01).max(0.0)
    }
}

impl Default for Song {
    fn default() -> Self {
        Song::new()
    }
}

impl Song {
    pub fn new() -> Self {
        let channels = 16;
        Song {
            name: "untitled".into(),
            tempo: 125,
            speed: 6,
            global_volume: 128,
            mix_volume: 0.7,
            channels,
            highlight_minor: 4,
            highlight_major: 16,
            orders: vec![0],
            patterns: vec![Pattern::new(64, channels)],
            channel_settings: vec![ChannelSettings::default(); MAX_CHANNELS],
            instruments: vec![crate::instrument::presets::init_synth()],
            fx: Default::default(),
            swing: 0.5,
            swing_rows: 1,
        }
    }

    /// Get pattern, creating empty ones up to `idx` if needed.
    pub fn pattern_mut(&mut self, idx: usize) -> &mut Pattern {
        while self.patterns.len() <= idx {
            self.patterns.push(Pattern::new(64, self.channels));
        }
        &mut self.patterns[idx]
    }

    pub fn instrument(&self, number: u8) -> Option<&Instrument> {
        if number == 0 {
            None
        } else {
            self.instruments.get(number as usize - 1)
        }
    }

    pub fn set_channels(&mut self, n: usize) {
        let n = n.clamp(1, MAX_CHANNELS);
        self.channels = n;
        for p in &mut self.patterns {
            p.resize(p.rows, n);
        }
    }

    /// Ensure invariants after loading.
    pub fn sanitize(&mut self) {
        self.channels = self.channels.clamp(1, MAX_CHANNELS);
        self.channel_settings
            .resize(MAX_CHANNELS, ChannelSettings::default());
        if self.patterns.is_empty() {
            self.patterns.push(Pattern::new(64, self.channels));
        }
        let ch = self.channels;
        for p in &mut self.patterns {
            if p.channels != ch || p.data.len() != p.rows * p.channels {
                let rows = p.rows.clamp(1, MAX_ROWS);
                p.data.resize(p.rows * p.channels, Cell::default());
                p.resize(rows, ch);
            }
        }
        if self.orders.is_empty() {
            self.orders.push(0);
        }
        self.tempo = self.tempo.max(32);
        self.speed = self.speed.max(1);
        self.instruments.truncate(MAX_INSTRUMENTS);
    }
}
