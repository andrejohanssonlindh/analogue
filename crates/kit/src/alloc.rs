//! Voice assignment and unison (P8.5) [SPEC §6.5, §6.6; D-009].
//!
//! Poly (D-009): each voice keeps the key it last played and a "last assigned" stamp.
//! - A key that a voice holds or last held goes back to that voice (repeated notes key the
//!   same voice).
//! - Otherwise the free voice (gate off) assigned longest ago is used; ties go to the
//!   lowest voice number, so from reset the order is voice 1, 2, 3, ...
//! - With every voice gated, the voice assigned longest ago is stolen; its key stops even
//!   though it is still held, and that key's release is then ignored.
//! - Released voices keep their key (and their release segment) until reassigned.
//! - `reset` (after TUNE / Retune) restarts assignment at voice 1.
//!
//! Unison (SPEC §6.6): every voice plays the lowest held key (low-note priority); gates
//! open together; a new key retriggers the envelopes only if no key was held; releasing
//! the lowest key moves all voices to the next lowest held key without a retrigger; the
//! gates close when the last key is released.
//!
//! Fixed-size state, no allocation: up to `MAX_VOICES` voices, 128 keys.

/// Most voices the engine supports (voice-count setting 1-10, PLAN Phase 9).
pub const MAX_VOICES: usize = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Voice {
    key: Option<u8>,
    gate: bool,
    stamp: u64,
}

/// What a key event did to the voices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Poly: `voice` now plays `key` with a new gate edge; `stolen` is the key it cut off.
    Assign {
        voice: usize,
        key: u8,
        stolen: Option<u8>,
    },
    /// Poly: `voice`'s gate closed.
    Release { voice: usize },
    /// Unison: all voices go to `key`; `retrigger` = new gate edge (no key was held).
    UnisonPitch { key: u8, retrigger: bool },
    /// Unison: last key released, all gates close.
    UnisonRelease,
    /// Nothing changed (e.g. the release of a key whose voice was stolen).
    None,
}

#[derive(Clone, Debug)]
pub struct Allocator {
    voices: [Voice; MAX_VOICES],
    n: usize,
    clock: u64,
    held: [bool; 128],
    unison: bool,
}

impl Allocator {
    /// `n` voices (clamped to 1..=MAX_VOICES).
    pub fn new(n: usize) -> Self {
        Self {
            voices: [Voice::default(); MAX_VOICES],
            n: n.clamp(1, MAX_VOICES),
            clock: 0,
            held: [false; 128],
            unison: false,
        }
    }

    pub fn voices(&self) -> usize {
        self.n
    }

    /// After TUNE / Retune: assignment restarts at voice 1; all gates close.
    pub fn reset(&mut self) {
        self.voices = [Voice::default(); MAX_VOICES];
        self.clock = 0;
        self.held = [false; 128];
    }

    /// Switch unison on or off. Held keys stay held; voices are released.
    pub fn set_unison(&mut self, on: bool) {
        self.unison = on;
        for v in &mut self.voices[..self.n] {
            v.gate = false;
        }
    }

    /// Key and gate of voice `i`.
    pub fn voice(&self, i: usize) -> (Option<u8>, bool) {
        let v = &self.voices[i];
        (v.key, v.gate)
    }

    /// Whether `key` is down as far as the allocator knows.
    pub fn is_held(&self, key: u8) -> bool {
        self.held[usize::from(key.min(127))]
    }

    fn lowest_held(&self) -> Option<u8> {
        self.held.iter().position(|&h| h).map(|k| k as u8)
    }

    pub fn note_on(&mut self, key: u8) -> Action {
        let key = key.min(127);
        if self.unison {
            let any_before = self.lowest_held().is_some();
            self.held[usize::from(key)] = true;
            let low = self.lowest_held().unwrap_or(key);
            for v in &mut self.voices[..self.n] {
                v.key = Some(low);
                v.gate = true;
            }
            return Action::UnisonPitch {
                key: low,
                retrigger: !any_before,
            };
        }
        self.held[usize::from(key)] = true;
        self.clock += 1;
        let vs = &self.voices[..self.n];
        let pick = vs
            .iter()
            .position(|v| v.key == Some(key))
            .or_else(|| oldest(vs, |v| !v.gate))
            .or_else(|| oldest(vs, |_| true))
            .unwrap_or(0);
        let v = &mut self.voices[pick];
        let stolen = if v.gate && v.key != Some(key) {
            v.key
        } else {
            None
        };
        *v = Voice {
            key: Some(key),
            gate: true,
            stamp: self.clock,
        };
        Action::Assign {
            voice: pick,
            key,
            stolen,
        }
    }

    pub fn note_off(&mut self, key: u8) -> Action {
        let key = key.min(127);
        self.held[usize::from(key)] = false;
        if self.unison {
            return match self.lowest_held() {
                Some(low) => {
                    for v in &mut self.voices[..self.n] {
                        v.key = Some(low);
                    }
                    Action::UnisonPitch {
                        key: low,
                        retrigger: false,
                    }
                }
                None => {
                    for v in &mut self.voices[..self.n] {
                        v.gate = false;
                    }
                    Action::UnisonRelease
                }
            };
        }
        match self.voices[..self.n]
            .iter()
            .position(|v| v.gate && v.key == Some(key))
        {
            Some(i) => {
                self.voices[i].gate = false;
                Action::Release { voice: i }
            }
            None => Action::None,
        }
    }
}

