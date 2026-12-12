//! Panel units to physical values: the `value` laws of an instrument's controls.json
//! (J1). With the `check` feature, [`check_laws`] compares an instrument's
//! laws with its controls.json, so the JSON stays the single source of truth.

#[cfg(feature = "check")]
extern crate std;

/// Value law of a 0..`panel_max` knob: `at_min` and `at_max` at the ends, exponential
/// or linear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    pub id: &'static str,
    pub at_min: f32,
    pub at_max: f32,
    pub exp: bool,
    pub panel_max: f32,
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
        }
    }

    /// Physical value at panel position `k`.
    #[inline]
    pub fn at(&self, k: f32) -> f32 {
        let t = (k / self.panel_max).clamp(0.0, 1.0);
        if self.exp {
            self.at_min * libm::powf(self.at_max / self.at_min, t)
        } else {
            self.at_min + (self.at_max - self.at_min) * t
        }
    }
}

/// Checks every law against controls.json (ends, curve, panel range of each control
/// that uses it) and that every knob with a linear or exp law is covered (a linear law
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
            if (v["curve"] == "exp") != law.exp {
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
}
