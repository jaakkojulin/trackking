//! Tick/row sequencing and IT-style effect commands.

use super::*;
use crate::instrument::Nna;
use crate::song::{
    Cell, NOTE_CUT, NOTE_FADE, NOTE_MAX, NOTE_OFF, ORDER_END, ORDER_SKIP, Pattern, VOL_NONE,
};

const fn fx(c: u8) -> u8 {
    c - b'A' + 1
}

const FX_A: u8 = fx(b'A');
const FX_B: u8 = fx(b'B');
const FX_C: u8 = fx(b'C');
const FX_D: u8 = fx(b'D');
const FX_E: u8 = fx(b'E');
const FX_F: u8 = fx(b'F');
const FX_G: u8 = fx(b'G');
const FX_H: u8 = fx(b'H');
const FX_J: u8 = fx(b'J');
const FX_M: u8 = fx(b'M');
const FX_O: u8 = fx(b'O');
const FX_Q: u8 = fx(b'Q');
const FX_S: u8 = fx(b'S');
const FX_T: u8 = fx(b'T');
const FX_V: u8 = fx(b'V');
const FX_X: u8 = fx(b'X');
const FX_Z: u8 = fx(b'Z');

impl Engine {
    /// Point the sequencer at `order`, skipping `+++` markers. Returns false at song end.
    pub(super) fn enter_order(&mut self, mut order: usize) -> bool {
        let orders = &self.song.orders;
        loop {
            match orders.get(order) {
                None => return false,
                Some(&ORDER_END) => return false,
                Some(&ORDER_SKIP) => order += 1,
                Some(&p) => {
                    self.seq.order = order;
                    self.seq.pattern = p as usize;
                    return true;
                }
            }
        }
    }

    /// Jump to row 0 of the next (`d` > 0) or previous order, as a pattern jump would:
    /// tempo, speed and sounding notes carry on. Past the end it wraps to the first order;
    /// before the first it restarts the first. Only while playing the song.
    pub(super) fn skip_order(&mut self, d: i8) {
        if self.seq.mode != PlayMode::Song {
            return;
        }
        let cur = self.seq.order;
        let entered = if d > 0 {
            self.enter_order(cur + 1) || self.enter_order(0)
        } else {
            // the nearest playable order before this one
            (0..cur)
                .rev()
                .find(|&o| {
                    self.song
                        .orders
                        .get(o)
                        .is_some_and(|&p| p != ORDER_SKIP && p != ORDER_END)
                })
                .is_some_and(|o| self.enter_order(o))
                || self.enter_order(cur)
        };
        if !entered {
            return;
        }
        self.seq.row = 0;
        self.seq.tick = 0;
        self.seq.pattern_delay = 0;
        self.seq.pending_break = None;
        self.seq.pending_jump = None;
        self.visited.iter_mut().for_each(|v| *v = 0);
    }

    fn pattern_rows(&self) -> usize {
        self.song
            .patterns
            .get(self.seq.pattern)
            .map(|p| p.rows)
            .unwrap_or(64)
    }

    pub(super) fn do_tick(&mut self) {
        if self.seq.row >= self.pattern_rows() {
            self.next_order(0);
        }
        if self.seq.mode == PlayMode::Stopped {
            return;
        }
        let row_ticks = self.seq.speed.max(1) as u32;
        let tick_in_row = self.seq.tick % row_ticks;
        if self.seq.tick == 0 {
            if self.stop_at_end {
                let key = self.seq.order * 256 + self.seq.row;
                let (w, b) = (key / 64, key % 64);
                if w < self.visited.len() {
                    if self.visited[w] & (1 << b) != 0 {
                        // song loops back on itself: treat as end
                        self.ended = true;
                        self.seq.mode = PlayMode::Stopped;
                        return;
                    }
                    self.visited[w] |= 1 << b;
                }
            }
            self.process_row();
        } else {
            let nch = self.song.channels.min(MAX_CHANNELS);
            for ch in 0..nch {
                self.tick_effects(ch, tick_in_row as u8);
            }
        }
        let nch = self.song.channels.min(MAX_CHANNELS);
        for ch in 0..nch {
            self.update_voice(ch);
        }
        self.seq.tick += 1;
        if self.seq.tick >= row_ticks * (1 + self.seq.pattern_delay as u32) {
            self.seq.tick = 0;
            self.seq.pattern_delay = 0;
            self.advance_row();
        }
    }

