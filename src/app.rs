//! Application state, key handling and editing operations.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use std::cell::{Cell as StdCell, RefCell};

use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use rtrb::{Consumer, Producer};

use crate::audio::Audio;
use crate::config::Prefs;
use crate::engine::{Command, Engine, Monitor, PlayMode};
use crate::export::{self, ExportOptions, Format, Progress};
use crate::instrument::params::params_for;
use crate::instrument::sample::load_audio_file;
use crate::instrument::{Instrument, InstrumentKind, SampleInst};
use crate::midi::{Midi, MidiNote, MidiShared};
use crate::song::{
    self, Cell, MAX_CHANNELS, MAX_INSTRUMENTS, MAX_PATTERNS, MAX_ROWS, NOTE_CUT, NOTE_MAX,
    NOTE_OFF, ORDER_END, ORDER_SKIP, Song, VOL_NONE,
};
use crate::ui::theme::{Theme, ThemeEntry};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Help,
    Pattern,
    Instruments,
    Orders,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Left,
    Right,
}

pub enum PromptAction {
    SaveAs,
    RenameSong,
    RenameInstrument(usize),
    RenameChannel(usize),
    SaveUserPreset(usize),
}

/// Preset picker: browses factory and user presets, auditioning each in the target slot.
pub struct Picker {
    pub slot: usize,
    pub original: Instrument,
    pub factory: Vec<crate::instrument::factory::Preset>,
    pub user: Vec<crate::instrument::library::UserPreset>,
    /// Index into `categories()`: factory categories, then "User".
    pub cat: usize,
    pub cursor: usize,
}

/// A line in the picker's left column.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PickerRow {
    /// Index into `Picker::groups()`.
    Group(usize),
    /// Index into `Picker::categories()`.
    Cat(usize),
}

impl Picker {
    /// The factory groups, with "User" added to the last one.
    pub fn groups() -> Vec<(&'static str, Vec<&'static str>)> {
        let mut g: Vec<_> = crate::instrument::factory::GROUPS
            .iter()
            .map(|(name, cats)| (*name, cats.to_vec()))
            .collect();
        if let Some(last) = g.last_mut() {
            last.1.push("User");
        }
        g
    }

    /// Every category, group by group; "User" is last.
    pub fn categories() -> Vec<&'static str> {
        let mut v = crate::instrument::factory::categories();
        v.push("User");
        v
    }

    /// Index into `categories()` of each group's first category.
    fn group_starts() -> Vec<usize> {
        Self::groups()
            .iter()
            .scan(0, |at, (_, c)| {
                let start = *at;
                *at += c.len();
                Some(start)
            })
            .collect()
    }

    pub fn group_of(cat: usize) -> usize {
        Self::group_starts()
            .iter()
            .rposition(|&s| s <= cat)
            .unwrap_or(0)
    }

    /// The left column: every group, the current one opened to show its categories.
    pub fn rows(&self) -> Vec<PickerRow> {
        let open = Self::group_of(self.cat);
        let starts = Self::group_starts();
        let mut v = Vec::new();
        for (g, (_, cats)) in Self::groups().iter().enumerate() {
            v.push(PickerRow::Group(g));
            if g == open {
                v.extend((0..cats.len()).map(|i| PickerRow::Cat(starts[g] + i)));
            }
        }
        v
    }

    /// Moves to the first category of the group `d` groups away (wrapping).
    pub fn jump_group(&mut self, d: isize) {
        let starts = Self::group_starts();
        let n = starts.len() as isize;
        let g = (Self::group_of(self.cat) as isize + d).rem_euclid(n);
        self.cat = starts[g as usize];
        self.cursor = 0;
    }

    pub fn is_user(&self) -> bool {
        self.cat + 1 == Self::categories().len()
    }

    /// Factory indices of the presets in the current category.
    fn listing(&self) -> Vec<usize> {
        if self.is_user() {
            return Vec::new();
        }
        let cat = Self::categories()[self.cat];
        crate::instrument::factory::listing(&self.factory, cat)
    }

    /// Names in the current category.
    pub fn names(&self) -> Vec<String> {
        if self.is_user() {
            return self.user.iter().map(|p| p.name.clone()).collect();
        }
        self.listing()
            .into_iter()
            .map(|i| self.factory[i].instrument.name.clone())
            .collect()
    }

    fn current(&self) -> Option<Result<Instrument, String>> {
        if self.is_user() {
            let p = self.user.get(self.cursor)?;
            return Some(crate::instrument::library::load(&p.path).map_err(|e| format!("{e:#}")));
        }
        let i = *self.listing().get(self.cursor)?;
        Some(Ok(self.factory[i].instrument.clone()))
    }
}

pub struct Prompt {
    pub title: String,
    pub text: String,
    pub action: PromptAction,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BrowseFor {
    Song,
    Sample(usize),
}

pub struct Browser {
    pub dir: PathBuf,
    pub entries: Vec<(String, bool)>,
    pub cursor: usize,
    pub purpose: BrowseFor,
}

impl Browser {
    pub fn new(dir: PathBuf, purpose: BrowseFor) -> Self {
        let mut b = Browser {
            dir,
            entries: Vec::new(),
            cursor: 0,
            purpose,
        };
        b.refresh();
        b
    }

    fn wanted(&self, name: &str) -> bool {
        let lower = name.to_ascii_lowercase();
        let exts: &[&str] = match self.purpose {
            BrowseFor::Song => &[".tkk"],
            BrowseFor::Sample(_) => &[
                ".wav", ".flac", ".ogg", ".mp3", ".aif", ".aiff", ".m4a", ".caf",
            ],
        };
        exts.iter().any(|e| lower.ends_with(e))
    }

    pub fn refresh(&mut self) {
        let mut dirs = Vec::new();
        let mut files = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&self.dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with('.') {
                    continue;
                }
                let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false)
                    || e.path().metadata().map(|m| m.is_dir()).unwrap_or(false);
                if is_dir {
                    dirs.push((name, true));
                } else if self.wanted(&name) {
                    files.push((name, false));
                }
            }
        }
        dirs.sort_by_key(|a| a.0.to_lowercase());
        files.sort_by_key(|a| a.0.to_lowercase());
        self.entries = vec![("..".into(), true)];
        self.entries.extend(dirs);
        self.entries.extend(files);
        self.cursor = self.cursor.min(self.entries.len().saturating_sub(1));
    }
}

pub struct ExportDialog {
    pub field: usize,
    pub format: Format,
    pub bits: u16,
    pub rate: u32,
    pub name: String,
}

pub struct ExportJob {
    pub progress: Arc<Progress>,
    pub handle: Option<JoinHandle<anyhow::Result<f32>>>,
    pub path: PathBuf,
}

pub enum Modal {
    Prompt(Prompt),
    Browser(Browser),
    Export(ExportDialog),
    Exporting(ExportJob),
    ConfirmQuit,
    ConfirmNew,
    Picker(Box<Picker>),
}

/// What a clickable screen region means. The UI records these while drawing each frame,
/// so mouse handling always matches what is on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    /// A button: clicking it replays this key (footer shortcuts, dialog answers).
    Key(KeyCode, KeyModifiers),
    /// Pattern cells; `top` is the first visible row.
    PatternGrid {
        top: usize,
        ch_scroll: usize,
    },
    ChannelHeader {
        ch_scroll: usize,
    },
    InstList {
        top: usize,
    },
    /// Parameter rows; the value slider (or ◂ value ▸) starts at `slider_x`.
    Param {
        top: usize,
        slider_x: u16,
        slider_w: u16,
    },
    OrderList {
        top: usize,
    },
    /// Song settings rows from field `top` on; values start at `value_x`.
    SongField {
        top: usize,
        value_x: u16,
    },
    /// The help text (scrolls with the wheel).
    Help,
    Setting {
        top: usize,
    },
    /// the preset picker's category list, scrolled to show `top` first
    PickerCats {
        top: usize,
    },
    PickerList {
        top: usize,
    },
    BrowserList {
        top: usize,
    },
    /// Export dialog fields (one per row); values start at `value_x`.
    ExportField {
        value_x: u16,
    },
    /// The open dialog's frame: clicks inside it never cancel it.
    ModalBox,
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub rect: Rect,
    pub zone: Zone,
}

#[derive(Clone, Copy)]
enum Drag {
    /// block selection in the pattern, anchored at (channel, row)
    Select(usize, usize),
    /// dragging a parameter slider
    Slider { slider_x: u16, slider_w: u16 },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Sel {
    pub ch0: usize,
    pub row0: usize,
    pub ch1: usize,
    pub row1: usize,
}

impl Sel {
    pub fn norm(a: (usize, usize), b: (usize, usize)) -> Sel {
        Sel {
            ch0: a.0.min(b.0),
            row0: a.1.min(b.1),
            ch1: a.0.max(b.0),
            row1: a.1.max(b.1),
        }
    }
    pub fn contains(&self, ch: usize, row: usize) -> bool {
        ch >= self.ch0 && ch <= self.ch1 && row >= self.row0 && row <= self.row1
    }
}

pub struct Clip {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Cell>,
}

/// Settings-screen rows.
#[derive(Clone, PartialEq, Eq)]
pub enum SettingItem {
    Header(String),
    /// index into `App::themes`
    Theme(usize),
    /// copy the current theme to an editable file
    EditTheme,
    AudioDevice(Option<String>),
    MidiIn(String),
    MidiOut(Option<String>),
    MidiThru,
    MidiChannelMap,
    MidiRecord,
}

pub const PIANO_LOWER: &str = "zsxdcvgbhnjm,l";
pub const PIANO_UPPER: &str = "q2w3er5t6y7ui9o0p";

pub fn piano_semitone(c: char) -> Option<u8> {
    if let Some(i) = PIANO_LOWER.find(c) {
        return Some(i as u8);
    }
    PIANO_UPPER.find(c).map(|i| 12 + i as u8)
}

pub struct App {
    pub song: Song,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    audio_dirty: bool,
    pub screen: Screen,
    pub modal: Option<Modal>,
    pub theme: Theme,
    /// built-in and user themes on offer
    pub themes: Vec<ThemeEntry>,

    // pattern editor
    pub cur_pattern: usize,
    pub cur_row: usize,
    pub cur_ch: usize,
    pub cur_col: usize,
    pub ch_scroll: usize,
    pub octave: u8,
    pub cur_inst: u8,
    pub edit_step: usize,
    pub edit_mode: bool,
    pub follow: bool,
    pub sel_anchor: Option<(usize, usize)>,
    /// clickable regions of the last frame, topmost last
    pub hits: RefCell<Vec<Hit>>,
    /// index in `hits` where the open dialog's regions start
    pub modal_hits_from: StdCell<usize>,
    drag: Option<Drag>,
    last_click: Option<(Instant, u16, u16)>,
    /// last wheel target and time, so a burst of wheel ticks is one undo step
    last_wheel: Option<(Instant, Zone, usize)>,
    pub sel: Option<Sel>,
    clipboard: Option<Clip>,
    undo: Vec<Song>,
    redo: Vec<Song>,

    // orders/song screen
    pub order_cursor: usize,
    pub order_focus: Focus,
    pub song_field: usize,
    /// First help line shown (the help screen clamps it).
    pub help_scroll: StdCell<usize>,
    order_typed: Option<u16>,

    // instruments screen
    pub inst_focus: Focus,
    pub param_cursor: usize,

    // settings
    pub settings_cursor: usize,
    pub settings_items: Vec<SettingItem>,
    pub midi_record: bool,

    // engine & devices
    cmd_tx: Producer<Command>,
    song_rx: Consumer<Arc<Song>>,
    midi_rx: Receiver<MidiNote>,
    pub audio: Audio,
    pub midi: Midi,
    pub midi_shared: Arc<MidiShared>,
    pub mon: Monitor,
    pub vu: [f32; MAX_CHANNELS],
    pub vu_master: [f32; 2],

