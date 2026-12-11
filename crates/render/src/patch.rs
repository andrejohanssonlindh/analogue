//! Versioned patch files (P9.2): the rules of tools/patch_model.py over the generated
//! tables in `engine::params`. See that module for the format.

use engine::params::{self, PATCH_CONTROLS, PATCH_VERSION};
use engine::{Live, Patch};
use serde_json::{Map, Value, json};

pub const FORMAT: &str = "fivefold-patch";
/// Decimals of a knob value in the file.
const DECIMALS: i32 = 4;

/// A loaded patch: name, values, and the ids that were missing (took their defaults).
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    pub name: String,
    pub patch: Patch,
    pub missing: Vec<&'static str>,
}

fn round(v: f32) -> f64 {
    let s = 10f64.powi(DECIMALS);
    (f64::from(v) * s).round() / s
}

pub fn from_value(d: &Value) -> Result<Loaded, String> {
    let obj = d.as_object().ok_or("patch must be a JSON object")?;
    match obj.get("format") {
        Some(Value::String(f)) if f == FORMAT => {}
        other => return Err(format!("format must be \"{FORMAT}\", got {other:?}")),
    }
    let version = obj.get("version").and_then(Value::as_u64);
    match version {
        Some(v) if (1..=u64::from(PATCH_VERSION)).contains(&v) => {}
        _ => {
            return Err(format!(
                "unsupported version {:?} (this build reads 1..{PATCH_VERSION})",
                obj.get("version")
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
        .find(|k| !PATCH_CONTROLS.iter().any(|c| c.id == k.as_str()))
    {
        return Err(format!("unknown control id {k:?}"));
    }
    let (mut patch, mut live) = (Patch::default(), Live::default());
    let mut missing = Vec::new();
    for c in &PATCH_CONTROLS {
        let Some(x) = p.get(c.id) else {
            missing.push(c.id);
            continue;
        };
        let v = if c.is_switch() {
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
            params::quantise(c, f as f32)
        };
        params::set(&mut patch, &mut live, c.id, v);
    }
    Ok(Loaded {
        name,
        patch,
        missing,
    })
}

pub fn to_value(name: &str, patch: &Patch) -> Value {
    let live = Live::default();
    let mut m = Map::new();
    for c in &PATCH_CONTROLS {
        let v = params::get(patch, &live, c.id).expect("generated id");
        let x = if c.is_switch() {
            Value::Bool(v > 0.5)
        } else {
            json!(round(params::quantise(c, v)))
        };
        m.insert(c.id.to_string(), x);
    }
    json!({ "format": FORMAT, "version": PATCH_VERSION, "name": name, "params": Value::Object(m) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init_file() -> Value {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/init_patch.json");
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn init_patch_is_the_default() {
        let l = from_value(&init_file()).unwrap();
        assert_eq!(l.patch, Patch::default());
        assert_eq!(l.name, "Init");
        assert!(l.missing.is_empty());
        assert_eq!(to_value("Init", &Patch::default()), init_file());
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
            let a = from_value(&to_value("x", &patch)).unwrap();
            let text = serde_json::to_string(&to_value("x", &a.patch)).unwrap();
            let b = from_value(&serde_json::from_str(&text).unwrap()).unwrap();
            assert_eq!(a.patch, b.patch);
            // Knobs land on their stored codes.
            for c in PATCH_CONTROLS.iter().filter(|c| !c.is_switch()) {
                let v = params::get(&a.patch, &live, c.id).unwrap();
                assert_eq!(v, params::quantise(c, v), "{}", c.id);
            }
        }
    }

    #[test]
    fn rejects_bad_files() {
        let ok = init_file();
        let bad = |f: &dyn Fn(&mut Value)| {
            let mut v = ok.clone();
            f(&mut v);
            from_value(&v).unwrap_err()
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
        assert_eq!(from_value(&v).unwrap().missing, vec!["glide"]);
    }
}
