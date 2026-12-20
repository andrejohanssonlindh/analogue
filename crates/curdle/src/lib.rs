//! Curdle: a swarm synthesizer (docs/instruments/curdle/PLAN.md, D-204). Each voice is a
//! swarm of 32 coupled phase oscillators (`swarm`); the engine (`engine`) plays up to 4
//! of them with an envelope and a stereo filter each, couples the voices at small-number
//! ratios (BOND) and moves their coupling with a slow tide.

#![no_std]

pub mod engine;
pub mod indicators;
pub mod map;
pub mod params;
pub mod swarm;
pub use engine::{BLOCK_FRAMES, Engine, MAX_VOICES};