    fn next_order(&mut self, row: usize) {
        if self.seq.mode == PlayMode::Pattern {
            self.seq.row = row;
            return;
        }
        if !self.enter_order(self.seq.order + 1) {
            if self.stop_at_end {
                self.ended = true;
                self.seq.mode = PlayMode::Stopped;
                return;
            }
            if !self.enter_order(0) {
                self.seq.mode = PlayMode::Stopped;
                return;
            }
        }
        self.seq.row = row;
    }

    fn advance_row(&mut self) {
        let brk = self.seq.pending_break.take();
        let jump = self.seq.pending_jump.take();
        if self.seq.mode == PlayMode::Pattern {
            if brk.is_some() || jump.is_some() {
                self.seq.row = brk.unwrap_or(0);
            } else {
                self.seq.row += 1;
                if self.seq.row >= self.pattern_rows() {
                    self.seq.row = 0;
                }
            }
            return;
        }
        if let Some(j) = jump {
            let row = brk.unwrap_or(0);
            if !self.enter_order(j) {
                self.seq.order = usize::MAX - 1;
                self.next_order(row);
                return;
            }
            self.seq.row = row;
            if self.seq.row >= self.pattern_rows() {
                self.seq.row = 0;
            }
            return;
        }
        if let Some(r) = brk {
            self.next_order(r);
            if self.seq.row >= self.pattern_rows() {
                self.seq.row = 0;
            }
            return;
        }
        self.seq.row += 1;
        if self.seq.row >= self.pattern_rows() {
            self.next_order(0);
        }
    }

    fn process_row(&mut self) {
        let song = self.song.clone();
        let empty = Pattern::new(0, 0);
        let pat = song.patterns.get(self.seq.pattern).unwrap_or(&empty);
        let row = self.seq.row;
        let nch = song.channels.min(MAX_CHANNELS);
        for ch in 0..nch {
            let cell = pat.cell(row, ch);
            let st = &mut self.chans[ch];
            st.effect = cell.effect;
            st.param = cell.param;
            st.cut_tick = None;
            st.delayed = None;
            st.arp_offset = 0.0;
            if cell.effect != FX_H {
                st.vib_offset = 0.0;
            }
            let sdx = if cell.effect == FX_S && cell.param >> 4 == 0xD {
                (cell.param & 0x0F) as f32
            } else {
                0.0
            };
            let late = if cell == Cell::default() {
                sdx
            } else {
                sdx + song.late_ticks(row, ch, self.seq.speed.max(1), self.seq.tempo)
            };
            let (whole, frac) = (late.floor(), late.fract());
            if whole >= 1.0 {
                st.delayed = Some((whole as u8, cell, frac));
                continue;
            }
            self.apply_cell_late(ch, cell, frac);
        }
    }

    /// Applies a cell whose note starts `frac` of a tick late (swing).
    fn apply_cell_late(&mut self, ch: usize, cell: Cell, frac: f32) {
        let spt = self.sr * 2.5 / self.seq.tempo.max(32) as f32;
        self.pending_wait = (frac * spt).round() as u32;
        self.apply_cell(ch, cell);
        self.pending_wait = 0;
    }

