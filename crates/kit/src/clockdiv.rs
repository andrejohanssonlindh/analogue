//! Clock dividers (C0.5): `K` integer dividers (1..=`MAX_DIV`) of one pulse stream, and
//! the merge of several dividers into one target's advance.
//!
//! Each divider counts the stream's pulses from its start: after `reset` every divider
//! fires on the next pulse (the downbeat), and then on every `n`-th pulse. A divisor
//! change keeps the count: the divider fires again once the count reaches the new
//! divisor (at once if it is already past it).
//!
//! A target (for example a sequencer) has a mask of the dividers assigned to it. Under
//! `Merge::Or` it advances once on a pulse where any of them fires, however many do;
//! under `Merge::Xor` only when exactly one fires. With no divider assigned it never
//! advances.

pub const MAX_DIV: u8 = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Merge {
    #[default]
    Or,
    Xor,
}

impl Merge {
    /// Whether a target with dividers `assigned` advances when the dividers `fired` fire
    /// (bit k = divider k).
    #[inline]
    pub fn advances(self, fired: u32, assigned: u32) -> bool {
        let hits = fired & assigned;
        match self {
            Merge::Or => hits != 0,
            Merge::Xor => hits.count_ones() == 1,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ClockDiv<const K: usize> {
    div: [u8; K],
    /// Pulses since each divider last fired; 0 = fires on the next pulse.
    count: [u8; K],
}

impl<const K: usize> Default for ClockDiv<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const K: usize> ClockDiv<K> {
    pub const fn new() -> Self {
        assert!(K <= 32, "fired masks are u32");
        Self {
            div: [1; K],
            count: [0; K],
        }
    }

    /// Divider `k`'s divisor, clamped to 1..=`MAX_DIV`.
    pub fn set_div(&mut self, k: usize, n: u8) {
        self.div[k] = n.clamp(1, MAX_DIV);
    }

    pub fn div(&self, k: usize) -> u8 {
        self.div[k]
    }

    /// Every divider fires on the next pulse.
    pub fn reset(&mut self) {
        self.count = [0; K];
    }

    /// One pulse of the stream: the mask of dividers that fire on it.
    #[inline]
    pub fn pulse(&mut self) -> u32 {
        let mut fired = 0;
        for k in 0..K {
            if self.count[k] == 0 || self.count[k] >= self.div[k] {
                fired |= 1 << k;
                self.count[k] = 0;
            }
            self.count[k] += 1;
            if self.count[k] >= self.div[k] {
                self.count[k] = 0;
            }
        }
        fired
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn advances(merge: Merge, divs: &[u8], pulses: usize) -> Vec<usize> {
        let mut c = ClockDiv::<4>::new();
        for (k, &n) in divs.iter().enumerate() {
            c.set_div(k, n);
        }
        let assigned = (1 << divs.len()) - 1;
        (0..pulses)
            .filter(|_| merge.advances(c.pulse(), assigned))
            .collect()
    }

    #[test]
    fn two_and_three_under_or_and_xor() {
        assert_eq!(advances(Merge::Or, &[2, 3], 7), vec![0, 2, 3, 4, 6]);
        assert_eq!(advances(Merge::Xor, &[2, 3], 7), vec![2, 3, 4]);
    }

    #[test]
    fn each_divider_fires_every_nth_pulse_from_the_downbeat() {
        for n in 1..=MAX_DIV {
            let mut c = ClockDiv::<1>::new();
            c.set_div(0, n);
            let hits: Vec<usize> = (0..64).filter(|_| c.pulse() != 0).collect();
            let want: Vec<usize> = (0..64).filter(|p| p % n as usize == 0).collect();
            assert_eq!(hits, want, "/{n}");
        }
        let mut c = ClockDiv::<1>::new();
        c.set_div(0, 0);
        assert_eq!(c.div(0), 1);
        c.set_div(0, 40);
        assert_eq!(c.div(0), MAX_DIV);
    }

    #[test]
    fn reset_returns_to_the_downbeat() {
        let mut c = ClockDiv::<2>::new();
        c.set_div(0, 3);
        c.set_div(1, 4);
        assert_eq!(c.pulse(), 0b11);
        c.pulse();
        c.reset();
        assert_eq!(c.pulse(), 0b11);
        assert_eq!(c.pulse(), 0);
    }

    #[test]
    fn a_divisor_change_keeps_the_count() {
        let mut c = ClockDiv::<1>::new();
        c.set_div(0, 8);
        assert_eq!(c.pulse(), 1);
        for _ in 0..4 {
            assert_eq!(c.pulse(), 0);
        }
        // 5 pulses since it fired; /3 is already past: fires on the next pulse, then every 3rd.
        c.set_div(0, 3);
        let hits: Vec<usize> = (0..7).filter(|_| c.pulse() != 0).collect();
        assert_eq!(hits, vec![0, 3, 6]);
        // Raising it lets the count run on to the new divisor.
        c.set_div(0, 5); // count is 1 after pulse 6
        let hits: Vec<usize> = (0..6).filter(|_| c.pulse() != 0).collect();
        assert_eq!(hits, vec![4]);
    }

    #[test]
    fn no_divider_assigned_never_advances_and_xor_counts_exactly_one() {
        assert!(!Merge::Or.advances(0b1111, 0));
        assert!(!Merge::Xor.advances(0b1111, 0));
        assert!(Merge::Xor.advances(0b0110, 0b0100));
        assert!(!Merge::Xor.advances(0b0111, 0b0111));
        assert!(Merge::Or.advances(0b0111, 0b0111));
        // Four generators, two assigned: the unassigned ones do not count.
        assert!(Merge::Xor.advances(0b1101, 0b0011));
    }

    #[test]
    fn coprime_dividers_repeat_after_their_product() {
        let mut c = ClockDiv::<4>::new();
        for (k, n) in [2, 3, 5, 7].into_iter().enumerate() {
            c.set_div(k, n);
        }
        let seq: Vec<u32> = (0..420).map(|_| c.pulse()).collect();
        assert_eq!(seq[..210], seq[210..]);
        assert!((1..210).all(|p| seq[p] != 0b1111));
    }
}
