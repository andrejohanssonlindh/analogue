//! Whisk: a sine VCO with thru-zero FM from a triangle MOD VCO, a wavefolder and a
//! state-variable filter in parallel or in series, and two generative 8-bit sequencers
//! (docs/instruments/whisk/PLAN.md, spec/whisk/SPEC.md). Voltages are the original's.
//!
//! W1.3: the generated control table; W2.6: the voice and the engine (`Engine`). The
//! sequencers (W3) and the patch bay's signals (W4) follow.

#![no_std]

pub mod engine;
pub mod jacks;
pub mod map;
pub mod panel;
pub mod params;
pub mod qtz;
pub mod seq;
pub use engine::{BLOCK_FRAMES, Engine, Order};
