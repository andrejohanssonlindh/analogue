//! A test engine for hosts that patch audio between engines (DK0.1): stereo in, stereo
//! out, no sound of its own except a constant and a one-sample impulse. It is not an
//! instrument (no controls.json, no page); the render CLI, the WASM tests and the desk
//! host's browser tests use it (`probe-wasm`, web/public/wasm/probe.wasm).
//!
//! Each side's output is `input × gain + dc`, plus 1.0 on the first sample after the
//! `impulse` action. With the defaults (gain 1, dc 0) it passes its input through sample
//! for sample. Its indicators report the frames rendered and the last transport the host
//! gave it (DK0.3), and the MIDI real-time bytes it was sent: clock ticks, starts, stops and
//! continues (DK8.14, the desk clock).

use crate::Instrument;
use crate::params::{ControlInfo, Kind};
use crate::transport::Transport;

/// Control indices: live controls, then the action.
pub const GAIN: usize = 0;
pub const DC: usize = 1;
pub const IMPULSE: usize = 2;

const CONTROLS: [ControlInfo; 2] = [
    ControlInfo {
        id: "gain",
        kind: Kind::Knob,
        min: 0.0,
        max: 4.0,
        default: 1.0,
        levels: 0,
    },
    ControlInfo {
        id: "dc",
        kind: Kind::Knob,
        min: -1.0,
        max: 1.0,
        default: 0.0,
        levels: 0,
    },
];
const IDS: [&str; 3] = ["gain", "dc", "impulse"];

pub struct Probe {
    gain: f32,
    dc: f32,
    impulse: bool,
    /// Frames rendered since `new` (an indicator, so a host can see the engine run).
    frames: u64,
    transport: Transport,
    /// MIDI real-time bytes received: 0xF8, 0xFA, 0xFC, 0xFB.
    realtime: [u32; 4],
}

