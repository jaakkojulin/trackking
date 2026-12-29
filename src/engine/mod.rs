//! Audio engine: sequencer + voice pool + mixer. One deterministic render path shared by
//! real-time playback and offline export. Never allocates in `render`.

pub mod fx;
pub mod record;
mod sequencer;
pub mod voice;

use std::f32::consts::FRAC_PI_4;
use std::sync::Arc;

use rtrb::{Consumer, Producer};

use crate::instrument::{InstrumentKind, MidiOut};
use crate::song::{MAX_CHANNELS, Song};
use voice::{BLOCK, Voice};

pub const MAX_VOICES: usize = 96;
pub const SCOPE_LEN: usize = 1024;
pub const LIVE_CHANNEL: usize = usize::MAX;

pub type MidiMsg = [u8; 3];

pub enum Command {
    SetSong(Arc<Song>),
    PlaySong {
        order: usize,
        row: usize,
    },
    PlayPattern {
        pattern: usize,
        row: usize,
    },
    Stop,
    /// Stop the song but keep its position, tempo, speed and channel state for `Resume`.
    Pause,
    /// Carry on from the start of the row where `Pause` stopped; without one, play the song
    /// from the top.
    Resume,
    /// While playing the song, go straight to the start of the next (+1) or previous (-1)
    /// order, keeping tempo, speed and sounding notes.
    SkipOrder(i8),
    LiveNoteOn {
        key: u32,
        inst: u8,
        note: u8,
        velocity: f32,
    },
    LiveNoteOff {
        key: u32,
    },
    AllNotesOff,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PlayMode {
    #[default]
    Stopped,
    Song,
    Pattern,
}

/// Snapshot of engine state for the UI.
#[derive(Clone)]
pub struct Monitor {
    pub mode: PlayMode,
    pub order: usize,
    pub pattern: usize,
    pub row: usize,
    pub tempo: u8,
    pub speed: u8,
    pub peak_l: f32,
    pub peak_r: f32,
    pub ch_peak: [f32; MAX_CHANNELS],
    pub scope: [f32; SCOPE_LEN],
    pub voices: usize,
    pub load: f32,
    /// seconds since playback started (kept after stopping)
    pub elapsed: f64,
}

impl Default for Monitor {
    fn default() -> Self {
        Monitor {
            mode: PlayMode::Stopped,
            order: 0,
            pattern: 0,
            row: 0,
            tempo: 125,
            speed: 6,
            peak_l: 0.0,
            peak_r: 0.0,
            ch_peak: [0.0; MAX_CHANNELS],
            scope: [0.0; SCOPE_LEN],
            voices: 0,
            load: 0.0,
            elapsed: 0.0,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct ChannelState {
    voice: Option<usize>,
    inst: u8,
    /// current base pitch (MIDI, fractional), after slides
    pitch: f32,
    /// 0..=64 note volume
    vol: u8,
    /// 0..=64 channel volume (Mxx)
    chan_vol: u8,
    /// relative pan offset set by effects
    pan: f32,
    effect: u8,
    param: u8,
    porta_target: f32,
    vib_phase: f32,
    vib_speed: u8,
    vib_depth: u8,
    arp_offset: f32,
    vib_offset: f32,
    mem_d: u8,
    mem_ef: u8,
    mem_g: u8,
    mem_j: u8,
    mem_o: u8,
    mem_q: u8,
    cut_tick: Option<u8>,
    /// A cell waiting for a later tick (SDx, swing), and how far past that tick its note
    /// starts, in ticks (swing's fraction of a tick)
    delayed: Option<(u8, crate::song::Cell, f32)>,
    /// Zxx filter offset in octaves (persists until changed)
    cutoff_oct: f32,
}

impl ChannelState {
    fn reset() -> Self {
        ChannelState {
            vol: 64,
            chan_vol: 64,
            ..Default::default()
        }
    }
}

struct Seq {
    mode: PlayMode,
    order: usize,
    pattern: usize,
    row: usize,
    tick: u32,
    speed: u8,
    tempo: u8,
    global_vol: u8,
    /// samples until next tick
    tick_left: f64,
    pending_jump: Option<usize>,
    pending_break: Option<usize>,
    pattern_delay: u8,
}

pub struct Engine {
    pub sr: f32,
    song: Arc<Song>,
    voices: Vec<Voice>,
    chans: [ChannelState; MAX_CHANNELS],
    seq: Seq,
    age: u64,
    mix_l: [f32; BLOCK],
    mix_r: [f32; BLOCK],
    tmp_l: [f32; BLOCK],
    tmp_r: [f32; BLOCK],
    send_delay: [[f32; BLOCK]; 2],
    send_reverb: [[f32; BLOCK]; 2],
    delay: fx::Delay,
    reverb: fx::Reverb,
    scope: [f32; SCOPE_LEN],
    scope_pos: usize,
    peak: [f32; 2],
    ch_peak: [f32; MAX_CHANNELS],
    midi_programs: [i16; 16],
    /// Export mode: stop instead of looping, and flag `ended`.
    pub stop_at_end: bool,
    pub ended: bool,
    /// frames rendered since playback started (for the elapsed-time display)
    play_frames: u64,
    /// the song is paused and `Resume` can carry on
    paused: bool,
    /// Free-running clocks for LFOs that don't retrigger, while the song is stopped: rows (at
    /// the current tempo) and seconds since the engine started.
    clock_rows: f64,
    clock_secs: f64,
    /// Sidechain duck: seconds since the last trigger, and the envelope level it started from.
    duck_t: f32,
    duck_from: f32,
    /// Frames the next started voice waits before sounding (swing's fraction of a tick)
    pending_wait: u32,
    /// Offline export only: records every voice for score export.
    pub recorder: Option<Box<record::Recorder>>,
    visited: Vec<u64>,
    inbox: Vec<Consumer<Command>>,
    song_return: Option<Producer<Arc<Song>>>,
    midi_out: Option<Producer<MidiMsg>>,
}

impl Engine {
    pub fn new(song: Arc<Song>, sr: f32) -> Self {
        let seq = Seq {
            mode: PlayMode::Stopped,
            order: 0,
            pattern: 0,
            row: 0,
            tick: 0,
            speed: song.speed,
            tempo: song.tempo,
            global_vol: song.global_volume,
            tick_left: 0.0,
            pending_jump: None,
            pending_break: None,
            pattern_delay: 0,
        };
        Engine {
            sr,
            song,
            voices: vec![Voice::default(); MAX_VOICES],
            chans: [ChannelState::reset(); MAX_CHANNELS],
            seq,
            age: 0,
            mix_l: [0.0; BLOCK],
            mix_r: [0.0; BLOCK],
            tmp_l: [0.0; BLOCK],
            tmp_r: [0.0; BLOCK],
            send_delay: [[0.0; BLOCK]; 2],
            send_reverb: [[0.0; BLOCK]; 2],
            delay: fx::Delay::new(sr),
            reverb: fx::Reverb::new(sr),
            scope: [0.0; SCOPE_LEN],
            scope_pos: 0,
            peak: [0.0; 2],
            ch_peak: [0.0; MAX_CHANNELS],
            midi_programs: [-1; 16],
            stop_at_end: false,
            ended: false,
            play_frames: 0,
            paused: false,
            clock_rows: 0.0,
            clock_secs: 0.0,
            duck_t: f32::INFINITY,
            duck_from: 0.0,
            pending_wait: 0,
            recorder: None,
            visited: vec![0; 256 * 256 / 64 * 4],
            inbox: Vec::new(),
            song_return: None,
            midi_out: None,
        }
    }

    /// Change sample rate; reallocates effect buffers (call off the audio thread).
    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sr = sr;
        self.delay = fx::Delay::new(sr);
        self.reverb = fx::Reverb::new(sr);
    }

    pub fn attach_inbox(&mut self, c: Consumer<Command>) {
        self.inbox.push(c);
    }

    pub fn attach_song_return(&mut self, p: Producer<Arc<Song>>) {
        self.song_return = Some(p);
    }

    pub fn attach_midi_out(&mut self, p: Producer<MidiMsg>) {
        self.midi_out = Some(p);
    }

    pub fn mode(&self) -> PlayMode {
        self.seq.mode
    }

    pub fn order(&self) -> usize {
        self.seq.order
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    fn drain_inbox(&mut self) {
        for i in 0..self.inbox.len() {
            while let Ok(cmd) = self.inbox[i].pop() {
                self.handle(cmd);
            }
        }
    }

    pub fn handle(&mut self, cmd: Command) {
        match cmd {
            Command::SetSong(s) => {
                let old = std::mem::replace(&mut self.song, s);
                if let Some(p) = &mut self.song_return {
                    // Hand the old snapshot back so it is freed off the audio thread.
                    let _ = p.push(old);
                }
            }
            Command::PlaySong { order, row } => self.play(PlayMode::Song, order, row),
            Command::PlayPattern { pattern, row } => {
                self.play(PlayMode::Pattern, 0, row);
                self.seq.pattern = pattern;
            }
            Command::SkipOrder(d) => self.skip_order(d),
            Command::Pause => {
                if self.seq.mode == PlayMode::Song {
                    self.stop();
                    self.paused = true;
                }
            }
            Command::Resume => self.resume(),
            Command::Stop => {
                self.stop();
                self.delay.clear();
                self.reverb.clear();
            }
            Command::LiveNoteOn {
                key,
                inst,
                note,
                velocity,
            } => self.live_note_on(key, inst, note, velocity),
            Command::LiveNoteOff { key } => {
                for i in 0..self.voices.len() {
                    let v = &self.voices[i];
                    if v.active && v.channel == LIVE_CHANNEL && v.live_key == key && !v.released {
                        self.release_voice(i);
                    }
                }
            }
            Command::AllNotesOff => {
                for i in 0..self.voices.len() {
                    if self.voices[i].active {
                        self.kill_voice(i);
                    }
                }
            }
        }
    }

    pub fn play(&mut self, mode: PlayMode, order: usize, row: usize) {
        self.stop_voices();
        self.paused = false;
        self.chans = [ChannelState::reset(); MAX_CHANNELS];
        let s = &self.song;
        self.seq.mode = mode;
        self.seq.speed = s.speed.max(1);
        self.seq.tempo = s.tempo.max(32);
        self.seq.global_vol = s.global_volume;
        self.seq.tick = 0;
        self.seq.tick_left = 0.0;
        self.seq.pending_break = None;
        self.seq.pending_jump = None;
        self.seq.pattern_delay = 0;
        self.seq.row = row;
        self.ended = false;
        self.play_frames = 0;
        self.visited.iter_mut().for_each(|v| *v = 0);
        if mode == PlayMode::Song {
            self.seq.order = order;
            if !self.enter_order(order) {
                self.seq.mode = PlayMode::Stopped;
                self.ended = true;
            }
            self.seq.row = row;
        }
    }

    /// Send every sounding voice into its release phase (used at the end of an export).
    pub fn release_all(&mut self) {
        for i in 0..self.voices.len() {
            if self.voices[i].active && !self.voices[i].released {
                self.release_voice(i);
            }
        }
    }

    pub fn stop(&mut self) {
        self.seq.mode = PlayMode::Stopped;
        self.paused = false;
        self.stop_voices();
    }

    fn resume(&mut self) {
        if !self.paused {
            return self.play(PlayMode::Song, 0, 0);
        }
        self.paused = false;
        // the order list may have been edited while paused
        if !self.enter_order(self.seq.order) && !self.enter_order(0) {
            return;
        }
        self.seq.mode = PlayMode::Song;
        self.seq.tick = 0;
        self.seq.tick_left = 0.0;
        self.seq.pattern_delay = 0;
        self.seq.pending_break = None;
        self.seq.pending_jump = None;
    }

    fn stop_voices(&mut self) {
        for i in 0..self.voices.len() {
            if self.voices[i].active && self.voices[i].channel != LIVE_CHANNEL {
                self.kill_voice(i);
            }
        }
        for c in self.chans.iter_mut() {
            c.voice = None;
        }
    }

    fn send_midi(&mut self, msg: MidiMsg) {
        if let Some(p) = &mut self.midi_out {
            let _ = p.push(msg);
        }
    }

    fn midi_note_off(&mut self, i: usize) {
        if let Some((ch, note)) = self.voices[i].midi_note.take() {
            self.send_midi([0x80 | ch, note, 0]);
        }
    }

    fn release_voice(&mut self, i: usize) {
        self.voices[i].release();
        self.midi_note_off(i);
    }

    fn kill_voice(&mut self, i: usize) {
        self.voices[i].kill();
        self.midi_note_off(i);
    }

    fn end_voice(&mut self, i: usize) {
        self.midi_note_off(i);
        self.voices[i].active = false;
        let ch = self.voices[i].channel;
        if ch < MAX_CHANNELS && self.chans[ch].voice == Some(i) {
            self.chans[ch].voice = None;
        }
    }

    fn alloc_voice(&mut self) -> usize {
        if let Some(i) = self.voices.iter().position(|v| !v.active) {
            return i;
        }
        // steal: prefer the oldest released/background voice, otherwise the oldest
        let pick = self
            .voices
            .iter()
            .enumerate()
            .filter(|(_, v)| !v.foreground || v.released)
            .min_by_key(|(_, v)| v.age)
            .or_else(|| self.voices.iter().enumerate().min_by_key(|(_, v)| v.age))
            .map(|(i, _)| i)
            .unwrap_or(0);
        self.end_voice(pick);
        pick
    }

    /// Start a voice. Returns the voice index.
    fn start_voice(
        &mut self,
        inst_no: u8,
        channel: usize,
        midi_note: u8,
        velocity: f32,
        offset: usize,
    ) -> Option<usize> {
        let song = self.song.clone();
        let inst = song.instrument(inst_no)?;
        if matches!(inst.kind, InstrumentKind::Empty) {
            return None;
        }
        let i = self.alloc_voice();
        self.age += 1;
        let pitch = midi_note as f32 + inst.transpose as f32;
        self.voices[i].start(inst_no, inst, channel, pitch, velocity, self.age);
        self.voices[i].row_secs = self.row_secs();
        self.voices[i].wait = self.pending_wait;
        if song.fx.duck_source == inst_no {
            self.duck_from = self.duck_level();
            self.duck_t = 0.0;
        }
        if let InstrumentKind::Analog(a) = &inst.kind
            && !a.lfo_retrig
        {
            // follow the song: synced LFOs keep to the beat grid, all voices in step
            let phase = if a.lfo_sync > 0 {
                let rows = if self.seq.mode == PlayMode::Stopped {
                    self.clock_rows
                } else {
                    let speed = self.seq.speed.max(1) as u32;
                    self.seq.row as f64 + (self.seq.tick % speed) as f64 / speed as f64
                };
                let len = crate::instrument::LFO_SYNC[a.lfo_sync as usize % 15].1 as f64;
                rows / len
            } else {
                self.clock_secs * a.lfo_rate as f64
            };
            self.voices[i].lfo_phase = phase.fract() as f32;
        }
        self.voices[i].pos = offset as f64;
        self.voices[i].gain = inst.volume;
        self.voices[i].pan = inst.pan;
        if let InstrumentKind::MidiOut(MidiOut {
            channel: mch,
            program,
        }) = inst.kind
        {
            let mch = mch & 0x0F;
            if program >= 0 && self.midi_programs[mch as usize] != program {
                self.midi_programs[mch as usize] = program;
                self.send_midi([0xC0 | mch, program as u8 & 0x7F, 0]);
            }
            let note = (pitch.round() as i32).clamp(0, 127) as u8;
            let vel = ((velocity * 127.0).round() as i32).clamp(1, 127) as u8;
            self.send_midi([0x90 | mch, note, vel]);
            self.voices[i].midi_note = Some((mch, note));
        }
        Some(i)
    }

    fn live_note_on(&mut self, key: u32, inst: u8, note: u8, velocity: f32) {
        for i in 0..self.voices.len() {
            let v = &self.voices[i];
            if v.active && v.channel == LIVE_CHANNEL && v.live_key == key && !v.released {
                self.release_voice(i);
            }
        }
        if let Some(i) = self.start_voice(inst, LIVE_CHANNEL, note, velocity, 0) {
            self.voices[i].live_key = key;
            self.voices[i].gain *= 0.4 + 0.6 * velocity;
        }
    }

    /// Render interleaved stereo frames into `out` (len = frames * 2).
    pub fn render(&mut self, out: &mut [f32]) {
        self.drain_inbox();
        let frames = out.len() / 2;
        let mut f = 0;
        while f < frames {
            if self.seq.mode != PlayMode::Stopped && self.seq.tick_left <= 0.0 {
                self.do_tick();
                let spt = self.sr as f64 * 2.5 / self.seq.tempo.max(32) as f64;
                self.seq.tick_left += spt;
            }
            let mut n = BLOCK.min(frames - f);
            if self.seq.mode != PlayMode::Stopped {
                n = n.min(self.seq.tick_left.ceil().max(1.0) as usize);
            }
            self.render_block(n);
            let mv = self.song.mix_volume;
            for i in 0..n {
                let l = (self.mix_l[i] * mv).tanh();
                let r = (self.mix_r[i] * mv).tanh();
                out[(f + i) * 2] = l;
                out[(f + i) * 2 + 1] = r;
                self.peak[0] = self.peak[0].max(l.abs());
                self.peak[1] = self.peak[1].max(r.abs());
                self.scope[self.scope_pos] = (l + r) * 0.5;
                self.scope_pos = (self.scope_pos + 1) % SCOPE_LEN;
            }
            if self.seq.mode != PlayMode::Stopped {
                self.seq.tick_left -= n as f64;
                self.play_frames += n as u64;
            }
            f += n;
        }
    }

    /// The sidechain duck envelope now, 0..1.
    fn duck_level(&self) -> f32 {
        if self.song.fx.duck_source == 0 {
            return 0.0;
        }
        fx::duck_env(self.duck_t, self.duck_from, self.song.fx.duck_release)
    }

    /// Length of a pattern row in seconds at the current tempo and speed.
    fn row_secs(&self) -> f32 {
        self.seq.speed.max(1) as f32 * 2.5 / self.seq.tempo.max(32) as f32
    }

    fn render_block(&mut self, n: usize) {
        let row_secs = self.row_secs();
        // the duck is part of each ducked voice's gain, so it ramps like volume (and records)
        let duck = self.duck_level();
        self.duck_t += n as f32 / self.sr;
        self.clock_secs += n as f64 / self.sr as f64;
        self.clock_rows += n as f64 / (row_secs * self.sr) as f64;
        self.mix_l[..n].fill(0.0);
        self.mix_r[..n].fill(0.0);
        for b in self
            .send_delay
            .iter_mut()
            .chain(self.send_reverb.iter_mut())
        {
            b[..n].fill(0.0);
        }
        let song = self.song.clone();
        for i in 0..self.voices.len() {
            if !self.voices[i].active {
                continue;
            }
            let Some(inst) = song.instrument(self.voices[i].inst) else {
                self.end_voice(i);
                continue;
            };
            let v = &mut self.voices[i];
            v.row_secs = row_secs;
            let ch = v.channel;
            let muted = ch < MAX_CHANNELS && song.channel_settings.get(ch).is_some_and(|c| c.mute);
            let g = if muted { 0.0 } else { v.gain };
            let g = g * (1.0 - inst.duck.clamp(0.0, 1.0) * duck);
            let angle = (v.pan.clamp(-1.0, 1.0) + 1.0) * FRAC_PI_4;
            let tl = g * angle.cos() * std::f32::consts::SQRT_2;
            let tr = g * angle.sin() * std::f32::consts::SQRT_2;
            if let Some(rec) = self.recorder.as_deref_mut() {
                rec.observe(i, v, tl, tr);
            }
            // a voice waiting to sound (swing, lag) starts its gain ramp at its onset, as the
            // Csound export does
            let skip = (v.wait as usize).min(n);
            let (tl, tr) = if skip == n { (0.0, 0.0) } else { (tl, tr) };
            let alive = v.render(inst, self.sr, &mut self.tmp_l[..n], &mut self.tmp_r[..n]);
            let steps = (n - skip).max(1) as f32;
            let dl = (tl - v.cur_l) / steps;
            let dr = (tr - v.cur_r) / steps;
            let mut pk = 0.0f32;
            let (ds, rs) = (inst.delay_send, inst.reverb_send);
            for j in 0..n {
                if j >= skip {
                    v.cur_l += dl;
                    v.cur_r += dr;
                }
                let a = self.tmp_l[j] * v.cur_l;
                let b = self.tmp_r[j] * v.cur_r;
                self.mix_l[j] += a;
                self.mix_r[j] += b;
                pk = pk.max(a.abs().max(b.abs()));
                if ds > 0.0 {
                    self.send_delay[0][j] += a * ds;
                    self.send_delay[1][j] += b * ds;
                }
                if rs > 0.0 {
                    self.send_reverb[0][j] += a * rs;
                    self.send_reverb[1][j] += b * rs;
                }
            }
            v.cur_l = tl;
            v.cur_r = tr;
            if ch < MAX_CHANNELS {
                self.ch_peak[ch] = self.ch_peak[ch].max(pk);
            }
            if !alive {
                self.end_voice(i);
                if let Some(rec) = self.recorder.as_deref_mut() {
                    rec.ended(i, n);
                }
            }
        }
        // send effect returns
        let fxs = &song.fx;
        let delay_samples = fxs.delay_rows.max(0.01) * row_secs * self.sr;
        let [dl, dr] = &self.send_delay;
        self.delay.process(
            fxs,
            delay_samples,
            (&dl[..n], &dr[..n]),
            (&mut self.mix_l[..n], &mut self.mix_r[..n]),
        );
        let [rl, rr] = &self.send_reverb;
        self.reverb.process(
            fxs,
            (&rl[..n], &rr[..n]),
            (&mut self.mix_l[..n], &mut self.mix_r[..n]),
        );
        if let Some(rec) = self.recorder.as_deref_mut() {
            rec.advance(n, delay_samples);
        }
    }

    /// Copy state for the UI. Peaks accumulate until the UI resets them.
    pub fn fill_monitor(&mut self, m: &mut Monitor) {
        m.mode = self.seq.mode;
        m.order = self.seq.order;
        m.pattern = self.seq.pattern;
        m.row = self.seq.row;
        m.tempo = self.seq.tempo;
        m.speed = self.seq.speed;
        m.peak_l = m.peak_l.max(self.peak[0]);
        m.peak_r = m.peak_r.max(self.peak[1]);
        for c in 0..MAX_CHANNELS {
            m.ch_peak[c] = m.ch_peak[c].max(self.ch_peak[c]);
        }
        self.peak = [0.0; 2];
        self.ch_peak = [0.0; MAX_CHANNELS];
        for i in 0..SCOPE_LEN {
            m.scope[i] = self.scope[(self.scope_pos + i) % SCOPE_LEN];
        }
        m.voices = self.active_voices();
        m.elapsed = self.play_frames as f64 / self.sr as f64;
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::song::{Cell, Song};

    fn song_with_note() -> Song {
        let mut s = Song::new();
        let p = s.pattern_mut(0);
        *p.cell_mut(0, 0).unwrap() = Cell {
            note: 61,
            instrument: 1,
            ..Default::default()
        };
        s
    }

    /// Two notes four rows apart on one channel, rendered with the voice recorder.
    fn record_glide(glide: f32, legato: bool) -> Vec<record::VoiceRec> {
        let mut s = Song::new();
        s.instruments[0].glide = glide;
        s.instruments[0].legato = legato;
        s.orders = vec![0, crate::song::ORDER_END];
        let p = s.pattern_mut(0);
        for (row, note) in [(0, 61), (4, 68)] {
            *p.cell_mut(row, 0).unwrap() = Cell {
                note,
                instrument: 1,
                ..Default::default()
            };
        }
        *p.cell_mut(8, 0).unwrap() = Cell {
            effect: 3,
            ..Default::default()
        };
        let mut e = Engine::new(Arc::new(s), 48000.0);
        e.recorder = Some(Box::default());
        e.stop_at_end = true;
        e.play(PlayMode::Song, 0, 0);
        let mut buf = vec![0.0; 2 * 256];
        while !e.ended {
            e.render(&mut buf);
        }
        e.recorder.take().unwrap().voices
    }

    #[test]
    fn glide_and_legato() {
        // no glide: two voices, the second starts on its own note
        let v = record_glide(0.0, false);
        assert_eq!(v.len(), 2);
        assert_eq!(v[1].points[0].pitch, 67.0);
        // glide: the second voice starts at the first's pitch and slides up over ~0.1 s
        let v = record_glide(0.1, false);
        assert_eq!(v.len(), 2);
        let p: Vec<f32> = v[1].points.iter().map(|p| p.pitch).collect();
        assert!((p[0] - 60.0).abs() < 0.2, "{p:?}");
        assert!(p.windows(2).all(|w| w[1] >= w[0]) && *p.last().unwrap() == 67.0);
        let done = v[1].points.iter().find(|p| p.pitch == 67.0).unwrap().frame - v[1].start;
        assert!((4300..5300).contains(&done), "slide took {done} frames");
        // legato: one voice, never released between the notes, sliding to the new pitch
        let v = record_glide(0.1, true);
        assert_eq!(v.len(), 1, "legato keeps the voice");
        let p: Vec<f32> = v[0].points.iter().map(|p| p.pitch).collect();
        assert!(p.contains(&60.0) && p.contains(&67.0));
        assert!(p.iter().any(|x| *x > 61.0 && *x < 66.0), "slides: {p:?}");
        // legato without glide: an instant pitch change, still one voice
        let v = record_glide(0.0, true);
        assert_eq!(v.len(), 1);
        assert!(!v[0].points.iter().any(|p| p.pitch > 60.5 && p.pitch < 66.5));
    }

    /// A held pad (instrument 2) ducked by a trigger (instrument 1) every four rows.
    pub(crate) fn ducked_song(duck: f32) -> Song {
        let mut s = Song::new();
        s.instruments = vec![
            crate::instrument::presets::kick(),
            crate::instrument::presets::analog_pad(),
        ];
        s.instruments[1].duck = duck;
        s.fx.duck_source = 1;
        s.fx.duck_release = 0.2;
        s.set_channels(2);
        s.orders = vec![0, crate::song::ORDER_END];
        let p = s.pattern_mut(0);
        *p.cell_mut(0, 1).unwrap() = Cell {
            note: 49,
            instrument: 2,
            ..Default::default()
        };
        for row in (8..32).step_by(4) {
            *p.cell_mut(row, 0).unwrap() = Cell {
                note: 37,
                instrument: 1,
                ..Default::default()
            };
        }
        *p.cell_mut(32, 0).unwrap() = Cell {
            effect: 3,
            ..Default::default()
        };
        s
    }

    #[test]
    fn sidechain_ducks_and_recovers() {
        let mut e = Engine::new(Arc::new(ducked_song(0.8)), 48000.0);
        e.recorder = Some(Box::default());
        e.stop_at_end = true;
        e.play(PlayMode::Song, 0, 0);
        let mut buf = vec![0.0; 2 * 256];
        while !e.ended {
            e.render(&mut buf);
        }
        let rec = e.recorder.take().unwrap();
        let pad = rec.voices.iter().find(|v| v.inst == 2).unwrap();
        let gain_at = |secs: f32| {
            let f = (secs * 48000.0) as u64;
            pad.points
                .iter()
                .rev()
                .find(|p| p.frame <= f)
                .unwrap()
                .gain_l
        };
        // a row is 0.12 s; triggers at rows 8, 12, ...
        let before = gain_at(0.9);
        let dipped = gain_at(0.96 + 0.01);
        let back = gain_at(0.96 + 0.3);
        assert!(dipped < before * 0.3, "dip {dipped} vs {before}");
        assert!((back - before).abs() < 0.01, "recovers: {back} vs {before}");
        // duck 0: untouched
        let mut e = Engine::new(Arc::new(ducked_song(0.0)), 48000.0);
        e.recorder = Some(Box::default());
        e.stop_at_end = true;
        e.play(PlayMode::Song, 0, 0);
        while !e.ended {
            e.render(&mut buf);
        }
        let rec = e.recorder.take().unwrap();
        let pad = rec.voices.iter().find(|v| v.inst == 2).unwrap();
        assert_eq!(pad.points.len(), 1, "no gain changes without a duck amount");
    }

    /// Notes on every row of three channels: full swing, no swing, and no swing with lag.
    pub(crate) fn swung_song() -> Song {
        let mut s = Song::new();
        s.swing = 0.6;
        s.set_channels(3);
        s.channel_settings[1].swing = 0.0;
        s.channel_settings[2].swing = 0.0;
        s.channel_settings[2].lag_ms = 10.0;
        // one instrument per channel, so the recording tells the players apart
        s.instruments = vec![crate::instrument::factory::hat_909_closed(); 3];
        s.orders = vec![0, crate::song::ORDER_END];
        let p = s.pattern_mut(0);
        for row in 0..8 {
            for ch in 0..3 {
                *p.cell_mut(row, ch).unwrap() = Cell {
                    note: 61,
                    instrument: ch as u8 + 1,
                    ..Default::default()
                };
            }
        }
        *p.cell_mut(8, 0).unwrap() = Cell {
            effect: 3,
            ..Default::default()
        };
        s
    }

    #[test]
    fn song_stops_after_the_last_order() {
        let mut s = Song::new();
        s.tempo = 255;
        s.orders = vec![0];
        s.pattern_mut(0).rows = 4;
        let mut e = Engine::new(Arc::new(s), 48000.0);
        e.play(PlayMode::Song, 0, 0);
        let mut buf = vec![0.0; 2 * 48000];
        e.render(&mut buf);
        assert_eq!(e.seq.mode, PlayMode::Stopped);
    }

    #[test]
    fn pause_resumes_where_it_stopped() {
        let mut s = Song::new();
        s.tempo = 200;
        s.orders = vec![0, 1, 2];
        for p in 0..3 {
            s.pattern_mut(p);
        }
        let mut e = Engine::new(Arc::new(s), 48000.0);
        e.play(PlayMode::Song, 1, 0);
        let mut buf = vec![0.0; 2 * 4800];
        e.render(&mut buf);
        e.seq.tempo = 150;
        e.handle(Command::Pause);
        let (order, row) = (e.seq.order, e.seq.row);
        assert_eq!(e.seq.mode, PlayMode::Stopped);
        assert!(row > 0);
        e.handle(Command::Resume);
        assert_eq!(e.seq.mode, PlayMode::Song);
        assert_eq!((e.seq.order, e.seq.row, e.seq.tempo), (order, row, 150));
        e.handle(Command::Stop);
        e.handle(Command::Resume);
        assert_eq!((e.seq.order, e.seq.row), (0, 0), "after a stop it plays from the top");
    }

    #[test]
    fn skip_order_jumps_and_wraps() {
        use crate::song::{ORDER_END, ORDER_SKIP};
        let mut s = Song::new();
        s.tempo = 200;
        s.orders = vec![0, ORDER_SKIP, 1, 2, ORDER_END];
        for p in 0..3 {
            s.pattern_mut(p);
        }
        let mut e = Engine::new(Arc::new(s), 48000.0);
        e.play(PlayMode::Song, 0, 0);
        let mut buf = vec![0.0; 2 * 4800];
        e.render(&mut buf);
        e.handle(Command::SkipOrder(1));
        assert_eq!(
            (e.seq.order, e.seq.pattern, e.seq.row),
            (2, 1, 0),
            "skips the +++"
        );
        e.render(&mut buf);
        let tempo = e.seq.tempo;
        e.handle(Command::SkipOrder(1));
        assert_eq!((e.seq.order, e.seq.row), (3, 0));
        assert_eq!(e.seq.tempo, tempo, "tempo carries on");
        e.handle(Command::SkipOrder(1));
        assert_eq!(e.seq.order, 0, "past the end wraps to the first order");
        e.handle(Command::SkipOrder(-1));
        assert_eq!(e.seq.order, 0, "before the first restarts the first");
        e.handle(Command::SkipOrder(1));
        e.handle(Command::SkipOrder(-1));
        assert_eq!(e.seq.order, 0, "back over the +++");
        e.render(&mut buf);
        assert_eq!(e.seq.mode, PlayMode::Song);
        e.play(PlayMode::Pattern, 0, 5);
        e.handle(Command::SkipOrder(1));
        assert_eq!(e.seq.mode, PlayMode::Pattern, "ignored outside song play");
    }

    #[test]
    fn swing_and_lag_per_channel() {
        let mut e = Engine::new(Arc::new(swung_song()), 48000.0);
        e.recorder = Some(Box::default());
        e.stop_at_end = true;
        e.play(PlayMode::Song, 0, 0);
        let mut buf = vec![0.0; 2 * 256];
        while !e.ended {
            e.render(&mut buf);
        }
        let rec = e.recorder.take().unwrap();
        // a row is 5760 frames (125 BPM, speed 6); onsets per channel, in start order
        let starts = |ch: usize| -> Vec<u64> {
            let mut v: Vec<u64> = rec
                .voices
                .iter()
                .filter(|v| v.inst as usize == ch + 1)
                .map(|v| v.start)
                .collect();
            v.sort_unstable();
            v
        };
        let swung = starts(0);
        let straight = starts(1);
        let lagged = starts(2);
        for row in 0..8u64 {
            let grid = row * 5760;
            // 60% swing: off-rows 0.2 of a row late
            let want = if row % 2 == 1 { grid + 1152 } else { grid };
            assert!(
                swung[row as usize].abs_diff(want) <= 1,
                "row {row}: {swung:?}"
            );
            assert_eq!(straight[row as usize], grid, "row {row}: {straight:?}");
            assert!(lagged[row as usize].abs_diff(grid + 480) <= 1, "{lagged:?}");
        }
    }

    /// The swung note is silent until its onset, not just recorded late.
    #[test]
    fn swung_note_sounds_late() {
        let mut s = swung_song();
        s.channel_settings[1].mute = true;
        s.channel_settings[2].mute = true;
        let mut e = Engine::new(Arc::new(s), 48000.0);
        e.stop_at_end = true;
        e.play(PlayMode::Song, 0, 0);
        let mut out = Vec::new();
        let mut buf = vec![0.0; 2 * 256];
        while out.len() < 2 * 9000 {
            e.render(&mut buf);
            out.extend_from_slice(&buf);
        }
        // row 1's hat starts at 5760 + 1152; the row 0 hat has died away by row 1
        let loud =
            |a: usize, b: usize| out[2 * a..2 * b].iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(loud(5000, 6900) < 1e-3, "early: {}", loud(5000, 6900));
        assert!(loud(6913, 7400) > 0.01, "sounds at the onset");
    }

    #[test]
    fn row_timing_matches_tempo() {
        // 125 BPM, speed 6: tick = 2.5/125 s = 20ms, row = 120ms
        let mut s = song_with_note();
        s.orders = vec![0, crate::song::ORDER_END];
        let sr = 48000.0;
        let mut e = Engine::new(Arc::new(s), sr);
        e.stop_at_end = true;
        e.play(PlayMode::Song, 0, 0);
        let mut buf = vec![0.0; 2 * 480];
        let mut frames = 0usize;
        while !e.ended && frames < 48000 * 20 {
            e.render(&mut buf);
            frames += 480;
        }
        let expected = (64.0 * 6.0 * sr as f64 * 2.5 / 125.0) as usize;
        assert!(
            (frames as isize - expected as isize).abs() < 1000,
            "frames {frames} expected {expected}"
        );
    }

    #[test]
    fn monitor_tracks_playback_position() {
        let mut e = Engine::new(Arc::new(crate::song::biscaynenights::demo_song()), 48000.0);
        e.play(PlayMode::Song, 0, 0);
        let mut buf = vec![0.0; 2 * 256];
        // ~1 second of 256-frame callbacks
        for _ in 0..190 {
            e.render(&mut buf);
        }
        let mut m = Monitor::default();
        e.fill_monitor(&mut m);
        assert_eq!(m.mode, PlayMode::Song);
        // 112 BPM speed 6 => ~7.5 rows per second
        assert!((7..=9).contains(&m.row), "row {}", m.row);
        assert!(m.voices > 0 && m.peak_l > 0.01);
        // 190 × 256 frames at 48 kHz
        assert!(
            (m.elapsed - 190.0 * 256.0 / 48000.0).abs() < 1e-6,
            "{}",
            m.elapsed
        );
        e.play(PlayMode::Song, 0, 0);
        e.fill_monitor(&mut m);
        assert_eq!(m.elapsed, 0.0, "restarting resets the clock");
    }

    #[test]
    fn elapsed_time_format() {
        use crate::ui::format_time;
        assert_eq!(format_time(0.0), "00:00");
        assert_eq!(format_time(83.9), "01:23");
        assert_eq!(format_time(3725.0), "1:02:05");
    }

    #[test]
    fn note_makes_sound() {
        let mut e = Engine::new(Arc::new(song_with_note()), 48000.0);
        e.play(PlayMode::Pattern, 0, 0);
        let mut buf = vec![0.0; 2 * 4800];
        e.render(&mut buf);
        let rms = (buf.iter().map(|x| x * x).sum::<f32>() / buf.len() as f32).sqrt();
        assert!(rms > 0.01, "rms {rms}");
        assert!(buf.iter().all(|x| x.abs() <= 1.0));
    }
}