    fn apply_cell(&mut self, ch: usize, cell: Cell) {
        let has_note = cell.note >= 1 && cell.note <= NOTE_MAX;
        {
            let st = &mut self.chans[ch];
            if cell.instrument > 0 {
                st.inst = cell.instrument;
                if cell.volume == VOL_NONE && has_note {
                    st.vol = 64;
                }
            }
            if cell.volume != VOL_NONE {
                st.vol = cell.volume.min(64);
            }
        }
        let (effect, param) = (cell.effect, cell.param);

        if has_note {
            let midi = cell.note - 1;
            let porta = effect == FX_G;
            let voice_live = self.chans[ch]
                .voice
                .is_some_and(|v| self.voices[v].active && !self.voices[v].released);
            if porta && voice_live {
                self.chans[ch].porta_target = midi as f32;
            } else {
                let mut offset = 0usize;
                if effect == FX_O {
                    if param > 0 {
                        self.chans[ch].mem_o = param;
                    }
                    offset = self.chans[ch].mem_o as usize * 256;
                }
                self.trigger(ch, midi, offset);
            }
        } else if cell.note == NOTE_OFF || cell.note == NOTE_FADE {
            if let Some(v) = self.chans[ch].voice {
                self.release_voice(v);
            }
        } else if cell.note == NOTE_CUT
            && let Some(v) = self.chans[ch].voice.take()
        {
            self.kill_voice(v);
        }

        let st = &mut self.chans[ch];
        match effect {
            FX_A if param > 0 => self.seq.speed = param,
            FX_B => self.seq.pending_jump = Some(param as usize),
            FX_C => self.seq.pending_break = Some(param as usize),
            FX_D => {
                if param > 0 {
                    st.mem_d = param;
                }
                let (x, y) = (st.mem_d >> 4, st.mem_d & 0x0F);
                if x == 0x0F && y > 0 {
                    st.vol = st.vol.saturating_sub(y);
                } else if y == 0x0F && x > 0 {
                    st.vol = (st.vol + x).min(64);
                }
            }
            FX_E | FX_F => {
                if param > 0 {
                    st.mem_ef = param;
                }
                let p = st.mem_ef;
                let dir = if effect == FX_F { 1.0 } else { -1.0 };
                if p >= 0xF0 {
                    st.pitch += dir * (p & 0x0F) as f32 / 16.0;
                } else if p >= 0xE0 {
                    st.pitch += dir * (p & 0x0F) as f32 / 64.0;
                }
            }
            FX_G if param > 0 => st.mem_g = param,
            FX_H => {
                if param >> 4 > 0 {
                    st.vib_speed = param >> 4;
                }
                if param & 0x0F > 0 {
                    st.vib_depth = param & 0x0F;
                }
            }
            FX_J if param > 0 => st.mem_j = param,
            FX_M => st.chan_vol = param.min(64),
            FX_Q if param > 0 => st.mem_q = param,
            FX_S => {
                let (x, y) = (param >> 4, param & 0x0F);
                match x {
                    0x8 => st.pan = y as f32 / 15.0 * 2.0 - 1.0,
                    0xC => st.cut_tick = Some(y.max(1)),
                    0xE => self.seq.pattern_delay = y,
                    _ => {}
                }
            }
            FX_T if param >= 0x20 => self.seq.tempo = param,
            FX_V => self.seq.global_vol = param.min(128),
            FX_X => st.pan = param as f32 / 255.0 * 2.0 - 1.0,
            // Z00..Z80: filter cutoff offset, Z40 = neutral, ±4 octaves
            FX_Z => st.cutoff_oct = (param.min(0x80) as f32 - 64.0) / 16.0,
            _ => {}
        }
    }

    fn trigger(&mut self, ch: usize, midi: u8, offset: usize) {
        let (glide, legato) = self
            .song
            .instrument(self.chans[ch].inst)
            .map_or((0.0, false), |i| (i.glide, i.legato));
        let prev = self.chans[ch].voice;
        // where a glide starts: what the previous voice sounds now (mid-slide included)
        let from = prev.map(|v| {
            let pv = &self.voices[v];
            let left = if pv.active && pv.channel == ch {
                pv.glide
            } else {
                0.0
            };
            self.chans[ch].pitch + left - midi as f32
        });
        if legato
            && let Some(v) = prev
            && self.voices[v].active
            && !self.voices[v].released
            && !self.voices[v].killing
            && self.voices[v].inst == self.chans[ch].inst
        {
            // legato: the sounding voice changes pitch; envelopes carry on
            self.voices[v].glide_from(from.unwrap_or(0.0), glide);
            let st = &mut self.chans[ch];
            st.pitch = midi as f32;
            st.porta_target = midi as f32;
            st.vib_phase = 0.0;
            return;
        }
        // new-note action for the previous voice
        if let Some(old) = self.chans[ch].voice.take() {
            let nna = self
                .song
                .instrument(self.voices[old].inst)
                .map(|i| i.nna)
                .unwrap_or(Nna::Cut);
            self.voices[old].foreground = false;
            match nna {
                Nna::Cut => self.kill_voice(old),
                Nna::Off => self.release_voice(old),
                Nna::Continue => {}
            }
        }
        let st = self.chans[ch];
        let velocity = st.vol as f32 / 64.0;
        if let Some(v) = self.start_voice(st.inst, ch, midi, velocity, offset) {
            self.chans[ch].voice = Some(v);
            if glide > 0.0
                && let Some(from) = from
            {
                self.voices[v].glide_from(from, glide);
            }
        }
        let st = &mut self.chans[ch];
        st.pitch = midi as f32;
        st.porta_target = midi as f32;
        st.vib_phase = 0.0;
    }

