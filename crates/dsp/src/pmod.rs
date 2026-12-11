//! Poly-mod (P8.3), per voice and at audio rate [SD431; SPEC §2.5; spec/routing.json; D-038].
//!
//! Sources (SD431, read for D-038), both summed as OTA output currents into the bus load
//! R4108 30 kΩ and buffered (U431, LM348 follower):
//! - OSC B: the waveforms switched on at OSC B enter the + input of a CA3280 with Id off
//!   (U428): saw through R4243 150 kΩ, pulse through R4251 200 kΩ, the shifted triangle
//!   through R4280 150 kΩ, into R4105 330 Ω. All on the same input, so (unlike the mixer)
//!   the pulse is not inverted, and saw and pulse are unipolar: they modulate one way.
//!   Iabc from PMOD OSC B AMT CV via R4107 3.32 kΩ.
//! - Filter envelope: the envelope through R445 22 kΩ into a CA3280 with Id active
//!   (R446 120 kΩ from +15 V, Id = 0.115 mA), − input R447 22 kΩ to ground (and the BAL
//!   trim). A linearised OTA, limited where the input current reaches Id: with D-031's
//!   provisional 5 V envelope peak that happens at about half the envelope.
//!   Iabc from PMOD FILT ENV AMT via R448 4.75 kΩ.
//! - Amounts: OTA gain linear in the knob CV, as the mixer [S2 2-9].
//! - Bus level: 6 V at amount 10 with the source at its reference level (OSC B triangle
//!   peak = 11 mV at the OTA; envelope at peak), routing.json / D-008, provisional. The
//!   bus is limited near the ±13 V swing of the OTA output and the LM348 (UNVERIFIED).
//! - Destinations (switches): FREQ A 301 kΩ (vs 100 kΩ), PW A 30.1 kΩ into the 52.3 kΩ PW
//!   summer, FILTER 54.9 kΩ (vs 100 kΩ, applied in `filter_cv`).

use crate::mixer::{DIV_150K, DIV_200K, tri_shift};
use crate::vca::{ENV_PEAK_V, sat};

const V_T: f32 = 0.0259;
/// OSC B reference input at the OTA (triangle peak, 5 V · 330 / 150 330).
pub const OSCB_REF_V: f32 = 5.0 * DIV_150K;
/// Bus volts at amount 10 with the source at its reference level (routing.json).
pub const PMOD_BUS_MAX_V: f32 = 6.0;
/// Swing limit of the bus (OTA output / LM348 on ±15 V), volts (UNVERIFIED).
pub const BUS_LIMIT_V: f32 = 13.0;
/// Envelope OTA: input resistor R445, Id through R446 120 kΩ from +15 V.
pub const ENV_R_IN: f32 = 22.0e3;
pub const ENV_ID_A: f32 = (15.0 - 1.2) / 120.0e3;
/// Depth gains (routing.json `poly_mod.dest`).
pub const PMOD_FREQ_A_GAIN: f32 = 100_000.0 / 301_000.0;
pub const PMOD_PW_A_GAIN: f32 = 52_300.0 / 30_100.0;

/// tanh(OSCB_REF_V / 2V_T) and sat(env_full_u()): the normalising denominators of
/// `bus_v`, as literals because libm is not `const` (test `denominators_match`).
const OSCB_TANH_REF: f32 = 0.208_773_91;
const ENV_SAT_FULL: f32 = 0.984_251_5;

/// OSC B waveform switches (the OSC B mixer switches also gate the poly-mod source).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OscBWaves {
    pub saw: bool,
    pub pulse: bool,
    pub tri: bool,
}

/// Envelope input current at full envelope over Id.
#[inline]
fn env_full_u() -> f32 {
    ENV_PEAK_V / ENV_R_IN / ENV_ID_A
}

