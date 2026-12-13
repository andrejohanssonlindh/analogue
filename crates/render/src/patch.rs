//! Versioned patch files (P9.2): the rules of tools/patch_model.py over an instrument's
//! generated control table (`kit::Instrument::PATCH`). See that module for the format.
//! Values are kept in patch order, as `kit::Instrument::load_patch` takes them; cables
//! (version 2, instruments with jacks, D-070) as (input, output) jack indices; data
//! blocks (version 3, J5) in block order.

use kit::params::{ControlInfo, DataBlock, quantise};
use serde_json::{Map, Value, json};

/// Decimals of a knob value in the file.
const DECIMALS: i32 = 4;

/// One instrument's patch format: `<id>-patch`, its version and programmable controls.
#[derive(Clone, Copy)]
pub struct Format {
    pub id: &'static str,
    pub version: u32,
    pub controls: &'static [ControlInfo],
    /// Patch bay jack ids (`kit::Instrument::JACKS_IN` / `JACKS_OUT`); empty: no cables.
    pub jacks_in: &'static [&'static str],
    pub jacks_out: &'static [&'static str],
    /// Data blocks (`kit::Instrument::DATA`); empty: none.
    pub data: &'static [DataBlock],
}

/// A dummy plug's "output" in a patch's cables: a plug with no cable (S4.3).
pub const DUMMY_PLUG: &str = "none";

/// The first format version with cables.
pub const VERSION_CABLES: u64 = 2;
/// The first format version with data blocks.
pub const VERSION_DATA: u64 = 3;

