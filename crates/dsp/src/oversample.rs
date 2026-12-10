//! Polyphase halfband oversampling, 2x and 4x (two cascaded halfband stages).
//!
//! A halfband FIR `h` of length 4K-1 has centre tap 0.5 and zeros at every other
//! offset from the centre, so in polyphase form one branch is the 2K "side" taps and
//! the other a pure delay:
//!
//! - up (gain 2):  y[2n] = sum_j 2 h[2j] x[n-j],   y[2n+1] = x[n-(K-1)]
//! - down:         y[n]  = sum_j h[2j] v[2n-2j] + 0.5 v[2n-2K+1]
//!
//! Coefficients come from `tools/design_halfband.py` (stage 1: 55 taps at 2x, stage 2:
//! 19 taps at 4x). Fixed-size state only: no allocation after construction.

use crate::halfband_coefs::{STAGE1, STAGE2};

/// Longest side-tap array a stage may use.
const MAX_SIDE: usize = 32;

/// Oversampling factor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Factor {
    X1,
    X2,
    X4,
}

impl Factor {
    pub fn ratio(self) -> usize {
        match self {
            Factor::X1 => 1,
            Factor::X2 => 2,
            Factor::X4 => 4,
        }
    }
}

/// History of the last `MAX_SIDE` samples, stored twice so the newest `n` are always
/// one contiguous slice (newest first).
#[derive(Clone)]
struct History {
    buf: [f32; 2 * MAX_SIDE],
    idx: usize,
}

impl History {
    const fn new() -> Self {
        Self {
            buf: [0.0; 2 * MAX_SIDE],
            idx: 0,
        }
    }

    #[inline]
    fn push(&mut self, x: f32) {
        self.idx = if self.idx == 0 {
            MAX_SIDE - 1
        } else {
            self.idx - 1
        };
        self.buf[self.idx] = x;
        self.buf[self.idx + MAX_SIDE] = x;
    }

    /// The newest `n` samples, newest first: `recent(n)[j]` is x[now - j].
    #[inline]
    fn recent(&self, n: usize) -> &[f32] {
        &self.buf[self.idx..self.idx + n]
    }
}

#[inline]
fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// One 2x interpolation stage.
#[derive(Clone)]
struct UpStage {
    side: &'static [f32],
    hist: History,
}

impl UpStage {
    const fn new(side: &'static [f32]) -> Self {
        Self {
            side,
            hist: History::new(),
        }
    }

    /// One input sample in, two output samples out (in time order).
    #[inline]
    fn push(&mut self, x: f32) -> (f32, f32) {
        self.hist.push(x);
        let w = self.hist.recent(self.side.len());
        let k = self.side.len() / 2;
        (2.0 * dot(w, self.side), w[k - 1])
    }
}

/// One 2x decimation stage.
#[derive(Clone)]
struct DownStage {
    side: &'static [f32],
    even: History,
    odd: History,
}

impl DownStage {
    const fn new(side: &'static [f32]) -> Self {
        Self {
            side,
            even: History::new(),
            odd: History::new(),
        }
    }

    /// Two input samples in (in time order), one output sample out.
    #[inline]
    fn push(&mut self, v0: f32, v1: f32) -> f32 {
        let k = self.side.len() / 2;
        self.even.push(v0);
        // Before this pair's odd sample is pushed, odd.recent(k)[k - 1] is the odd
        // sample K pairs back: v[2n - 2K + 1].
        let y = dot(self.even.recent(self.side.len()), self.side) + 0.5 * self.odd.recent(k)[k - 1];
        self.odd.push(v1);
        y
    }
}

/// 1x/2x/4x up- and downsampler pair for one channel. `upsample` and `downsample` keep
/// separate state, so a block can be upsampled, processed and downsampled in turn.
#[derive(Clone)]
pub struct Oversampler {
    factor: Factor,
    up1: UpStage,
    up2: UpStage,
    down1: DownStage,
    down2: DownStage,
}

impl Oversampler {
    pub fn new(factor: Factor) -> Self {
        Self {
            factor,
            up1: UpStage::new(&STAGE1),
            up2: UpStage::new(&STAGE2),
            down1: DownStage::new(&STAGE1),
            down2: DownStage::new(&STAGE2),
        }
    }

    pub fn factor(&self) -> Factor {
        self.factor
    }

    /// Clears all filter state.
    pub fn reset(&mut self) {
        *self = Self::new(self.factor);
    }

    /// Group delay of `upsample`, in base-rate samples.
    pub fn up_latency(&self) -> f32 {
        let s1 = (STAGE1.len() - 1) as f32 / 2.0; // 2K-1 samples at 2x
        let s2 = (STAGE2.len() - 1) as f32 / 4.0; // 2K-1 samples at 4x
        match self.factor {
            Factor::X1 => 0.0,
            Factor::X2 => s1,
            Factor::X4 => s1 + s2,
        }
    }

    /// Group delay of `downsample`, in base-rate samples (equal to `up_latency`).
    pub fn down_latency(&self) -> f32 {
        self.up_latency()
    }

    /// Up then down, in base-rate samples.
    pub fn latency(&self) -> f32 {
        self.up_latency() + self.down_latency()
    }