/// Bus voltage from OSC B's chip outputs (volts), its switches and the PMOD OSC B amount
/// (0..10), and the filter envelope (0..1) with the PMOD FILT ENV amount (0..10).
#[inline]
pub fn bus_v(
    saw_v: f32,
    pulse_v: f32,
    tri_v: f32,
    w: OscBWaves,
    osc_b_amt: f32,
    env: f32,
    env_amt: f32,
) -> f32 {
    let mut vin = 0.0;
    if w.saw {
        vin += saw_v * DIV_150K;
    }
    if w.pulse {
        vin += pulse_v * DIV_200K;
    }
    if w.tri {
        vin += tri_shift(tri_v) * DIV_150K;
    }
    let osc = libm::tanhf(vin * (0.5 / V_T)) * (1.0 / OSCB_TANH_REF);
    let e = sat(env * env_full_u()) * (1.0 / ENV_SAT_FULL);
    let v = PMOD_BUS_MAX_V
        * (osc_b_amt.clamp(0.0, 10.0) / 10.0 * osc + env_amt.clamp(0.0, 10.0) / 10.0 * e);
    BUS_LIMIT_V * limit(v / BUS_LIMIT_V)
}

/// Swing limit: u / (1 + u^8)^(1/8), within 0.05 % of linear below 0.5 (a sharper knee
/// than the OTA current limit: an op-amp output stage).
#[inline]
fn limit(u: f32) -> f32 {
    let u2 = u * u;
    let u8 = (u2 * u2) * (u2 * u2);
    u / libm::sqrtf(libm::sqrtf(libm::sqrtf(1.0 + u8)))
}

/// Destination switches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dest {
    pub freq_a: bool,
    pub pw_a: bool,
    pub filter: bool,
}

/// What the poly-mod adds at each destination.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Routed {
    /// Octaves added to OSC A.
    pub freq_a_oct: f32,
    /// Volts added at OSC A's PWM input (0-5 V = 0-100 %).
    pub pw_a_v: f32,
    /// Bus value for `filter_cv::FilterCvIn::pmod` (1.0 = 6 V).
    pub filter_bus: f32,
}

