//! MIDI input (live play + recording) and output (MidiOut instruments) via midir.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use midir::{MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use rtrb::{Consumer, Producer};

use crate::engine::{Command, MidiMsg};

pub const CLIENT: &str = "trackking";

/// Note events forwarded to the UI for recording into patterns.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)] // note-off and channel kept for future multi-channel recording
pub enum MidiNote {
    On { note: u8, velocity: u8, channel: u8 },
    Off { note: u8, channel: u8 },
}

/// State shared between MIDI callbacks and the UI.
pub struct MidiShared {
    /// Instrument number (1-based) used for incoming notes.
    pub instrument: AtomicU8,
    /// If true, MIDI channel N plays instrument N (1..16) instead of the current instrument.
    pub channel_map: AtomicBool,
    /// Pass notes to the engine for live monitoring.
    pub thru: AtomicBool,
}

pub struct Midi {
    shared: Arc<MidiShared>,
    engine_tx: Arc<Mutex<Producer<Command>>>,
    ui_tx: Sender<MidiNote>,
    inputs: Vec<(String, MidiInputConnection<()>)>,
    #[cfg(unix)]
    virtual_in: Option<MidiInputConnection<()>>,
    out: Arc<Mutex<Option<(String, MidiOutputConnection)>>>,
    pub error: Option<String>,
}

fn make_callback(
    shared: Arc<MidiShared>,
    engine_tx: Arc<Mutex<Producer<Command>>>,
    ui_tx: Sender<MidiNote>,
) -> impl FnMut(u64, &[u8], &mut ()) + Send + 'static {
    move |_ts, msg, _| {
        if msg.len() < 3 {
            return;
        }
        let status = msg[0] & 0xF0;
        let channel = msg[0] & 0x0F;
        let (note, vel) = (msg[1] & 0x7F, msg[2] & 0x7F);
        let event = match status {
            0x90 if vel > 0 => MidiNote::On {
                note,
                velocity: vel,
                channel,
            },
            0x80 | 0x90 => MidiNote::Off { note, channel },
            _ => return,
        };
        let key = 1000 + channel as u32 * 128 + note as u32;
        if shared.thru.load(Ordering::Relaxed) {
            let inst = if shared.channel_map.load(Ordering::Relaxed) {
                channel + 1
            } else {
                shared.instrument.load(Ordering::Relaxed)
            };
            let cmd = match event {
                MidiNote::On { velocity, .. } => Command::LiveNoteOn {
                    key,
                    inst,
                    note,
                    velocity: velocity as f32 / 127.0,
                },
                MidiNote::Off { .. } => Command::LiveNoteOff { key },
            };
            if let Ok(mut p) = engine_tx.lock() {
                let _ = p.push(cmd);
            }
        }
        let _ = ui_tx.send(event);
    }
}

impl Midi {
    pub fn new(
        shared: Arc<MidiShared>,
        engine_tx: Producer<Command>,
        ui_tx: Sender<MidiNote>,
        mut out_rx: Consumer<MidiMsg>,
    ) -> Self {
        let out: Arc<Mutex<Option<(String, MidiOutputConnection)>>> = Arc::new(Mutex::new(None));
        // MIDI out pump: engine → port. Sends within ~1ms of the audio callback producing the event.
        let out2 = out.clone();
        #[cfg(unix)]
        let mut virtual_out: Option<MidiOutputConnection> = {
            use midir::os::unix::VirtualOutput;
            MidiOutput::new(CLIENT)
                .ok()
                .and_then(|m| m.create_virtual("trackking out").ok())
        };
        thread::Builder::new()
            .name("midi-out".into())
            .spawn(move || {
                loop {
                    while let Ok(msg) = out_rx.pop() {
                        let len = match msg[0] & 0xF0 {
                            0xC0 | 0xD0 => 2,
                            _ => 3,
                        };
                        if let Ok(mut g) = out2.lock()
                            && let Some((_, conn)) = g.as_mut()
                        {
                            let _ = conn.send(&msg[..len]);
                        }
                        #[cfg(unix)]
                        if let Some(v) = virtual_out.as_mut() {
                            let _ = v.send(&msg[..len]);
                        }
                    }
                    if out_rx.is_abandoned() {
                        break;
                    }
                    thread::sleep(Duration::from_millis(1));
                }
            })
            .expect("spawn midi thread");

        let mut m = Midi {
            shared,
            engine_tx: Arc::new(Mutex::new(engine_tx)),
            ui_tx,
            inputs: Vec::new(),
            #[cfg(unix)]
            virtual_in: None,
            out,
            error: None,
        };
        #[cfg(unix)]
        {
            use midir::os::unix::VirtualInput;
            if let Ok(mi) = MidiInput::new(CLIENT) {
                let cb = make_callback(m.shared.clone(), m.engine_tx.clone(), m.ui_tx.clone());
                m.virtual_in = mi.create_virtual("trackking in", cb, ()).ok();
            }
        }
        m
    }

