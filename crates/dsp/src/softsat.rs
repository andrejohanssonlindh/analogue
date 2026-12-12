//! Soft saturation of a summed signal before a filter input (D-061).
//!
//! `saturate(x, limit) = limit * tanh(x / limit)`: linear for small signals, bounded by
//! ±`limit`. The sources say only that mixer levels at maximum "mildly" saturate the
//! filter (D-061); `MIXER_LIMIT_V` is chosen so that one full-level ±5 V source loses about
//! 9 % of its peak and all three together stay below 9 V (D-061, UNVERIFIED).

/// Saturation limit of the percussion mixer, volts (D-061).
pub const MIXER_LIMIT_V: f32 = 9.0;

/// `limit * tanh(x / limit)`.
#[inline]
pub fn saturate(x: f32, limit: f32) -> f32 {
    limit * libm::tanhf(x / limit)
}

/// Identity up to `knee`, then a tanh bend toward `limit` (never past it), with slope 1
/// at the knee: an output stage that leaves normal levels untouched (D-068).
#[inline]
pub fn soft_limit(x: f32, knee: f32, limit: f32) -> f32 {
    let a = x.abs();
    if a <= knee {
        return x;
    }
    let r = limit - knee;
    (knee + r * libm::tanhf((a - knee) / r)).copysign(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soft_limit_is_exact_below_the_knee_smooth_and_bounded() {
        let f = |x| soft_limit(x, 0.9, 1.0);
        for i in -900..=900 {
            let x = i as f32 * 0.001;
            assert_eq!(f(x), x);
        }
        // Slope 1 just past the knee, monotonic, never past the limit, odd.
        assert!(((f(0.901) - f(0.9)) / 0.001 - 1.0).abs() < 0.01);
        let mut prev = f(-100.0);
        for i in -2000..=2000 {
            let y = f(i as f32 * 0.01);
            assert!(y >= prev && y.abs() <= 1.0, "{i}");
            prev = y;
        }
        assert_eq!(f(-1.3), -f(1.3));
        assert!(f(1.3) > 0.99 && f(f32::INFINITY) == 1.0);
    }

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
