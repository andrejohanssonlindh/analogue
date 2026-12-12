//! Pitch quantizing (J9): a scale is a table of degrees in cents within one period
//! (1200 cents for an octave), ascending from 0. A voltage (1 V/oct) snaps to the
//! nearest degree above a root; ties go to the lower degree. The scales themselves
//! (equal divisions, just ratios) are the instrument's.

/// Cents per volt at 1 V/oct.
pub const CENTS_PER_V: f32 = 1200.0;

/// A scale: ascending degrees in cents from 0, within `period` cents.
#[derive(Clone, Copy, Debug)]
pub struct Scale<'a> {
    pub degrees: &'a [f32],
    pub period: f32,
}

impl<'a> Scale<'a> {
    pub const fn octave(degrees: &'a [f32]) -> Self {
        Self {
            degrees,
            period: 1200.0,
        }
    }

    /// `v` (volts, 1 V/oct) on the nearest degree above `root_v`.
    pub fn quantize(&self, v: f32, root_v: f32) -> f32 {
        if self.degrees.is_empty() {
            return v;
        }
        let x = (v - root_v) * CENTS_PER_V;
        let k = libm::floorf(x / self.period);
        let r = x - k * self.period;
        let mut best = self.degrees[0];
        let mut dist = (r - best).abs();
        for &d in &self.degrees[1..] {
            let e = (r - d).abs();
            if e < dist {
                best = d;
                dist = e;
            }
        }
        // The next period's first degree, for values near the top.
        let up = self.degrees[0] + self.period;
        if (up - r).abs() < dist {
            best = up;
        }
        root_v + (k * self.period + best) / CENTS_PER_V
    }
}

/// `n` equal divisions of the octave, as cents (`out` holds at least `n`).
pub fn equal(n: usize, out: &mut [f32]) -> &[f32] {
    for (i, c) in out.iter_mut().take(n).enumerate() {
        *c = 1200.0 * i as f32 / n as f32;
    }
    &out[..n]
}

/// Cents of a frequency ratio.
pub fn cents(ratio: f32) -> f32 {
    1200.0 * libm::log2f(ratio)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables() -> Vec<Vec<f32>> {
        let mut buf = [0.0; 12];
        let mut t = vec![equal(12, &mut buf).to_vec()];
        t.push(equal(8, &mut buf).to_vec());
        t.push(vec![0.0, 200.0, 400.0, 500.0, 700.0, 900.0, 1100.0]); // a major scale
        let ji = [
            1.0,
            9.0 / 8.0,
            5.0 / 4.0,
            4.0 / 3.0,
            3.0 / 2.0,
            5.0 / 3.0,
            15.0 / 8.0,
        ];
        t.push(ji.iter().map(|&r| cents(r)).collect());
        t
    }

    fn on_scale(t: &[f32], v: f32, root: f32) -> bool {
        let x = (v - root) * CENTS_PER_V;
        let r = x - 1200.0 * libm::floorf(x / 1200.0 + 1e-6);
        t.iter()
            .any(|&d| (r - d).abs() < 0.12 || (r - d - 1200.0).abs() < 0.12)
    }

    #[test]
    fn always_on_the_scale_idempotent_and_monotone() {
        for t in tables() {
            let s = Scale::octave(&t);
            for root in [0.0_f32, 0.25, -1.0] {
                let mut last = f32::NEG_INFINITY;
                for i in -2000..2000 {
                    let v = i as f32 * 0.003_1;
                    let q = s.quantize(v, root);
                    assert!(on_scale(&t, q, root), "{v} -> {q}");
                    assert!((s.quantize(q, root) - q).abs() < 1e-4, "idempotent at {v}");
                    assert!(q >= last - 1e-5, "monotone at {v}");
                    last = q;
                }
            }
        }
    }

    #[test]
    fn transpose_by_semitones_shifts() {
        let mut buf = [0.0; 12];
        let t = equal(12, &mut buf).to_vec();
        let s = Scale::octave(&t);
        for n in 0..12 {
            let st = n as f32 / 12.0;
            for i in 0..200 {
                let v = i as f32 * 0.011;
                assert!((s.quantize(v + st, 0.0) - (s.quantize(v, 0.0) + st)).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn ties_go_down_and_empty_passes_through() {
        let t = [0.0, 200.0];
        let s = Scale::octave(&t);
        assert!((s.quantize(100.0 / 1200.0, 0.0) - 0.0).abs() < 1e-6);
        assert!(
            (s.quantize(0.95, 0.0) - 1.0).abs() < 1e-6,
            "wraps to the next octave"
        );
        assert_eq!(Scale::octave(&[]).quantize(0.123, 0.0), 0.123);
    }
}
