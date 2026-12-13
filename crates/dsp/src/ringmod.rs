//! Ring modulator: the product of two ±`ref_v` signals scaled back to ±`ref_v`, then a
//! soft limit. Only the sum and difference tones come out; the inputs cancel.

use crate::softsat::soft_limit;

/// Ring modulator with a soft limit above `knee` towards `limit` (volts).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingMod {
    pub ref_v: f32,
    pub knee: f32,
    pub limit: f32,
}

impl RingMod {
    pub const fn new(ref_v: f32, knee: f32, limit: f32) -> Self {
        Self { ref_v, knee, limit }
    }

    /// `a · b / ref_v`, soft-limited.
    #[inline]
    pub fn process(&self, a: f32, b: f32) -> f32 {
        soft_limit(a * b / self.ref_v, self.knee, self.limit)
    }
}