#[inline]
pub fn route(v: f32, d: Dest) -> Routed {
    Routed {
        freq_a_oct: if d.freq_a { v * PMOD_FREQ_A_GAIN } else { 0.0 },
        pw_a_v: if d.pw_a { v * PMOD_PW_A_GAIN } else { 0.0 },
        filter_bus: if d.filter { v / PMOD_BUS_MAX_V } else { 0.0 },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denominators_match() {
        let r = libm::tanhf(OSCB_REF_V / (2.0 * V_T));
        assert!((OSCB_TANH_REF / r - 1.0).abs() < 1e-6, "{r}");
        let e = sat(env_full_u());
        assert!((ENV_SAT_FULL / e - 1.0).abs() < 1e-6, "{e}");
        for u in [0.0f32, 0.3, 0.5, 0.9, 1.0, 1.5, 4.0] {
            let want = u / libm::powf(1.0 + u.powi(8), 0.125);
            assert!((limit(u) - want).abs() <= 1e-6 * want.max(1e-3), "{u}");
        }
    }
    use crate::filter_cv::{FilterCvIn, PMOD_FILTER_GAIN, filter_cv};
    use crate::osc::{PULSE_HIGH_V, SAW_PEAK_V, TRI_PEAK_V};

    const TRI: OscBWaves = OscBWaves {
        saw: false,
        pulse: false,
        tri: true,
    };
    const SAW: OscBWaves = OscBWaves {
        saw: true,
        pulse: false,
        tri: false,
    };
    const PUL: OscBWaves = OscBWaves {
        saw: false,
        pulse: true,
        tri: false,
    };

    /// Reference levels: OSC B triangle peak at amount 10 = ±6 V; envelope peak at amount
    /// 10 = 6 V; no switch on = no OSC B modulation [SPEC §2.5]; amounts linear.
    #[test]
    fn source_levels() {
        let b = |s, p, t, w, a| bus_v(s, p, t, w, a, 0.0, 0.0);
        assert!((b(0.0, 0.0, TRI_PEAK_V, TRI, 10.0) - 6.0).abs() < 0.01);
        assert!((b(0.0, 0.0, 0.0, TRI, 10.0) + 6.0).abs() < 0.01);
        assert_eq!(
            b(
                SAW_PEAK_V,
                PULSE_HIGH_V,
                TRI_PEAK_V,
                OscBWaves::default(),
                10.0
            ),
            0.0
        );
        assert!((bus_v(0.0, 0.0, 0.0, TRI, 0.0, 1.0, 10.0) - 6.0).abs() < 0.01);
        let half = b(0.0, 0.0, TRI_PEAK_V, TRI, 5.0);
        assert!((half - 3.0).abs() < 0.01, "{half}");
    }

    /// Saw and pulse are unipolar and not inverted: 0 at their low level, positive high,
    /// about 2x the triangle peak before the OTA's compression (22 mV vs 11 mV).
    #[test]
    fn saw_and_pulse_one_way() {
        let b = |s, p, w| bus_v(s, p, 0.0, w, 10.0, 0.0, 0.0);
        assert_eq!(b(0.0, 0.0, SAW), 0.0);
        let saw = b(SAW_PEAK_V, 0.0, SAW);
        let pul = b(0.0, PULSE_HIGH_V, PUL);
        // 22 mV through tanh: 1.917x the triangle reference = 11.50 V, then the swing
        // limit: 11.05 V.
        assert!((saw - 11.05).abs() < 0.05, "{saw}");
        assert!(pul > 11.0 && (pul - saw).abs() < 0.2, "{pul}");
    }

    /// Envelope path: linearised OTA, limited at Id. With the 5 V envelope peak (D-031) the
    /// input current at peak is 1.98 Id, so half the envelope already gives 85 % of the
    /// full bus level.
    #[test]
    fn envelope_limits_at_id() {
        assert!((env_full_u() - 1.976).abs() < 0.01, "{}", env_full_u());
        let e = |x| bus_v(0.0, 0.0, 0.0, TRI, 0.0, x, 10.0);
        assert!((e(0.5) / e(1.0) - 0.85).abs() < 0.01, "{}", e(0.5) / e(1.0));
        assert!(
            (e(0.1) / e(1.0) - 0.201).abs() < 0.005,
            "{}",
            e(0.1) / e(1.0)
        );
        assert_eq!(e(0.0), 0.0);
    }

    /// Bus swing limited near 13 V (all OSC B waves high, both amounts 10).
    #[test]
    fn bus_is_bounded() {
        let all = OscBWaves {
            saw: true,
            pulse: true,
            tri: true,
        };
        let v = bus_v(SAW_PEAK_V, PULSE_HIGH_V, TRI_PEAK_V, all, 10.0, 1.0, 10.0);
        assert!(v < BUS_LIMIT_V && v > 12.0, "{v}");
    }

    /// Routing per routing.json: at 6 V, FREQ A 1.993 oct, FILTER 10.929 oct, PW A 208.5 %.
    #[test]
    fn routing_depths() {
        let all = Dest {
            freq_a: true,
            pw_a: true,
            filter: true,
        };
        let r = route(6.0, all);
        assert!((r.freq_a_oct - 1.993).abs() < 1e-3, "{}", r.freq_a_oct);
        assert!((r.pw_a_v / 5.0 * 100.0 - 208.5).abs() < 0.1, "{}", r.pw_a_v);
        let base = FilterCvIn::default();
        let d = filter_cv(&FilterCvIn {
            pmod: r.filter_bus,
            ..base
        }) - filter_cv(&base);
        assert!(
            (d - 10.929).abs() < 5e-3 && (PMOD_FILTER_GAIN * 6.0 - d).abs() < 1e-3,
            "{d}"
        );
        assert_eq!(route(6.0, Dest::default()), Routed::default());
    }
}