    /// Writes `input.len() * ratio` samples to `output` (processes as many input
    /// samples as fit).
    pub fn upsample(&mut self, input: &[f32], output: &mut [f32]) {
        match self.factor {
            Factor::X1 => {
                let n = input.len().min(output.len());
                output[..n].copy_from_slice(&input[..n]);
            }
            Factor::X2 => {
                for (x, o) in input.iter().zip(output.as_chunks_mut::<2>().0) {
                    let (a, b) = self.up1.push(*x);
                    o[0] = a;
                    o[1] = b;
                }
            }
            Factor::X4 => {
                for (x, o) in input.iter().zip(output.as_chunks_mut::<4>().0) {
                    let (a, b) = self.up1.push(*x);
                    let (a0, a1) = self.up2.push(a);
                    let (b0, b1) = self.up2.push(b);
                    o[0] = a0;
                    o[1] = a1;
                    o[2] = b0;
                    o[3] = b1;
                }
            }
        }
    }

    /// Writes `input.len() / ratio` samples to `output` (processes as many as fit).
    pub fn downsample(&mut self, input: &[f32], output: &mut [f32]) {
        match self.factor {
            Factor::X1 => {
                let n = input.len().min(output.len());
                output[..n].copy_from_slice(&input[..n]);
            }
            Factor::X2 => {
                for (v, o) in input.as_chunks::<2>().0.iter().zip(output.iter_mut()) {
                    *o = self.down1.push(v[0], v[1]);
                }
            }
            Factor::X4 => {
                for (v, o) in input.as_chunks::<4>().0.iter().zip(output.iter_mut()) {
                    let u0 = self.down2.push(v[0], v[1]);
                    let u1 = self.down2.push(v[2], v[3]);
                    *o = self.down1.push(u0, u1);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coefficients_are_a_unit_dc_halfband() {
        for side in [&STAGE1[..], &STAGE2[..]] {
            assert!(side.len() <= MAX_SIDE && side.len() % 2 == 0);
            // Sum of all taps = side taps + 0.5 centre = 1 (unit DC gain).
            let sum: f32 = side.iter().sum::<f32>() + 0.5;
            assert!((sum - 1.0).abs() < 1e-5, "{sum}");
            // Linear phase: symmetric.
            for j in 0..side.len() / 2 {
                assert_eq!(side[j], side[side.len() - 1 - j]);
            }
        }
    }

    fn settle(f: Factor) -> (Vec<f32>, Vec<f32>) {
        let r = f.ratio();
        let mut os = Oversampler::new(f);
        let input = vec![0.25f32; 256];
        let mut up = vec![0.0; 256 * r];
        os.upsample(&input, &mut up);
        let mut down = vec![0.0; 256];
        os.downsample(&up, &mut down);
        (up, down)
    }

    #[test]
    fn dc_passes_with_unit_gain() {
        for f in [Factor::X1, Factor::X2, Factor::X4] {
            let (up, down) = settle(f);
            for &v in &up[up.len() / 2..] {
                assert!((v - 0.25).abs() < 1e-5, "{f:?} up {v}");
            }
            for &v in &down[128..] {
                assert!((v - 0.25).abs() < 1e-5, "{f:?} down {v}");
            }
        }
    }

    #[test]
    fn round_trip_is_a_pure_delay_in_the_passband() {
        // A 1 kHz sine at 48 kHz through up and down equals the input delayed by
        // latency() base samples.
        let sr = 48_000.0f64;
        for f in [Factor::X1, Factor::X2, Factor::X4] {
            let mut os = Oversampler::new(f);
            let n = 4096;
            let x: Vec<f32> = (0..n)
                .map(|i| (2.0 * core::f64::consts::PI * 1000.0 * i as f64 / sr).sin() as f32)
                .collect();
            let mut up = vec![0.0; n * f.ratio()];
            os.upsample(&x, &mut up);
            let mut y = vec![0.0; n];
            os.downsample(&up, &mut y);
            let d = os.latency() as f64;
            let mut worst = 0.0f64;
            for (i, &yi) in y.iter().enumerate().skip(200) {
                let expect = (2.0 * core::f64::consts::PI * 1000.0 * (i as f64 - d) / sr).sin();
                worst = worst.max((yi as f64 - expect).abs());
            }
            assert!(worst < 1e-4, "{f:?}: worst {worst:e}, latency {d}");
        }
    }

    #[test]
    fn latencies() {
        assert_eq!(Oversampler::new(Factor::X1).latency(), 0.0);
        assert_eq!(Oversampler::new(Factor::X2).latency(), 27.0);
        assert_eq!(Oversampler::new(Factor::X4).latency(), 31.5);
    }

    #[test]
    fn block_splitting_does_not_change_output() {
        for f in [Factor::X2, Factor::X4] {
            let r = f.ratio();
            let x: Vec<f32> = (0..300)
                .map(|i| ((i * 7919) % 101) as f32 / 50.0 - 1.0)
                .collect();
            let mut a = Oversampler::new(f);
            let mut whole = vec![0.0; 300 * r];
            a.upsample(&x, &mut whole);
            let mut b = Oversampler::new(f);
            let mut parts = vec![0.0; 300 * r];
            let (mut i, mut len) = (0, 1);
            while i < 300 {
                let n = len.min(300 - i);
                b.upsample(&x[i..i + n], &mut parts[i * r..(i + n) * r]);
                i += n;
                len = len % 64 + 13;
            }
            assert_eq!(whole, parts, "{f:?}");
        }
    }

    #[test]
    fn reset_clears_state() {
        let mut os = Oversampler::new(Factor::X4);
        let mut out = [0.0f32; 64];
        os.upsample(&[1.0; 16], &mut out);
        os.reset();
        os.upsample(&[0.0; 16], &mut out);
        assert!(out.iter().all(|&v| v == 0.0));
    }
}
