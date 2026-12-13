//! Patterns and pattern memory (S3.1, SPEC §2.1, §5 rows 25, 27, 29).
//!
//! A pattern is 32 steps (note volts, gate 1–8 eighths of the step with 8 a tie, accent,
//! rest, glide, ratchet 1–4) plus its end step, clock division, swing amount and swing
//! interval [SM p.19][SM p.22][SM p.25][SM p.31][SM p.38][SM p.46]. Memory is 64
//! locations in 8 banks of 8 [SM p.19], and there is always one active pattern, a
//! working copy of a location [SM p.33]: restore reloads it [SM p.32][SM p.40], save
//! writes it to a location [SM p.32][SM p.39].
//!
//! Initialized steps play −1 V at a 50 % gate [SM p.44][SM p.45]; an initialized pattern
//! ends at step 1 (row 27, the STEP-mode tutorial's single repeating note [SM p.33]).
//! Steps edited before keep their values when the end moves past them; steps never
//! edited are initialized as the end reaches them [SM p.44]. Step-write past the end
//! moves the end to the written step (row 27). Rotation moves the steps up to the end
//! one place left or right [SM p.46].
//!
//! Playback order (global, not stored, row 29) [SM p.41]: forward, reverse, pendulum
//! (the end steps play once per turn), random (uniform over the steps to the end, from
//! the engine's seeded generator).
//!
//! Both are exposed as data blocks: `pattern` (the active pattern, `PATTERN_LEN` values)
//! and `bank_1` … `bank_8` (8 locations each, `BANK_LEN` values), laid out by `Pattern::write_data` / `read_data`. Each
//! value is stored as its difference from the initialized pattern's, so a block of zeros
//! (a block's default, what a patch without the block loads) is the initialized pattern.

use dsp::rng::Rng;

pub const STEPS: usize = 32;
pub const BANKS: usize = 8;
pub const LOCATIONS: usize = 64;
/// The tie's gate length, eighths of the step [SM p.26].
pub const TIE: u8 = 8;
/// Note of an initialized step, volts [SM p.44].
pub const INIT_NOTE_V: f32 = -1.0;
/// Gate of an initialized step, eighths (50 %) [SM p.44].
pub const INIT_GATE: u8 = 4;
/// Clock division (and swing interval) of an initialized pattern: 1/16 (row 25).
pub const INIT_DIVISION: u8 = 16;
/// The 24 note values of the clock division and the swing interval, as in
/// controls.json `clock_division` choices: 2/1 … 1/64, each dotted, straight, triplet.
pub const DIVISIONS: usize = 24;

/// Length of note value `i` (0..24) in quarter notes.
pub fn division_quarters(i: u8) -> f64 {
    let i = usize::from(i.min(DIVISIONS as u8 - 1));
    let base = 8.0 / f64::from(1u32 << (i / 3)); // 2/1 = 8 quarters
    match i % 3 {
        0 => base * 1.5,
        1 => base,
        _ => base * 2.0 / 3.0,
    }
}

/// One step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub note_v: f32,
    /// Gate length in eighths of the step, 1..=8; 8 is a tie.
    pub gate: u8,
    pub accent: bool,
    pub rest: bool,
    pub glide: bool,
    /// Notes in the step, 1..=4.
    pub ratchet: u8,
    /// Edited since the pattern was initialized (the set-end fill rule).
    pub edited: bool,
}

impl Step {
    pub const INIT: Step = Step {
        note_v: INIT_NOTE_V,
        gate: INIT_GATE,
        accent: false,
        rest: false,
        glide: false,
        ratchet: 1,
        edited: false,
    };

    pub fn tie(&self) -> bool {
        self.gate >= TIE
    }
}

