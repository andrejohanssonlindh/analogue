//! Colander: two VCOs with subharmonic dividers, two 4-step sequencers clocked by four
//! rhythm generators (docs/instruments/colander/PLAN.md, spec/colander/SPEC.md).
//! Voltages are the original's.
//!
//! C1.1: the generated control table; C2: the voice and the engine (`Engine`); C3: the
//! clock, rhythm generators, sequencers and transport (`transport`). The patch bay's
//! voice jacks (C4) follow.

#![no_std]

pub mod engine;
pub mod env;
pub mod jacks;
pub mod map;
pub mod osc;
pub mod params;
pub mod pitch;
pub mod transport;
pub mod vcf;
pub use engine::{BLOCK_FRAMES, Engine};
