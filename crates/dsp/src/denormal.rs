//! Denormal (subnormal) protection for recursive DSP state.
//!
//! A decaying recursive filter fed silence drifts into the f32 subnormal range
//! (below 1.18e-38), where x86 arithmetic is many times slower, and the update
//! `y += c * (x - y)` can stall there for ever once `c * y` underflows. WebAssembly
//! requires IEEE subnormals (no flush-to-zero mode), so this affects the browser
//! build too. Two protections are offered; the engine's choice and the benchmark
//! behind it are in DECISIONS.md D-004.

/// Magnitude for offset injection: about -360 dBFS, far below any audible level, and
/// about 1e20 times the smallest normal f32, so state fed with it stays normal.
pub const OFFSET: f32 = 1e-18;

/// `flush` sets values smaller than this in magnitude to exactly zero (-400 dBFS).
pub const FLUSH_BELOW: f32 = 1e-20;

/// Returns 0 for |x| < FLUSH_BELOW (and for subnormals), else x.
#[inline(always)]
pub fn flush(x: f32) -> f32 {
    if libm::fabsf(x) < FLUSH_BELOW { 0.0 } else { x }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Linear 4-pole cascade with global feedback (a resonant ladder-like filter),
    /// fed an impulse then silence for `n` samples. Returns the count of subnormal
    /// state values seen.
    fn subnormals_in_decay(n: usize, protect: fn(f32) -> f32, inject: f32) -> usize {
        let c = 0.05f32;
        let k = 3.5f32;
        let mut s = [0.0f32; 4];
        let mut count = 0;
        for i in 0..n {
            let x = if i == 0 { 1.0 } else { 0.0 };
            let mut u = x - k * s[3] + inject;
            for st in s.iter_mut() {
                *st = protect(*st + c * (u - *st));
                u = *st;
            }
            count += s.iter().filter(|v| v.is_subnormal()).count();
        }
        count
    }

    #[test]
    fn unprotected_decay_reaches_subnormals() {
        assert!(subnormals_in_decay(200_000, |x| x, 0.0) > 1000);
    }

    #[test]
    fn flush_prevents_subnormals() {
        assert_eq!(subnormals_in_decay(200_000, flush, 0.0), 0);
    }

    #[test]
    fn offset_injection_prevents_subnormals() {
        assert_eq!(subnormals_in_decay(200_000, |x| x, OFFSET), 0);
    }

    #[test]
    fn flush_keeps_audio_values() {
        assert_eq!(flush(1e-10), 1e-10);
        assert_eq!(flush(-0.5), -0.5);
        assert_eq!(flush(1e-21), 0.0);
        assert_eq!(flush(f32::MIN_POSITIVE / 2.0), 0.0);
    }
}