/// Values per step in the data layout.
pub const STEP_VALUES: usize = 7;
/// Header values: end, division, swing, swing interval.
pub const HEADER_VALUES: usize = 4;
/// Values per pattern in the data layout.
pub const PATTERN_LEN: usize = HEADER_VALUES + STEPS * STEP_VALUES;
/// Locations per bank, and the values of one bank's data block.
pub const PER_BANK: usize = LOCATIONS / BANKS;
pub const BANK_LEN: usize = PER_BANK * PATTERN_LEN;
/// The data blocks' common range: every value lies in it (controls.json `data`).
pub const DATA_MIN: f32 = -16.0;
pub const DATA_MAX: f32 = 31.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pattern {
    pub steps: [Step; STEPS],
    /// The last step that plays, 1..=32.
    pub end: u8,
    /// Clock division, index into the 24 note values.
    pub division: u8,
    /// Swing amount a in −1..1 (row 26; shown as −100..+100 %).
    pub swing: f32,
    /// Swing interval, index into the 24 note values.
    pub swing_interval: u8,
}

impl Default for Pattern {
    fn default() -> Self {
        Self::INIT
    }
}

impl Pattern {
    pub const INIT: Pattern = Pattern {
        steps: [Step::INIT; STEPS],
        end: 1,
        division: INIT_DIVISION,
        swing: 0.0,
        swing_interval: INIT_DIVISION,
    };

    /// Initialize: every step and the timing as new (SHIFT + RESET + PATTERN) [SM p.40].
    pub fn initialize(&mut self) {
        *self = Self::INIT;
    }

    /// Number of steps that play.
    pub fn len(&self) -> usize {
        usize::from(self.end.clamp(1, STEPS as u8))
    }

    /// Always at least one step.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// Sets the end step (1..=32). Steps past the old end that were never edited are
    /// initialized; edited steps keep their values [SM p.44][SM p.45].
    pub fn set_end(&mut self, end: u8) {
        let end = end.clamp(1, STEPS as u8);
        let old = self.len();
        for s in self.steps.iter_mut().take(usize::from(end)).skip(old) {
            if !s.edited {
                *s = Step::INIT;
            }
        }
        self.end = end;
    }

    /// Writes step `i` (0-based) and marks it edited; writing past the end moves the end
    /// to it (row 27).
    pub fn write(&mut self, i: usize, mut step: Step) {
        if i >= STEPS {
            return;
        }
        if i >= self.len() {
            self.set_end(i as u8 + 1);
        }
        step.edited = true;
        step.gate = step.gate.clamp(1, TIE);
        step.ratchet = step.ratchet.clamp(1, 4);
        self.steps[i] = step;
    }

    /// Rotates the playing steps one place: left (step 2 becomes step 1) or right
    /// [SM p.46].
    pub fn rotate(&mut self, left: bool) {
        let n = self.len();
        if left {
            self.steps[..n].rotate_left(1);
        } else {
            self.steps[..n].rotate_right(1);
        }
    }

    /// Writes the data layout into `out` (`PATTERN_LEN` values), each value relative to
    /// the initialized pattern's.
    pub fn write_data(&self, out: &mut [f32]) {
        if out.len() < PATTERN_LEN {
            return;
        }
        let rel = |v: u8, init: u8| f32::from(v) - f32::from(init);
        let flag = |b: bool| f32::from(u8::from(b));
        out[0] = rel(self.end, 1);
        out[1] = rel(self.division, INIT_DIVISION);
        out[2] = self.swing;
        out[3] = rel(self.swing_interval, INIT_DIVISION);
        for (s, o) in self.steps.iter().zip(
            out[HEADER_VALUES..]
                .as_chunks_mut::<STEP_VALUES>()
                .0
                .iter_mut(),
        ) {
            o[0] = s.note_v - INIT_NOTE_V;
            o[1] = rel(s.gate, INIT_GATE);
            o[2] = flag(s.accent);
            o[3] = flag(s.rest);
            o[4] = flag(s.glide);
            o[5] = rel(s.ratchet, 1);
            o[6] = flag(s.edited);
        }
    }

