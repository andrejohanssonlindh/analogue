//! Wheel-mod (P8.2) [SD354; SPEC §2.5; spec/routing.json; D-037].
//!
//! Signal path (SD354, rev 3.2):
//! - Source mix: the LFO (P8.1, at R3140 330 Ω) and the wheel noise (P7.2, through R3119
//!   20 kΩ into R3120 330 Ω) each drive a CA3280 with Id off (U378 halves). One CV, W MOD
//!   SRC MIX (0-10 V from the DAC), sets both control currents in opposite directions:
//!   - noise: PNP Q307, base grounded, emitter from the CV through R3116 8.2 kΩ:
//!     I = (CV − V_EB) / 8.2 kΩ, so 0 below 0.6 V and 1.15 mA at 10 V;
//!   - LFO: PNP Q308, base at the CV, emitter fed from +15 V by R3128 10 kΩ with R3130
//!     20 kΩ to ground: I = (15 − 1.5·(CV + V_EB)) / 10 kΩ, so 1.41 mA at 0 V and 0 from
//!     9.4 V.
//! - The two OTA output currents sum into R3113 10 kΩ, then R3172 75 kΩ into R3173 330 Ω
//!   at the MOD wheel VCA (another 3280, Id off), whose current follows the wheel
//!   linearly (D-012), then the W-MOD buffer.
//! - Destinations (4016 switches into the master summers, all voices alike): FREQ A,
//!   FREQ B (182 kΩ vs 100 kΩ), FILTER (13.3 kΩ), PW A, PW B (15 kΩ, then the 0.523 PW stage).
//!
//! Units: `bus` is the W-MOD buffer voltage over `WMOD_BUS_MAX_V` (0.55 V, D-008), so the
//! LFO triangle at its peak, source mix 0 and full wheel is 1.0. Depths come from
//! spec/routing.json (tests/python/test_p8_wmod.py checks the constants).

use crate::filter_cv::WMOD_BUS_MAX_V;

/// Thermal voltage and emitter-base drop (textbook values, as D-031).
const V_T: f32 = 0.0259;
const V_EB: f32 = 0.6;
/// LFO node volts per LFO unit (triangle peak): 5 V · 330 / 160 330 (lfo.rs).
pub const LFO_UNIT_V: f32 = 5.0 * 330.0 / 160_330.0;
/// Wheel noise into the noise OTA: R3119 20 kΩ into R3120 330 Ω.
pub const NOISE_DIV: f32 = 330.0 / 20_330.0;
/// Placeholder (D-037): RMS of the noise at its OTA input equals the LFO triangle's RMS at
/// its OTA input (the 5837's output level is not in the scans).
pub const NOISE_IN_RMS_V: f32 = LFO_UNIT_V * 0.577_350_3;
/// Summing load R3113 and the attenuator into the wheel VCA (R3172 / R3173).
const R_SUM: f32 = 10.0e3;
const WHEEL_DIV: f32 = 330.0 / 75_330.0;

/// Depth gains (routing.json `wheel_mod.dest`): octaves (or summer volts) per bus volt.
pub const WMOD_FREQ_A_GAIN: f32 = 100.0 / 182.0;
pub const WMOD_FREQ_B_GAIN: f32 = 100.0 / 182.0;
pub const WMOD_PW_GAIN: f32 = 100.0 / 15.0;
/// Voice-board PW stage (R4163 100 kΩ / R4162 52.3 kΩ), PW at the chip per summer volt.
pub const PW_STAGE_GAIN: f32 = 0.523;

#[inline]
fn softplus(x: f32) -> f32 {
    if x > 20.0 * V_T {
        x
    } else {
        V_T * libm::log1pf(libm::expf(x / V_T))
    }
}

/// Control currents (amps) of the LFO and noise OTAs for the SOURCE MIX knob 0..10
/// (CV in volts = knob).
#[inline]
pub fn source_currents(knob: f32) -> (f32, f32) {
    let cv = knob.clamp(0.0, 10.0);
    let i_lfo = softplus(15.0 - 1.5 * (cv + V_EB)) / R_SUM;
    let i_noise = softplus(cv - V_EB) / 8.2e3;
    (i_lfo, i_noise)
}

