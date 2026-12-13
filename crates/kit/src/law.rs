//! Panel units to physical values: the `value` laws of an instrument's controls.json
//! (J1). With the `check` feature, [`check_laws`] compares an instrument's
//! laws with its controls.json, so the JSON stays the single source of truth.

#[cfg(feature = "check")]
extern crate std;

/// The shape between a law's ends (controls.json `curve`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Linear,
    Exp,
    /// `at_min + (at_max − at_min) t²`: fine control low on the knob.
    Squared,
    /// `at_max × audio_taper(t)`: see [`audio_taper`]; `at_min` is 0.
    Audio,
}

impl Shape {
    /// The controls.json `curve` name.
    pub const fn name(self) -> &'static str {
        match self {
            Shape::Linear => "linear",
            Shape::Exp => "exp",
            Shape::Squared => "squared",
            Shape::Audio => "audio",
        }
    }
}

/// The kit's audio taper (curve "audio"): 0 at 0, −40 dB at 10 % of the travel, rising
/// linearly in dB to 0 dB at full; linear in gain from 0 to −40 dB below 10 %.
#[inline]
pub fn audio_taper(t: f32) -> f32 {
    if t <= 0.0 {
        0.0
    } else if t < 0.1 {
        0.01 * t / 0.1
    } else {
        libm::powf(10.0, -40.0 * (1.0 - t.min(1.0)) / 0.9 / 20.0)
    }
}

/// Value law of a 0..`panel_max` knob: `at_min` and `at_max` at the ends, and the
/// shape between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    pub id: &'static str,
    pub at_min: f32,
    pub at_max: f32,
    pub exp: bool,
    pub panel_max: f32,
    pub shape: Shape,
}

impl Law {
    pub const fn new(
        id: &'static str,
        at_min: f32,
        at_max: f32,
        exp: bool,
        panel_max: f32,
    ) -> Self {
        Self {
            id,
            at_min,
            at_max,
            exp,
            panel_max,
            shape: if exp { Shape::Exp } else { Shape::Linear },
        }
    }

    /// The same ends with another shape (`Squared`, `Audio`).
    pub const fn shaped(self, shape: Shape) -> Self {
        Self {
            shape,
            exp: matches!(shape, Shape::Exp),
            ..self
        }
    }

    /// Physical value at panel position `k`.
    #[inline]
    pub fn at(&self, k: f32) -> f32 {
        let t = (k / self.panel_max).clamp(0.0, 1.0);
        match self.shape {
            Shape::Exp => self.at_min * libm::powf(self.at_max / self.at_min, t),
            Shape::Linear => self.at_min + (self.at_max - self.at_min) * t,
            Shape::Squared => self.at_min + (self.at_max - self.at_min) * t * t,
            Shape::Audio => self.at_max * audio_taper(t),
        }
    }
}

/// Checks every law against controls.json (ends, curve, panel range of each control
/// that uses it) and that every knob with a value law other than stepped is covered (a linear law
/// whose ends are the panel's range is the identity and needs none). Returns the
/// number of controls checked.
#[cfg(feature = "check")]
pub fn check_laws(
    laws: &[(Law, &[&str])],
    controls_json: &str,
) -> Result<usize, std::string::String> {
    use std::format;
    let data: serde_json::Value =
        serde_json::from_str(controls_json).map_err(|e| format!("{e}"))?;
    let controls = data["controls"].as_array().ok_or("no controls")?;
    let mut checked = 0;
    for (law, ids) in laws {
        for id in *ids {
            let c = controls
                .iter()
                .find(|c| c["id"] == *id)
                .ok_or_else(|| format!("{id} missing"))?;
            let v = &c["value"];
            let close = |a: f64, b: f32| (a - f64::from(b)).abs() <= 1e-6 * a.abs().max(1.0);
            let num = |x: &serde_json::Value, what: &str| {
                x.as_f64().ok_or_else(|| format!("{id} {what}"))
            };
            if !close(num(&v["at_min"], "at_min")?, law.at_min) {
                return Err(format!("{id} at_min"));
            }
            if !close(num(&v["at_max"], "at_max")?, law.at_max) {
                return Err(format!("{id} at_max"));
            }
            if v["curve"] != law.shape.name() {
                return Err(format!("{id} curve"));
            }
            if num(&c["panel"]["max"], "panel max")? as f32 != law.panel_max {
                return Err(format!("{id} panel max"));
            }
            if num(&c["panel"]["min"], "panel min")? != 0.0 {
                return Err(format!("{id} panel min"));
            }
            checked += 1;
        }
    }
    let knobs = controls
        .iter()
        .filter(|c| {
            let v = &c["value"];
            // An identity law (linear, the panel range is the value range) needs no law.
            let identity = v["curve"] == "linear"
                && v["at_min"] == c["panel"]["min"]
                && v["at_max"] == c["panel"]["max"];
            c["kind"] == "knob" && v["curve"] != "stepped" && v.is_object() && !identity
        })
        .count();
    if checked != knobs {
        return Err(format!(
            "{checked} controls checked, {knobs} knobs with a law"
        ));
    }
    Ok(checked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_and_exp_ends_and_middle() {
        let lin = Law::new("x", -5.0, 5.0, false, 10.0);
        assert_eq!(lin.at(0.0), -5.0);
        assert_eq!(lin.at(5.0), 0.0);
        assert_eq!(lin.at(10.0), 5.0);
        assert_eq!(lin.at(12.0), 5.0, "clamped");
        let exp = Law::new("y", 20.0, 20_000.0, true, 10.0);
        assert!((exp.at(5.0) - 632.455_5).abs() < 0.01);
        assert!((exp.at(10.0) - 20_000.0).abs() < 0.05);
        let seven = Law::new("z", 0.0, 1.0, false, 7.0);
        assert_eq!(seven.at(3.5), 0.5);
    }

    #[test]
    fn squared_and_audio_shapes() {
        let sq = Law::new("s", 0.0, 2.0, false, 10.0).shaped(Shape::Squared);
        assert_eq!((sq.at(0.0), sq.at(5.0), sq.at(10.0)), (0.0, 0.5, 2.0));
        let a = Law::new("a", 0.0, 1.0, false, 10.0).shaped(Shape::Audio);
        assert_eq!((a.at(0.0), a.at(10.0)), (0.0, 1.0));
        assert!((20.0 * libm::log10f(a.at(1.0)) + 40.0).abs() < 1e-3);
        assert!((20.0 * libm::log10f(a.at(5.0)) + 40.0 * 5.0 / 9.0).abs() < 1e-3);
        let mut last = -1.0;
        for k in 0..=100 {
            let g = a.at(k as f32 / 10.0);
            assert!(g > last || k == 0);
            last = g;
        }
        assert_eq!(Shape::Audio.name(), "audio");
    }
}