/// Index of the voice with the smallest stamp among those matching `f` (lowest index on a
/// tie).
fn oldest(vs: &[Voice], f: impl Fn(&Voice) -> bool) -> Option<usize> {
    let mut best: Option<(u64, usize)> = None;
    for (i, v) in vs.iter().enumerate() {
        if f(v) && best.is_none_or(|(s, _)| v.stamp < s) {
            best = Some((v.stamp, i));
        }
    }
    best.map(|(_, i)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(a: &mut Allocator, k: u8) -> usize {
        match a.note_on(k) {
            Action::Assign { voice, .. } => voice,
            x => panic!("{x:?}"),
        }
    }

    /// SPEC §6.5: first key voice 1, second voice 2, ...; after five, the earliest-used
    /// voice is reassigned to each new note.
    #[test]
    fn rotation() {
        let mut a = Allocator::new(5);
        let mut got = Vec::new();
        for k in [60u8, 62, 64, 65, 67, 69, 71, 72] {
            got.push(on(&mut a, k));
            a.note_off(k);
        }
        assert_eq!(got, [0, 1, 2, 3, 4, 0, 1, 2]);
    }

    /// Repeated notes key the same voice, even after other notes in between.
    #[test]
    fn repeated_note_same_voice() {
        let mut a = Allocator::new(5);
        let mut got = Vec::new();
        for k in [60u8, 60, 62, 60, 64, 62] {
            got.push(on(&mut a, k));
            a.note_off(k);
        }
        assert_eq!(got, [0, 0, 1, 0, 2, 1]);
    }

    /// Five keys held, a sixth steals the oldest note's voice; that key stays silent even
    /// though held, and its release is ignored.
    #[test]
    fn sixth_key_steals_oldest() {
        let mut a = Allocator::new(5);
        for k in [60u8, 62, 64, 65, 67] {
            on(&mut a, k);
        }
        assert_eq!(
            a.note_on(69),
            Action::Assign {
                voice: 0,
                key: 69,
                stolen: Some(60)
            }
        );
        assert_eq!(
            a.note_on(71),
            Action::Assign {
                voice: 1,
                key: 71,
                stolen: Some(62)
            }
        );
        assert_eq!(a.note_off(60), Action::None);
        assert_eq!(a.voice(0), (Some(69), true));
        assert_eq!(a.note_off(69), Action::Release { voice: 0 });
    }

    /// A released voice is preferred over stealing; among free voices, the one assigned
    /// longest ago.
    #[test]
    fn free_voice_before_steal() {
        let mut a = Allocator::new(5);
        for k in [60u8, 62, 64, 65, 67] {
            on(&mut a, k);
        }
        a.note_off(64); // voice 2 free
        a.note_off(62); // voice 1 free, but voice 1 was assigned earlier
        assert_eq!(on(&mut a, 70), 1);
        assert_eq!(on(&mut a, 72), 2);
        assert_eq!(
            a.note_on(74),
            Action::Assign {
                voice: 0,
                key: 74,
                stolen: Some(60)
            }
        );
    }

    /// After TUNE the first voice assigned is voice 1.
    #[test]
    fn reset_restarts_at_voice_one() {
        let mut a = Allocator::new(5);
        for k in [60u8, 62, 64] {
            on(&mut a, k);
            a.note_off(k);
        }
        a.reset();
        assert_eq!(on(&mut a, 70), 0);
        assert_eq!(on(&mut a, 71), 1);
    }

    /// Voice count setting: 1 and 10 voices.
    #[test]
    fn voice_counts() {
        let mut a = Allocator::new(1);
        assert_eq!(on(&mut a, 60), 0);
        assert_eq!(
            a.note_on(62),
            Action::Assign {
                voice: 0,
                key: 62,
                stolen: Some(60)
            }
        );
        let mut a = Allocator::new(10);
        let got: Vec<usize> = (0..12u8).map(|k| on(&mut a, 60 + k)).collect();
        assert_eq!(got, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1]);
        assert_eq!(Allocator::new(0).voices(), 1);
        assert_eq!(Allocator::new(99).voices(), MAX_VOICES);
    }

    /// SPEC §6.6: unison plays the lowest held key on all voices; retrigger only from no
    /// keys held; release of the lowest moves to the next lowest without retrigger.
    #[test]
    fn unison_low_note_priority() {
        let mut a = Allocator::new(5);
        a.set_unison(true);
        assert_eq!(
            a.note_on(64),
            Action::UnisonPitch {
                key: 64,
                retrigger: true
            }
        );
        assert_eq!(
            a.note_on(67),
            Action::UnisonPitch {
                key: 64,
                retrigger: false
            }
        );
        assert_eq!(
            a.note_on(60),
            Action::UnisonPitch {
                key: 60,
                retrigger: false
            }
        );
        assert!((0..5).all(|i| a.voice(i) == (Some(60), true)));
        assert_eq!(
            a.note_off(60),
            Action::UnisonPitch {
                key: 64,
                retrigger: false
            }
        );
        assert_eq!(
            a.note_off(67),
            Action::UnisonPitch {
                key: 64,
                retrigger: false
            }
        );
        assert_eq!(a.note_off(64), Action::UnisonRelease);
        assert!((0..5).all(|i| !a.voice(i).1));
        assert_eq!(
            a.note_on(62),
            Action::UnisonPitch {
                key: 62,
                retrigger: true
            }
        );
    }
}