/// OTA (Id off) output current for input `v` volts and control current `i`.
#[inline]
fn ota(v: f32, i: f32) -> f32 {
    i * libm::tanhf(v / (2.0 * V_T))
}

/// Wheel VCA output for its node voltage (before the 75 k / 330 attenuator), unscaled.
#[inline]
fn wheel_vca(v_node: f32, wheel: f32) -> f32 {
    wheel.clamp(0.0, 1.0) * libm::tanhf(v_node * WHEEL_DIV / (2.0 * V_T))
}

/// Bus value at the reference point (LFO peak, mix 0, wheel 1) used for normalisation.
fn reference() -> f32 {
    let (il, _) = source_currents(0.0);
    wheel_vca(R_SUM * ota(LFO_UNIT_V, il), 1.0)
}

/// Wheel-mod source mix and wheel VCA.
#[derive(Clone, Debug)]
pub struct WheelMod {
    inv_ref: f32,
    noise_scale: f32,
}

impl WheelMod {
    /// `wheel_noise_rms`: RMS of the wheel-noise samples that will be passed in
    /// (`noise::wheel_rms()` for `noise::WheelNoise`).
    pub fn new(wheel_noise_rms: f32) -> Self {
        Self {
            inv_ref: 1.0 / reference(),
            noise_scale: NOISE_IN_RMS_V / wheel_noise_rms,
        }
    }

    /// `lfo` in LFO units (lfo.rs), `noise` a wheel-noise sample, SOURCE MIX knob 0..10,
    /// MOD wheel 0..1. Returns the bus value (1.0 = 0.55 V).
    #[inline]
    pub fn process(&self, lfo: f32, noise: f32, mix_knob: f32, wheel: f32) -> f32 {
        let (il, inn) = source_currents(mix_knob);
        let i = ota(lfo * LFO_UNIT_V, il) + ota(noise * self.noise_scale, inn);
        wheel_vca(R_SUM * i, wheel) * self.inv_ref
    }
}

/// Destination switches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dest {
    pub freq_a: bool,
    pub freq_b: bool,
    pub pw_a: bool,
    pub pw_b: bool,
    pub filter: bool,
}

/// What the wheel-mod adds at each destination.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Routed {
    /// Octaves added to OSC A / OSC B pitch.
    pub freq_a_oct: f32,
    pub freq_b_oct: f32,
    /// Volts added at the 3340 PWM input (0-5 V = 0-100 %).
    pub pw_a_v: f32,
    pub pw_b_v: f32,
    /// Bus value for `filter_cv::FilterCvIn::wmod` (which applies the 13.3 kΩ gain).
    pub filter_bus: f32,
}