    pub fn input_ports() -> Vec<String> {
        let Ok(mi) = MidiInput::new(CLIENT) else {
            return Vec::new();
        };
        mi.ports()
            .iter()
            .filter_map(|p| mi.port_name(p).ok())
            .filter(|n| !n.contains("trackking"))
            .collect()
    }

    pub fn output_ports() -> Vec<String> {
        let Ok(mo) = MidiOutput::new(CLIENT) else {
            return Vec::new();
        };
        mo.ports()
            .iter()
            .filter_map(|p| mo.port_name(p).ok())
            .filter(|n| !n.contains("trackking"))
            .collect()
    }

    pub fn connected_inputs(&self) -> Vec<String> {
        self.inputs.iter().map(|(n, _)| n.clone()).collect()
    }

    pub fn connected_output(&self) -> Option<String> {
        self.out
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|(n, _)| n.clone()))
    }

    pub fn has_virtual_ports(&self) -> bool {
        #[cfg(unix)]
        {
            self.virtual_in.is_some()
        }
        #[cfg(not(unix))]
        {
            false
        }
    }

    pub fn toggle_input(&mut self, name: &str) {
        if let Some(pos) = self.inputs.iter().position(|(n, _)| n == name) {
            let (_, conn) = self.inputs.remove(pos);
            conn.close();
            return;
        }
        let result = (|| -> Result<MidiInputConnection<()>, String> {
            let mi = MidiInput::new(CLIENT).map_err(|e| e.to_string())?;
            let port = mi
                .ports()
                .into_iter()
                .find(|p| mi.port_name(p).ok().as_deref() == Some(name))
                .ok_or("port vanished")?;
            let cb = make_callback(
                self.shared.clone(),
                self.engine_tx.clone(),
                self.ui_tx.clone(),
            );
            mi.connect(&port, "trackking-in", cb, ())
                .map_err(|e| e.to_string())
        })();
        match result {
            Ok(c) => {
                self.inputs.push((name.to_string(), c));
                self.error = None;
            }
            Err(e) => self.error = Some(format!("MIDI in: {e}")),
        }
    }

    pub fn set_output(&mut self, name: Option<&str>) {
        let mut g = self.out.lock().unwrap();
        if let Some((_, c)) = g.take() {
            c.close();
        }
        let Some(name) = name else { return };
        let result = (|| -> Result<MidiOutputConnection, String> {
            let mo = MidiOutput::new(CLIENT).map_err(|e| e.to_string())?;
            let port = mo
                .ports()
                .into_iter()
                .find(|p| mo.port_name(p).ok().as_deref() == Some(name))
                .ok_or("port vanished")?;
            mo.connect(&port, "trackking-out")
                .map_err(|e| e.to_string())
        })();
        match result {
            Ok(c) => {
                *g = Some((name.to_string(), c));
                self.error = None;
            }
            Err(e) => self.error = Some(format!("MIDI out: {e}")),
        }
    }

    /// Connect the first available hardware input, if any.
    pub fn auto_connect(&mut self) {
        if let Some(first) = Self::input_ports().into_iter().next() {
            self.toggle_input(&first);
        }
    }

    /// Send all-notes-off on every channel of the output port.
    pub fn panic(&self) {
        if let Ok(mut g) = self.out.lock()
            && let Some((_, c)) = g.as_mut()
        {
            for ch in 0..16u8 {
                let _ = c.send(&[0xB0 | ch, 123, 0]);
            }
        }
    }
}
