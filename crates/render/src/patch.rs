//! Versioned patch files (P9.2): the rules of tools/patch_model.py over an instrument's
//! generated control table (`kit::Instrument::PATCH`). See that module for the format.
//! Values are kept in patch order, as `kit::Instrument::load_patch` takes them.

use kit::params::{ControlInfo, quantise};
use serde_json::{Map, Value, json};

/// Decimals of a knob value in the file.
const DECIMALS: i32 = 4;

/// One instrument's patch format: `<id>-patch`, its version and programmable controls.
#[derive(Clone, Copy)]
pub struct Format {
    pub id: &'static str,
    pub version: u32,
    pub controls: &'static [ControlInfo],
}

/// A loaded patch: name, values in patch order, and the ids that were missing (took
/// their defaults).
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    pub name: String,
    pub values: Vec<f32>,
    pub missing: Vec<&'static str>,
}

fn round(v: f32) -> f64 {
    let s = 10f64.powi(DECIMALS);
    (f64::from(v) * s).round() / s
}

impl Format {
    pub fn name(&self) -> String {
        format!("{}-patch", self.id)
    }

    /// Default values in patch order (the init patch).
    pub fn defaults(&self) -> Vec<f32> {
        self.controls.iter().map(|c| c.default).collect()
    }

    pub fn from_value(&self, d: &Value) -> Result<Loaded, String> {
        let fmt = self.name();
        let obj = d.as_object().ok_or("patch must be a JSON object")?;
        match obj.get("format") {
            Some(Value::String(f)) if *f == fmt => {}
            other => return Err(format!("format must be \"{fmt}\", got {other:?}")),
        }
        match obj.get("version").and_then(Value::as_u64) {
            Some(v) if (1..=u64::from(self.version)).contains(&v) => {}
            _ => {
                return Err(format!(
                    "unsupported version {:?} (this build reads 1..{})",
                    obj.get("version"),
                    self.version
                ));
            }
        }
        if let Some(k) = obj
            .keys()
            .find(|k| !["format", "version", "name", "params"].contains(&k.as_str()))
        {
            return Err(format!("unknown key {k:?}"));
        }
        let name = match obj.get("name") {
            None => String::new(),
            Some(Value::String(s)) => s.clone(),
            Some(_) => return Err("name must be a string".into()),
        };
        let empty = Map::new();
        let p = match obj.get("params") {
            None => &empty,
            Some(Value::Object(m)) => m,
            Some(_) => return Err("params must be an object".into()),
        };
        if let Some(k) = p
            .keys()
            .find(|k| !self.controls.iter().any(|c| c.id == k.as_str()))
        {
            return Err(format!("unknown control id {k:?}"));
        }
        let mut values = self.defaults();
        let mut missing = Vec::new();
        for (c, slot) in self.controls.iter().zip(values.iter_mut()) {
            let Some(x) = p.get(c.id) else {
                missing.push(c.id);
                continue;
            };
            *slot = if c.is_switch() {
                match x {
                    Value::Bool(b) => f32::from(u8::from(*b)),
                    _ => {
                        return Err(format!(
                            "{}: switch value must be true/false, got {x}",
                            c.id
                        ));
                    }
                }
            } else {
                let f = x
                    .as_f64()
                    .filter(|f| f.is_finite())
                    .ok_or_else(|| format!("{}: knob value must be a number, got {x}", c.id))?;
                if !(f64::from(c.min)..=f64::from(c.max)).contains(&f) {
                    return Err(format!("{}: {f} outside {}..{}", c.id, c.min, c.max));
                }
                quantise(c, f as f32)
            };
        }
        Ok(Loaded {
            name,
            values,
            missing,
        })
    }

    pub fn to_value(&self, name: &str, values: &[f32]) -> Value {
        let mut m = Map::new();
        for (c, &v) in self.controls.iter().zip(values) {
            let x = if c.is_switch() {
                Value::Bool(v > 0.5)
            } else {
                json!(round(quantise(c, v)))
            };
            m.insert(c.id.to_string(), x);
        }
        json!({ "format": self.name(), "version": self.version, "name": name, "params": Value::Object(m) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::params::{self, PATCH_CONTROLS, PATCH_VERSION};
    use engine::{Live, Patch};

    const FIVEFOLD: Format = Format {
        id: "fivefold",
        version: PATCH_VERSION,
        controls: &PATCH_CONTROLS,
    };

    fn init_file() -> Value {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/init_patch.json");
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    /// Values in patch order, read from a `Patch`.
    fn values(p: &Patch) -> Vec<f32> {
        let live = Live::default();
        PATCH_CONTROLS
            .iter()
            .map(|c| params::get(p, &live, c.id).unwrap())
            .collect()
    }

    #[test]
    fn init_patch_is_the_default() {
        let l = FIVEFOLD.from_value(&init_file()).unwrap();
        assert_eq!(l.values, values(&Patch::default()));
        assert_eq!(l.values, FIVEFOLD.defaults());
        assert_eq!(l.name, "Init");
        assert!(l.missing.is_empty());
        assert_eq!(FIVEFOLD.to_value("Init", &FIVEFOLD.defaults()), init_file());
    }

    #[test]
    fn random_patches_round_trip() {
        let mut state = 9u64;
        let mut next = || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 40) as f32 / (1u64 << 24) as f32
        };
        for _ in 0..500 {
            let (mut patch, mut live) = (Patch::default(), Live::default());
            for c in &PATCH_CONTROLS {
                let v = c.min + next() * (c.max - c.min);
                params::set(&mut patch, &mut live, c.id, v);
            }
            let a = FIVEFOLD
                .from_value(&FIVEFOLD.to_value("x", &values(&patch)))
                .unwrap();
            let text = serde_json::to_string(&FIVEFOLD.to_value("x", &a.values)).unwrap();
            let b = FIVEFOLD
                .from_value(&serde_json::from_str(&text).unwrap())
                .unwrap();
            assert_eq!(a.values, b.values);
            // Knobs land on their stored codes.
            for (c, &v) in PATCH_CONTROLS.iter().zip(&a.values) {
                if !c.is_switch() {
                    assert_eq!(v, quantise(c, v), "{}", c.id);
                }
            }
        }
    }

    #[test]
    fn rejects_bad_files() {
        let ok = init_file();
        let bad = |f: &dyn Fn(&mut Value)| {
            let mut v = ok.clone();
            f(&mut v);
            FIVEFOLD.from_value(&v).unwrap_err()
        };
        assert!(bad(&|v| v["format"] = json!("other")).contains("format"));
        assert!(bad(&|v| v["version"] = json!(PATCH_VERSION + 1)).contains("version"));
        assert!(bad(&|v| v["params"]["cutof"] = json!(1)).contains("unknown control"));
        assert!(bad(&|v| v["params"]["filter_cutoff"] = json!(11)).contains("outside"));
        assert!(bad(&|v| v["params"]["unison"] = json!(1)).contains("true/false"));
        assert!(bad(&|v| v["extra"] = json!(1)).contains("unknown key"));
        // Globals are not stored [S3 2-2].
        assert!(bad(&|v| v["params"]["volume"] = json!(5)).contains("unknown control"));
        // Missing ids take defaults and are reported.
        let mut v = ok.clone();
        v["params"].as_object_mut().unwrap().remove("glide");
        assert_eq!(FIVEFOLD.from_value(&v).unwrap().missing, vec!["glide"]);
    }
}
