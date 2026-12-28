//! Voice recording for score export (Csound): what every voice did, frame by frame, as the
//! sequencer actually played it. Effects (slides, vibrato, arpeggio, volume, pan, Zxx), NNA,
//! note cuts and voice stealing are all captured as they happened, so an exported score keeps
//! the engine's exact timing. Used only by offline export; the real-time path never records.

use super::voice::Voice;

/// A voice's control values from `frame` on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub frame: u64,
    /// MIDI pitch including slides, vibrato, arpeggio and transpose
    pub pitch: f32,
    /// Left and right gain after volume, pan law and mute
    pub gain_l: f32,
    pub gain_r: f32,
    /// Zxx filter offset in octaves
    pub cutoff_oct: f32,
}

#[derive(Clone, Debug)]
pub struct VoiceRec {
    /// 1-based instrument number
    pub inst: u8,
    pub velocity: f32,
    /// Engine voice id (unique per started voice)
    pub age: u64,
    pub start: u64,
    /// Sample start offset in frames (Oxx)
    pub offset: f64,
    /// LFO phase at the start (0..1) and the row length then, in seconds (synced LFOs)
    pub lfo_phase: f32,
    pub row_secs: f32,
    /// Frame where the voice was released (note off, NNA off, end of song)
    pub release: Option<u64>,
    /// Frame where a fast de-click fade-out began (note cut, NNA cut)
    pub kill: Option<u64>,
    /// Frame after the voice's last sample
    pub end: u64,
    pub points: Vec<Point>,
}

#[derive(Default)]
pub struct Recorder {
    /// Frames rendered so far
    pub frame: u64,
    pub voices: Vec<VoiceRec>,
    /// Delay time in samples from a frame on (changes with tempo and speed)
    pub delay: Vec<(u64, f32)>,
    /// Index into `voices` of the record each voice slot is playing
    open: Vec<Option<usize>>,
}

impl Recorder {
    /// Called for every active voice at the start of each rendered block, before it renders.
    pub(super) fn observe(&mut self, slot: usize, v: &Voice, gain_l: f32, gain_r: f32) {
        if self.open.len() <= slot {
            self.open.resize(slot + 1, None);
        }
        let idx = match self.open[slot] {
            Some(ix) if self.voices[ix].age == v.age => ix,
            stale => {
                // the slot was stolen for a new note: the old voice stopped here
                if let Some(ix) = stale {
                    self.voices[ix].end = self.frame;
                }
                self.voices.push(VoiceRec {
                    inst: v.inst,
                    velocity: v.velocity,
                    age: v.age,
                    // swing: the voice sounds from here
                    start: self.frame + v.wait as u64,
                    offset: v.pos,
                    lfo_phase: v.lfo_phase,
                    row_secs: v.row_secs,
                    release: None,
                    kill: None,
                    end: u64::MAX,
                    points: Vec::new(),
                });
                self.open[slot] = Some(self.voices.len() - 1);
                self.voices.len() - 1
            }
        };
        let r = &mut self.voices[idx];
        if v.released && r.release.is_none() {
            r.release = Some(self.frame);
        }
        if v.killing && r.kill.is_none() {
            r.kill = Some(self.frame);
        }
        let p = Point {
            frame: self.frame.max(r.start),
            pitch: v.sounding_pitch(),
            gain_l,
            gain_r,
            cutoff_oct: v.cutoff_oct,
        };
        let changed = r.points.last().is_none_or(|l| {
            (l.pitch, l.gain_l, l.gain_r, l.cutoff_oct)
                != (p.pitch, p.gain_l, p.gain_r, p.cutoff_oct)
        });
        if r.points.last().is_some_and(|l| l.frame == p.frame) {
            // still waiting to sound: the latest values replace the earlier ones
            *r.points.last_mut().unwrap() = p;
        } else if changed {
            r.points.push(p);
        }
    }

    /// The voice in `slot` finished `n` frames into the current block.
    pub(super) fn ended(&mut self, slot: usize, n: usize) {
        if let Some(ix) = self.open.get_mut(slot).and_then(Option::take) {
            self.voices[ix].end = self.frame + n as u64;
        }
    }

    pub(super) fn advance(&mut self, n: usize, delay_samples: f32) {
        if self.delay.last().is_none_or(|&(_, d)| d != delay_samples) {
            self.delay.push((self.frame, delay_samples));
        }
        self.frame += n as u64;
    }

    /// Close voices still sounding when rendering stopped.
    pub fn finish(&mut self) {
        for slot in self.open.iter_mut() {
            if let Some(ix) = slot.take() {
                self.voices[ix].end = self.frame;
            }
        }
    }
}
