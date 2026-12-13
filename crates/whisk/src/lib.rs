//! Whisk: a sine VCO with thru-zero FM from a triangle MOD VCO, a wavefolder and a
//! state-variable filter in parallel, and two generative 8-bit sequencers
//! (docs/instruments/whisk/PLAN.md, spec/whisk/SPEC.md). Voltages are the original's.
//!
//! W1.3: the generated control table. The engine (W2.6) and the sequencers (W3) follow.

#![no_std]

pub mod params;
