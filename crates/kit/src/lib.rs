//! Instrument-neutral parts shared by every instrument (docs/kit/README.md).
//!
//! - [`alloc`]: polyphonic voice assignment with unison (last-assigned, steal oldest).
//! - [`arp`]: arpeggiator between the keys and the allocator (13 patterns, D-053).
//! - [`gate`]: gate inputs with hysteresis and fixed-length trigger pulses.
//! - [`law`]: panel units to physical values, checked against controls.json.
//! - [`midicc`]: 14-bit controllers (MSB/LSB pairs), pitch bend, song position.
//! - [`midiclock`]: MIDI or analog clock follower, fractional ticks per step.
//! - [`mono`]: monophonic note priority (last, low, high) over held keys.
//! - [`quantize`]: pitch quantizing to cent tables with a root.
//! - [`transport`]: the desk's tempo and beat position, internal or from MIDI clock (DK0.3).
//! - [`probe`]: a stereo pass-through test engine for hosts that patch audio (DK0.1).
//! - [`instrument`]: the [`Instrument`] interface every engine implements, so the
//!   WASM exports ([`export_wasm!`]), the web host and the tools work with any of them.
//!
//! DSP building blocks (oscillators, filters, envelopes, ...) live in the `dsp` crate.
//! Everything here is `no_std`, fixed-size and allocation-free in the audio path.

#![cfg_attr(not(test), no_std)]

pub mod alloc;
pub mod arp;
pub mod clockdiv;
pub mod gate;
pub mod instrument;

pub mod instrument_wasm;
pub mod law;
pub mod midicc;
pub mod midiclock;
pub mod mono;
pub mod params;
pub mod patchbay;
pub mod probe;
pub mod quantize;
pub mod stepseq;
pub mod transport;

pub use instrument::Instrument;
