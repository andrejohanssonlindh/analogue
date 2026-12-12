//! Skillet: a monophonic semi-modular voice with a 32-step sequencer
//! (docs/instruments/skillet/PLAN.md, spec/skillet/SPEC.md). Voltages are the original's.
//!
//! S1.4: the generated control table. S2: the voice parts (`vco`, ...); S2.6 wires them
//! into the engine. The sequencer is S3.

#![cfg_attr(not(test), no_std)]

pub mod eg;
pub mod modsrc;
pub mod params;
pub mod vco;
