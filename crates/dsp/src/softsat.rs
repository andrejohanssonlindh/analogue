//! Soft saturation of a summed signal before a filter input (Kettle mixer, K2.2, D-061).
//!
//! `saturate(x, limit) = limit * tanh(x / limit)`: linear for small signals, bounded by
//! ±`limit`. The sources say only that mixer levels at maximum "mildly" saturate the
//! filter [KS]; `MIXER_LIMIT_V` is chosen so that one full-level ±5 V source loses about
//! 9 % of its peak and all three together stay below 9 V (D-061, UNVERIFIED).

/// Saturation limit of the percussion mixer, volts (D-061).
pub const MIXER_LIMIT_V: f32 = 9.0;

/// `limit * tanh(x / limit)`.
#[inline]
pub fn saturate(x: f32, limit: f32) -> f32 {
    limit * libm::tanhf(x / limit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_for_small_signals_mild_at_full_level_and_bounded() {
        let s = |x| saturate(x, MIXER_LIMIT_V);
        assert!((s(1.0) - 1.0).abs() < 0.005);
        let one = s(5.0) / 5.0;
        assert!((0.88..0.93).contains(&one), "one full source keeps {one}");
        assert!(s(15.0) < MIXER_LIMIT_V && s(-15.0) > -MIXER_LIMIT_V);
        assert_eq!(s(-3.0), -s(3.0));
        let mut prev = s(-20.0);
        for i in -199..=200 {
            let y = s(i as f32 * 0.1);
            assert!(y > prev);
            prev = y;
        }
    }
}