    /// Reads the data layout (`PATTERN_LEN` finite values); out-of-range values are
    /// clamped to what a step can hold.
    pub fn read_data(values: &[f32]) -> Option<Pattern> {
        if values.len() < PATTERN_LEN || values[..PATTERN_LEN].iter().any(|v| !v.is_finite()) {
            return None;
        }
        let int = |v: f32, init: u8, lo: u8, hi: u8| {
            libm::roundf(v + f32::from(init)).clamp(f32::from(lo), f32::from(hi)) as u8
        };
        let flag = |v: f32| v >= 0.5;
        let last = DIVISIONS as u8 - 1;
        let mut p = Pattern {
            end: int(values[0], 1, 1, STEPS as u8),
            division: int(values[1], INIT_DIVISION, 0, last),
            swing: values[2].clamp(-1.0, 1.0),
            swing_interval: int(values[3], INIT_DIVISION, 0, last),
            ..Pattern::INIT
        };
        for (s, v) in p
            .steps
            .iter_mut()
            .zip(values[HEADER_VALUES..].as_chunks::<STEP_VALUES>().0.iter())
        {
            *s = Step {
                note_v: (v[0] + INIT_NOTE_V).clamp(-5.0, 5.0),
                gate: int(v[1], INIT_GATE, 1, TIE),
                accent: flag(v[2]),
                rest: flag(v[3]),
                glide: flag(v[4]),
                ratchet: int(v[5], 1, 1, 4),
                edited: flag(v[6]),
            };
        }
        Some(p)
    }
}

/// The 64 locations and the active pattern.
#[derive(Clone, Debug)]
pub struct Memory {
    saved: [Pattern; LOCATIONS],
    /// The active pattern: a working copy of `location`.
    pub active: Pattern,
    location: u8,
    /// Saves so far (wrapping): the page stores the banks when it changes (S5.2).
    saves: u32,
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}

impl Memory {
    pub const fn new() -> Self {
        Self {
            saved: [Pattern::INIT; LOCATIONS],
            active: Pattern::INIT,
            location: 0,
            saves: 0,
        }
    }

    /// The active pattern's location (0..64: bank × 8 + pattern).
    pub fn location(&self) -> usize {
        usize::from(self.location)
    }

    pub fn saved(&self, loc: usize) -> &Pattern {
        &self.saved[loc.min(LOCATIONS - 1)]
    }

    /// Selects location `loc`: the active pattern becomes its saved copy.
    pub fn select(&mut self, loc: usize) {
        self.location = loc.min(LOCATIONS - 1) as u8;
        self.active = self.saved[self.location()];
    }

    /// Restore: the active pattern returns to its saved copy (PATTERN + RESET) [SM p.40].
    pub fn restore(&mut self) {
        self.active = self.saved[self.location()];
    }

    /// Save the active pattern to `loc`, which becomes the active location [SM p.32].
    pub fn save(&mut self, loc: usize) {
        self.location = loc.min(LOCATIONS - 1) as u8;
        self.saved[self.location()] = self.active;
        self.saves = self.saves.wrapping_add(1);
    }

    /// How many saves so far (wrapping).
    pub fn saves(&self) -> u32 {
        self.saves
    }

    /// Bank `bank` (0..8) in the data layout (`BANK_LEN` values).
    pub fn write_bank(&self, bank: usize, out: &mut [f32]) {
        if bank >= BANKS {
            return;
        }
        let saved = &self.saved[bank * PER_BANK..(bank + 1) * PER_BANK];
        for (p, o) in saved
            .iter()
            .zip(out.as_chunks_mut::<PATTERN_LEN>().0.iter_mut())
        {
            p.write_data(o);
        }
    }

    /// Replaces bank `bank`; the active pattern is not changed. False (and no change)
    /// when a pattern does not read.
    pub fn read_bank(&mut self, bank: usize, values: &[f32]) -> bool {
        if bank >= BANKS || values.len() < BANK_LEN {
            return false;
        }
        let mut next = [Pattern::INIT; PER_BANK];
        for (p, v) in next
            .iter_mut()
            .zip(values.as_chunks::<PATTERN_LEN>().0.iter())
        {
            match Pattern::read_data(v) {
                Some(q) => *p = q,
                None => return false,
            }
        }
        self.saved[bank * PER_BANK..(bank + 1) * PER_BANK].copy_from_slice(&next);
        true
    }
}

/// Playback order (row 29) [SM p.41].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Order {
    #[default]
    Forward,
    Reverse,
    Pendulum,
    Random,
}

