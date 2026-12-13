//! Monophonic note priority (J3): a stack of up to 16 held notes. The sounding note is
//! the last, lowest or highest held; on release it returns to the next by priority.
//! `legato` tells whether a new note arrived while another was held (no retrigger on
//! instruments that slide or skip the envelope attack then). Pressing the sounding key
//! again (a repeated MIDI note-on) is legato too: the key was held, so no retrigger.

/// Which held note sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    Last,
    Low,
    High,
}

/// The result of a key event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonoEvent {
    /// Nothing changed for the voice.
    None,
    /// Play `note`; `legato` if a note was already sounding.
    Play {
        note: u8,
        velocity: u8,
        legato: bool,
    },
    /// Every key is up.
    Release,
}

const N: usize = 16;

/// Held notes in press order (oldest first).
#[derive(Clone, Copy, Debug)]
pub struct MonoNotes {
    notes: [(u8, u8); N],
    len: usize,
    priority: Priority,
    sounding: Option<u8>,
}

impl MonoNotes {
    pub const fn new(priority: Priority) -> Self {
        Self {
            notes: [(0, 0); N],
            len: 0,
            priority,
            sounding: None,
        }
    }

    pub fn set_priority(&mut self, p: Priority) {
        self.priority = p;
    }

    pub fn priority(&self) -> Priority {
        self.priority
    }

    /// The sounding note, if any key is held.
    pub fn sounding(&self) -> Option<u8> {
        self.sounding
    }

    /// Number of held keys.
    pub fn held(&self) -> usize {
        self.len
    }

    fn pick(&self) -> Option<(u8, u8)> {
        let held = &self.notes[..self.len];
        match self.priority {
            Priority::Last => held.last().copied(),
            Priority::Low => held.iter().copied().min_by_key(|n| n.0),
            Priority::High => held.iter().copied().max_by_key(|n| n.0),
        }
    }

    fn remove(&mut self, note: u8) -> bool {
        if let Some(i) = self.notes[..self.len].iter().position(|n| n.0 == note) {
            self.notes.copy_within(i + 1..self.len, i);
            self.len -= 1;
            true
        } else {
            false
        }
    }

    /// A key goes down. With 16 held, the oldest is dropped.
    pub fn press(&mut self, note: u8, velocity: u8) -> MonoEvent {
        self.remove(note);
        if self.len == N {
            self.notes.copy_within(1..N, 0);
            self.len -= 1;
        }
        self.notes[self.len] = (note, velocity);
        self.len += 1;
        self.update(true)
    }

    /// A key goes up.
    pub fn release(&mut self, note: u8) -> MonoEvent {
        if !self.remove(note) {
            return MonoEvent::None;
        }
        self.update(false)
    }

    /// Every key up (all notes off, panic).
    pub fn clear(&mut self) -> MonoEvent {
        self.len = 0;
        self.update(false)
    }

    fn update(&mut self, pressed: bool) -> MonoEvent {
        let was = self.sounding;
        match self.pick() {
            None => {
                self.sounding = None;
                if was.is_some() {
                    MonoEvent::Release
                } else {
                    MonoEvent::None
                }
            }
            Some((note, velocity)) => {
                self.sounding = Some(note);
                // A press always plays (a retrigger of the same pitch included); a release
                // plays only when the sounding note changes.
                if pressed || was != Some(note) {
                    MonoEvent::Play {
                        note,
                        velocity,
                        legato: was.is_some(),
                    }
                } else {
                    MonoEvent::None
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(note: u8, legato: bool) -> MonoEvent {
        MonoEvent::Play {
            note,
            velocity: 100,
            legato,
        }
    }

    #[test]
    fn last_note_returns_to_the_latest_held() {
        let mut m = MonoNotes::new(Priority::Last);
        assert_eq!(m.press(60, 100), play(60, false));
        assert_eq!(m.press(64, 100), play(64, true));
        assert_eq!(m.press(67, 100), play(67, true));
        assert_eq!(m.release(64), MonoEvent::None, "not sounding");
        assert_eq!(m.release(67), play(60, true));
        assert_eq!(m.release(60), MonoEvent::Release);
        assert_eq!(m.release(60), MonoEvent::None);
    }

    #[test]
    fn low_and_high_priority() {
        let mut lo = MonoNotes::new(Priority::Low);
        assert_eq!(lo.press(64, 100), play(64, false));
        assert_eq!(
            lo.press(67, 100),
            MonoEvent::Play {
                note: 64,
                velocity: 100,
                legato: true
            }
        );
        assert_eq!(lo.press(60, 100), play(60, true));
        assert_eq!(lo.release(60), play(64, true));
        let mut hi = MonoNotes::new(Priority::High);
        hi.press(64, 100);
        assert_eq!(
            hi.press(60, 100),
            MonoEvent::Play {
                note: 64,
                velocity: 100,
                legato: true
            }
        );
        assert_eq!(hi.press(72, 100), play(72, true));
        assert_eq!(hi.release(72), play(64, true));
    }

    #[test]
    fn sixteen_held_drops_the_oldest() {
        let mut m = MonoNotes::new(Priority::Last);
        for n in 0..20 {
            m.press(40 + n, 100);
        }
        assert_eq!(m.held(), 16);
        for n in (44..60).rev() {
            m.release(n);
        }
        assert_eq!(m.sounding(), None, "40..43 were dropped");
        assert_eq!(m.clear(), MonoEvent::None);
    }
}