impl Instrument for Probe {
    const ID: &'static str = "probe";
    const PATCH: &'static [ControlInfo] = &[];
    const PATCH_VERSION: u32 = 1;
    const SETTINGS: &'static [&'static str] = &[];
    const INDICATORS: &'static [&'static str] = &[
        "frames",
        "beat",
        "bpm",
        "running",
        "ticks",
        "starts",
        "stops",
        "continues",
    ];
    const AUDIO_IN: usize = 2;
    const AUDIO_OUT: usize = 2;

    fn new(sample_rate: f32, _seed: u64) -> Option<Self> {
        (sample_rate.is_finite() && sample_rate > 0.0).then_some(Self {
            gain: 1.0,
            dc: 0.0,
            impulse: false,
            frames: 0,
            transport: Transport::default(),
            realtime: [0; 4],
        })
    }
    fn param_count() -> usize {
        IDS.len()
    }
    fn param_id(i: usize) -> Option<&'static str> {
        IDS.get(i).copied()
    }
    fn is_action(i: usize) -> bool {
        i == IMPULSE
    }
    fn settle(&mut self, _seconds: f64) {}
    fn set(&mut self, i: usize, value: f32) -> bool {
        match i {
            GAIN | DC => {
                let c = &CONTROLS[i];
                let v = value.clamp(c.min, c.max);
                if i == GAIN {
                    self.gain = v;
                } else {
                    self.dc = v;
                }
                true
            }
            IMPULSE => {
                self.impulse = true;
                true
            }
            _ => false,
        }
    }
    fn get(&self, i: usize) -> f32 {
        match i {
            GAIN => self.gain,
            DC => self.dc,
            _ => f32::NAN,
        }
    }
    fn load_patch(&mut self, _values: &[f32]) {}
    fn note_on(&mut self, _note: u8, _velocity: u8) {}
    fn note_off(&mut self, _note: u8) {}
    fn indicator(&self, k: usize) -> f32 {
        match k {
            0 => self.frames as f32,
            1 => self.transport.beat as f32,
            2 => self.transport.bpm,
            3 => f32::from(u8::from(self.transport.running)),
            4..=7 => self.realtime[k - 4] as f32,
            _ => f32::NAN,
        }
    }
    fn transport(&mut self, t: &Transport) {
        self.transport = *t;
    }
    fn midi_realtime(&mut self, status: u8) {
        let k = match status {
            0xF8 => 0,
            0xFA => 1,
            0xFC => 2,
            0xFB => 3,
            _ => return,
        };
        self.realtime[k] = self.realtime[k].saturating_add(1);
    }
    fn set_settings(&mut self, _values: &[f32]) {}
    fn setting(&self, _k: usize) -> f32 {
        f32::NAN
    }
    fn process(&mut self, out: &mut [f32]) {
        let n = out.len();
        let mut r = [0.0f32; crate::instrument_wasm::MAX_FRAMES];
        let mut done = 0;
        while done < n {
            let m = (n - done).min(r.len());
            self.process_audio([&[], &[]], [&mut out[done..done + m], &mut r[..m]]);
            done += m;
        }
    }
    fn process_audio(&mut self, inp: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let [l, r] = out;
        self.frames += l.len() as u64;
        for (side, o) in [l, r].into_iter().enumerate() {
            let x = inp[side];
            for (i, s) in o.iter_mut().enumerate() {
                *s = x.get(i).copied().unwrap_or(0.0) * self.gain + self.dc;
            }
            if self.impulse
                && let Some(s) = o.first_mut()
            {
                *s += 1.0;
            }
        }
        self.impulse = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe() -> Probe {
        Probe::new(48_000.0, 0).unwrap()
    }

    /// DK0.1: with the defaults the probe returns its input sample for sample.
    #[test]
    fn passes_its_input_through() {
        let mut p = probe();
        let l: Vec<f32> = (0..128)
            .map(|i| ((i * 37) % 101) as f32 / 50.0 - 1.0)
            .collect();
        let r: Vec<f32> = l.iter().map(|x| -x * 0.5).collect();
        let (mut ol, mut or) = ([9.0f32; 128], [9.0f32; 128]);
        p.process_audio([&l, &r], [&mut ol, &mut or]);
        assert_eq!(&ol[..], &l[..]);
        assert_eq!(&or[..], &r[..]);
        assert_eq!(p.indicator(0), 128.0);
    }

    /// DK8.14: it counts the MIDI real-time bytes it gets.
    #[test]
    fn counts_midi_realtime() {
        let mut p = probe();
        for s in [0xFA, 0xF8, 0xF8, 0xFC, 0xFB, 0xF8, 0xFE] {
            p.midi_realtime(s);
        }
        assert_eq!([4, 5, 6, 7].map(|k| p.indicator(k)), [3.0, 1.0, 1.0, 1.0]);
    }

    #[test]
    fn gain_dc_and_one_impulse() {
        let mut p = probe();
        assert!(p.set(GAIN, 0.5) && p.set(DC, 0.25) && p.set(IMPULSE, 1.0));
        let x = [1.0f32; 4];
        let (mut ol, mut or) = ([0.0f32; 4], [0.0f32; 4]);
        p.process_audio([&x, &x], [&mut ol, &mut or]);
        assert_eq!(ol, [1.75, 0.75, 0.75, 0.75]);
        assert_eq!(or, ol);
        p.process_audio([&x, &x], [&mut ol, &mut or]);
        assert_eq!(ol, [0.75; 4], "the impulse is one sample once");
        assert!(!p.set(9, 1.0) && p.get(IMPULSE).is_nan());
        assert!(p.set(GAIN, 99.0) && p.get(GAIN) == 4.0, "clamped");
    }

    /// Without audio in (mono `process`) it plays its dc and impulse only.
    #[test]
    fn mono_process_without_input() {
        let mut p = probe();
        p.set(DC, -0.5);
        p.set(IMPULSE, 1.0);
        let mut out = [0.0f32; 300];
        p.process(&mut out);
        assert_eq!(out[0], 0.5);
        assert!(out[1..].iter().all(|&v| v == -0.5));
    }
}
