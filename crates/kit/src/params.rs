//! Control-table types shared by every instrument's generated `params.rs`
//! (tools/gen_patch.py): one control's kind, range, default and stored resolution, and
//! the snapping of a value to that resolution.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Knob,
    Wheel,
    Switch,
    Pedal,
    /// A parameter button (J6): momentary 0/1, cycling 0..=max, or tri-state 0..=2.
    Button,
}

/// A named block of numbers saved with a patch (format v3, J5): sequencer memory or
/// engine state, `len` values in `min..=max`, each `default` in the init patch. A
/// `memory` block (S5.2) is the instrument's own memory: it is set and read through the
/// same interface but is not part of patches (the page keeps it across sessions).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DataBlock {
    pub id: &'static str,
    pub len: usize,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub memory: bool,
}

/// One control's range, default and stored resolution (0 = continuous).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlInfo {
    pub id: &'static str,
    pub kind: Kind,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub levels: u16,
}

impl ControlInfo {
    pub fn is_switch(&self) -> bool {
        matches!(self.kind, Kind::Switch | Kind::Pedal)
    }
}

/// A value snapped to the control's stored resolution (identity if continuous).
pub fn quantise(info: &ControlInfo, v: f32) -> f32 {
    let v = v.clamp(info.min, info.max);
    if info.levels < 2 {
        return v;
    }
    let steps = f32::from(info.levels - 1);
    let c = libm::roundf((v - info.min) / (info.max - info.min) * steps);
    info.min + c * (info.max - info.min) / steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantise_is_idempotent_and_clamps() {
        let c = ControlInfo {
            id: "k",
            kind: Kind::Knob,
            min: 0.0,
            max: 10.0,
            default: 5.0,
            levels: 121,
        };
        for i in 0..=2000 {
            let v = -1.0 + i as f32 * 0.006;
            let q = quantise(&c, v);
            assert_eq!(quantise(&c, q), q, "{v}");
            assert!((0.0..=10.0).contains(&q));
        }
        let s = ControlInfo {
            kind: Kind::Switch,
            levels: 0,
            max: 1.0,
            ..c
        };
        assert_eq!(quantise(&s, 0.7), 0.7);
        assert!(s.is_switch() && !c.is_switch());
    }
}