    fn tick_effects(&mut self, ch: usize, tick: u8) {
        let st = &mut self.chans[ch];
        let effect = st.effect;
        if let Some((t, cell, frac)) = st.delayed
            && t == tick
        {
            st.delayed = None;
            self.apply_cell_late(ch, cell, frac);
            return;
        }
        let st = &mut self.chans[ch];
        match effect {
            FX_D => {
                let (x, y) = (st.mem_d >> 4, st.mem_d & 0x0F);
                if y == 0 && x > 0 && x != 0x0F {
                    st.vol = (st.vol + x).min(64);
                } else if x == 0 && y > 0 && y != 0x0F {
                    st.vol = st.vol.saturating_sub(y);
                }
            }
            FX_E | FX_F => {
                let p = st.mem_ef;
                if p < 0xE0 {
                    let dir = if effect == FX_F { 1.0 } else { -1.0 };
                    st.pitch = (st.pitch + dir * p as f32 / 16.0).clamp(0.0, 135.0);
                }
            }
            FX_G => {
                let speed = st.mem_g as f32 / 16.0;
                if st.pitch < st.porta_target {
                    st.pitch = (st.pitch + speed).min(st.porta_target);
                } else if st.pitch > st.porta_target {
                    st.pitch = (st.pitch - speed).max(st.porta_target);
                }
            }
            FX_H => {
                st.vib_phase = (st.vib_phase + st.vib_speed as f32 / 64.0).fract();
                st.vib_offset =
                    (st.vib_phase * std::f32::consts::TAU).sin() * st.vib_depth as f32 / 16.0;
            }
            FX_J => {
                let (x, y) = (st.mem_j >> 4, st.mem_j & 0x0F);
                st.arp_offset = match tick % 3 {
                    1 => x as f32,
                    2 => y as f32,
                    _ => 0.0,
                };
            }
            FX_Q => {
                let every = st.mem_q & 0x0F;
                if every > 0 && tick.is_multiple_of(every) {
                    let note = st.pitch.round().clamp(0.0, 127.0) as u8;
                    let pitch = st.pitch;
                    self.trigger(ch, note, 0);
                    self.chans[ch].pitch = pitch;
                }
            }
            FX_S => {
                if st.cut_tick == Some(tick)
                    && let Some(v) = st.voice.take()
                {
                    self.kill_voice(v);
                }
            }
            _ => {}
        }
    }

    fn update_voice(&mut self, ch: usize) {
        let st = self.chans[ch];
        let Some(vi) = st.voice else { return };
        let song = &self.song;
        let Some(inst) = song.instrument(self.voices[vi].inst) else {
            return;
        };
        let cs = &song.channel_settings[ch];
        let v = &mut self.voices[vi];
        if !v.active {
            return;
        }
        v.pitch = st.pitch + st.arp_offset + st.vib_offset + inst.transpose as f32;
        v.gain = inst.volume
            * (st.vol as f32 / 64.0)
            * (st.chan_vol as f32 / 64.0)
            * (cs.volume as f32 / 64.0)
            * (self.seq.global_vol as f32 / 128.0);
        v.pan = (cs.pan + st.pan + inst.pan).clamp(-1.0, 1.0);
        v.cutoff_oct = st.cutoff_oct;
    }
}