    pub message: Option<(String, Instant)>,
    preview_off_at: Option<Instant>,
    pub key_release: bool,
    pub last_dir: PathBuf,
    pub quit: bool,
}

pub struct AppInit {
    pub cmd_tx: Producer<Command>,
    pub song_rx: Consumer<Arc<Song>>,
    pub midi_rx: Receiver<MidiNote>,
    pub audio: Audio,
    pub midi: Midi,
    pub midi_shared: Arc<MidiShared>,
}

impl App {
    pub fn new(song: Song, path: Option<PathBuf>, init: AppInit) -> Self {
        let last_dir = path
            .as_ref()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .filter(|p| !p.as_os_str().is_empty())
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        let mut app = App {
            song,
            path,
            dirty: false,
            audio_dirty: true,
            screen: Screen::Pattern,
            modal: None,
            theme: Theme::miami_night(),
            themes: crate::ui::theme::Palette::builtin()
                .into_iter()
                .map(|palette| ThemeEntry {
                    palette,
                    path: None,
                })
                .collect(),
            cur_pattern: 0,
            cur_row: 0,
            cur_ch: 0,
            cur_col: 0,
            ch_scroll: 0,
            octave: 4,
            cur_inst: 1,
            edit_step: 1,
            edit_mode: true,
            follow: true,
            sel_anchor: None,
            hits: RefCell::new(Vec::new()),
            modal_hits_from: StdCell::new(0),
            drag: None,
            last_click: None,
            last_wheel: None,
            sel: None,
            clipboard: None,
            undo: Vec::new(),
            redo: Vec::new(),
            order_cursor: 0,
            order_focus: Focus::Left,
            song_field: 0,
            help_scroll: StdCell::new(0),
            order_typed: None,
            inst_focus: Focus::Left,
            param_cursor: 0,
            settings_cursor: 0,
            settings_items: Vec::new(),
            midi_record: true,
            cmd_tx: init.cmd_tx,
            song_rx: init.song_rx,
            midi_rx: init.midi_rx,
            audio: init.audio,
            midi: init.midi,
            midi_shared: init.midi_shared,
            mon: Monitor::default(),
            vu: [0.0; MAX_CHANNELS],
            vu_master: [0.0; 2],
            message: None,
            preview_off_at: None,
            key_release: false,
            last_dir,
            quit: false,
        };
        app.cur_pattern = app
            .song
            .orders
            .first()
            .copied()
            .filter(|&o| (o as usize) < MAX_PATTERNS)
            .unwrap_or(0) as usize;
        app.song.pattern_mut(app.cur_pattern);
        app
    }

    pub fn msg(&mut self, s: impl Into<String>) {
        self.message = Some((s.into(), Instant::now()));
    }

    fn send(&mut self, cmd: Command) {
        let _ = self.cmd_tx.push(cmd);
    }

    /// Called every frame: sync with engine, MIDI, export jobs, timers.
    pub fn tick(&mut self) {
        while let Ok(old) = self.song_rx.pop() {
            drop(old);
        }
        if self.audio_dirty {
            self.audio_dirty = false;
            let snapshot = Arc::new(self.song.clone());
            self.send(Command::SetSong(snapshot));
        }
        // monitor
        if let Ok(mut m) = self.audio.monitor.lock() {
            self.mon = m.clone();
            m.peak_l = 0.0;
            m.peak_r = 0.0;
            m.ch_peak = [0.0; MAX_CHANNELS];
        }
        for c in 0..MAX_CHANNELS {
            self.vu[c] = (self.vu[c] * 0.82).max(self.mon.ch_peak[c]);
        }
        self.vu_master[0] = (self.vu_master[0] * 0.85).max(self.mon.peak_l);
        self.vu_master[1] = (self.vu_master[1] * 0.85).max(self.mon.peak_r);

        if self.follow && self.mon.mode != PlayMode::Stopped {
            self.cur_pattern = self.mon.pattern;
            self.cur_row = self.mon.row;
            if self.mon.mode == PlayMode::Song {
                self.order_cursor = self.mon.order;
            }
        }

        self.midi_shared
            .instrument
            .store(self.cur_inst, Ordering::Relaxed);
        while let Ok(ev) = self.midi_rx.try_recv() {
            self.on_midi(ev);
        }

        if let Some(t) = self.preview_off_at
            && Instant::now() >= t
        {
            self.preview_off_at = None;
            self.send(Command::LiveNoteOff { key: 1 });
        }

        if let Some(Modal::Exporting(job)) = &mut self.modal
            && job.handle.as_ref().is_some_and(|h| h.is_finished())
        {
            let path = job.path.clone();
            let res = job.handle.take().unwrap().join();
            self.modal = None;
            match res {
                Ok(Ok(secs)) => self.msg(format!("Exported {:.1}s to {}", secs, path.display())),
                Ok(Err(e)) => self.msg(format!("Export failed: {e}")),
                Err(_) => self.msg("Export crashed"),
            }
        }
        if let Some((_, t)) = &self.message
            && t.elapsed() > Duration::from_secs(6)
        {
            self.message = None;
        }
    }

    fn on_midi(&mut self, ev: MidiNote) {
        let MidiNote::On { note, velocity, .. } = ev else {
            return;
        };
        if self.screen != Screen::Pattern
            || !self.edit_mode
            || !self.midi_record
            || self.modal.is_some()
        {
            return;
        }
        let playing = self.mon.mode != PlayMode::Stopped;
        let row = if playing && self.follow {
            self.mon.row
        } else {
            self.cur_row
        };
        let (pat, ch, inst) = (self.cur_pattern, self.cur_ch, self.cur_inst);
        self.snapshot();
        let n = note.saturating_add(1).min(NOTE_MAX);
        if let Some(c) = self.song.pattern_mut(pat).cell_mut(row, ch) {
            c.note = n;
            c.instrument = inst;
            c.volume = ((velocity as u16 * 64 + 63) / 127).min(64) as u8;
        }
        if !playing {
            self.move_row(self.edit_step as isize);
        }
    }

    // ---------------------------------------------------------------- editing helpers

    fn snapshot(&mut self) {
        self.undo.push(self.song.clone());
        if self.undo.len() > 200 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.dirty = true;
        self.audio_dirty = true;
    }

    /// Mark song changed without an undo step (for continuous tweaks after a snapshot).
    fn changed(&mut self) {
        self.dirty = true;
        self.audio_dirty = true;
    }

