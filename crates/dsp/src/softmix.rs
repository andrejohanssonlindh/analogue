//! A saturating mixer: each channel's gain on a square law (unity at the knob's centre
//! when the top gain is 4), a soft limit per channel, then a soft limit on the sum. Below the channel
//! knee a signal passes untouched, so a full-level input at unity gain stays clean; above
//! the centre the gain drives it into the limits (it clips, it never folds).

use crate::softsat::soft_limit;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoftMix {
    /// Gain at the top of the knob (0 at the bottom, a quarter of it at the centre).
    pub gain_max: f32,
    pub ch_knee: f32,
    pub ch_limit: f32,
    pub sum_knee: f32,
    pub sum_limit: f32,
}

impl SoftMix {
    pub const fn new(
        gain_max: f32,
        ch_knee: f32,
        ch_limit: f32,
        sum_knee: f32,
        sum_limit: f32,
    ) -> Self {
        Self {
            gain_max,
            ch_knee,
            ch_limit,
            sum_knee,
            sum_limit,
        }
    }

    /// A level knob 0..10 as gain: `gain_max`·(k/10)², the kit's `squared` curve.
    #[inline]
    pub fn gain(&self, knob: f32) -> f32 {
        let t = knob.clamp(0.0, 10.0) / 10.0;
        self.gain_max * t * t
    }

    /// One channel at gain `g`.
    #[inline]
    pub fn channel(&self, x: f32, g: f32) -> f32 {
        soft_limit(x * g, self.ch_knee, self.ch_limit)
    }

    /// The channels at their gains, summed and limited.
    #[inline]
    pub fn mix<const N: usize>(&self, x: [f32; N], g: [f32; N]) -> f32 {
        let s: f32 = x.iter().zip(g).map(|(&v, g)| self.channel(v, g)).sum();
        soft_limit(s, self.sum_knee, self.sum_limit)
    }
}
