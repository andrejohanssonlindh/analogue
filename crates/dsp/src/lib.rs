//! DSP core for the synthesiser.
//!
//! `no_std`-compatible: builds without the standard library unless the `std`
//! feature is enabled (tests always link std). Nothing in this crate may
//! allocate inside a `process()` path.

#![cfg_attr(not(any(feature = "std", test)), no_std)]

/// Crate version, used by the render CLI and the WASM wrapper to report what they run.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[rustfmt::skip]
mod halfband_coefs;
pub mod ad_env;
pub mod blend;
pub mod blep;
pub mod blosc;
pub mod butter;
pub mod decay_env;
pub mod denormal;
pub mod drift;
pub mod env;
pub mod expconv;
pub mod fastmath;
pub mod filter;
pub mod filter_cv;
pub mod ladder_bjt;
#[rustfmt::skip]
mod minblep_table;
pub mod lfo;
pub mod mixer;
pub mod noise;
pub mod osc;
pub mod output;
pub mod oversample;
pub mod perf;
pub mod pink;
pub mod pitch;
pub mod pmod;
pub mod ringmod;
pub mod rng;
pub mod saw_vco;
pub mod smooth;
pub mod softmix;
pub mod softsat;
pub mod subdiv;
pub mod svf2;
pub mod tilt;
pub mod tzfm;
pub mod vca;
pub mod vco;
pub mod wavefold;
pub mod wmod;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_set() {
        assert!(!VERSION.is_empty());
    }
}
