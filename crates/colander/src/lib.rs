//! Colander: two VCOs with subharmonic dividers, two 4-step sequencers clocked by four
//! rhythm generators (docs/instruments/colander/PLAN.md, spec/colander/SPEC.md).
//! Voltages are the original's.
//!
//! C1.1: the generated control table. The voice (C2) and the sequencers (C3) follow.

#![no_std]

pub mod env;
pub mod map;
pub mod osc;
pub mod params;
pub mod pitch;
pub mod vcf;
