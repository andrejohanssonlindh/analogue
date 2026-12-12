//! Patch bay: a fixed set of `I` input jacks and `O` output jacks with cables between
//! them. A patched input reads its cable; an unpatched one reads its normal, a value
//! the engine supplies (usually an internal signal). Patching an input breaks its normal.
//!
//! Signals are per sample. An engine computes its outputs for a sample, stores them, and
//! reads its inputs from the stored outputs of the previous sample. That one-sample delay
//! (at the engine's internal rate) is what lets any cable, including a feedback loop such
//! as VCO 2 into its own FM input, be evaluated without an ordering problem.
//!
//! One cable per input (a jack takes one plug); an output may feed several inputs, as
//! with stackable cables (D-064). Fixed-size state only: no allocation.
//!
//! An input can also be driven from outside the engine (R2a: a cable from another
//! instrument in the rack, held for one block): it then reads as patched with that value,
//! ahead of any internal cable, until the external value is cleared.

/// No cable at an input.
const NONE: u8 = u8::MAX;

/// A patch bay with `I` inputs and `O` outputs (each at most 255).
#[derive(Clone, Copy, Debug)]
pub struct PatchBay<const I: usize, const O: usize> {
    src: [u8; I],
    /// External values by input; NaN: not driven from outside.
    ext: [f32; I],
}

/// Equal when the cables and the external values (bit for bit, so "not driven" NaN equals
/// itself) are.
impl<const I: usize, const O: usize> PartialEq for PatchBay<I, O> {
    fn eq(&self, other: &Self) -> bool {
        self.src == other.src
            && self
                .ext
                .iter()
                .zip(&other.ext)
                .all(|(a, b)| a.to_bits() == b.to_bits())
    }
}

impl<const I: usize, const O: usize> Default for PatchBay<I, O> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const I: usize, const O: usize> PatchBay<I, O> {
    /// No cables.
    pub const fn new() -> Self {
        assert!(I < 255 && O < 255, "at most 254 jacks per side");
        Self {
            src: [NONE; I],
            ext: [f32::NAN; I],
        }
    }

    /// Connects output `out` to input `inp`, replacing any cable at that input. False
    /// (and no change) for a jack that does not exist.
    pub fn connect(&mut self, inp: usize, out: usize) -> bool {
        if inp >= I || out >= O {
            return false;
        }
        self.src[inp] = out as u8;
        true
    }

    /// Removes the cable at input `inp`, if any.
    pub fn disconnect(&mut self, inp: usize) {
        if inp < I {
            self.src[inp] = NONE;
        }
    }

    /// Removes every cable.
    pub fn clear(&mut self) {
        self.src = [NONE; I];
    }

    /// The output patched into input `inp`.
    pub fn source(&self, inp: usize) -> Option<usize> {
        self.src
            .get(inp)
            .copied()
            .filter(|&s| s != NONE)
            .map(usize::from)
    }

    /// Patched by an internal cable or driven from outside.
    pub fn is_patched(&self, inp: usize) -> bool {
        self.source(inp).is_some() || self.external(inp).is_some()
    }

    /// Drive input `inp` from outside the engine (`Some`, finite), or stop (`None`).
    /// Ignored for a jack that does not exist or a value that is not finite.
    pub fn set_external(&mut self, inp: usize, v: Option<f32>) {
        if let Some(e) = self.ext.get_mut(inp) {
            match v {
                Some(x) if x.is_finite() => *e = x,
                Some(_) => {}
                None => *e = f32::NAN,
            }
        }
    }

    /// The external value at input `inp`, if it is driven from outside.
    pub fn external(&self, inp: usize) -> Option<f32> {
        self.ext.get(inp).copied().filter(|v| !v.is_nan())
    }

    /// Stop driving every input from outside.
    pub fn clear_external(&mut self) {
        self.ext = [f32::NAN; I];
    }

    /// Cables as (input, output) pairs, by input.
    pub fn cables(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        (0..I).filter_map(|i| self.source(i).map(|o| (i, o)))
    }

    /// The value at input `inp`: its external value, else the patched output's value from
    /// `outputs`, else `normal`.
    #[inline]
    pub fn read(&self, inp: usize, outputs: &[f32; O], normal: f32) -> f32 {
        if let Some(v) = self.external(inp) {
            return v;
        }
        match self.src.get(inp) {
            Some(&s) if s != NONE => outputs[usize::from(s)],
            _ => normal,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Bay = PatchBay<15, 9>;

    #[test]
    fn an_external_value_acts_as_a_cable_ahead_of_the_internal_one() {
        let mut b = Bay::new();
        let outs: [f32; 9] = core::array::from_fn(|i| i as f32 + 0.5);
        b.set_external(3, Some(2.25));
        assert!(b.is_patched(3));
        assert_eq!(b.read(3, &outs, -1.0), 2.25);
        assert_eq!(b.cables().count(), 0, "not an internal cable");
        b.connect(3, 1);
        assert_eq!(b.read(3, &outs, -1.0), 2.25, "external first");
        b.set_external(3, Some(f32::NAN));
        assert_eq!(b.read(3, &outs, -1.0), 2.25, "non-finite ignored");
        b.set_external(3, None);
        assert_eq!(b.read(3, &outs, -1.0), 1.5, "back to the internal cable");
        b.disconnect(3);
        assert!(!b.is_patched(3));
        assert_eq!(b.read(3, &outs, -1.0), -1.0, "and to the normal");
        b.set_external(99, Some(1.0));
        b.set_external(0, Some(1.0));
        b.clear_external();
        assert!(!b.is_patched(0));
    }

    #[test]
    fn unpatched_inputs_read_their_normal_and_a_cable_breaks_it() {
        let mut b = Bay::new();
        let outs: [f32; 9] = core::array::from_fn(|i| i as f32 + 0.5);
        for i in 0..15 {
            assert_eq!(b.read(i, &outs, -1.0), -1.0);
        }
        assert!(b.connect(4, 7));
        assert_eq!(b.read(4, &outs, -1.0), 7.5);
        assert_eq!(
            b.read(5, &outs, -1.0),
            -1.0,
            "other inputs keep their normal"
        );
        b.disconnect(4);
        assert_eq!(
            b.read(4, &outs, -1.0),
            -1.0,
            "unpatching restores the normal"
        );
    }

    #[test]
    fn one_cable_per_input_and_fan_out_from_an_output() {
        let mut b = Bay::new();
        assert!(b.connect(0, 2));
        assert!(b.connect(0, 3));
        assert_eq!(b.source(0), Some(3), "a new cable replaces the old one");
        assert!(b.connect(1, 3));
        assert!(b.connect(2, 3));
        assert_eq!(b.cables().collect::<Vec<_>>(), vec![(0, 3), (1, 3), (2, 3)]);
        b.clear();
        assert_eq!(b.cables().count(), 0);
    }

    #[test]
    fn jacks_that_do_not_exist_are_refused() {
        let mut b = Bay::new();
        assert!(!b.connect(15, 0));
        assert!(!b.connect(0, 9));
        assert_eq!(b, Bay::new());
        b.disconnect(99);
        assert_eq!(b.source(99), None);
        let outs = [1.0f32; 9];
        assert_eq!(b.read(99, &outs, 0.25), 0.25);
    }
}
