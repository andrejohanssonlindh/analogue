//! Fast approximations of `exp2`, `tanh` and `tan`, each with a measured maximum
//! error (`crates/dsp/examples/fastmath_errors.rs`, table in reports/fastmath.json,
//! bounds checked by tests/python/test_p3_fastmath.py). Where an approximation's
//! error would show up in a metric, use the exact `libm` function instead.

const LOG2_E: f32 = core::f32::consts::LOG2_E;

/// 2^x. Relative error below 3e-7 for x in [-126, 126]; inputs are clamped to that
/// range (so the result is always a normal, finite f32).
#[inline]
// The first polynomial coefficient is a fitted value close to, but deliberately not
// equal to, ln 2.
#[allow(clippy::approx_constant)]
pub fn exp2(x: f32) -> f32 {
    let x = x.clamp(-126.0, 126.0);
    // Round to nearest integer without a float-to-int conversion: adding 1.5 * 2^23
    // leaves the integer part in the low mantissa bits.
    const MAGIC: f32 = 12_582_912.0;
    let shifted = x + MAGIC;
    let xi = shifted - MAGIC;
    let i = shifted.to_bits().wrapping_sub(MAGIC.to_bits()) as i32;
    let f = x - xi; // in [-0.5, 0.5]
    // Degree-5 polynomial for 2^f on [-0.5, 0.5], p(0) = 1, fitted for minimum
    // relative error (max 9.1e-8 in f64 arithmetic).
    let p = 1.0
        + f * (0.693_147
            + f * (0.240_222_42 + f * (0.055_507_336 + f * (0.009_671_513 + f * 0.001_326_472_4))));
    f32::from_bits(((i + 127) as u32) << 23) * p
}

/// e^x via `exp2`. Relative error below 5e-6 for x in [-87, 87]: the f32 rounding of
/// x * log2(e) adds about 4e-8 * |x| to `exp2`'s error (measured 3.9e-6 at x = -86).
#[inline]
pub fn exp(x: f32) -> f32 {
    exp2(x * LOG2_E)
}

/// tanh(x). Absolute error below 1e-6 everywhere; relative error below 1e-6 for
/// |x| < 1/16, where the odd series keeps small-signal gain exact.
#[inline]
pub fn tanh(x: f32) -> f32 {
    let a = libm::fabsf(x);
    if a < 0.0625 {
        let x2 = x * x;
        return x * (1.0 + x2 * (-1.0 / 3.0 + x2 * (2.0 / 15.0)));
    }
    // tanh|x| = (1 - t) / (1 + t), t = e^(-2|x|) in (0, 1]: no overflow.
    let t = exp2(-2.0 * LOG2_E * a);
    let r = (1.0 - t) / (1.0 + t);
    if x < 0.0 { -r } else { r }
}

/// tanh(x) without exp or branches (P5.9a): Pade [9/8] approximant on x clamped to
/// +-6.297 (where it reaches 1). Absolute error below 6.8e-6 everywhere and below 1e-6
/// for |x| < 5; the odd series is exact to x^17 near 0, so small-signal gain is exact.
/// One division; suited to SIMD.
#[inline]
pub fn tanh_pade(x: f32) -> f32 {
    let x = x.clamp(-6.297, 6.297);
    let x2 = x * x;
    let num = x * (34_459_425.0 + x2 * (4_729_725.0 + x2 * (135_135.0 + x2 * (990.0 + x2))));
    let den = 34_459_425.0 + x2 * (16_216_200.0 + x2 * (945_945.0 + x2 * (13_860.0 + 45.0 * x2)));
    (num / den).clamp(-1.0, 1.0)
}

/// tan(x) for |x| <= 1.5 (bilinear prewarp of cutoffs up to 0.477 x sample rate):
/// relative error below 2e-6 there (1.374e-6 over every f32, largest near 1.5). Padé [7/6]
/// approximant; inputs are clamped to [-1.5, 1.5].
#[inline]
pub fn tan(x: f32) -> f32 {
    let x = x.clamp(-1.5, 1.5);
    let x2 = x * x;
    let num = x * (135_135.0 + x2 * (-17_325.0 + x2 * (378.0 - x2)));
    let den = 135_135.0 + x2 * (-62_370.0 + x2 * (3_150.0 - 28.0 * x2));
    num / den
}

#[cfg(test)]
mod tests {
    #[test]
    fn tanh_pade_accuracy() {
        let mut worst = 0.0f64;
        let mut worst_small = 0.0f64;
        for i in -200_000..=200_000 {
            let x = i as f32 * 5.0e-5;
            let e = (super::tanh_pade(x) as f64 - (x as f64).tanh()).abs();
            worst = worst.max(e);
            if x.abs() < 0.01 && x != 0.0 {
                worst_small = worst_small.max(e / (x as f64).abs());
            }
        }
        assert!(worst < 7.0e-6, "{worst}");
        assert!(worst_small < 1.0e-6, "{worst_small}");
        assert_eq!(super::tanh_pade(1.0e9), 1.0);
        assert_eq!(super::tanh_pade(-1.0e9), -1.0);
    }

    use super::*;

    #[test]
    fn exp2_exact_at_integers_and_continuous() {
        for i in -126..=126 {
            let v = exp2(i as f32);
            let e = libm::exp2(i as f64);
            assert!(((v as f64) / e - 1.0).abs() < 3e-7, "2^{i}");
        }
        // Across an integer boundary the value does not jump.
        let below = exp2(3.0 - 1e-6);
        let at = exp2(3.0);
        assert!((at - below).abs() / at < 1e-5);
        assert!(exp2(1000.0).is_finite() && exp2(-1000.0) > 0.0);
    }

    #[test]
    fn tanh_is_odd_bounded_and_saturates() {
        for i in -2000..=2000 {
            let x = i as f32 / 100.0;
            let y = tanh(x);
            assert_eq!(y, -tanh(-x));
            assert!(y.abs() <= 1.0);
            assert!((y as f64 - libm::tanh(x as f64)).abs() < 1e-6, "x {x}");
        }
        assert_eq!(tanh(0.0), 0.0);
        assert_eq!(tanh(f32::MAX), 1.0);
        assert_eq!(tanh(f32::INFINITY), 1.0);
    }

    #[test]
    fn tanh_small_signal_gain() {
        for &x in &[1e-8f32, 1e-5, 1e-3, 0.03, 0.0624] {
            let r = tanh(x) as f64 / libm::tanh(x as f64);
            assert!((r - 1.0).abs() < 1e-6, "x {x}: ratio {r}");
        }
    }

    #[test]
    fn tan_matches_on_prewarp_range() {
        for i in 1..=1500 {
            let x = i as f32 / 1000.0;
            let r = tan(x) as f64 / libm::tan(x as f64);
            assert!((r - 1.0).abs() < 2e-6, "x {x}: ratio {r}");
        }
        assert_eq!(tan(0.0), 0.0);
        assert_eq!(tan(-0.5), -tan(0.5));
    }
}