/// A loaded patch: name, values in patch order, and the ids that were missing (took
/// their defaults).
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    pub name: String,
    pub values: Vec<f32>,
    pub missing: Vec<&'static str>,
    /// (input, output) jack indices, by input.
    pub cables: Vec<(usize, usize)>,
    /// One vector per data block, in block order.
    pub data: Vec<Vec<f32>>,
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

    /// Every data block at its default.
    pub fn default_data(&self) -> Vec<Vec<f32>> {
        self.data.iter().map(|b| vec![b.default; b.len]).collect()
    }

    pub fn read(&self, d: &Value) -> Result<Loaded, String> {
        let fmt = self.name();
        let obj = d.as_object().ok_or("patch must be a JSON object")?;
        match obj.get("format") {
            Some(Value::String(f)) if *f == fmt => {}
            other => return Err(format!("format must be \"{fmt}\", got {other:?}")),
        }
        let version = match obj.get("version").and_then(Value::as_u64) {
            Some(v) if (1..=u64::from(self.version)).contains(&v) => v,
            _ => {
                return Err(format!(
                    "unsupported version {:?} (this build reads 1..{})",
                    obj.get("version"),
                    self.version
                ));
            }
        };
        let cables_key = version >= VERSION_CABLES && !self.jacks_in.is_empty();
        let data_key = version >= VERSION_DATA && self.data.iter().any(|b| !b.memory);
        if let Some(k) = obj.keys().find(|k| {
            !(["format", "version", "name", "params"].contains(&k.as_str())
                || (cables_key && k.as_str() == "cables")
                || (data_key && k.as_str() == "data"))
        }) {
            return Err(format!("unknown key {k:?}"));
        }
        let cables = self.read_cables(obj.get("cables"))?;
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
        let data = self.read_data(obj.get("data"), &mut missing)?;
        Ok(Loaded {
            name,
            values,
            missing,
            cables,
            data,
        })
    }

    fn read_data(
        &self,
        d: Option<&Value>,
        missing: &mut Vec<&'static str>,
    ) -> Result<Vec<Vec<f32>>, String> {
        let mut out = self.default_data();
        let empty = Map::new();
        let m = match d {
            None => &empty,
            Some(Value::Object(m)) => m,
            Some(_) => return Err("data must be an object".into()),
        };
        if let Some(k) = m
            .keys()
            .find(|k| !self.data.iter().any(|b| !b.memory && b.id == k.as_str()))
        {
            return Err(format!("unknown data block {k:?}"));
        }
        // Memory blocks (S5.2) are not part of patches: they stay at their defaults.
        for (b, slot) in self
            .data
            .iter()
            .zip(out.iter_mut())
            .filter(|(b, _)| !b.memory)
        {
            let Some(x) = m.get(b.id) else {
                missing.push(b.id);
                continue;
            };
            let xs = x
                .as_array()
                .filter(|a| a.len() == b.len)
                .ok_or_else(|| format!("data {}: length must be {}", b.id, b.len))?;
            for (k, (v, s)) in xs.iter().zip(slot.iter_mut()).enumerate() {
                let f = v.as_f64().filter(|f| f.is_finite()).ok_or_else(|| {
                    format!("data {}[{k}]: value must be a number, got {v}", b.id)
                })?;
                if !(f64::from(b.min)..=f64::from(b.max)).contains(&f) {
                    return Err(format!(
                        "data {}[{k}]: {f} outside {}..{}",
                        b.id, b.min, b.max
                    ));
                }
                *s = f as f32;
            }
        }
        Ok(out)
    }

    fn read_cables(&self, c: Option<&Value>) -> Result<Vec<(usize, usize)>, String> {
        let Some(c) = c else {
            return Ok(Vec::new());
        };
        let m = c.as_object().ok_or("cables must be an object")?;
        let mut out = Vec::new();
        for (k, v) in m {
            let i = self
                .jacks_in
                .iter()
                .position(|j| j == k)
                .ok_or_else(|| format!("cables: unknown input jack {k:?}"))?;
            // "none": a dummy plug, output index `jacks_out.len()` (kit::patchbay, S4.3).
            let o = v
                .as_str()
                .and_then(|s| {
                    (s == DUMMY_PLUG)
                        .then_some(self.jacks_out.len())
                        .or_else(|| self.jacks_out.iter().position(|j| *j == s))
                })
                .ok_or_else(|| format!("cables: {k}: unknown output jack {v}"))?;
            out.push((i, o));
        }
        out.sort_unstable();
        Ok(out)
    }

    pub fn write(
        &self,
        name: &str,
        values: &[f32],
        cables: &[(usize, usize)],
        data: &[Vec<f32>],
    ) -> Value {
        let mut m = Map::new();
        for (c, &v) in self.controls.iter().zip(values) {
            let x = if c.is_switch() {
                Value::Bool(v > 0.5)
            } else {
                json!(round(quantise(c, v)))
            };
            m.insert(c.id.to_string(), x);
        }
        let mut d = json!({ "format": self.name(), "version": self.version, "name": name, "params": Value::Object(m) });
        if !self.jacks_in.is_empty() {
            let mut sorted = cables.to_vec();
            sorted.sort_unstable();
            let c: Map<String, Value> = sorted
                .iter()
                .map(|&(i, o)| {
                    let out = self.jacks_out.get(o).copied().unwrap_or(DUMMY_PLUG);
                    (self.jacks_in[i].to_string(), json!(out))
                })
                .collect();
            d["cables"] = Value::Object(c);
        }
        if self.data.iter().any(|b| !b.memory) {
            let m: Map<String, Value> = self
                .data
                .iter()
                .zip(data)
                .filter(|(b, _)| !b.memory)
                .map(|(b, xs)| (b.id.to_string(), xs.iter().map(|&x| round(x)).collect()))
                .collect();
            d["data"] = Value::Object(m);
        }
        d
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
        jacks_in: &[],
        jacks_out: &[],
        data: &[],
    };
    const KETTLE: Format = Format {
        id: "kettle",
        version: kettle::params::PATCH_VERSION,
        controls: &kettle::params::PATCH_CONTROLS,
        jacks_in: &kettle::jacks::INPUT_IDS,
        jacks_out: &kettle::jacks::OUTPUT_IDS,
        data: &[],
    };
    const TOY_DATA: [DataBlock; 3] = [
        DataBlock {
            id: "steps",
            len: 4,
            min: -5.0,
            max: 5.0,
            default: 0.0,
            memory: false,
        },
        DataBlock {
            id: "flags",
            len: 2,
            min: 0.0,
            max: 255.0,
            default: 1.0,
            memory: false,
        },
        DataBlock {
            id: "bank",
            len: 3,
            min: 0.0,
            max: 9.0,
            default: 2.0,
            memory: true,
        },
    ];
    const TOY: Format = Format {
        id: "fivefold",
        version: 3,
        controls: &PATCH_CONTROLS,
        jacks_in: &[],
        jacks_out: &[],
        data: &TOY_DATA,
    };

    #[test]
    fn memory_blocks_are_not_part_of_patches() {
        let mut data = TOY.default_data();
        data[2] = vec![7.0, 7.0, 7.0];
        let d = TOY.write("x", &TOY.defaults(), &[], &data);
        assert!(d["data"].get("bank").is_none(), "not written");
        let l = TOY.read(&d).unwrap();
        assert_eq!(l.data[2], vec![2.0; 3], "read at its default");
        assert!(!l.missing.contains(&"bank"));
        let mut v = d.clone();
        v["data"]["bank"] = json!([1, 1, 1]);
        assert!(TOY.read(&v).unwrap_err().contains("unknown data"));
    }

    #[test]
    fn data_blocks_round_trip_and_bad_ones_are_refused() {
        let mut data = TOY.default_data();
        data[0] = vec![1.25, -5.0, 5.0, 0.5];
        let d = TOY.write("x", &TOY.defaults(), &[], &data);
        assert_eq!(d["version"], json!(3));
        assert_eq!(d["data"]["steps"], json!([1.25, -5.0, 5.0, 0.5]));
        let l = TOY.read(&d).unwrap();
        assert_eq!(l.data, data);
        assert!(l.missing.is_empty());
        let bad = |f: &dyn Fn(&mut Value)| {
            let mut v = d.clone();
            f(&mut v);
            TOY.read(&v).unwrap_err()
        };
        assert!(bad(&|v| v["data"]["steps"] = json!([0, 0, 0])).contains("length"));
        assert!(bad(&|v| v["data"]["steps"] = json!([0, 0, 0, 9])).contains("outside"));
        assert!(bad(&|v| v["data"]["steps"] = json!([0, 0, 0, "x"])).contains("number"));
        assert!(bad(&|v| v["data"]["nope"] = json!([0])).contains("unknown data"));
        assert!(bad(&|v| v["data"] = json!([1, 2])).contains("object"));
        // A missing block takes its default; versions 1 and 2 have no data key.
        let mut v = d.clone();
        v["data"].as_object_mut().unwrap().remove("flags");
        let l = TOY.read(&v).unwrap();
        assert_eq!(
            (l.data[1].clone(), l.missing),
            (vec![1.0, 1.0], vec!["flags"])
        );
        let mut v1 = d.clone();
        v1["version"] = json!(2);
        assert!(TOY.read(&v1).unwrap_err().contains("unknown key"));
        v1.as_object_mut().unwrap().remove("data");
        assert_eq!(TOY.read(&v1).unwrap().data, TOY.default_data());
        // Without blocks there is no data key.
        assert!(
            FIVEFOLD
                .write("x", &FIVEFOLD.defaults(), &[], &[])
                .get("data")
                .is_none()
        );
    }

    #[test]
    fn kettle_cables_round_trip_and_bad_ones_are_refused() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../spec/kettle/init_patch.json"
        );
        let init: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let l = KETTLE.read(&init).unwrap();
        assert!(l.cables.is_empty());
        assert_eq!(KETTLE.write("Init", &l.values, &[], &[]), init);
        let cables = [(11, 5), (0, 4)];
        let d = KETTLE.write("x", &l.values, &cables, &[]);
        assert_eq!(
            d["cables"],
            json!({"in_trigger": "out_vco1", "in_vco2_cv": "out_vco2"})
        );
        assert_eq!(KETTLE.read(&d).unwrap().cables, vec![(0, 4), (11, 5)]);
        // A dummy plug (S4.3): "none", output index jacks_out.len().
        let n = KETTLE.jacks_out.len();
        let dummy = KETTLE.write("x", &l.values, &[(3, n)], &[]);
        assert_eq!(dummy["cables"][KETTLE.jacks_in[3]], json!("none"));
        assert_eq!(KETTLE.read(&dummy).unwrap().cables, vec![(3, n)]);
        let mut bad = d.clone();
        bad["cables"]["in_nope"] = json!("out_vco1");
        assert!(
            KETTLE
                .read(&bad)
                .unwrap_err()
                .contains("unknown input jack")
        );
        let mut bad = d.clone();
        bad["cables"]["in_trigger"] = json!("in_tempo");
        assert!(
            KETTLE
                .read(&bad)
                .unwrap_err()
                .contains("unknown output jack")
        );
        // Version 1 files have no cables key.
        let mut v1 = d.clone();
        v1["version"] = json!(1);
        assert!(KETTLE.read(&v1).unwrap_err().contains("unknown key"));
        v1.as_object_mut().unwrap().remove("cables");
        assert!(KETTLE.read(&v1).unwrap().cables.is_empty());
        // Fivefold has no cables at any version.
        let mut f = FIVEFOLD.write("x", &FIVEFOLD.defaults(), &[], &[]);
        assert!(f.get("cables").is_none());
        f["cables"] = json!({});
        assert!(FIVEFOLD.read(&f).unwrap_err().contains("unknown key"));
    }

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
        let l = FIVEFOLD.read(&init_file()).unwrap();
        assert_eq!(l.values, values(&Patch::default()));
        assert_eq!(l.values, FIVEFOLD.defaults());
        assert_eq!(l.name, "Init");
        assert!(l.missing.is_empty());
        assert_eq!(
            FIVEFOLD.write("Init", &FIVEFOLD.defaults(), &[], &[]),
            init_file()
        );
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
                .read(&FIVEFOLD.write("x", &values(&patch), &[], &[]))
                .unwrap();
            let text = serde_json::to_string(&FIVEFOLD.write("x", &a.values, &[], &[])).unwrap();
            let b = FIVEFOLD
                .read(&serde_json::from_str(&text).unwrap())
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
            FIVEFOLD.read(&v).unwrap_err()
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
        assert_eq!(FIVEFOLD.read(&v).unwrap().missing, vec!["glide"]);
    }
}
