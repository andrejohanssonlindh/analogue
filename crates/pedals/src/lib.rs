//! The desk's pedals (docs/desk/PLAN.md, DK3–DK5), ported from the user's FXboard
//! (refs/fxboard, spec/pedals/sources.md). Each pedal implements [`Pedal`]: its controls
//! from its generated `params.rs`, and its effect on a stereo block. [`Engine`] makes any
//! pedal a kit [`Instrument`] with two audio inputs and outputs (ABI 10) and a bypass
//! footswitch: while bypassed the input passes untouched, bit for bit, and the pedal is
//! not run.
//!
//! Every control of a pedal is a patch control (stored in programs and desk scenes); the
//! footswitch is the control with id `bypass`, a switch. A pedal without one is always in
//! (TAPE, a recorder: its footswitch is REC, an action drawn by its own face).

#![cfg_attr(not(test), no_std)]

// Pedals with delay lines allocate them once, in `new` (DK3.3); the real-time paths do not
// (tests/realtime_alloc.rs).
extern crate alloc;

pub mod bitcrush;
pub mod chorus;
pub mod crumb;
pub mod delay;
pub mod fray;
pub mod reel;
pub mod reverb;
pub mod sieve;
pub mod spool;
pub mod tangle;
pub mod tape;
pub mod thru;

use kit::Instrument;
use kit::instrument_wasm::{MAX_FRAMES, MAX_PORTS};
use kit::params::{ControlInfo, quantise};
use kit::transport::Transport;

/// The sample rates a pedal runs at, Hz: the host's rates with room either side. Each
/// pedal's `new` refuses others (DK3.7a), so no delay line is sized from a wild rate.
pub const RATES: core::ops::RangeInclusive<f32> = 1_000.0..=384_000.0;

/// `sample_rate` is one a pedal runs at (finite, within `RATES`).
pub fn rate_ok(sample_rate: f32) -> bool {
    sample_rate.is_finite() && RATES.contains(&sample_rate)
}

/// The most controls a pedal may have.
pub const MAX_CONTROLS: usize = 48;

/// One pedal's effect. Its controls are `PATCH` (the generated `params::PATCH_CONTROLS`),
/// one of them `bypass`, which the [`Engine`] keeps to itself.
pub trait Pedal: Sized {
    const ID: &'static str;
    const PATCH: &'static [ControlInfo];
    const PATCH_VERSION: u32;
    /// Buttons that run something (after the patch controls in index order).
    const ACTIONS: &'static [&'static str] = &[];
    const INDICATORS: &'static [&'static str] = &[];
    /// Sample slots (kit::Instrument::SAMPLES, DK4.2).
    const SAMPLES: &'static [&'static str] = &[];
    /// Stereo audio inputs (DK7.1): 1, or more for a pedal that takes several (REEL's
    /// channels), at most kit's `MAX_PORTS`.
    const PORTS: usize = 1;
    fn new(sample_rate: f32, seed: u64) -> Option<Self>;
    /// Patch control `i` is now `v` (panel units, clamped and quantised). Not called for
    /// bypass.
    fn set(&mut self, i: usize, v: f32);
    fn action(&mut self, _k: usize) {}
    /// Notes (DK5.2): from the desk's MIDI routing, on the item's channel, and the
    /// computer keys. Default: ignored.
    fn note_on(&mut self, _note: u8, _velocity: u8) {}
    fn note_off(&mut self, _note: u8) {}
    fn transport(&mut self, _t: &Transport) {}
    fn indicator(&self, _k: usize) -> f32 {
        f32::NAN
    }
    /// kit::Instrument::sample_room, sample_loaded and sample (DK4.2).
    fn sample_room(&mut self, _k: usize, _frames: usize) -> Option<[&mut [f32]; 2]> {
        None
    }
    fn sample_loaded(&mut self, _k: usize, _frames: usize, _rate: f32) {}
    fn sample(&self, _k: usize) -> Option<([&[f32]; 2], f32)> {
        None
    }
    /// The effect on one block: `inp` and `out` are the same length (at most
    /// [`MAX_FRAMES`]). No allocation.
    fn process(&mut self, inp: [&[f32]; 2], out: [&mut [f32]; 2]);
    /// The effect with every port (`PORTS` of them, each `n` frames). Default: the first
    /// port through [`Pedal::process`].
    fn process_ports(&mut self, inp: &[[&[f32]; 2]], out: [&mut [f32]; 2]) {
        self.process(inp[0], out);
    }
}