/// Which step plays next.
#[derive(Clone, Debug)]
pub struct Playhead {
    pub order: Order,
    step: usize,
    /// Pendulum direction: true while going up.
    up: bool,
    rng: Rng,
}

impl Playhead {
    pub fn new(seed: u64) -> Self {
        Self {
            order: Order::Forward,
            step: 0,
            up: true,
            rng: Rng::stream(seed, 7),
        }
    }

    pub fn step(&self) -> usize {
        self.step
    }

    /// Goes to step `step` (step address, a selected step); the order carries on from it.
    pub fn go(&mut self, step: usize) {
        self.step = step.min(STEPS - 1);
    }

    /// Back to the first step of the order (RESET) [SM p.29].
    pub fn reset(&mut self, len: usize) {
        self.up = true;
        self.step = if self.order == Order::Reverse {
            len.max(1) - 1
        } else {
            0
        };
    }

    /// Moves to the next step of a pattern of `len` steps and returns it.
    pub fn advance(&mut self, len: usize) -> usize {
        let len = len.clamp(1, STEPS);
        let s = self.step.min(len - 1);
        self.step = match self.order {
            Order::Forward => (s + 1) % len,
            Order::Reverse => (s + len - 1) % len,
            Order::Pendulum if len == 1 => 0,
            Order::Pendulum => {
                if self.up && s + 1 >= len {
                    self.up = false;
                } else if !self.up && s == 0 {
                    self.up = true;
                }
                if self.up { s + 1 } else { s - 1 }
            }
            Order::Random => (self.rng.next_u32() as usize) % len,
        };
        self.step
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn division_lengths() {
        assert_eq!(division_quarters(16), 0.25); // 1/16
        assert_eq!(division_quarters(15), 0.375); // 1/16 dotted
        assert!((division_quarters(17) - 1.0 / 6.0).abs() < 1e-12); // 1/16 triplet
        assert_eq!(division_quarters(1), 8.0); // 2/1
        assert_eq!(division_quarters(22), 0.0625); // 1/64
    }

    /// [SM p.44][SM p.45]: an initialized pattern plays −1 V at 50 % on step 1; moving
    /// the end initializes the new steps, and steps edited before keep their values.
    #[test]
    fn initialize_and_the_set_end_fill_rule() {
        let mut p = Pattern::INIT;
        assert_eq!(p.len(), 1);
        assert_eq!(p.steps[0], Step::INIT);
        assert_eq!((Step::INIT.note_v, Step::INIT.gate), (-1.0, 4));
        p.set_end(8);
        assert!(p.steps[..8].iter().all(|s| *s == Step::INIT));
        // Edit step 6, shorten to 4, then extend again: step 6 comes back as edited.
        let edited = Step {
            note_v: 0.5,
            gate: 8,
            accent: true,
            ..Step::INIT
        };
        p.write(5, edited);
        p.steps[6].note_v = 3.0; // a stale value in a step never edited
        p.set_end(4);
        p.set_end(8);
        assert_eq!(
            p.steps[5],
            Step {
                edited: true,
                ..edited
            }
        );
        assert_eq!(p.steps[6], Step::INIT, "a never-edited step is initialized");
        p.initialize();
        assert_eq!(p, Pattern::INIT);
    }

    #[test]
    fn step_write_past_the_end_moves_it() {
        let mut p = Pattern::INIT;
        p.write(
            2,
            Step {
                note_v: 1.0,
                ..Step::INIT
            },
        );
        assert_eq!(p.end, 3);
        assert!(p.steps[1] == Step::INIT && p.steps[2].edited);
        p.write(40, Step::INIT); // no step 41: ignored
        assert_eq!(p.end, 3);
    }

    /// [SM p.46]: KB and STEP rotate the pattern left and right by one step.
    #[test]
    fn rotate_moves_the_playing_steps() {
        let mut p = Pattern::INIT;
        for i in 0..4 {
            p.write(
                i,
                Step {
                    note_v: i as f32,
                    ..Step::INIT
                },
            );
        }
        p.rotate(true);
        let notes: Vec<f32> = p.steps[..4].iter().map(|s| s.note_v).collect();
        assert_eq!(notes, [1.0, 2.0, 3.0, 0.0]);
        assert_eq!(p.steps[4], Step::INIT, "steps past the end stay");
        p.rotate(false);
        p.rotate(false);
        let notes: Vec<f32> = p.steps[..4].iter().map(|s| s.note_v).collect();
        assert_eq!(notes, [3.0, 0.0, 1.0, 2.0]);
    }

    /// [SM p.41]: forward, reverse, pendulum and random orders.
    #[test]
    fn playback_orders() {
        let run = |order, n: usize, len| {
            let mut h = Playhead::new(1);
            h.order = order;
            h.reset(len);
            let mut v = vec![h.step()];
            for _ in 1..n {
                v.push(h.advance(len));
            }
            v
        };
        assert_eq!(run(Order::Forward, 6, 4), [0, 1, 2, 3, 0, 1]);
        assert_eq!(run(Order::Reverse, 6, 4), [3, 2, 1, 0, 3, 2]);
        assert_eq!(run(Order::Pendulum, 9, 4), [0, 1, 2, 3, 2, 1, 0, 1, 2]);
        assert_eq!(run(Order::Pendulum, 3, 1), [0, 0, 0]);
        let r = run(Order::Random, 4000, 8);
        let mut count = [0usize; 8];
        r.iter().for_each(|&s| count[s] += 1);
        assert!(count.iter().all(|&c| (400..600).contains(&c)), "{count:?}");
        assert_eq!(r, run(Order::Random, 4000, 8), "seeded");
    }

    #[test]
    fn memory_save_restore_select() {
        let mut m = Memory::new();
        m.active.write(
            0,
            Step {
                note_v: 2.0,
                ..Step::INIT
            },
        );
        m.save(9);
        assert_eq!(m.location(), 9);
        m.active.write(
            0,
            Step {
                note_v: -3.0,
                ..Step::INIT
            },
        );
        m.restore();
        assert_eq!(m.active.steps[0].note_v, 2.0);
        m.select(0);
        assert_eq!(m.active, Pattern::INIT);
        m.select(9);
        assert_eq!(m.active.steps[0].note_v, 2.0);
    }

    #[test]
    fn data_layout_round_trips_and_clamps() {
        let mut p = Pattern::INIT;
        p.write(
            3,
            Step {
                note_v: -4.25,
                gate: 8,
                accent: true,
                rest: false,
                glide: true,
                ratchet: 3,
                edited: false,
            },
        );
        p.swing = -0.32;
        p.division = 13;
        let mut d = [0.0f32; PATTERN_LEN];
        p.write_data(&mut d);
        assert!(d.iter().all(|v| (DATA_MIN..=DATA_MAX).contains(v)));
        assert_eq!(Pattern::read_data(&d), Some(p));
        // Zeros are the initialized pattern (a block's default).
        assert_eq!(Pattern::read_data(&[0.0; PATTERN_LEN]), Some(Pattern::INIT));
        d[HEADER_VALUES + 1] = 99.0; // gate of step 1
        d[0] = -9.0;
        let q = Pattern::read_data(&d).unwrap();
        assert_eq!((q.steps[0].gate, q.end), (8, 1));
        d[5] = f32::NAN;
        assert_eq!(Pattern::read_data(&d), None);
        // A bank: round trip, and a bad pattern leaves it unchanged.
        let mut m = Memory::new();
        m.active = p;
        m.save(63); // bank 8, pattern 8
        let mut bank = vec![0.0f32; BANK_LEN];
        m.write_bank(7, &mut bank);
        let mut n = Memory::new();
        assert!(n.read_bank(7, &bank));
        assert_eq!(n.saved(63), &p);
        assert_eq!(n.saved(55), &Pattern::INIT);
        bank[PATTERN_LEN * 2] = f32::INFINITY;
        assert!(!n.read_bank(7, &bank));
        assert_eq!(n.saved(63), &p);
        assert!(!n.read_bank(8, &bank));
    }
}