/// Route a bus value to the switched destinations.
#[inline]
pub fn route(bus: f32, d: Dest) -> Routed {
    let v = bus * WMOD_BUS_MAX_V;
    let pw = v * WMOD_PW_GAIN * PW_STAGE_GAIN;
    Routed {
        freq_a_oct: if d.freq_a { v * WMOD_FREQ_A_GAIN } else { 0.0 },
        freq_b_oct: if d.freq_b { v * WMOD_FREQ_B_GAIN } else { 0.0 },
        pw_a_v: if d.pw_a { pw } else { 0.0 },
        pw_b_v: if d.pw_b { pw } else { 0.0 },
        filter_bus: if d.filter { bus } else { 0.0 },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter_cv::WMOD_FILTER_GAIN;

    /// SD354 control currents: LFO 1.41 mA at mix 0, off from 9.4; noise off below 0.6,
    /// 1.15 mA at 10; complementary and close to linear between.
    #[test]
    fn source_mix_currents() {
        let (l0, n0) = source_currents(0.0);
        let (l10, n10) = source_currents(10.0);
        assert!((l0 - 1.41e-3).abs() < 2e-6 && n0 < 1e-8, "{l0} {n0}");
        assert!(
            l10 < 1e-8 && (n10 - 9.4 / 8.2e3).abs() < 2e-6,
            "{l10} {n10}"
        );
        let (l5, n5) = source_currents(5.0);
        assert!((l5 / l0 - 4.4 / 9.4).abs() < 1e-3 && (n5 / n10 - 4.4 / 9.4).abs() < 1e-3);
        let mut prev = (f32::INFINITY, -1.0);
        for k in 0..=100 {
            let (l, n) = source_currents(k as f32 / 10.0);
            assert!(l <= prev.0 && n >= prev.1);
            prev = (l, n);
        }
    }

    /// Normalisation and the wheel: LFO triangle peak, mix 0, wheel 1 = 1.0; linear in the
    /// wheel; wheel 0 = nothing; mix 10 removes the LFO.
    #[test]
    fn wheel_and_mix() {
        let w = WheelMod::new(1.0);
        assert!((w.process(1.0, 0.0, 0.0, 1.0) - 1.0).abs() < 1e-5);
        assert!((w.process(-1.0, 0.0, 0.0, 1.0) + 1.0).abs() < 1e-5);
        for wh in [0.0f32, 0.25, 0.5, 0.9] {
            assert!((w.process(1.0, 0.0, 0.0, wh) - wh).abs() < 1e-5);
        }
        assert!(w.process(1.0, 0.0, 10.0, 1.0).abs() < 1e-6);
        assert!(w.process(0.0, 1.0, 0.0, 1.0).abs() < 1e-6);
        // Saw (0..2) and square (0..2.16) drive both OTAs harder: 2 units = 1.84, not 2
        // (source OTA 0.963 of linear, wheel VCA 0.955).
        let two = w.process(2.0, 0.0, 0.0, 1.0);
        assert!((two - 1.838).abs() < 0.005, "{two}");
    }

    /// Noise at full SOURCE MIX: RMS = triangle-equivalent input times the current ratio
    /// 1.146 / 1.41 (placeholder input level, D-037).
    #[test]
    fn noise_level() {
        let rms_in = 0.2;
        let w = WheelMod::new(rms_in);
        let mut rng = crate::rng::WhiteNoise::new(5);
        let n = 200_000;
        let mut sq = 0.0f64;
        for _ in 0..n {
            let x = rms_in * 1.732_050_8 * rng.uniform();
            sq += f64::from(w.process(0.0, x, 10.0, 1.0)).powi(2);
        }
        let rms = (sq / f64::from(n)).sqrt() as f32;
        let expect = 0.577_35 * (9.4 / 8.2e3) / 1.41e-3;
        assert!((rms / expect - 1.0).abs() < 0.02, "{rms} {expect}");
    }

    /// Routing per controls.json switches and routing.json depths (expected: freq 0.302
    /// oct, filter 4.135 oct, PW 38.35 % at bus 1).
    #[test]
    fn routing_depths() {
        let all = Dest {
            freq_a: true,
            freq_b: true,
            pw_a: true,
            pw_b: true,
            filter: true,
        };
        let r = route(1.0, all);
        assert!((r.freq_a_oct - 0.302).abs() < 1e-3 && (r.freq_b_oct - 0.302).abs() < 1e-3);
        assert!(
            (r.pw_a_v / 5.0 * 100.0 - 38.35).abs() < 0.01,
            "{}",
            r.pw_a_v
        );
        assert_eq!(r.pw_a_v, r.pw_b_v);
        assert!((r.filter_bus * WMOD_BUS_MAX_V * WMOD_FILTER_GAIN - 4.135).abs() < 1e-3);
        // Each switch alone routes only its destination.
        let none = route(1.0, Dest::default());
        assert_eq!(none, Routed::default());
        let only = route(
            -0.5,
            Dest {
                freq_b: true,
                ..Dest::default()
            },
        );
        assert!(only.freq_a_oct == 0.0 && only.freq_b_oct < 0.0 && only.filter_bus == 0.0);
    }
}