/// A pedal as a kit instrument, with its bypass.
pub struct Engine<P: Pedal> {
    pedal: P,
    values: [f32; MAX_CONTROLS],
    /// The `bypass` switch, if the pedal has one (TAPE has none: it is always in).
    bypass: Option<usize>,
    bypassed: bool,
}

impl<P: Pedal> Engine<P> {
    /// True while the footswitch has the pedal out of the signal.
    pub fn bypassed(&self) -> bool {
        self.bypassed
    }
    /// The pedal itself (tests).
    pub fn pedal(&self) -> &P {
        &self.pedal
    }
    fn apply(&mut self, i: usize, v: f32) {
        let c = &P::PATCH[i];
        let v = v.clamp(c.min, c.max);
        let v = if c.is_switch() {
            if v > 0.5 { 1.0 } else { 0.0 }
        } else {
            quantise(c, v)
        };
        self.values[i] = v;
        if Some(i) == self.bypass {
            self.bypassed = v > 0.5;
        } else {
            self.pedal.set(i, v);
        }
    }
}

impl<P: Pedal> Instrument for Engine<P> {
    const ID: &'static str = P::ID;
    const PATCH: &'static [ControlInfo] = P::PATCH;
    const PATCH_VERSION: u32 = P::PATCH_VERSION;
    const SETTINGS: &'static [&'static str] = &[];
    const INDICATORS: &'static [&'static str] = P::INDICATORS;
    const SAMPLES: &'static [&'static str] = P::SAMPLES;
    const AUDIO_IN: usize = 2 * P::PORTS;
    const AUDIO_OUT: usize = 2;

    fn new(sample_rate: f32, seed: u64) -> Option<Self> {
        if P::PATCH.len() > MAX_CONTROLS || P::PORTS == 0 || P::PORTS > MAX_PORTS {
            return None;
        }
        let bypass = P::PATCH
            .iter()
            .position(|c| c.id == "bypass" && c.is_switch());
        let mut e = Engine {
            pedal: P::new(sample_rate, seed)?,
            values: [0.0; MAX_CONTROLS],
            bypass,
            bypassed: false,
        };
        for i in 0..P::PATCH.len() {
            e.apply(i, P::PATCH[i].default);
        }
        Some(e)
    }
    fn param_count() -> usize {
        P::PATCH.len() + P::ACTIONS.len()
    }
    fn param_id(i: usize) -> Option<&'static str> {
        if i < P::PATCH.len() {
            Some(P::PATCH[i].id)
        } else {
            P::ACTIONS.get(i - P::PATCH.len()).copied()
        }
    }
    fn is_action(i: usize) -> bool {
        i >= P::PATCH.len() && i < Self::param_count()
    }
    fn settle(&mut self, _seconds: f64) {}
    fn set(&mut self, i: usize, value: f32) -> bool {
        if i < P::PATCH.len() {
            self.apply(i, value);
            true
        } else if Self::is_action(i) {
            self.pedal.action(i - P::PATCH.len());
            true
        } else {
            false
        }
    }
    fn get(&self, i: usize) -> f32 {
        if i < P::PATCH.len() {
            self.values[i]
        } else {
            f32::NAN
        }
    }
    fn load_patch(&mut self, values: &[f32]) {
        for (i, &v) in values.iter().enumerate().take(P::PATCH.len()) {
            self.apply(i, v);
        }
    }
    fn note_on(&mut self, note: u8, velocity: u8) {
        self.pedal.note_on(note, velocity);
    }
    fn note_off(&mut self, note: u8) {
        self.pedal.note_off(note);
    }
    fn transport(&mut self, t: &Transport) {
        self.pedal.transport(t);
    }
    fn indicator(&self, k: usize) -> f32 {
        self.pedal.indicator(k)
    }
    fn sample_room(&mut self, k: usize, frames: usize) -> Option<[&mut [f32]; 2]> {
        self.pedal.sample_room(k, frames)
    }
    fn sample_loaded(&mut self, k: usize, frames: usize, rate: f32) {
        self.pedal.sample_loaded(k, frames, rate);
    }
    fn sample(&self, k: usize) -> Option<([&[f32]; 2], f32)> {
        self.pedal.sample(k)
    }
    fn set_settings(&mut self, _values: &[f32]) {}
    fn setting(&self, _k: usize) -> f32 {
        f32::NAN
    }
    /// Without an audio host: the pedal on silence, left side only.
    fn process(&mut self, out: &mut [f32]) {
        let mut r = [0.0f32; MAX_FRAMES];
        for chunk in out.chunks_mut(MAX_FRAMES) {
            let m = chunk.len();
            self.process_audio([&[], &[]], [chunk, &mut r[..m]]);
        }
    }
    fn process_audio(&mut self, inp: [&[f32]; 2], out: [&mut [f32]; 2]) {
        self.process_ports(&[inp], out);
    }
    /// Every port (DK7.1); a missing or short port is silence, so the pedal always sees
    /// `PORTS` ports of n frames. Bypassed, the first port passes untouched.
    fn process_ports(&mut self, inp: &[[&[f32]; 2]], out: [&mut [f32]; 2]) {
        let [l, r] = out;
        let n = l.len().min(r.len()).min(MAX_FRAMES);
        let zero = [0.0f32; MAX_FRAMES];
        let mut ports: [[&[f32]; 2]; MAX_PORTS] = [[&zero[..n], &zero[..n]]; MAX_PORTS];
        for (p, port) in ports.iter_mut().enumerate().take(P::PORTS) {
            for side in 0..2 {
                if let Some(x) = inp.get(p).map(|q| q[side])
                    && x.len() >= n
                {
                    port[side] = &x[..n];
                }
            }
        }
        if self.bypassed {
            l[..n].copy_from_slice(ports[0][0]);
            r[..n].copy_from_slice(ports[0][1]);
        } else if P::PORTS == 1 {
            self.pedal.process(ports[0], [&mut l[..n], &mut r[..n]]);
        } else {
            self.pedal
                .process_ports(&ports[..P::PORTS], [&mut l[..n], &mut r[..n]]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::thru::Thru;
    use kit::Instrument;

    fn signal(n: usize, k: f32) -> Vec<f32> {
        (0..n)
            .map(|i| (i as f32 * k).sin() * 0.8 + (i as f32 * k * 3.1).cos() * 0.15)
            .collect()
    }

    /// DK3.7a: every pedal, and every pedal's engine, refuses a sample rate it cannot run
    /// at (zero, NaN, infinite, under 1 kHz or over 384 kHz) and takes the host's rates.
    #[test]
    fn every_pedal_refuses_a_bad_sample_rate() {
        use super::Pedal;
        fn check<P: Pedal>() {
            for sr in [
                0.0,
                -48_000.0,
                f32::NAN,
                f32::INFINITY,
                999.0,
                384_001.0,
                1e9,
            ] {
                assert!(P::new(sr, 1).is_none(), "{} took {sr}", P::ID);
                assert!(
                    <super::Engine<P> as Instrument>::new(sr, 1).is_none(),
                    "{} engine took {sr}",
                    P::ID
                );
            }
            for sr in [8_000.0, 44_100.0, 48_000.0, 96_000.0, 384_000.0] {
                assert!(P::new(sr, 1).is_some(), "{} refused {sr}", P::ID);
            }
        }
        check::<super::thru::Effect>();
        check::<super::sieve::Effect>();
        check::<super::bitcrush::Effect>();
        check::<super::chorus::Effect>();
        check::<super::reverb::Effect>();
        check::<super::delay::Effect>();
        check::<super::fray::Effect>();
        check::<super::tangle::Effect>();
        check::<super::spool::Effect>();
        check::<super::tape::Effect>();
        check::<super::crumb::Effect>();
    }

    /// DK4.2: Thru's sample slot keeps a 4 s sample bit for bit; too long or another slot
    /// has no room.
    #[test]
    fn thrus_sample_slot_keeps_what_is_put_in() {
        use super::thru::SAMPLE_FRAMES;
        let mut e = Thru::new(48_000.0, 0).unwrap();
        assert_eq!(<Thru as Instrument>::SAMPLES, &["sample"]);
        assert!(e.sample(0).is_none());
        assert!(e.sample_room(0, SAMPLE_FRAMES + 1).is_none());
        assert!(e.sample_room(1, 10).is_none());
        let n = 4 * 48_000;
        let [l, r] = e.sample_room(0, n).unwrap();
        for i in 0..n {
            l[i] = (i as f32 * 1e-3).sin();
            r[i] = (i % 97) as f32 / 97.0 - 0.5;
        }
        e.sample_loaded(0, n, 48_000.0);
        let ([l, r], rate) = e.sample(0).unwrap();
        assert_eq!((l.len(), r.len(), rate), (n, n, 48_000.0));
        assert!(
            (0..n).all(|i| l[i] == (i as f32 * 1e-3).sin() && r[i] == (i % 97) as f32 / 97.0 - 0.5)
        );
    }

    /// DK3.1: the test pedal at unity and the bypassed pedal both pass the input bit for bit.
    #[test]
    fn thru_is_bit_exact_engaged_and_bypassed() {
        let mut e = Thru::new(48_000.0, 1).unwrap();
        let bypass = Thru::index_of("bypass").unwrap();
        let (il, ir) = (signal(128, 0.031), signal(128, 0.0173));
        for b in [0.0, 1.0, 0.0] {
            assert!(Instrument::set(&mut e, bypass, b));
            assert_eq!(e.bypassed(), b > 0.5);
            let (mut l, mut r) = ([9.0f32; 128], [9.0f32; 128]);
            e.process_audio([&il, &ir], [&mut l, &mut r]);
            for i in 0..128 {
                assert_eq!(l[i].to_bits(), il[i].to_bits());
                assert_eq!(r[i].to_bits(), ir[i].to_bits());
            }
        }
    }

    /// Bypass skips the pedal: with LEVEL at 0.5 engaged halves, bypassed passes.
    #[test]
    fn bypass_takes_the_pedal_out() {
        let mut e = Thru::new(48_000.0, 1).unwrap();
        Instrument::set(&mut e, Thru::index_of("level").unwrap(), 0.5);
        let il = signal(64, 0.05);
        let (mut l, mut r) = ([0.0f32; 64], [0.0f32; 64]);
        e.process_audio([&il, &il], [&mut l, &mut r]);
        assert!(l.iter().zip(&il).all(|(a, b)| *a == b * 0.5));
        e.load_patch(&[0.5, 1.0]);
        e.process_audio([&il, &il], [&mut l, &mut r]);
        assert!(l.iter().zip(&il).all(|(a, b)| a == b));
    }

    /// Controls clamp to their panel range; the bypass switch reads as 0 or 1; an unknown
    /// index is refused; a short input is silence; mono processing is silence.
    #[test]
    fn controls_clamp_and_inputs_are_safe() {
        let mut e = Thru::new(48_000.0, 1).unwrap();
        Instrument::set(&mut e, 0, 9.0);
        assert_eq!(e.get(0), 2.0);
        Instrument::set(&mut e, 1, 0.7);
        assert_eq!(e.get(1), 1.0);
        assert!(!Instrument::set(&mut e, 99, 1.0));
        assert!(e.get(99).is_nan());
        Instrument::set(&mut e, 1, 0.0);
        let (mut l, mut r) = ([5.0f32; 32], [5.0f32; 32]);
        e.process_audio([&[], &[1.0; 4]], [&mut l, &mut r]);
        assert!(l.iter().chain(&r).all(|v| *v == 0.0));
        let mut m = [5.0f32; 300];
        e.process(&mut m);
        assert!(m.iter().all(|v| *v == 0.0));
        assert_eq!(
            (Thru::AUDIO_IN, Thru::AUDIO_OUT, Thru::param_count()),
            (2, 2, 2)
        );
    }
}