    fn undo(&mut self) {
        if let Some(s) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.song, s));
            self.audio_dirty = true;
            self.dirty = true;
            self.clamp_cursor();
            self.msg("Undo");
        }
    }

    fn redo(&mut self) {
        if let Some(s) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.song, s));
            self.audio_dirty = true;
            self.dirty = true;
            self.clamp_cursor();
            self.msg("Redo");
        }
    }

    fn clamp_cursor(&mut self) {
        self.cur_pattern = self.cur_pattern.min(MAX_PATTERNS - 1);
        let rows = self.song.pattern_mut(self.cur_pattern).rows;
        self.cur_row = self.cur_row.min(rows.saturating_sub(1));
        self.cur_ch = self.cur_ch.min(self.song.channels - 1);
        self.order_cursor = self
            .order_cursor
            .min(self.song.orders.len().saturating_sub(1));
    }

    pub fn pattern_rows(&self) -> usize {
        self.song
            .patterns
            .get(self.cur_pattern)
            .map(|p| p.rows)
            .unwrap_or(64)
    }

    fn move_row(&mut self, d: isize) {
        let rows = self.pattern_rows() as isize;
        self.cur_row = (self.cur_row as isize + d).clamp(0, rows - 1) as usize;
    }

    fn cell_mut(&mut self) -> &mut Cell {
        let (r, c) = (self.cur_row, self.cur_ch);
        let p = self.song.pattern_mut(self.cur_pattern);
        p.cell_mut(r, c).expect("cursor in range")
    }

    fn preview(&mut self, inst: u8, midi_note: u8) {
        if inst == 0 {
            return;
        }
        self.send(Command::LiveNoteOn {
            key: 1,
            inst,
            note: midi_note,
            velocity: 0.9,
        });
        if !self.key_release {
            self.preview_off_at = Some(Instant::now() + Duration::from_millis(700));
        }
    }

    pub fn selection(&self) -> Option<Sel> {
        self.sel
    }

    fn current_block(&self) -> Sel {
        self.sel.unwrap_or(Sel {
            ch0: self.cur_ch,
            row0: self.cur_row,
            ch1: self.cur_ch,
            row1: self.cur_row,
        })
    }

    fn copy_block(&mut self, cut: bool) {
        let b = self.current_block();
        let p = self.song.pattern_mut(self.cur_pattern).clone();
        let (w, h) = (b.ch1 - b.ch0 + 1, b.row1 - b.row0 + 1);
        let mut cells = Vec::with_capacity(w * h);
        for r in b.row0..=b.row1 {
            for c in b.ch0..=b.ch1 {
                cells.push(p.cell(r, c));
            }
        }
        self.clipboard = Some(Clip { w, h, cells });
        if cut {
            self.snapshot();
            let p = self.song.pattern_mut(self.cur_pattern);
            for r in b.row0..=b.row1 {
                for c in b.ch0..=b.ch1 {
                    if let Some(x) = p.cell_mut(r, c) {
                        *x = Cell::default();
                    }
                }
            }
            self.msg(format!("Cut {w}×{h}"));
        } else {
            self.msg(format!("Copied {w}×{h}"));
        }
    }

    fn paste(&mut self) {
        let Some(clip) = self.clipboard.take() else {
            self.msg("Clipboard empty");
            return;
        };
        self.snapshot();
        let (r0, c0) = (self.cur_row, self.cur_ch);
        let p = self.song.pattern_mut(self.cur_pattern);
        for r in 0..clip.h {
            for c in 0..clip.w {
                if let Some(x) = p.cell_mut(r0 + r, c0 + c) {
                    *x = clip.cells[r * clip.w + c];
                }
            }
        }
        self.clipboard = Some(clip);
    }

    fn transpose(&mut self, semis: i32) {
        let b = self.current_block();
        self.snapshot();
        let p = self.song.pattern_mut(self.cur_pattern);
        for r in b.row0..=b.row1 {
            for c in b.ch0..=b.ch1 {
                if let Some(x) = p.cell_mut(r, c)
                    && x.note >= 1
                    && x.note <= NOTE_MAX
                {
                    x.note = (x.note as i32 + semis).clamp(1, NOTE_MAX as i32) as u8;
                }
            }
        }
    }

    fn insert_row(&mut self, delete: bool) {
        self.snapshot();
        let b = self.current_block();
        let (row, pat) = (self.cur_row, self.cur_pattern);
        let p = self.song.pattern_mut(pat);
        let rows = p.rows;
        for ch in b.ch0..=b.ch1 {
            if delete {
                for r in row..rows {
                    let next = if r + 1 < rows {
                        p.cell(r + 1, ch)
                    } else {
                        Cell::default()
                    };
                    *p.cell_mut(r, ch).unwrap() = next;
                }
            } else {
                for r in (row + 1..rows).rev() {
                    let prev = p.cell(r - 1, ch);
                    *p.cell_mut(r, ch).unwrap() = prev;
                }
                *p.cell_mut(row, ch).unwrap() = Cell::default();
            }
        }
    }

    fn toggle_mute(&mut self, solo: bool) {
        let ch = self.cur_ch;
        let n = self.song.channels;
        if solo {
            let settings = &mut self.song.channel_settings[..n];
            let already = settings
                .iter()
                .enumerate()
                .all(|(c, s)| s.mute == (c != ch));
            for (c, s) in settings.iter_mut().enumerate() {
                s.mute = !already && c != ch;
            }
        } else {
            let m = &mut self.song.channel_settings[ch].mute;
            *m = !*m;
        }
        self.changed();
    }

    // ---------------------------------------------------------------- transport

    fn play_song(&mut self, from_cursor: bool) {
        let order = if from_cursor { self.order_cursor } else { 0 };
        self.audio_dirty = true;
        self.tick();
        self.send(Command::PlaySong { order, row: 0 });
    }

    fn play_pattern(&mut self, row: usize) {
        self.audio_dirty = true;
        self.tick();
        self.send(Command::PlayPattern {
            pattern: self.cur_pattern,
            row,
        });
    }

    fn skip_order(&mut self, d: i8) {
        if self.mon.mode != PlayMode::Song {
            return self.msg("Skipping orders works while the song plays (F5)");
        }
        self.send(Command::SkipOrder(d));
    }

    fn pause(&mut self) {
        self.send(Command::Pause);
        self.send(Command::AllNotesOff);
        self.midi.panic();
    }

    fn resume(&mut self) {
        self.audio_dirty = true;
        self.tick();
        self.send(Command::Resume);
    }

    fn stop(&mut self) {
        self.send(Command::Stop);
        self.send(Command::AllNotesOff);
        self.midi.panic();
    }

    // ---------------------------------------------------------------- file ops

    pub fn save(&mut self) {
        match self.path.clone() {
            Some(p) => match song::io::save(&self.song, &p) {
                Ok(()) => {
                    self.dirty = false;
                    self.msg(format!("Saved {}", p.display()));
                }
                Err(e) => self.msg(format!("Save failed: {e:#}")),
            },
            None => self.open_save_as(),
        }
    }

    fn open_save_as(&mut self) {
        let default = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("{}.tkk", sanitize_filename(&self.song.name)));
        self.modal = Some(Modal::Prompt(Prompt {
            title: format!("Save song as (in {})", self.last_dir.display()),
            text: default,
            action: PromptAction::SaveAs,
        }));
    }

    pub fn load(&mut self, path: &Path) {
        match song::io::load(path) {
            Ok(mut s) => {
                pad_instruments(&mut s);
                self.stop();
                self.song = s;
                self.path = Some(path.to_path_buf());
                self.dirty = false;
                self.audio_dirty = true;
                self.undo.clear();
                self.redo.clear();
                self.cur_pattern = self
                    .song
                    .orders
                    .first()
                    .copied()
                    .filter(|&o| (o as usize) < MAX_PATTERNS)
                    .unwrap_or(0) as usize;
                self.cur_row = 0;
                self.cur_ch = 0;
                self.order_cursor = 0;
                self.clamp_cursor();
                if let Some(d) = path.parent() {
                    self.last_dir = d.to_path_buf();
                }
                self.msg(format!("Loaded {}", path.display()));
            }
            Err(e) => self.msg(format!("Load failed: {e:#}")),
        }
    }

    fn load_sample(&mut self, slot: usize, path: &Path) {
        match load_audio_file(path) {
            Ok(data) => {
                self.snapshot();
                let name = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                let frames = data.frames();
                let (ch, rate) = (data.channels, data.rate);
                let inst = &mut self.song.instruments[slot];
                inst.name = name.chars().take(24).collect();
                inst.kind =
                    InstrumentKind::Sample(SampleInst::from_data(data, &path.to_string_lossy()));
                inst.volume = 0.8;
                self.msg(format!("Loaded sample: {frames} frames, {ch}ch, {rate} Hz"));
            }
            Err(e) => self.msg(format!("Sample load failed: {e:#}")),
        }
    }

    fn start_export(&mut self, d: &ExportDialog) {
        let mut name = d.name.trim().to_string();
        if name.is_empty() {
            name = sanitize_filename(&self.song.name);
        }
        let mut path = PathBuf::from(&name);
        if path.extension().is_none() || Format::from_path(&path) != Some(d.format) {
            path.set_extension(d.format.ext());
        }
        if path.is_relative() {
            path = self.last_dir.join(path);
        }
        let opts = ExportOptions {
            path: path.clone(),
            format: d.format,
            bits: d.bits,
            sample_rate: d.rate,
            max_tail: 10.0,
        };
        let song = Arc::new(self.song.clone());
        let progress = Arc::new(Progress::default());
        let p2 = progress.clone();
        let handle = std::thread::spawn(move || export::export(song, &opts, &p2));
        self.modal = Some(Modal::Exporting(ExportJob {
            progress,
            handle: Some(handle),
            path,
        }));
    }

    /// Rescans theme files and selects `wanted` (or the saved choice, or the default).
    pub fn init_theme(&mut self, wanted: Option<&str>) {
        let saved = Prefs::load().theme;
        let name = wanted
            .map(str::to_string)
            .or(saved)
            .unwrap_or_else(|| crate::ui::theme::DEFAULT_THEME.to_string());
        self.rescan_themes();
        if !self.apply_theme(&name) {
            self.msg(format!(
                "Unknown theme {name:?}: see F12 Setup for the list"
            ));
        }
    }

    fn rescan_themes(&mut self) {
        let (themes, problems) = crate::ui::theme::available(&crate::ui::theme::themes_dir());
        self.themes = themes;
        if let Some(p) = problems.first() {
            let more = if problems.len() > 1 {
                format!(" (+{} more)", problems.len() - 1)
            } else {
                String::new()
            };
            self.msg(format!("Theme file: {p}{more}"));
        }
    }

    /// Switches to the named theme (case-insensitive); false if there is none.
    pub fn apply_theme(&mut self, name: &str) -> bool {
        match self
            .themes
            .iter()
            .find(|t| t.palette.name.eq_ignore_ascii_case(name))
        {
            Some(t) => {
                self.theme = Theme::from_palette(&t.palette);
                true
            }
            None => false,
        }
    }

    fn choose_theme(&mut self, i: usize) {
        let Some(t) = self.themes.get(i) else { return };
        let name = t.palette.name.clone();
        self.apply_theme(&name);
        let prefs = Prefs {
            theme: Some(name.clone()),
        };
        match prefs.save() {
            Ok(()) => self.msg(format!("Theme: {name}")),
            Err(e) => self.msg(format!("Theme {name} (not saved: {e})")),
        }
    }

    /// Writes the current theme to the themes folder so its colours can be edited.
    fn edit_theme_file(&mut self) {
        let Some(cur) = self
            .themes
            .iter()
            .find(|t| t.palette.name == self.theme.name)
            .cloned()
        else {
            return;
        };
        if let Some(path) = &cur.path {
            return self.msg(format!(
                "Edit {} then press r here to reload",
                path.display()
            ));
        }
        let dir = crate::ui::theme::themes_dir();
        let mut p = cur.palette.clone();
        p.name = format!("{} custom", p.name);
        let path = dir.join(format!("{}.theme", sanitize_filename(&p.name)));
        if path.exists() {
            return self.msg(format!(
                "{} exists: edit it, then press r here to reload",
                path.display()
            ));
        }
        let res = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, p.to_file()));
        match res {
            Err(e) => self.msg(format!("Can't write {}: {e}", path.display())),
            Ok(()) => {
                self.rescan_themes();
                if let Some(i) = self.themes.iter().position(|t| t.palette.name == p.name) {
                    self.choose_theme(i);
                }
                self.refresh_settings();
                self.msg(format!(
                    "Wrote {}: edit the colours, then press r here to reload",
                    path.display()
                ));
            }
        }
    }

    pub fn refresh_settings(&mut self) {
        let mut items = vec![SettingItem::Header(format!(
            "Theme (own themes: {})",
            crate::ui::theme::themes_dir().display()
        ))];
        items.extend((0..self.themes.len()).map(SettingItem::Theme));
        items.push(SettingItem::EditTheme);
        items.extend([
            SettingItem::Header(format!("Audio output ({})", self.audio.host_name)),
            SettingItem::AudioDevice(None),
        ]);
        for d in crate::audio::output_device_names() {
            items.push(SettingItem::AudioDevice(Some(d)));
        }
        items.push(SettingItem::Header(
            "MIDI input ports (Enter toggles)".into(),
        ));
        for p in Midi::input_ports() {
            items.push(SettingItem::MidiIn(p));
        }
        items.push(SettingItem::Header("MIDI output port".into()));
        items.push(SettingItem::MidiOut(None));
        for p in Midi::output_ports() {
            items.push(SettingItem::MidiOut(Some(p)));
        }
        items.push(SettingItem::Header("MIDI options".into()));
        items.push(SettingItem::MidiThru);
        items.push(SettingItem::MidiChannelMap);
        items.push(SettingItem::MidiRecord);
        self.settings_items = items;
        self.settings_cursor = self.settings_cursor.min(self.settings_items.len() - 1);
        if matches!(
            self.settings_items[self.settings_cursor],
            SettingItem::Header(_)
        ) {
            self.settings_cursor += 1;
        }
    }

    // ---------------------------------------------------------------- key handling

    pub fn on_key(&mut self, k: KeyEvent) {
        if k.kind == KeyEventKind::Release {
            if let KeyCode::Char(c) = k.code
                && piano_semitone(c.to_ascii_lowercase()).is_some()
            {
                self.send(Command::LiveNoteOff { key: 1 });
            }
            return;
        }
        if self.modal.is_some() {
            self.on_modal_key(k);
            return;
        }
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let alt = k.modifiers.contains(KeyModifiers::ALT);
        let shift = k.modifiers.contains(KeyModifiers::SHIFT);

        // global keys
        match (k.code, ctrl) {
            (KeyCode::F(1), _) => return self.screen = Screen::Help,
            (KeyCode::F(2), _) => return self.screen = Screen::Pattern,
            (KeyCode::F(3), _) => return self.screen = Screen::Instruments,
            (KeyCode::F(4), _) | (KeyCode::F(11), _) => return self.screen = Screen::Orders,
            (KeyCode::F(12), _) => {
                self.refresh_settings();
                return self.screen = Screen::Settings;
            }
            (KeyCode::F(5), _) => return self.play_song(shift),
            (KeyCode::F(6), _) => return self.play_pattern(if shift { self.cur_row } else { 0 }),
            (KeyCode::F(7), _) => return self.play_pattern(self.cur_row),
            (KeyCode::F(8), _) => return self.stop(),
            (KeyCode::Right, _) if ctrl || alt => return self.skip_order(1),
            (KeyCode::Left, _) if ctrl || alt => return self.skip_order(-1),
            (KeyCode::F(9), _) if alt || ctrl => return self.toggle_mute(false),
            (KeyCode::F(10), _) if alt || ctrl => return self.toggle_mute(true),
            (KeyCode::F(9), _) | (KeyCode::Char('o'), true) => {
                self.modal = Some(Modal::Browser(Browser::new(
                    self.last_dir.clone(),
                    BrowseFor::Song,
                )));
                return;
            }
            (KeyCode::F(10), _) => return self.open_save_as(),
            (KeyCode::Char('s'), true) => return self.save(),
            (KeyCode::Char('e'), true) => {
                let name = self
                    .path
                    .as_ref()
                    .and_then(|p| p.file_stem())
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| sanitize_filename(&self.song.name));
                self.modal = Some(Modal::Export(ExportDialog {
                    field: 0,
                    format: Format::Wav,
                    bits: 24,
                    rate: 48000,
                    name,
                }));
                return;
            }
            (KeyCode::Char('q'), true) => {
                if self.dirty {
                    self.modal = Some(Modal::ConfirmQuit);
                } else {
                    self.quit = true;
                }
                return;
            }
            (KeyCode::Char('n'), true) => return self.modal = Some(Modal::ConfirmNew),
            (KeyCode::Char('b'), true) => return self.open_picker(),
            (KeyCode::Char('w'), true) => {
                let idx = (self.cur_inst.max(1) - 1) as usize;
                let inst = &self.song.instruments[idx];
                if matches!(inst.kind, InstrumentKind::Empty) {
                    return self.msg("Nothing to save: instrument slot is empty");
                }
                self.modal = Some(Modal::Prompt(Prompt {
                    title: format!("Save instrument {:02} as user preset", idx + 1),
                    text: inst.name.clone(),
                    action: PromptAction::SaveUserPreset(idx),
                }));
                return;
            }
            (KeyCode::Char('z'), true) => return self.undo(),
            (KeyCode::Char('y'), true) => return self.redo(),
            (KeyCode::Char('p'), true) => {
                match self.mon.mode {
                    PlayMode::Stopped => self.resume(),
                    PlayMode::Song => self.pause(),
                    PlayMode::Pattern => self.stop(),
                }
                return;
            }
            (KeyCode::Char('l'), true) if self.screen != Screen::Instruments => {
                if self.mon.mode == PlayMode::Stopped {
                    self.play_pattern(0)
                } else {
                    self.stop()
                }
                return;
            }
            (KeyCode::Char('f'), true) => {
                self.follow = !self.follow;
                return self.msg(if self.follow {
                    "Follow playback on"
                } else {
                    "Follow playback off"
                });
            }
            _ => {}
        }
        // octave / instrument / pattern selection, shared by editors
        if !ctrl && !alt {
            match k.code {
                KeyCode::Char('*') => return self.octave = (self.octave + 1).min(8),
                KeyCode::Char('/') => return self.octave = self.octave.saturating_sub(1),
                KeyCode::Char('>') | KeyCode::Char(']') => {
                    return self.cur_inst = (self.cur_inst + 1).min(MAX_INSTRUMENTS as u8);
                }
                KeyCode::Char('<') | KeyCode::Char('[') => {
                    return self.cur_inst = self.cur_inst.saturating_sub(1).max(1);
                }
                KeyCode::Char('}') => return self.skip_order(1),
                KeyCode::Char('{') => return self.skip_order(-1),
                _ => {}
            }
        }

        match self.screen {
            Screen::Pattern => self.pattern_key(k, ctrl, alt, shift),
            Screen::Instruments => self.instruments_key(k, ctrl, shift),
            Screen::Orders => self.orders_key(k, shift),
            Screen::Settings => self.settings_key(k),
            Screen::Help => match k.code {
                KeyCode::Esc => self.screen = Screen::Pattern,
                // the help screen clamps the offset to what it has to show
                KeyCode::Up | KeyCode::PageUp | KeyCode::Down | KeyCode::PageDown => {
                    let step = if matches!(k.code, KeyCode::PageUp | KeyCode::PageDown) {
                        10
                    } else {
                        1
                    };
                    let s = self.help_scroll.get();
                    self.help_scroll
                        .set(if matches!(k.code, KeyCode::Up | KeyCode::PageUp) {
                            s.saturating_sub(step)
                        } else {
                            s + step
                        });
                }
                KeyCode::Home => self.help_scroll.set(0),
                KeyCode::End => self.help_scroll.set(usize::MAX / 2),
                _ => {}
            },
        }
    }

    /// Loads the picker's highlighted preset into its slot so it can be heard.
    fn audition(&mut self, p: &Picker) {
        self.send(Command::AllNotesOff);
        match p.current() {
            Some(Ok(inst)) => self.song.instruments[p.slot] = inst,
            Some(Err(e)) => self.msg(format!("Can't load preset: {e}")),
            None => self.song.instruments[p.slot] = p.original.clone(),
        }
        self.audio_dirty = true;
    }

    // ---------------------------------------------------------------- mouse

    /// Replays a key press, so buttons and double-clicks share the keyboard's code paths.
    fn press(&mut self, code: KeyCode, mods: KeyModifiers) {
        self.on_key(KeyEvent::new(code, mods));
    }

    pub fn on_mouse(&mut self, m: MouseEvent) {
        let (x, y) = (m.column, m.row);
        let hits = self.hits.borrow().clone();
        // with a dialog open, only its own regions respond
        let from = if self.modal.is_some() {
            self.modal_hits_from.get().min(hits.len())
        } else {
            0
        };
        let at = |x: u16, y: u16| {
            hits[from..]
                .iter()
                .rev()
                .find(|h| h.rect.contains(ratatui::layout::Position::new(x, y)))
                .copied()
        };
        let hit = at(x, y);
        let shift = m.modifiers.contains(KeyModifiers::SHIFT);
        match m.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                let now = Instant::now();
                let double = self.last_click.is_some_and(|(t, lx, ly)| {
                    now.duration_since(t) < Duration::from_millis(400) && lx == x && ly == y
                });
                self.last_click = if double { None } else { Some((now, x, y)) };
                self.drag = None;
                match hit {
                    Some(h) => self.click(h, x, y, double, shift),
                    // a click outside a dialog dismisses it, like Esc (but never aborts an export)
                    None if self.modal.is_some()
                        && !matches!(self.modal, Some(Modal::Exporting(_))) =>
                    {
                        self.press(KeyCode::Esc, KeyModifiers::NONE)
                    }
                    None => {}
                }
            }
            MouseEventKind::Down(MouseButton::Right) => {
                if let Some(Hit {
                    rect,
                    zone: Zone::ChannelHeader { ch_scroll } | Zone::PatternGrid { ch_scroll, .. },
                }) = hit
                    && let Some(ch) = self.channel_at(rect, ch_scroll, x)
                {
                    // right-click a channel: mute; with Shift: solo
                    self.cur_ch = ch;
                    self.toggle_mute(shift);
                }
            }
            MouseEventKind::Drag(MouseButton::Left) => match self.drag {
                Some(Drag::Select(ch0, row0)) => {
                    let grid = hits[from..].iter().rev().find_map(|h| match h.zone {
                        Zone::PatternGrid { top, ch_scroll } => Some((h.rect, top, ch_scroll)),
                        _ => None,
                    });
                    if let Some((rect, top, ch_scroll)) = grid {
                        // past the top or bottom edge, scroll one row at a time
                        let row = if y < rect.y {
                            top.saturating_sub(1)
                        } else if y >= rect.bottom() {
                            top + rect.height as usize
                        } else {
                            top + (y - rect.y) as usize
                        };
                        let xc = x.clamp(rect.x, rect.right().saturating_sub(1));
                        let ch = self.channel_at(rect, ch_scroll, xc).unwrap_or(self.cur_ch);
                        let row = row.min(self.pattern_rows() - 1);
                        self.cur_row = row;
                        self.cur_ch = ch;
                        if (ch, row) != (ch0, row0) {
                            self.sel = Some(Sel::norm((ch0, row0), (ch, row)));
                        }
                    }
                }
                Some(Drag::Slider { slider_x, slider_w }) => {
                    self.set_param_from_x(x, slider_x, slider_w);
                    self.changed();
                }
                None => {}
            },
            MouseEventKind::Up(_) => self.drag = None,
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                let up = m.kind == MouseEventKind::ScrollUp;
                if let Some(h) = hit {
                    self.wheel(h, x, y, if up { -1 } else { 1 }, shift);
                }
            }
            MouseEventKind::ScrollLeft | MouseEventKind::ScrollRight => {
                if matches!(
                    hit.map(|h| h.zone),
                    Some(Zone::PatternGrid { .. } | Zone::ChannelHeader { .. })
                ) {
                    let d = if m.kind == MouseEventKind::ScrollLeft {
                        -1
                    } else {
                        1
                    };
                    self.move_channel(d);
                }
            }
            _ => {}
        }
    }

    /// Channel under column `x` of a pattern-grid or channel-header region (both start with
    /// the row-number column).
    fn channel_at(&self, rect: Rect, ch_scroll: usize, x: u16) -> Option<usize> {
        use crate::ui::pattern::{CH_W, ROWNUM_W};
        let gx = rect.x + ROWNUM_W;
        if x < gx {
            return None;
        }
        let ch = ch_scroll + ((x - gx) / CH_W) as usize;
        (ch < self.song.channels).then_some(ch)
    }

    fn move_channel(&mut self, d: i32) {
        let n = self.song.channels as i32;
        self.cur_ch = (self.cur_ch as i32 + d).clamp(0, n - 1) as usize;
    }

    fn click(&mut self, h: Hit, x: u16, y: u16, double: bool, shift: bool) {
        let dy = (y - h.rect.y) as usize;
        let none = KeyModifiers::NONE;
        match h.zone {
            Zone::Key(code, mods) => self.press(code, mods),
            Zone::ModalBox | Zone::Help => {}
            Zone::PatternGrid { top, ch_scroll } => {
                use crate::ui::pattern::{CH_W, COLS, ROWNUM_W};
                let row = (top + dy).min(self.pattern_rows() - 1);
                let ch = self.channel_at(h.rect, ch_scroll, x);
                if shift {
                    // extend a block from the cursor to the click
                    let a = self.sel_anchor.unwrap_or((self.cur_ch, self.cur_row));
                    self.sel_anchor = Some(a);
                    let ch = ch.unwrap_or(self.cur_ch);
                    self.sel = Some(Sel::norm(a, (ch, row)));
                    self.cur_row = row;
                    self.cur_ch = ch;
                    return;
                }
                self.cur_row = row;
                self.sel = None;
                self.sel_anchor = None;
                if let Some(ch) = ch {
                    self.cur_ch = ch;
                    let within = (x - h.rect.x - ROWNUM_W) % CH_W;
                    self.cur_col = COLS.iter().rposition(|(o, _)| *o <= within).unwrap_or(0);
                }
                self.drag = Some(Drag::Select(self.cur_ch, row));
            }
            Zone::ChannelHeader { ch_scroll } => {
                if let Some(ch) = self.channel_at(h.rect, ch_scroll, x) {
                    self.cur_ch = ch;
                    if double {
                        self.toggle_mute(false);
                    }
                }
            }
            Zone::InstList { top } => {
                self.cur_inst = (top + dy + 1).min(MAX_INSTRUMENTS) as u8;
                self.inst_focus = Focus::Left;
                if double {
                    self.open_picker();
                }
            }
            Zone::Param {
                top,
                slider_x,
                slider_w,
            } => {
                let idx = (self.cur_inst.max(1) - 1) as usize;
                let params = params_for(&self.song.instruments[idx]);
                let Some(&p) = params.get(top + dy) else {
                    return;
                };
                self.param_cursor = top + dy;
                self.inst_focus = Focus::Right;
                if x < slider_x {
                    if double {
                        self.press(KeyCode::Enter, none);
                    }
                    return;
                }
                if p.fraction(&self.song.instruments[idx]).is_some() {
                    if x < slider_x + slider_w {
                        self.snapshot();
                        self.set_param_from_x(x, slider_x, slider_w);
                        self.drag = Some(Drag::Slider { slider_x, slider_w });
                    }
                } else {
                    // ◂ value ▸: the left arrow steps back, anything else steps forward
                    let code = if x <= slider_x + 1 {
                        KeyCode::Left
                    } else {
                        KeyCode::Right
                    };
                    self.press(code, none);
                }
            }
            Zone::OrderList { top } => {
                self.order_cursor = (top + dy).min(self.song.orders.len());
                self.order_focus = Focus::Left;
                self.order_typed = None;
                if double {
                    self.press(KeyCode::Enter, none);
                }
            }
            Zone::SongField { top, value_x } => {
                let dy = top + dy;
                if dy >= Self::SONG_FIELDS.len() {
                    return;
                }
                self.song_field = dy;
                self.order_focus = Focus::Right;
                if dy == 0 {
                    if double || x >= value_x {
                        self.press(KeyCode::Enter, none);
                    }
                } else if x >= value_x {
                    let code = if x <= value_x + 1 {
                        KeyCode::Left
                    } else {
                        KeyCode::Right
                    };
                    self.press(code, none);
                }
            }
            Zone::Setting { top } => {
                let i = top + dy;
                if matches!(
                    self.settings_items.get(i),
                    None | Some(SettingItem::Header(_))
                ) {
                    return;
                }
                self.settings_cursor = i;
                if double {
                    self.press(KeyCode::Enter, none);
                }
            }
            Zone::PickerCats { top } => {
                if let Some(Modal::Picker(mut p)) = self.modal.take() {
                    let cat = match p.rows().get(top + dy) {
                        Some(PickerRow::Cat(c)) => Some(*c),
                        // a closed group opens on its first category
                        Some(PickerRow::Group(g)) if *g != Picker::group_of(p.cat) => {
                            Some(Picker::group_starts()[*g])
                        }
                        _ => None,
                    };
                    if let Some(c) = cat.filter(|c| *c != p.cat) {
                        p.cat = c;
                        p.cursor = 0;
                        self.audition(&p);
                    }
                    self.modal = Some(Modal::Picker(p));
                }
            }
            Zone::PickerList { top } => {
                if let Some(Modal::Picker(mut p)) = self.modal.take() {
                    let i = top + dy;
                    let moved = i != p.cursor && i < p.names().len();
                    if moved {
                        p.cursor = i;
                        self.audition(&p);
                    }
                    self.modal = Some(Modal::Picker(p));
                    if double {
                        self.press(KeyCode::Enter, none);
                    }
                }
            }
            Zone::BrowserList { top } => {
                if let Some(Modal::Browser(b)) = &mut self.modal {
                    b.cursor = (top + dy).min(b.entries.len().saturating_sub(1));
                    if double {
                        self.press(KeyCode::Enter, none);
                    }
                }
            }
            Zone::ExportField { value_x } => {
                if let Some(Modal::Export(d)) = &mut self.modal {
                    d.field = dy.min(3);
                    if dy < 3 && x >= value_x {
                        let code = if x <= value_x + 1 {
                            KeyCode::Left
                        } else {
                            KeyCode::Right
                        };
                        self.press(code, none);
                    }
                }
            }
        }
    }

    /// Mouse wheel: `d` is -1 (up) or +1 (down). Over values it adjusts them (up = more).
    fn wheel(&mut self, h: Hit, x: u16, y: u16, d: i32, shift: bool) {
        let dy = (y - h.rect.y) as usize;
        match h.zone {
            Zone::PatternGrid { .. } if shift => self.move_channel(d),
            Zone::PatternGrid { .. } => self.move_row(d as isize * 2),
            Zone::ChannelHeader { .. } => self.move_channel(d),
            Zone::InstList { .. } => {
                self.cur_inst = (self.cur_inst as i32 + d).clamp(1, MAX_INSTRUMENTS as i32) as u8
            }
            Zone::Param { top, slider_x, .. } if x >= slider_x => {
                let idx = (self.cur_inst.max(1) - 1) as usize;
                let params = params_for(&self.song.instruments[idx]);
                if let Some(&p) = params.get(top + dy) {
                    self.param_cursor = top + dy;
                    self.inst_focus = Focus::Right;
                    self.undo_step_for_wheel(h.zone, top + dy);
                    p.adjust(&mut self.song.instruments[idx], -d, shift);
                }
            }
            Zone::Param { .. } => {
                let n =
                    params_for(&self.song.instruments[(self.cur_inst.max(1) - 1) as usize]).len();
                self.param_cursor = (self.param_cursor as i32 + d).clamp(0, n as i32 - 1) as usize;
                self.inst_focus = Focus::Right;
            }
            Zone::OrderList { .. } => {
                self.order_cursor =
                    (self.order_cursor as i32 + d).clamp(0, self.song.orders.len() as i32) as usize;
                self.order_typed = None;
            }
            Zone::SongField { top, value_x } if x >= value_x && top + dy > 0 => {
                let dy = top + dy;
                if dy < Self::SONG_FIELDS.len() {
                    self.song_field = dy;
                    self.order_focus = Focus::Right;
                    if dy != 9 && dy != 10 {
                        self.undo_step_for_wheel(h.zone, dy);
                    }
                    self.adjust_song_field(dy, -d, shift);
                }
            }
            Zone::SongField { .. } | Zone::Setting { .. } => {
                let code = if d < 0 { KeyCode::Up } else { KeyCode::Down };
                self.press(code, KeyModifiers::NONE);
            }
            Zone::Help => {
                let code = if d < 0 { KeyCode::Up } else { KeyCode::Down };
                self.press(code, KeyModifiers::NONE);
            }
            Zone::PickerCats { .. } => {
                let code = if d < 0 { KeyCode::Left } else { KeyCode::Right };
                self.press(code, KeyModifiers::NONE);
            }
            Zone::PickerList { .. } | Zone::BrowserList { .. } => {
                let code = if d < 0 { KeyCode::Up } else { KeyCode::Down };
                self.press(code, KeyModifiers::NONE);
            }
            Zone::ExportField { .. } => {
                let code = if d < 0 { KeyCode::Right } else { KeyCode::Left };
                if let Some(Modal::Export(e)) = &mut self.modal {
                    e.field = dy.min(3);
                }
                self.press(code, KeyModifiers::NONE);
            }
            _ => {}
        }
    }

    /// A burst of wheel ticks on the same value is one undo step.
    fn undo_step_for_wheel(&mut self, zone: Zone, item: usize) {
        let now = Instant::now();
        let same = self.last_wheel.is_some_and(|(t, z, i)| {
            z == zone && i == item && now.duration_since(t) < Duration::from_millis(1500)
        });
        if same {
            self.changed();
        } else {
            self.snapshot();
        }
        self.last_wheel = Some((now, zone, item));
    }

    fn set_param_from_x(&mut self, x: u16, slider_x: u16, slider_w: u16) {
        let idx = (self.cur_inst.max(1) - 1) as usize;
        let params = params_for(&self.song.instruments[idx]);
        if let Some(&p) = params.get(self.param_cursor) {
            // centre of the clicked cell, so the last cell reaches 100%
            let f = (x.saturating_sub(slider_x) as f32 + 0.5) / slider_w.max(1) as f32;
            let f = if x + 1 >= slider_x + slider_w {
                1.0
            } else if x <= slider_x {
                0.0
            } else {
                f
            };
            p.set_fraction(&mut self.song.instruments[idx], f);
        }
    }

    fn open_picker(&mut self) {
        let slot = (self.cur_inst.max(1) - 1) as usize;
        let mut p = Picker {
            slot,
            original: self.song.instruments[slot].clone(),
            factory: crate::instrument::factory::factory(),
            user: crate::instrument::library::list(),
            cat: 0,
            cursor: 0,
        };
        // start where the current instrument lives (its home category), if it is a preset
        let name = &p.original.name;
        let cats = Picker::categories();
        if let Some(found) = p.factory.iter().find(|f| &f.instrument.name == name) {
            p.cat = cats.iter().position(|c| *c == found.category).unwrap_or(0);
            p.cursor = p.names().iter().position(|n| n == name).unwrap_or(0);
        } else if let Some(i) = p.user.iter().position(|u| &u.name == name) {
            p.cat = cats.len() - 1;
            p.cursor = i;
        }
        if let Some(Ok(inst)) = p.current() {
            self.song.instruments[slot] = inst;
            self.audio_dirty = true;
        }
        self.modal = Some(Modal::Picker(Box::new(p)));
    }

    fn note_from_key(&self, k: &KeyEvent) -> Option<u8> {
        let KeyCode::Char(c) = k.code else {
            return None;
        };
        if k.modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return None;
        }
        let semi = piano_semitone(c.to_ascii_lowercase())?;
        let v = self.octave as u16 * 12 + semi as u16 + 1;
        (v <= NOTE_MAX as u16).then_some(v as u8)
    }

    fn pattern_key(&mut self, k: KeyEvent, ctrl: bool, alt: bool, shift: bool) {
        let rows = self.pattern_rows();
        let nch = self.song.channels;
        let major = self.song.highlight_major.max(1) as isize;

        // selection with shift+arrows
        let nav = matches!(
            k.code,
            KeyCode::Up
                | KeyCode::Down
                | KeyCode::Left
                | KeyCode::Right
                | KeyCode::PageUp
                | KeyCode::PageDown
                | KeyCode::Home
                | KeyCode::End
        );
        if nav && shift {
            if self.sel_anchor.is_none() {
                self.sel_anchor = Some((self.cur_ch, self.cur_row));
            }
        } else if nav {
            self.sel_anchor = None;
        }

        match k.code {
            KeyCode::Up => self.move_row(-1),
            KeyCode::Down => self.move_row(1),
            KeyCode::PageUp => self.move_row(-major),
            KeyCode::PageDown => self.move_row(major),
            KeyCode::Home => self.cur_row = 0,
            KeyCode::End => self.cur_row = rows - 1,
            KeyCode::Left if shift => self.cur_ch = self.cur_ch.saturating_sub(1),
            KeyCode::Right if shift => self.cur_ch = (self.cur_ch + 1).min(nch - 1),
            KeyCode::Left => {
                if self.cur_col > 0 {
                    self.cur_col -= 1;
                } else if self.cur_ch > 0 {
                    self.cur_ch -= 1;
                    self.cur_col = 7;
                }
            }
            KeyCode::Right => {
                if self.cur_col < 7 {
                    self.cur_col += 1;
                } else if self.cur_ch + 1 < nch {
                    self.cur_ch += 1;
                    self.cur_col = 0;
                }
            }
            KeyCode::Tab => {
                self.cur_ch = (self.cur_ch + 1) % nch;
                self.cur_col = 0;
            }
            KeyCode::BackTab => {
                self.cur_ch = (self.cur_ch + nch - 1) % nch;
                self.cur_col = 0;
            }
            KeyCode::Esc => {
                self.sel = None;
                self.sel_anchor = None;
            }
            KeyCode::Char(' ') => {
                self.edit_mode = !self.edit_mode;
                self.msg(if self.edit_mode {
                    "Edit mode ON"
                } else {
                    "Edit mode OFF (notes only preview)"
                });
            }
            KeyCode::Char('+') => {
                self.cur_pattern = (self.cur_pattern + 1).min(MAX_PATTERNS - 1);
                self.song.pattern_mut(self.cur_pattern);
                self.clamp_cursor();
            }
            KeyCode::Char('-') => {
                self.cur_pattern = self.cur_pattern.saturating_sub(1);
                self.clamp_cursor();
            }
            KeyCode::Char('c') if ctrl => self.copy_block(false),
            KeyCode::Char('x') if ctrl => self.copy_block(true),
            KeyCode::Char('v') if ctrl => self.paste(),
            KeyCode::Char('c') if alt => self.copy_block(false),
            KeyCode::Char('z') if alt => self.copy_block(true),
            KeyCode::Char('p') if alt => self.paste(),
            KeyCode::Char('b') if alt => self.sel_anchor = Some((self.cur_ch, self.cur_row)),
            KeyCode::Char('e') if alt => {
                if let Some(a) = self.sel_anchor {
                    self.sel = Some(Sel::norm(a, (self.cur_ch, self.cur_row)));
                }
            }
            KeyCode::Char('l') if alt => {
                self.sel = Some(Sel {
                    ch0: self.cur_ch,
                    row0: 0,
                    ch1: self.cur_ch,
                    row1: rows - 1,
                });
            }
            KeyCode::Char('u') if alt => {
                self.sel = None;
                self.sel_anchor = None;
            }
            KeyCode::Char('q') if alt => self.transpose(1),
            KeyCode::Char('a') if alt => self.transpose(-1),
            KeyCode::Char('Q') if alt => self.transpose(12),
            KeyCode::Char('A') if alt => self.transpose(-12),
            KeyCode::Insert => self.insert_row(false),
            KeyCode::Delete => self.insert_row(true),
            KeyCode::Backspace => {
                if self.edit_mode {
                    self.snapshot();
                    *self.cell_mut() = Cell::default();
                    self.move_row(-1);
                }
            }
            KeyCode::Enter => {
                // pick up instrument from the cell under the cursor
                let c = self
                    .song
                    .pattern_mut(self.cur_pattern)
                    .cell(self.cur_row, self.cur_ch);
                if c.instrument > 0 {
                    self.cur_inst = c.instrument;
                }
            }
            KeyCode::Char(ch) if !ctrl && !alt => self.pattern_char(ch, &k),
            _ => {}
        }
        if nav
            && shift
            && let Some(a) = self.sel_anchor
        {
            self.sel = Some(Sel::norm(a, (self.cur_ch, self.cur_row)));
        }
    }

    fn pattern_char(&mut self, ch: char, k: &KeyEvent) {
        let step = self.edit_step as isize;
        if k.kind == KeyEventKind::Repeat
            && self.cur_col == 0
            && piano_semitone(ch.to_ascii_lowercase()).is_some()
        {
            return;
        }
        match self.cur_col {
            0 => {
                let cut = match ch {
                    '1' => Some(NOTE_CUT),
                    '`' | '~' | '=' => Some(NOTE_OFF),
                    _ => None,
                };
                if let Some(n) = cut {
                    if self.edit_mode {
                        self.snapshot();
                        let c = self.cell_mut();
                        c.note = n;
                        c.instrument = 0;
                        self.move_row(step);
                    }
                    return;
                }
                if ch == '.' {
                    if self.edit_mode {
                        self.snapshot();
                        let c = self.cell_mut();
                        c.note = 0;
                        c.instrument = 0;
                        c.volume = VOL_NONE;
                        self.move_row(step);
                    }
                    return;
                }
                if let Some(note) = self.note_from_key(k) {
                    let inst = self.cur_inst;
                    self.preview(inst, note - 1);
                    if self.edit_mode {
                        self.snapshot();
                        let c = self.cell_mut();
                        c.note = note;
                        c.instrument = inst;
                        self.move_row(step);
                    }
                }
            }
            1 | 2 => {
                if !self.edit_mode {
                    return;
                }
                if ch == '.' {
                    self.snapshot();
                    self.cell_mut().instrument = 0;
                    self.move_row(step);
                } else if let Some(d) = ch.to_digit(10) {
                    self.snapshot();
                    let col = self.cur_col;
                    let c = self.cell_mut();
                    let (tens, ones) = (c.instrument / 10, c.instrument % 10);
                    c.instrument = if col == 1 {
                        d as u8 * 10 + ones
                    } else {
                        tens * 10 + d as u8
                    };
                    c.instrument = c.instrument.min(MAX_INSTRUMENTS as u8);
                    if c.instrument > 0 {
                        self.cur_inst = c.instrument;
                    }
                    self.move_row(step);
                }
            }
            3 | 4 => {
                if !self.edit_mode {
                    return;
                }
                if ch == '.' {
                    self.snapshot();
                    self.cell_mut().volume = VOL_NONE;
                    self.move_row(step);
                } else if let Some(d) = ch.to_digit(10) {
                    self.snapshot();
                    let col = self.cur_col;
                    let c = self.cell_mut();
                    let cur = if c.volume == VOL_NONE { 0 } else { c.volume };
                    let (tens, ones) = (cur / 10, cur % 10);
                    let v = if col == 3 {
                        d as u8 * 10 + ones
                    } else {
                        tens * 10 + d as u8
                    };
                    c.volume = v.min(64);
                    self.move_row(step);
                }
            }
            5 => {
                if !self.edit_mode {
                    return;
                }
                if ch == '.' {
                    self.snapshot();
                    let c = self.cell_mut();
                    c.effect = 0;
                    c.param = 0;
                    self.move_row(step);
                } else if ch.is_ascii_alphabetic() {
                    self.snapshot();
                    self.cell_mut().effect = ch.to_ascii_uppercase() as u8 - b'A' + 1;
                    self.move_row(step);
                }
            }
            _ => {
                if !self.edit_mode {
                    return;
                }
                if ch == '.' {
                    self.snapshot();
                    self.cell_mut().param = 0;
                    self.move_row(step);
                } else if let Some(d) = ch.to_digit(16) {
                    self.snapshot();
                    let col = self.cur_col;
                    let c = self.cell_mut();
                    c.param = if col == 6 {
                        (d as u8) << 4 | (c.param & 0x0F)
                    } else {
                        (c.param & 0xF0) | d as u8
                    };
                    self.move_row(step);
                }
            }
        }
    }

    fn instruments_key(&mut self, k: KeyEvent, ctrl: bool, shift: bool) {
        let idx = (self.cur_inst.max(1) - 1) as usize;
        if ctrl && k.code == KeyCode::Char('l') {
            self.modal = Some(Modal::Browser(Browser::new(
                self.last_dir.clone(),
                BrowseFor::Sample(idx),
            )));
            return;
        }
        if ctrl && k.code == KeyCode::Char('d') {
            // duplicate into next empty slot
            if let Some(free) = self
                .song
                .instruments
                .iter()
                .position(|i| matches!(i.kind, InstrumentKind::Empty))
            {
                self.snapshot();
                let mut copy = self.song.instruments[idx].clone();
                copy.name = format!("{} copy", copy.name).chars().take(24).collect();
                self.song.instruments[free] = copy;
                self.cur_inst = free as u8 + 1;
                self.msg(format!("Duplicated to {:02}", free + 1));
            }
            return;
        }
        match k.code {
            KeyCode::Tab | KeyCode::BackTab => {
                self.inst_focus = if self.inst_focus == Focus::Left {
                    Focus::Right
                } else {
                    Focus::Left
                };
                return;
            }
            KeyCode::Esc => {
                self.inst_focus = Focus::Left;
                return;
            }
            _ => {}
        }
        if let Some(note) = self.note_from_key(&k) {
            if k.kind != KeyEventKind::Repeat {
                self.preview(self.cur_inst, note - 1);
            }
            return;
        }
        match self.inst_focus {
            Focus::Left => match k.code {
                KeyCode::Up => self.cur_inst = self.cur_inst.saturating_sub(1).max(1),
                KeyCode::Down => self.cur_inst = (self.cur_inst + 1).min(MAX_INSTRUMENTS as u8),
                KeyCode::PageUp => self.cur_inst = self.cur_inst.saturating_sub(16).max(1),
                KeyCode::PageDown => {
                    self.cur_inst = (self.cur_inst + 16).min(MAX_INSTRUMENTS as u8)
                }
                KeyCode::Right => self.inst_focus = Focus::Right,
                KeyCode::Enter => {
                    let name = self.song.instruments[idx].name.clone();
                    self.modal = Some(Modal::Prompt(Prompt {
                        title: format!("Instrument {:02} name", idx + 1),
                        text: name,
                        action: PromptAction::RenameInstrument(idx),
                    }));
                }
                KeyCode::Delete => {
                    self.snapshot();
                    self.song.instruments[idx] = Instrument::default();
                }
                _ => {}
            },
            Focus::Right => {
                let params = params_for(&self.song.instruments[idx]);
                self.param_cursor = self.param_cursor.min(params.len().saturating_sub(1));
                match k.code {
                    KeyCode::Up => self.param_cursor = self.param_cursor.saturating_sub(1),
                    KeyCode::Down => {
                        self.param_cursor = (self.param_cursor + 1).min(params.len() - 1)
                    }
                    KeyCode::PageUp => self.param_cursor = self.param_cursor.saturating_sub(8),
                    KeyCode::PageDown => {
                        self.param_cursor = (self.param_cursor + 8).min(params.len() - 1)
                    }
                    KeyCode::Left | KeyCode::Right => {
                        let dir = if k.code == KeyCode::Left { -1 } else { 1 };
                        let p = params[self.param_cursor];
                        if k.kind == KeyEventKind::Press {
                            self.snapshot();
                        } else {
                            self.changed();
                        }
                        p.adjust(&mut self.song.instruments[idx], dir, shift);
                        if p.label == "Type" && self.song.instruments[idx].name.is_empty() {
                            self.song.instruments[idx].name =
                                self.song.instruments[idx].kind.tag().to_string() + " new";
                        }
                    }
                    KeyCode::Enter if params[self.param_cursor].label == "Type" => {
                        if matches!(
                            self.song.instruments[idx].kind,
                            InstrumentKind::Sample(_) | InstrumentKind::Empty
                        ) {
                            self.modal = Some(Modal::Browser(Browser::new(
                                self.last_dir.clone(),
                                BrowseFor::Sample(idx),
                            )));
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    pub const SONG_FIELDS: [&'static str; 27] = [
        "Song name",
        "Tempo",
        "Speed",
        "Global volume",
        "Mix volume",
        "Channels",
        "Pattern rows",
        "Row highlight",
        "Bar highlight",
        "Edit step",
        "Octave",
        "Channel volume",
        "Channel pan",
        "Delay time",
        "Delay feedback",
        "Delay tone",
        "Delay level",
        "Reverb size",
        "Reverb damping",
        "Reverb level",
        "Duck trigger",
        "Duck release",
        "Swing",
        "Swing unit",
        "Channel swing",
        "Channel lag",
        "Channel name",
    ];

    pub fn song_field_value(&self, i: usize) -> String {
        let s = &self.song;
        let cs = &s.channel_settings[self.cur_ch];
        match i {
            0 => s.name.clone(),
            1 => format!("{}", s.tempo),
            2 => format!("{}", s.speed),
            3 => format!("{}", s.global_volume),
            4 => format!("{:.2}", s.mix_volume),
            5 => format!("{}", s.channels),
            6 => format!("{} (pattern {:03})", self.pattern_rows(), self.cur_pattern),
            7 => format!("{}", s.highlight_minor),
            8 => format!("{}", s.highlight_major),
            9 => format!("{}", self.edit_step),
            10 => format!("{}", self.octave),
            11 => format!("{} (channel {:02})", cs.volume, self.cur_ch + 1),
            12 => format!("{:+.2} (channel {:02})", cs.pan, self.cur_ch + 1),
            13 => format!("{} rows", s.fx.delay_rows),
            14 => format!("{:.2}", s.fx.delay_feedback),
            15 => format!("{:.2}", s.fx.delay_tone),
            16 => format!("{:.2}", s.fx.delay_level),
            17 => format!("{:.2}", s.fx.reverb_size),
            18 => format!("{:.2}", s.fx.reverb_damp),
            19 => format!("{:.2}", s.fx.reverb_level),
            20 => match s.fx.duck_source {
                0 => "Off".into(),
                n => format!("instrument {n:02}"),
            },
            21 => format!("{:.2} s", s.fx.duck_release),
            22 => match s.swing {
                x if x <= 0.5 => "Off (50%)".into(),
                x => format!("{:.0}%", x * 100.0),
            },
            23 => match s.swing_rows {
                2 => "2 rows (8ths)".into(),
                _ => "1 row (16ths)".into(),
            },
            24 => format!("{:.0}% (channel {:02})", cs.swing * 100.0, self.cur_ch + 1),
            25 => format!("{:.0} ms (channel {:02})", cs.lag_ms, self.cur_ch + 1),
            26 => match cs.name.as_str() {
                "" => format!("(none) (channel {:02}) Enter", self.cur_ch + 1),
                name => format!("{name} (channel {:02})", self.cur_ch + 1),
            },
            _ => String::new(),
        }
    }

    fn adjust_song_field(&mut self, i: usize, d: i32, coarse: bool) {
        let m = if coarse { 10 } else { 1 };
        let dd = d * m;
        let add = |v: i64, lo: i64, hi: i64| (v + dd as i64).clamp(lo, hi);
        match i {
            1 => self.song.tempo = add(self.song.tempo as i64, 32, 255) as u8,
            2 => self.song.speed = add(self.song.speed as i64, 1, 31) as u8,
            3 => self.song.global_volume = add(self.song.global_volume as i64, 0, 128) as u8,
            4 => self.song.mix_volume = (self.song.mix_volume + 0.05 * dd as f32).clamp(0.05, 2.0),
            5 => {
                let n = add(self.song.channels as i64, 1, MAX_CHANNELS as i64) as usize;
                self.song.set_channels(n);
                self.cur_ch = self.cur_ch.min(n - 1);
            }
            6 => {
                let cur = self.pattern_rows() as i64;
                let step = if coarse { 16 } else { 1 };
                let n = (cur + d as i64 * step).clamp(1, MAX_ROWS as i64) as usize;
                let ch = self.song.channels;
                self.song.pattern_mut(self.cur_pattern).resize(n, ch);
                self.cur_row = self.cur_row.min(n - 1);
            }
            7 => self.song.highlight_minor = add(self.song.highlight_minor as i64, 1, 64) as usize,
            8 => self.song.highlight_major = add(self.song.highlight_major as i64, 1, 256) as usize,
            9 => self.edit_step = add(self.edit_step as i64, 0, 64) as usize,
            10 => self.octave = add(self.octave as i64, 0, 8) as u8,
            11 => {
                let c = &mut self.song.channel_settings[self.cur_ch];
                c.volume = (c.volume as i64 + dd as i64).clamp(0, 64) as u8;
            }
            12 => {
                let c = &mut self.song.channel_settings[self.cur_ch];
                c.pan = (c.pan + 0.05 * dd as f32).clamp(-1.0, 1.0);
            }
            13 => {
                self.song.fx.delay_rows =
                    (self.song.fx.delay_rows + 0.5 * dd as f32).clamp(0.5, 32.0)
            }
            14..=19 => {
                let f = &mut self.song.fx;
                let (v, hi) = match i {
                    14 => (&mut f.delay_feedback, 0.95),
                    15 => (&mut f.delay_tone, 1.0),
                    16 => (&mut f.delay_level, 1.5),
                    17 => (&mut f.reverb_size, 1.0),
                    18 => (&mut f.reverb_damp, 1.0),
                    _ => (&mut f.reverb_level, 1.5),
                };
                *v = (*v + 0.01 * dd as f32).clamp(0.0, hi);
            }
            20 => {
                let max = self.song.instruments.len().min(99) as i64;
                self.song.fx.duck_source = add(self.song.fx.duck_source as i64, 0, max) as u8;
            }
            21 => {
                self.song.fx.duck_release =
                    (self.song.fx.duck_release + 0.01 * dd as f32).clamp(0.02, 2.0)
            }
            22 => {
                let pct = (self.song.swing * 100.0).round() as i64;
                self.song.swing = add(pct, 50, 75) as f32 / 100.0;
            }
            23 => self.song.swing_rows = if self.song.swing_rows == 2 { 1 } else { 2 },
            24 => {
                let c = &mut self.song.channel_settings[self.cur_ch];
                c.swing = (c.swing + 0.05 * dd as f32).clamp(0.0, 1.0);
            }
            25 => {
                let c = &mut self.song.channel_settings[self.cur_ch];
                c.lag_ms = (c.lag_ms + dd as f32).clamp(0.0, 30.0);
            }
            _ => {}
        }
    }

    fn orders_key(&mut self, k: KeyEvent, shift: bool) {
        if matches!(k.code, KeyCode::Tab | KeyCode::BackTab) {
            self.order_focus = if self.order_focus == Focus::Left {
                Focus::Right
            } else {
                Focus::Left
            };
            return;
        }
        if self.order_focus == Focus::Right {
            match k.code {
                KeyCode::Up => self.song_field = self.song_field.saturating_sub(1),
                KeyCode::Down => {
                    self.song_field = (self.song_field + 1).min(Self::SONG_FIELDS.len() - 1)
                }
                KeyCode::Enter if self.song_field == 0 => {
                    self.modal = Some(Modal::Prompt(Prompt {
                        title: "Song name".into(),
                        text: self.song.name.clone(),
                        action: PromptAction::RenameSong,
                    }));
                }
                KeyCode::Enter if self.song_field == 26 => {
                    let ch = self.cur_ch;
                    self.modal = Some(Modal::Prompt(Prompt {
                        title: format!("Channel {:02} name", ch + 1),
                        text: self.song.channel_settings[ch].name.clone(),
                        action: PromptAction::RenameChannel(ch),
                    }));
                }
                KeyCode::Left | KeyCode::Right => {
                    let d = if k.code == KeyCode::Left { -1 } else { 1 };
                    if self.song_field >= 1 && self.song_field != 9 && self.song_field != 10 {
                        if k.kind == KeyEventKind::Press {
                            self.snapshot()
                        } else {
                            self.changed()
                        }
                    }
                    self.adjust_song_field(self.song_field, d, shift);
                }
                KeyCode::Esc => self.order_focus = Focus::Left,
                _ => {}
            }
            return;
        }
        let len = self.song.orders.len();
        match k.code {
            KeyCode::Up => {
                self.order_cursor = self.order_cursor.saturating_sub(1);
                self.order_typed = None;
            }
            KeyCode::Down => {
                self.order_cursor = (self.order_cursor + 1).min(len);
                self.order_typed = None;
            }
            KeyCode::PageUp => self.order_cursor = self.order_cursor.saturating_sub(16),
            KeyCode::PageDown => self.order_cursor = (self.order_cursor + 16).min(len),
            KeyCode::Home => self.order_cursor = 0,
            KeyCode::End => self.order_cursor = len,
            KeyCode::Char('p' | 'P') => {
                if self.mon.mode == PlayMode::Stopped {
                    self.play_song(true)
                } else {
                    self.stop()
                }
            }
            KeyCode::Char(c) if c.is_ascii_digit() => {
                self.snapshot();
                let d = c.to_digit(10).unwrap() as u16;
                let v = match self.order_typed {
                    Some(prev) if prev < 100 => prev * 10 + d,
                    _ => d,
                };
                let v = v.min(MAX_PATTERNS as u16 - 1);
                self.order_typed = Some(v);
                self.set_order(self.order_cursor, v);
            }
            KeyCode::Char('+') => {
                self.snapshot();
                self.set_order(self.order_cursor, ORDER_SKIP);
                self.order_cursor += 1;
            }
            KeyCode::Char('-') => {
                self.snapshot();
                self.set_order(self.order_cursor, ORDER_END);
                self.order_cursor += 1;
            }
            KeyCode::Left | KeyCode::Right => {
                if let Some(&o) = self.song.orders.get(self.order_cursor)
                    && o < MAX_PATTERNS as u16
                {
                    self.snapshot();
                    let d: i32 = if k.code == KeyCode::Left { -1 } else { 1 };
                    let v = (o as i32 + d).clamp(0, MAX_PATTERNS as i32 - 1) as u16;
                    self.set_order(self.order_cursor, v);
                }
            }
            KeyCode::Insert => {
                self.snapshot();
                let v = self
                    .song
                    .orders
                    .get(self.order_cursor)
                    .copied()
                    .unwrap_or(0);
                let at = self.order_cursor.min(len);
                self.song
                    .orders
                    .insert(at, if v >= ORDER_SKIP { 0 } else { v });
            }
            KeyCode::Delete => {
                if self.order_cursor < len && len > 1 {
                    self.snapshot();
                    self.song.orders.remove(self.order_cursor);
                    self.clamp_cursor();
                }
            }
            KeyCode::Char('n') => {
                // next unused pattern number at cursor
                let used: Vec<bool> = (0..MAX_PATTERNS)
                    .map(|i| {
                        self.song.orders.contains(&(i as u16))
                            || self.song.patterns.get(i).is_some_and(|p| !p.is_empty())
                    })
                    .collect();
                if let Some(free) = used.iter().position(|u| !u) {
                    self.snapshot();
                    self.set_order(self.order_cursor, free as u16);
                }
            }
            KeyCode::Enter => {
                if let Some(&o) = self.song.orders.get(self.order_cursor)
                    && (o as usize) < MAX_PATTERNS
                {
                    self.cur_pattern = o as usize;
                    self.song.pattern_mut(self.cur_pattern);
                    self.clamp_cursor();
                    self.screen = Screen::Pattern;
                }
            }
            _ => {}
        }
    }

    fn set_order(&mut self, idx: usize, v: u16) {
        while self.song.orders.len() <= idx {
            self.song.orders.push(0);
        }
        self.song.orders[idx] = v;
        if (v as usize) < MAX_PATTERNS {
            self.song.pattern_mut(v as usize);
        }
    }

    fn settings_key(&mut self, k: KeyEvent) {
        if self.settings_items.is_empty() {
            self.refresh_settings();
        }
        let n = self.settings_items.len();
        let is_header =
            |a: &App, i: usize| matches!(a.settings_items.get(i), Some(SettingItem::Header(_)));
        match k.code {
            KeyCode::Up => {
                let mut i = self.settings_cursor;
                while i > 0 {
                    i -= 1;
                    if !is_header(self, i) {
                        self.settings_cursor = i;
                        break;
                    }
                }
            }
            KeyCode::Down => {
                let mut i = self.settings_cursor;
                while i + 1 < n {
                    i += 1;
                    if !is_header(self, i) {
                        self.settings_cursor = i;
                        break;
                    }
                }
            }
            KeyCode::Char('r') => {
                let name = self.theme.name.clone();
                self.message = None;
                self.rescan_themes();
                if !self.apply_theme(&name) {
                    self.apply_theme(crate::ui::theme::DEFAULT_THEME);
                }
                self.refresh_settings();
                if self.message.is_none() {
                    self.msg("Device lists and themes reloaded");
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                let item = self.settings_items[self.settings_cursor].clone();
                match item {
                    SettingItem::Theme(i) => self.choose_theme(i),
                    SettingItem::EditTheme => self.edit_theme_file(),
                    SettingItem::AudioDevice(d) => {
                        match self.audio.start(d.as_deref()) {
                            Ok(()) => {
                                let name = self.audio.device_name.clone();
                                self.msg(format!("Audio: {name}"));
                            }
                            Err(e) => {
                                self.audio.error = Some(e.to_string());
                                self.msg(format!("Audio error: {e:#}"));
                            }
                        }
                        self.audio_dirty = true;
                    }
                    SettingItem::MidiIn(p) => self.midi.toggle_input(&p),
                    SettingItem::MidiOut(p) => self.midi.set_output(p.as_deref()),
                    SettingItem::MidiThru => {
                        let v = !self.midi_shared.thru.load(Ordering::Relaxed);
                        self.midi_shared.thru.store(v, Ordering::Relaxed);
                    }
                    SettingItem::MidiChannelMap => {
                        let v = !self.midi_shared.channel_map.load(Ordering::Relaxed);
                        self.midi_shared.channel_map.store(v, Ordering::Relaxed);
                    }
                    SettingItem::MidiRecord => self.midi_record = !self.midi_record,
                    SettingItem::Header(_) => {}
                }
                if let Some(e) = self.midi.error.take() {
                    self.msg(e);
                }
            }
            _ => {}
        }
    }

    fn on_modal_key(&mut self, k: KeyEvent) {
        let Some(modal) = self.modal.take() else {
            return;
        };
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        match modal {
            Modal::ConfirmQuit => match k.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => self.quit = true,
                KeyCode::Char('s') | KeyCode::Char('S') => {
                    self.save();
                    if !self.dirty {
                        self.quit = true;
                    }
                }
                _ => {}
            },
            Modal::ConfirmNew => {
                if matches!(k.code, KeyCode::Char('y') | KeyCode::Char('Y')) {
                    self.stop();
                    self.song = Song::new();
                    pad_instruments(&mut self.song);
                    self.path = None;
                    self.dirty = false;
                    self.audio_dirty = true;
                    self.undo.clear();
                    self.redo.clear();
                    self.cur_pattern = 0;
                    self.cur_row = 0;
                    self.cur_ch = 0;
                    self.order_cursor = 0;
                    self.msg("New song");
                }
            }
            Modal::Picker(mut p) => {
                let n = p.names().len();
                let cats = Picker::categories().len();
                let mut moved = false;
                match k.code {
                    KeyCode::Esc => {
                        self.song.instruments[p.slot] = p.original.clone();
                        self.audio_dirty = true;
                        self.send(Command::AllNotesOff);
                        return;
                    }
                    KeyCode::Enter => {
                        let chosen = std::mem::replace(
                            &mut self.song.instruments[p.slot],
                            p.original.clone(),
                        );
                        if n == 0 {
                            self.audio_dirty = true;
                            return;
                        }
                        self.snapshot();
                        self.msg(format!("Instrument {:02}: {}", p.slot + 1, chosen.name));
                        self.song.instruments[p.slot] = chosen;
                        return;
                    }
                    KeyCode::Left | KeyCode::BackTab => {
                        p.cat = (p.cat + cats - 1) % cats;
                        p.cursor = 0;
                        moved = true;
                    }
                    KeyCode::Right | KeyCode::Tab => {
                        p.cat = (p.cat + 1) % cats;
                        p.cursor = 0;
                        moved = true;
                    }
                    KeyCode::PageUp => {
                        p.jump_group(-1);
                        moved = true;
                    }
                    KeyCode::PageDown => {
                        p.jump_group(1);
                        moved = true;
                    }
                    KeyCode::Up if p.cursor > 0 => {
                        p.cursor -= 1;
                        moved = true;
                    }
                    KeyCode::Down if p.cursor + 1 < n => {
                        p.cursor += 1;
                        moved = true;
                    }
                    KeyCode::Home => {
                        p.cursor = 0;
                        moved = true;
                    }
                    KeyCode::End => {
                        p.cursor = n.saturating_sub(1);
                        moved = true;
                    }
                    KeyCode::Char('*') => self.octave = (self.octave + 1).min(8),
                    KeyCode::Char('/') => self.octave = self.octave.saturating_sub(1),
                    _ => {
                        if let Some(note) = self.note_from_key(&k)
                            && k.kind != KeyEventKind::Repeat
                        {
                            self.preview(p.slot as u8 + 1, note - 1);
                        }
                    }
                }
                if moved {
                    self.audition(&p);
                }
                self.modal = Some(Modal::Picker(p));
            }
            Modal::Prompt(mut p) => match k.code {
                KeyCode::Esc => {}
                KeyCode::Enter => self.finish_prompt(p),
                KeyCode::Backspace => {
                    p.text.pop();
                    self.modal = Some(Modal::Prompt(p));
                }
                KeyCode::Char('u') if ctrl => {
                    p.text.clear();
                    self.modal = Some(Modal::Prompt(p));
                }
                KeyCode::Char(c) if !ctrl => {
                    if p.text.chars().count() < 200 {
                        p.text.push(c);
                    }
                    self.modal = Some(Modal::Prompt(p));
                }
                _ => self.modal = Some(Modal::Prompt(p)),
            },
            Modal::Browser(mut b) => {
                match k.code {
                    KeyCode::Esc => return,
                    KeyCode::Up => b.cursor = b.cursor.saturating_sub(1),
                    KeyCode::Down => {
                        b.cursor = (b.cursor + 1).min(b.entries.len().saturating_sub(1))
                    }
                    KeyCode::PageUp => b.cursor = b.cursor.saturating_sub(20),
                    KeyCode::PageDown => {
                        b.cursor = (b.cursor + 20).min(b.entries.len().saturating_sub(1))
                    }
                    KeyCode::Home => b.cursor = 0,
                    KeyCode::End => b.cursor = b.entries.len().saturating_sub(1),
                    KeyCode::Backspace | KeyCode::Left => {
                        if let Some(parent) = b.dir.parent() {
                            let from = b.dir.file_name().map(|s| s.to_string_lossy().to_string());
                            b.dir = parent.to_path_buf();
                            b.refresh();
                            if let Some(f) = from {
                                b.cursor = b.entries.iter().position(|e| e.0 == f).unwrap_or(0);
                            }
                        }
                    }
                    KeyCode::Char('~') => {
                        if let Some(h) = std::env::var_os("HOME") {
                            b.dir = PathBuf::from(h);
                            b.cursor = 0;
                            b.refresh();
                        }
                    }
                    KeyCode::Enter | KeyCode::Right => {
                        if let Some((name, is_dir)) = b.entries.get(b.cursor).cloned() {
                            if is_dir {
                                b.dir = if name == ".." {
                                    b.dir
                                        .parent()
                                        .map(Path::to_path_buf)
                                        .unwrap_or(b.dir.clone())
                                } else {
                                    b.dir.join(name)
                                };
                                b.cursor = 0;
                                b.refresh();
                            } else if k.code == KeyCode::Enter {
                                let path = b.dir.join(&name);
                                self.last_dir = b.dir.clone();
                                match b.purpose {
                                    BrowseFor::Song => {
                                        if self.dirty {
                                            self.msg("Unsaved changes were discarded");
                                        }
                                        self.load(&path)
                                    }
                                    BrowseFor::Sample(slot) => self.load_sample(slot, &path),
                                }
                                return;
                            }
                        }
                    }
                    KeyCode::Char(c) if !ctrl => {
                        // preview the selected sample file with the piano keys? jump to first entry starting with c
                        let lc = c.to_ascii_lowercase();
                        if let Some(i) = b
                            .entries
                            .iter()
                            .enumerate()
                            .skip(b.cursor + 1)
                            .chain(b.entries.iter().enumerate().take(b.cursor + 1))
                            .find(|(_, e)| e.0.to_ascii_lowercase().starts_with(lc))
                            .map(|(i, _)| i)
                        {
                            b.cursor = i;
                        }
                    }
                    _ => {}
                }
                self.modal = Some(Modal::Browser(b));
            }
            Modal::Export(mut d) => {
                match k.code {
                    KeyCode::Esc => return,
                    KeyCode::Up => d.field = d.field.saturating_sub(1),
                    KeyCode::Down | KeyCode::Tab => d.field = (d.field + 1).min(3),
                    KeyCode::Enter => {
                        self.start_export(&d);
                        return;
                    }
                    KeyCode::Left | KeyCode::Right if d.field < 3 => {
                        let fwd = k.code == KeyCode::Right;
                        match d.field {
                            0 => {
                                let all = Format::ALL;
                                let i = all.iter().position(|f| *f == d.format).unwrap_or(0);
                                let i = if fwd {
                                    (i + 1) % all.len()
                                } else {
                                    (i + all.len() - 1) % all.len()
                                };
                                d.format = all[i];
                                if !d.format.bit_depths().contains(&d.bits) {
                                    d.bits = 24;
                                }
                            }
                            1 => {
                                let opts = d.format.bit_depths();
                                let i = opts.iter().position(|b| *b == d.bits).unwrap_or(0);
                                let i = if fwd {
                                    (i + 1) % opts.len()
                                } else {
                                    (i + opts.len() - 1) % opts.len()
                                };
                                d.bits = opts[i];
                            }
                            _ => {
                                let opts = [44100u32, 48000, 88200, 96000];
                                let i = opts.iter().position(|r| *r == d.rate).unwrap_or(1);
                                let i = if fwd {
                                    (i + 1) % opts.len()
                                } else {
                                    (i + opts.len() - 1) % opts.len()
                                };
                                d.rate = opts[i];
                            }
                        }
                    }
                    KeyCode::Backspace if d.field == 3 => {
                        d.name.pop();
                    }
                    KeyCode::Char(c) if d.field == 3 && !ctrl => d.name.push(c),
                    _ => {}
                }
                self.modal = Some(Modal::Export(d));
            }
            Modal::Exporting(job) => {
                if k.code == KeyCode::Esc {
                    job.progress.cancel.store(true, Ordering::Relaxed);
                }
                self.modal = Some(Modal::Exporting(job));
            }
        }
    }

    fn finish_prompt(&mut self, p: Prompt) {
        match p.action {
            PromptAction::SaveAs => {
                let mut name = p.text.trim().to_string();
                if name.is_empty() {
                    return;
                }
                if !name.ends_with(".tkk") {
                    name.push_str(".tkk");
                }
                let mut path = PathBuf::from(name);
                if path.is_relative() {
                    path = self.last_dir.join(path);
                }
                self.path = Some(path);
                self.save();
            }
            PromptAction::RenameSong => {
                self.snapshot();
                self.song.name = p.text.chars().take(40).collect();
            }
            PromptAction::SaveUserPreset(i) => {
                let name = p.text.trim();
                if name.is_empty() {
                    return self.msg("Preset name is empty");
                }
                match crate::instrument::library::save(&self.song.instruments[i], name) {
                    Ok((path, replaced)) => self.msg(format!(
                        "{} user preset {}",
                        if replaced { "Replaced" } else { "Saved" },
                        path.display()
                    )),
                    Err(e) => self.msg(format!("Save failed: {e:#}")),
                }
            }
            PromptAction::RenameInstrument(i) => {
                self.snapshot();
                self.song.instruments[i].name = p.text.chars().take(24).collect();
            }
            PromptAction::RenameChannel(ch) => {
                self.snapshot();
                self.song.channel_settings[ch].name = p.text.trim().chars().take(24).collect();
            }
        }
    }
}

pub fn sanitize_filename(s: &str) -> String {
    let t: String = s
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if t.is_empty() { "untitled".into() } else { t }
}

pub fn pad_instruments(song: &mut Song) {
    while song.instruments.len() < MAX_INSTRUMENTS {
        song.instruments.push(Instrument::default());
    }
}

/// Build the engine + channels + devices and return the app.
pub fn build(song: Song, path: Option<PathBuf>) -> App {
    let mut song = song;
    pad_instruments(&mut song);
    let (cmd_tx, cmd_rx) = rtrb::RingBuffer::<Command>::new(1024);
    let (midi_cmd_tx, midi_cmd_rx) = rtrb::RingBuffer::<Command>::new(1024);
    let (ret_tx, ret_rx) = rtrb::RingBuffer::<Arc<Song>>::new(256);
    let (mout_tx, mout_rx) = rtrb::RingBuffer::<crate::engine::MidiMsg>::new(4096);
    let (ui_midi_tx, ui_midi_rx) = std::sync::mpsc::channel();

    let mut engine = Engine::new(Arc::new(song.clone()), 48000.0);
    engine.attach_inbox(cmd_rx);
    engine.attach_inbox(midi_cmd_rx);
    engine.attach_song_return(ret_tx);
    engine.attach_midi_out(mout_tx);
    let engine = Arc::new(Mutex::new(engine));

    let mut audio = Audio::new(engine);
    if let Err(e) = audio.start(None) {
        audio.error = Some(format!("{e:#}"));
    }
    let midi_shared = Arc::new(MidiShared {
        instrument: std::sync::atomic::AtomicU8::new(1),
        channel_map: std::sync::atomic::AtomicBool::new(false),
        thru: std::sync::atomic::AtomicBool::new(true),
    });
    let mut midi = Midi::new(midi_shared.clone(), midi_cmd_tx, ui_midi_tx, mout_rx);
    midi.auto_connect();

    let mut app = App::new(
        song,
        path,
        AppInit {
            cmd_tx,
            song_rx: ret_rx,
            midi_rx: ui_midi_rx,
            audio,
            midi,
            midi_shared,
        },
    );
    if let Some(e) = app.audio.error.clone() {
        app.msg(format!("Audio unavailable: {e} (F12 to pick a device)"));
    }
    app
}
