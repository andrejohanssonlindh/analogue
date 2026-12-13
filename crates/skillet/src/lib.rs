//! Skillet: a monophonic semi-modular voice with a 32-step sequencer
//! (docs/instruments/skillet/PLAN.md, spec/skillet/SPEC.md). Voltages are the original's.
//!
//! The voice parts (S2.1–S2.5): `vco`, `modsrc` (LFO, noise, mixers), `eg` (EG, VCA,
//! VOLUME), `mods` (modulation routing, glide, accent), and the ladder from
//! `dsp::ladder_bjt`. `engine` wires them (S2.6). The sequencer is S3.

#![cfg_attr(not(test), no_std)]

pub mod assign;
pub mod editor;
pub mod eg;
pub mod engine;
pub mod jacks;
pub mod leds;
pub mod map;
pub mod mods;
pub mod modsrc;
pub mod params;
pub mod pattern;
pub mod seq;
pub mod vco;

pub use engine::{BLOCK_FRAMES, Engine, OUT_PER_V};
