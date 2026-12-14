//! REEL (DK7.2, D-170): a multitrack recorder. Up to [`PORTS`] channels, each its own
//! stereo audio input (a kit port, DK7.1); one REC, SYNC and BARS for all of them on
//! TAPE's state machine ([`Takes`]), so every channel's take starts and ends on the same
//! frame. Each port is recorded into its own ring of [`RING_SECONDS`] (sample slots
//! `ch1`..`ch8`), which the page reads out as the take goes, as TAPE's face does. The
//! output is the sum of the ports: REEL can sit before OUTPUT as a submix. Its face keeps
//! the channel list (names, arm switches); the engine records every port.

pub mod params;
#[cfg(test)]
mod tests;

use crate::tape::{P_BARS, P_SYNC, Takes};
use crate::{Engine, Pedal};
use alloc::vec;
use alloc::vec::Vec;
use kit::params::ControlInfo;
use kit::transport::Transport;

/// Channels (ports).
pub const PORTS: usize = 8;
/// Each channel's ring the page reads takes out of, in seconds at the engine's rate.
pub const RING_SECONDS: f32 = 5.0;

/// The pedal's effect.
pub struct Effect {
    sr: f32,
    takes: Takes,
    /// Each port's ring: left, right.
    rings: Vec<[Vec<f32>; 2]>,
    peak: [f32; PORTS],
}

impl Effect {
    pub(crate) fn set_param(&mut self, id: usize, v: f32) {
        self.takes.set_param(id, v);
    }

    pub(crate) fn trigger(&mut self, id: usize) {
        self.takes.trigger(id);
    }
}

impl Pedal for Effect {
    const ID: &'static str = "reel";
    const PATCH: &'static [ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    const ACTIONS: &'static [&'static str] = &["rec"];
    /// TAPE's status (state, seconds, takes finished, the take's number, its frames), then
    /// each channel's peak (the louder side), recording or not.
    const INDICATORS: &'static [&'static str] = &[
        "state", "seconds", "takes", "take", "frames", "peak1", "peak2", "peak3", "peak4", "peak5",
        "peak6", "peak7", "peak8",
    ];
    /// Each channel's ring: frame k of a take is at k mod its length.
    const SAMPLES: &'static [&'static str] =
        &["ch1", "ch2", "ch3", "ch4", "ch5", "ch6", "ch7", "ch8"];
    const PORTS: usize = PORTS;

    fn new(sample_rate: f32, _seed: u64) -> Option<Self> {
        if !crate::rate_ok(sample_rate) {
            return None;
        }
        let cap = (sample_rate * RING_SECONDS) as usize;
        Some(Effect {
            sr: sample_rate,
            takes: Takes::new(sample_rate),
            rings: (0..PORTS)
                .map(|_| [vec![0.0; cap], vec![0.0; cap]])
                .collect(),
            peak: [0.0; PORTS],
        })
    }

    fn set(&mut self, i: usize, v: f32) {
        match params::PATCH_CONTROLS[i].id {
            "sync" => self.set_param(P_SYNC, v),
            "bars" => self.set_param(P_BARS, v),
            _ => {}
        }
    }

    fn action(&mut self, k: usize) {
        self.trigger(k);
    }

    fn transport(&mut self, t: &Transport) {
        self.takes.transport(t);
    }

    fn indicator(&self, k: usize) -> f32 {
        match k {
            0 => self.takes.state(),
            1 => self.takes.seconds(),
            2 => self.takes.takes(),
            3 => self.takes.take_no() as f32,
            4 => self.takes.frames(),
            5..=12 => self.peak[k - 5],
            _ => f32::NAN,
        }
    }

    fn sample(&self, k: usize) -> Option<([&[f32]; 2], f32)> {
        let ring = self.rings.get(k)?;
        (self.takes.take_no() > 0).then(|| ([&ring[0][..], &ring[1][..]], self.sr))
    }

    /// One port alone (a host without ports): it is channel 1.
    fn process(&mut self, inp: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let n = inp[0].len().min(MAX_BLOCK);
        let zero = [0.0f32; MAX_BLOCK];
        let mut ports = [[&zero[..n], &zero[..n]]; PORTS];
        ports[0] = [&inp[0][..n], &inp[1][..n]];
        self.process_ports(&ports, out);
    }

    fn process_ports(&mut self, inp: &[[&[f32]; 2]], out: [&mut [f32]; 2]) {
        let [o0, o1] = out;
        let n = o0.len();
        let cap = self.rings[0][0].len() as u64;
        let fall = libm::expf(-(n as f32) / (0.3 * self.sr));
        let mut pk = self.peak.map(|p| p * fall);
        for i in 0..n {
            let (mut l, mut r) = (0.0, 0.0);
            for port in inp {
                l += port[0][i];
                r += port[1][i];
            }
            o0[i] = l;
            o1[i] = r;
            // The meters run whether or not a take does (levels are set before REC).
            for (p, port) in inp.iter().enumerate() {
                pk[p] = pk[p].max(port[0][i].abs()).max(port[1][i].abs());
            }
            if let Some(k) = self.takes.frame(i) {
                let w = (k % cap) as usize;
                for (p, port) in inp.iter().enumerate() {
                    let ring = &mut self.rings[p];
                    ring[0][w] = port[0][i];
                    ring[1][w] = port[1][i];
                }
            }
        }
        self.peak = pk;
        self.takes.end_block(n);
    }
}

const MAX_BLOCK: usize = kit::instrument_wasm::MAX_FRAMES;

/// REEL as a kit instrument.
pub type Reel = Engine<Effect>;
