//! Triangle/square VCO with exponential 1 V/oct pitch, linear FM and hard sync, for
//! percussion voices (Kettle K2.2, D-061).
//!
//! Built on the band-limited core of `blosc` (polyBLEP/BLAMP corrections at every corner,
//! edge and sync reset). Run it at the voice's oversampled rate. Outputs are bipolar,
//! ±`OUT_PEAK_V` volts: the triangle, or a 50 % square.
//!
//! Pitch: `hz_from_volts` is exactly `C0_HZ * 2^v` (0 V = C0, the D-005 convention).
//! Linear FM adds `depth * FM_HZ_PER_V * mod_v` Hz to the exponential pitch, the same
//! deviation at every carrier pitch. It is not through-zero: a negative result stalls
//! the oscillator at 0 Hz (D-061, UNVERIFIED).

use crate::blep::PolyBlep4;
use crate::blosc::BlOsc;
use crate::osc::{PULSE_HIGH_V, PW_FULL_V, TRI_PEAK_V};

/// Output peak, volts (the original's VCO jacks are ±5 V [KV]).
pub const OUT_PEAK_V: f32 = 5.0;
/// C0, Hz: 0 V at the pitch input.
pub const C0_HZ: f32 = 16.351_598;
/// Linear-FM deviation at depth 1 per volt of modulator, Hz/V. At depth 1 a ±5 V
/// modulator swings the carrier by ±4 x 261.6 Hz (index 4 at C4 on both VCOs). D-061.
pub const FM_HZ_PER_V: f32 = 4.0 * 261.625_58 / OUT_PEAK_V;

/// Frequency for a 1 V/oct pitch voltage (0 V = C0).
#[inline]
pub fn hz_from_volts(v: f32) -> f32 {
    C0_HZ * libm::exp2f(v)
}

/// Carrier frequency under linear FM: `base_hz` plus `depth` (0..1) times the modulator
/// voltage times `FM_HZ_PER_V`; never below 0.
#[inline]
pub fn linear_fm_hz(base_hz: f32, mod_v: f32, depth: f32) -> f32 {
    (base_hz + depth * FM_HZ_PER_V * mod_v).max(0.0)
}

/// One triangle/square VCO.
#[derive(Clone, Debug)]
pub struct Vco {
    osc: BlOsc<PolyBlep4>,
}

impl Vco {
    /// `start_phase` in [0, 1).
    pub fn new(sample_rate: f32, start_phase: f32) -> Self {
        Self {
            osc: BlOsc::new(sample_rate, start_phase, 0.5 * PW_FULL_V),
        }
    }

    /// Output delay of the corrections, samples.
    pub const LATENCY: usize = BlOsc::<PolyBlep4>::LATENCY;

    /// Fraction of the last sample interval at which the phase wrapped, if it did: the
    /// sync input of another VCO.
    pub fn last_reset(&self) -> Option<f32> {
        self.osc.last_reset()
    }

    /// One sample at `f_hz`: the square if `square`, else the triangle, volts. `sync`
    /// resets the phase at that fraction of the interval (a master's `last_reset`).
    #[inline]
    pub fn step(&mut self, f_hz: f32, square: bool, sync: Option<f32>) -> f32 {
        let o = self.osc.step_sync(f_hz, 0.5 * PW_FULL_V, sync);
        if square {
            (o.pulse / PULSE_HIGH_V * 2.0 - 1.0) * OUT_PEAK_V
        } else {
            (o.tri / TRI_PEAK_V * 2.0 - 1.0) * OUT_PEAK_V
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f32 = 192_000.0; // 4x of 48 kHz

    /// Measured frequency from the phase wraps over `seconds`.
    fn measure_hz(f: f32, seconds: f32) -> f64 {
        let mut v = Vco::new(FS, 0.0);
        let n = (seconds * FS) as usize;
        let (mut first, mut last, mut count) = (None, 0.0f64, 0u32);
        for i in 0..n {
            v.step(f, false, None);
            if let Some(x) = v.last_reset() {
                let t = (i as f64 - 1.0 + f64::from(x)) / f64::from(FS);
                if first.is_none() {
                    first = Some(t);
                } else {
                    count += 1;
                }
                last = t;
            }
        }
        f64::from(count) / (last - first.unwrap())
    }

    #[test]
    fn tracks_one_volt_per_octave_over_six_octaves() {
        for oct in 1..=7 {
            let want = f64::from(C0_HZ) * 2f64.powi(oct);
            let got = measure_hz(hz_from_volts(oct as f32), 1.0);
            let cents = 1200.0 * (got / want).log2();
            assert!(
                cents.abs() < 5.0,
                "octave {oct}: {got} Hz vs {want}: {cents} cents"
            );
        }
    }

    #[test]
    fn fm_depth_zero_is_exactly_unmodulated() {
        let (mut a, mut b, mut m) = (Vco::new(FS, 0.0), Vco::new(FS, 0.0), Vco::new(FS, 0.3));
        let f = hz_from_volts(4.0);
        for _ in 0..48_000 {
            let mv = m.step(97.0, true, None);
            assert_eq!(
                a.step(f, false, None),
                b.step(linear_fm_hz(f, mv, 0.0), false, None)
            );
        }
    }

    #[test]
    fn fm_is_linear_and_not_through_zero() {
        assert_eq!(linear_fm_hz(200.0, 1.0, 0.5), 200.0 + 0.5 * FM_HZ_PER_V);
        assert_eq!(linear_fm_hz(200.0, -1.0, 0.5), 200.0 - 0.5 * FM_HZ_PER_V);
        assert_eq!(linear_fm_hz(100.0, -5.0, 1.0), 0.0);
    }

    #[test]
    fn outputs_are_bipolar_five_volts_and_centred() {
        for square in [false, true] {
            let mut v = Vco::new(FS, 0.0);
            let (mut lo, mut hi, mut sum) = (0.0f32, 0.0f32, 0.0f64);
            let n = 192_000;
            for _ in 0..n {
                let x = v.step(200.0, square, None);
                lo = lo.min(x);
                hi = hi.max(x);
                sum += f64::from(x);
            }
            assert!(
                (hi - 5.0).abs() < 0.3 && (lo + 5.0).abs() < 0.3,
                "{square}: {lo}..{hi}"
            );
            assert!(
                (sum / f64::from(n)).abs() < 0.02,
                "{square}: mean {}",
                sum / f64::from(n)
            );
        }
    }

    #[test]
    fn hard_sync_locks_the_slave_to_the_master_period() {
        let period = 480usize; // master at FS / 480 = 400 Hz
        let (mut m, mut s) = (Vco::new(FS, 0.0), Vco::new(FS, 0.37));
        let f1 = FS / period as f32;
        let mut out = vec![0.0f32; 20 * period];
        for o in out.iter_mut() {
            m.step(f1, true, None);
            *o = s.step(2.71 * f1, true, m.last_reset());
        }
        let worst = (10 * period..19 * period)
            .map(|n| (out[n] - out[n + period]).abs())
            .fold(0.0f32, f32::max);
        assert!(
            worst < 1e-2,
            "synced output not periodic at the master: {worst}"
        );
    }
}
