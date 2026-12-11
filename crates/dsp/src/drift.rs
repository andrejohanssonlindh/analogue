//! Slow oscillator pitch drift and random start phase (P4.10, D-018).
//!
//! Drift: each oscillator gets its own mean-reverting random walk (`rng::RandomWalk`) in
//! pitch, RMS `RMS_CENTS * slop` and correlation time `TAU_S`, added to its CV at 1 V/oct.
//! Slop 0 gives exactly zero drift. `retune` zeroes the walk, as TUNE re-measures the
//! oscillators (PLAN §2 "Retune"); it then wanders back to its stationary spread over
//! about `TAU_S`.
//!
//! Start phase: free-running oscillators start at a seeded random phase at slop > 0 and
//! at phase 0 at slop 0 (ideal). Both draw from streams of their own, so they do not shift
//! the tolerance profile.

use crate::rng::{RandomWalk, Rng};

/// Drift RMS at slop 1, cents (D-018, provisional).
pub const RMS_CENTS: f32 = 1.5;
/// Drift correlation time, seconds (D-018, provisional).
pub const TAU_S: f32 = 60.0;

/// Stream ids (mixed with the seed) for drift and start phase.
const DRIFT_STREAM: u64 = 0xd41f_7000;
const PHASE_STREAM: u64 = 0x9a5e_0000;

#[inline]
fn stream_seed(seed: u64, kind: u64, voice: u32, osc: usize) -> u64 {
    let id = kind ^ ((voice as u64) << 4) ^ osc as u64;
    seed ^ id.wrapping_mul(0x9e37_79b9_7f4a_7c15)
}

/// Pitch drift of one oscillator.
#[derive(Clone, Debug)]
pub struct OscDrift {
    walk: RandomWalk,
}

impl OscDrift {
    /// Drift for oscillator `osc` (0 = A, 1 = B) of `voice`, stepped `step_rate` times a
    /// second (the control rate).
    pub fn new(seed: u64, voice: u32, osc: usize, slop: f32, step_rate: f32) -> Self {
        let rms = slop.max(0.0) * RMS_CENTS / 1200.0;
        Self {
            walk: RandomWalk::new(
                stream_seed(seed, DRIFT_STREAM, voice, osc),
                rms,
                TAU_S,
                step_rate,
            ),
        }
    }

    /// Advances one control step; returns the drift in volts (1 V/oct).
    #[inline]
    pub fn next_v(&mut self) -> f32 {
        self.walk.next_value()
    }

    /// Current drift in volts.
    pub fn value_v(&self) -> f32 {
        self.walk.value()
    }

    /// TUNE: drift back to zero.
    pub fn retune(&mut self) {
        self.walk.set(0.0);
    }
}

/// Start phase in [0, 1) of oscillator `osc` of `voice`: seeded at slop > 0, 0 at slop 0.
pub fn start_phase(seed: u64, voice: u32, osc: usize, slop: f32) -> f32 {
    if slop <= 0.0 {
        return 0.0;
    }
    Rng::new(stream_seed(seed, PHASE_STREAM, voice, osc)).next_f32()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slop_zero_has_no_drift_and_phase_zero() {
        let mut d = OscDrift::new(7, 0, 0, 0.0, 375.0);
        for _ in 0..100_000 {
            assert_eq!(d.next_v(), 0.0);
        }
        assert_eq!(start_phase(7, 3, 1, 0.0), 0.0);
    }

    #[test]
    fn streams_are_reproducible_and_distinct() {
        let run = |v, o| {
            let mut d = OscDrift::new(11, v, o, 1.0, 375.0);
            (0..1000).map(|_| d.next_v()).collect::<Vec<_>>()
        };
        assert_eq!(run(0, 0), run(0, 0));
        assert_ne!(run(0, 0), run(0, 1));
        assert_ne!(run(0, 0), run(1, 0));
        let p: Vec<f32> = (0..5)
            .flat_map(|v| (0..2).map(move |o| start_phase(11, v, o, 1.0)))
            .collect();
        assert!(p.iter().all(|&x| (0.0..1.0).contains(&x)));
        for i in 0..p.len() {
            for j in 0..i {
                assert_ne!(p[i], p[j]);
            }
        }
    }

    #[test]
    fn retune_zeroes_the_drift() {
        let mut d = OscDrift::new(3, 0, 0, 2.0, 375.0);
        for _ in 0..10_000 {
            d.next_v();
        }
        d.retune();
        assert_eq!(d.value_v(), 0.0);
        // One step later it is tiny: sqrt(1 - a^2) of the RMS.
        assert!(d.next_v().abs() * 1200.0 < 0.5);
    }
}
