//! Arpeggiator (P15.2, D-053). Post-original: the rev3 has none; nothing here is a
//! hardware fact. Sits between the keys and the voice allocator: the engine passes key
//! presses here while the arp is on and plays what `tick` returns.
//!
//! Clock: step lengths in f64 samples, accumulated, so the grid does not drift; the first
//! step falls on the sample the first key arrives. Swing lengthens the first step of each
//! pair. Gate is a fraction of the step (1.0 = legato: the note ends as the next starts).
//! Fixed-size state only: no allocation.

use dsp::rng::Rng;

/// Most keys the arp tracks at once (further keys are ignored until one is released).
pub const MAX_KEYS: usize = 16;
/// Widest octave span.
pub const MAX_OCTAVES: usize = 4;
const MAX_NOTES: usize = MAX_KEYS * MAX_OCTAVES;
const MAX_SEQ: usize = 2 * MAX_NOTES;
/// Most events one sample can produce: every sounding note off, then a chord on.
pub const MAX_OUT: usize = 2 * MAX_NOTES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    /// Ascending pitch over every octave, each note once (D-053).
    Up,
    Down,
    /// Up then down, the top and bottom notes once.
    UpDown,
    /// Up then down, the top and bottom notes twice.
    UpDownInclusive,
    /// Down then up, the bottom and top notes once.
    DownUp,
    /// The order the keys were pressed.
    AsPlayed,
    /// Any note, never the same twice in a row (with two or more).
    Random,
    /// One step up or down the ascending list at random (always a new note).
    Walk,
    /// Lowest, highest, second lowest, second highest, ...
    Converge,
    /// Converge backwards: from the middle outwards.
    Diverge,
    /// The lowest note between each of the others, ascending.
    Thumb,
    /// The highest note between each of the others, ascending.
    Pinky,
    /// Every held note at once, one octave per step (octaves above 127 are skipped).
    Chord,
}

impl Pattern {
    pub const ALL: [Pattern; 13] = [
        Pattern::Up,
        Pattern::Down,
        Pattern::UpDown,
        Pattern::UpDownInclusive,
        Pattern::DownUp,
        Pattern::AsPlayed,
        Pattern::Random,
        Pattern::Walk,
        Pattern::Converge,
        Pattern::Diverge,
        Pattern::Thumb,
        Pattern::Pinky,
        Pattern::Chord,
    ];

    /// The pattern for a knob position (0..=12, rounded).
    pub fn from_knob(v: f32) -> Self {
        let i = if v.is_finite() { libm::roundf(v) } else { 0.0 };
        Self::ALL[(i.clamp(0.0, 12.0)) as usize]
    }
}

/// Beats per step for each DIVISION position: 1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32.
pub const DIVISION_BEATS: [f64; 6] = [1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];

/// The arp's panel values as the controls carry them (D-053 ranges): pattern 0-12,
/// octaves 1-4, tempo 40-240 BPM, division 0-5, gate 5-100 %, swing 50-75 %, latch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panel {
    pub pattern: f32,
    pub octaves: f32,
    pub tempo: f32,
    pub division: f32,
    pub gate: f32,
    pub swing: f32,
    pub latch: bool,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            pattern: 0.0,
            octaves: 1.0,
            tempo: 120.0,
            division: 3.0,
            gate: 50.0,
            swing: 50.0,
            latch: false,
        }
    }
}

/// Arp settings in their own units (`from_panel` converts the panel values).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    pub pattern: Pattern,
    /// 1..=4.
    pub octaves: usize,
    pub bpm: f64,
    /// Index into `DIVISION_BEATS`.
    pub division: usize,
    /// Fraction of the step the note sounds, 0.05..=1.
    pub gate: f64,
    /// Share of a pair of steps taken by the first, 0.5..=0.75.
    pub swing: f64,
    pub latch: bool,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            pattern: Pattern::Up,
            octaves: 1,
            bpm: 120.0,
            division: 3,
            gate: 0.5,
            swing: 0.5,
            latch: false,
        }
    }
}

impl Params {
    /// From the panel values (an instrument's arp controls).
    pub fn from_panel(l: &Panel) -> Self {
        let round = |v: f32, lo: f32, hi: f32| {
            if v.is_finite() {
                libm::roundf(v).clamp(lo, hi)
            } else {
                lo
            }
        };
        let fin = |v: f32, d: f32| if v.is_finite() { v } else { d };
        Self {
            pattern: Pattern::from_knob(l.pattern),
            octaves: round(l.octaves, 1.0, MAX_OCTAVES as f32) as usize,
            bpm: f64::from(fin(l.tempo, 120.0).clamp(40.0, 240.0)),
            division: round(l.division, 0.0, 5.0) as usize,
            gate: f64::from(fin(l.gate, 50.0).clamp(5.0, 100.0)) / 100.0,
            swing: f64::from(fin(l.swing, 50.0).clamp(50.0, 75.0)) / 100.0,
            latch: l.latch,
        }
    }

    /// Samples per step before swing.
    pub fn step_samples(&self, fs: f64) -> f64 {
        fs * 60.0 / self.bpm * DIVISION_BEATS[self.division.min(DIVISION_BEATS.len() - 1)]
    }
}

/// What the arp asks the voices to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    On { note: u8, velocity: u8 },
    Off { note: u8 },
}

/// Events from one `tick`.
pub struct OutBuf {
    ev: [Out; MAX_OUT],
    n: usize,
}

impl Default for OutBuf {
    fn default() -> Self {
        Self {
            ev: [Out::Off { note: 0 }; MAX_OUT],
            n: 0,
        }
    }
}

impl OutBuf {
    pub fn events(&self) -> &[Out] {
        &self.ev[..self.n]
    }

    fn push(&mut self, e: Out) {
        if self.n < MAX_OUT {
            self.ev[self.n] = e;
            self.n += 1;
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Key {
    note: u8,
    velocity: u8,
}

/// A small fixed list of keys in press order.
#[derive(Clone, Copy)]
struct Keys {
    k: [Key; MAX_KEYS],
    n: usize,
}

impl Keys {
    const EMPTY: Self = Self {
        k: [Key {
            note: 0,
            velocity: 0,
        }; MAX_KEYS],
        n: 0,
    };

    fn as_slice(&self) -> &[Key] {
        &self.k[..self.n]
    }

    fn position(&self, note: u8) -> Option<usize> {
        self.as_slice().iter().position(|k| k.note == note)
    }

    fn add(&mut self, note: u8, velocity: u8) -> bool {
        if let Some(i) = self.position(note) {
            self.k[i].velocity = velocity;
            return false;
        }
        if self.n == MAX_KEYS {
            return false;
        }
        self.k[self.n] = Key { note, velocity };
        self.n += 1;
        true
    }

    fn remove(&mut self, note: u8) -> bool {
        let Some(i) = self.position(note) else {
            return false;
        };
        self.k.copy_within(i + 1..self.n, i);
        self.n -= 1;
        true
    }
}

pub struct Arp {
    fs: f64,
    /// Keys physically down, in press order.
    down: Keys,
    /// The notes the arp plays (the keys down, or with latch the last set).
    set: Keys,
    /// The set spread over the octaves: every note once, in ascending pitch.
    asc: [Key; MAX_NOTES],
    /// The same in press order, octave by octave (each note once).
    played: [Key; MAX_NOTES],
    n_notes: usize,
    /// Chord: the set's notes per octave, ascending; block `b` ends at `block_end[b]`.
    chord: [Key; MAX_NOTES],
    block_end: [usize; MAX_OCTAVES],
    n_blocks: usize,
    /// The pattern's cycle (not used by Random, Walk and Chord).
    seq: [Key; MAX_SEQ],
    n_seq: usize,
    built_for: Option<(Pattern, usize)>,
    /// Position in `seq` (in `asc` for Random and Walk); `usize::MAX` before the first step.
    pos: usize,
    /// The note of the last single-note step, to keep the place when the notes change.
    last: Option<u8>,
    steps: u64,
    sounding: [u8; MAX_NOTES],
    n_sounding: usize,
    running: bool,
    to_step: f64,
    to_off: f64,
    rng: Rng,
}

impl Arp {
    pub fn new(fs: f64, seed: u64) -> Self {
        Self {
            fs,
            down: Keys::EMPTY,
            set: Keys::EMPTY,
            asc: [Key::default(); MAX_NOTES],
            played: [Key::default(); MAX_NOTES],
            n_notes: 0,
            chord: [Key::default(); MAX_NOTES],
            block_end: [0; MAX_OCTAVES],
            n_blocks: 0,
            seq: [Key::default(); MAX_SEQ],
            n_seq: 0,
            built_for: None,
            pos: 0,
            last: None,
            steps: 0,
            sounding: [0; MAX_NOTES],
            n_sounding: 0,
            running: false,
            to_step: 0.0,
            to_off: f64::INFINITY,
            rng: Rng::new(seed ^ 0xa4b_0000),
        }
    }

    /// A key went down. With latch, the first key after all were released starts a new set.
    pub fn key_down(&mut self, note: u8, velocity: u8, latch: bool) {
        if latch && self.down.n == 0 {
            self.set = Keys::EMPTY;
        }
        self.down.add(note, velocity);
        if self.set.add(note, velocity) {
            self.built_for = None;
        }
    }

    /// A key went up; without latch its note leaves the set.
    pub fn key_up(&mut self, note: u8, latch: bool) {
        self.down.remove(note);
        if !latch && self.set.remove(note) {
            self.built_for = None;
        }
    }

    /// Latch was switched off: notes no longer held leave the set.
    pub fn unlatch(&mut self) {
        self.set = self.down;
        self.built_for = None;
    }

    /// Keys physically down (note, velocity), in press order.
    pub fn held(&self) -> impl Iterator<Item = (u8, u8)> + '_ {
        self.down.as_slice().iter().map(|k| (k.note, k.velocity))
    }

    /// Notes the arp is sounding now.
    pub fn sounding(&self) -> &[u8] {
        &self.sounding[..self.n_sounding]
    }

    /// Stop: offs for every sounding note; the set is kept (keys still held).
    pub fn stop(&mut self, out: &mut OutBuf) {
        self.release_all(out);
        self.running = false;
    }

    fn release_all(&mut self, out: &mut OutBuf) {
        for &n in &self.sounding[..self.n_sounding] {
            out.push(Out::Off { note: n });
        }
        self.n_sounding = 0;
        self.to_off = f64::INFINITY;
    }

    /// Advance one sample; `out` receives this sample's events (cleared first).
    pub fn tick(&mut self, p: &Params, out: &mut OutBuf) {
        out.n = 0;
        if self.set.n == 0 {
            if self.running {
                self.stop(out);
            }
            return;
        }
        if !self.running {
            self.running = true;
            self.steps = 0;
            self.pos = usize::MAX; // before the first step
            self.last = None;
            self.to_step = 0.0;
            self.to_off = f64::INFINITY;
        }
        if self.built_for != Some((p.pattern, p.octaves)) {
            self.build(p.pattern, p.octaves);
        }
        if self.to_off <= 0.0 {
            self.release_all(out);
        }
        if self.to_step <= 0.0 {
            self.release_all(out);
            self.step(p, out);
            let pair = 2.0 * p.step_samples(self.fs);
            let first = self.steps.is_multiple_of(2);
            let len = if first {
                pair * p.swing
            } else {
                pair * (1.0 - p.swing)
            };
            self.steps += 1;
            self.to_step += len;
            self.to_off = if p.gate >= 1.0 {
                f64::INFINITY
            } else {
                len * p.gate
            };
        }
        self.to_step -= 1.0;
        self.to_off -= 1.0;
    }

    fn sound(&mut self, k: Key, out: &mut OutBuf) {
        if self.n_sounding < MAX_NOTES && !self.sounding().contains(&k.note) {
            self.sounding[self.n_sounding] = k.note;
            self.n_sounding += 1;
            out.push(Out::On {
                note: k.note,
                velocity: k.velocity,
            });
        }
    }

    fn step(&mut self, p: &Params, out: &mut OutBuf) {
        let n = self.n_notes;
        if n == 0 {
            return;
        }
        match p.pattern {
            Pattern::Chord => {
                let b = (self.steps as usize) % self.n_blocks.max(1);
                let start = if b == 0 { 0 } else { self.block_end[b - 1] };
                for i in start..self.block_end[b] {
                    self.sound(self.chord[i], out);
                }
            }
            Pattern::Random => {
                // `asc` holds each note once, so another index is another note.
                let mut i = (self.rng.next_u32() as usize) % n;
                if n > 1 && Some(self.asc[i].note) == self.last {
                    i = (i + 1 + (self.rng.next_u32() as usize) % (n - 1)) % n;
                }
                self.pos = i;
                self.last = Some(self.asc[i].note);
                self.sound(self.asc[i], out);
            }
            Pattern::Walk => {
                let i = if self.pos >= n {
                    0
                } else if self.pos == 0 {
                    usize::from(n > 1)
                } else if self.pos == n - 1 || self.rng.next_u32() & 1 == 0 {
                    self.pos - 1
                } else {
                    self.pos + 1
                };
                self.pos = i;
                self.last = Some(self.asc[i].note);
                self.sound(self.asc[i], out);
            }
            _ => {
                let i = if self.pos == usize::MAX {
                    0
                } else {
                    (self.pos + 1) % self.n_seq
                };
                self.pos = i;
                self.last = Some(self.seq[i].note);
                self.sound(self.seq[i], out);
            }
        }
    }

    /// Spread the set over the octaves and lay out the pattern's cycle.
    fn build(&mut self, pattern: Pattern, octaves: usize) {
        let octaves = octaves.clamp(1, MAX_OCTAVES);
        // Ascending: sort the set by note (insertion sort, no allocation).
        let mut sorted = self.set;
        let s = &mut sorted.k[..sorted.n];
        for i in 1..s.len() {
            let mut j = i;
            while j > 0 && s[j - 1].note > s[j].note {
                s.swap(j - 1, j);
                j -= 1;
            }
        }
        // Octave by octave: the chord blocks (ascending) and the press order. Notes above
        // 127 are dropped; a note already there from a lower octave is not added again.
        let (mut n, mut m, mut c, mut b) = (0, 0, 0, 0);
        for o in 0..octaves {
            let shift = 12 * o as u16;
            let block = c;
            for k in sorted.as_slice() {
                if u16::from(k.note) + shift <= 127 {
                    self.chord[c] = Key {
                        note: k.note + shift as u8,
                        ..*k
                    };
                    c += 1;
                }
            }
            if c > block {
                self.block_end[b] = c;
                b += 1;
            }
            for k in self.set.as_slice() {
                let note = u16::from(k.note) + shift;
                if note <= 127 && !self.played[..m].iter().any(|q| u16::from(q.note) == note) {
                    self.played[m] = Key {
                        note: note as u8,
                        ..*k
                    };
                    m += 1;
                }
            }
        }
        self.n_blocks = b;
        // Ascending pitch over every octave: the distinct notes, sorted (insertion sort).
        for &k in &self.played[..m] {
            let mut j = n;
            while j > 0 && self.asc[j - 1].note > k.note {
                self.asc[j] = self.asc[j - 1];
                j -= 1;
            }
            self.asc[j] = k;
            n += 1;
        }
        self.n_notes = n;
        let a = &self.asc[..n];
        let mut len = 0;
        let mut push = |k: Key, seq: &mut [Key; MAX_SEQ]| {
            seq[len] = k;
            len += 1;
        };
        let seq = &mut self.seq;
        match pattern {
            Pattern::Up | Pattern::Random | Pattern::Walk | Pattern::Chord => {
                a.iter().for_each(|&k| push(k, seq));
            }
            Pattern::Down => a.iter().rev().for_each(|&k| push(k, seq)),
            Pattern::UpDown => {
                a.iter().for_each(|&k| push(k, seq));
                if n > 2 {
                    a[1..n - 1].iter().rev().for_each(|&k| push(k, seq));
                }
            }
            Pattern::UpDownInclusive => {
                a.iter().for_each(|&k| push(k, seq));
                if n > 1 {
                    a.iter().rev().for_each(|&k| push(k, seq));
                }
            }
            Pattern::DownUp => {
                a.iter().rev().for_each(|&k| push(k, seq));
                if n > 2 {
                    a[1..n - 1].iter().for_each(|&k| push(k, seq));
                }
            }
            Pattern::AsPlayed => self.played[..m].iter().for_each(|&k| push(k, seq)),
            Pattern::Converge | Pattern::Diverge => {
                let (mut lo, mut hi) = (0usize, n);
                let mut take_low = true;
                while lo < hi {
                    if take_low {
                        push(a[lo], seq);
                        lo += 1;
                    } else {
                        hi -= 1;
                        push(a[hi], seq);
                    }
                    take_low = !take_low;
                }
            }
            Pattern::Thumb => {
                if n == 1 {
                    push(a[0], seq);
                }
                for &k in &a[1..] {
                    push(a[0], seq);
                    push(k, seq);
                }
            }
            Pattern::Pinky => {
                if n == 1 {
                    push(a[0], seq);
                }
                for &k in &a[..n.saturating_sub(1)] {
                    push(k, seq);
                    push(a[n - 1], seq);
                }
            }
        }
        if pattern == Pattern::Diverge {
            seq[..len].reverse();
        }
        self.n_seq = len.max(1);
        if len == 0 {
            self.seq[0] = self.asc[0];
        }
        // Keep the place when the notes change mid-run: continue after the last note
        // played if it is still there, else from the same index.
        if self.pos != usize::MAX {
            let list = match pattern {
                Pattern::Random | Pattern::Walk => &self.asc[..n],
                _ => &self.seq[..self.n_seq],
            };
            let at = self
                .last
                .and_then(|l| list.iter().position(|k| k.note == l));
            self.pos = at.unwrap_or(self.pos % list.len().max(1));
        }
        self.built_for = Some((pattern, octaves));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f64 = 48_000.0;

    fn arp_with(notes: &[u8]) -> Arp {
        let mut a = Arp::new(FS, 1);
        for &n in notes {
            a.key_down(n, 100, false);
        }
        a
    }

    /// Notes switched on at each step, for `steps` steps.
    fn run(a: &mut Arp, p: &Params, steps: usize) -> std::vec::Vec<std::vec::Vec<u8>> {
        let mut out = OutBuf::default();
        let mut got = std::vec::Vec::new();
        let mut guard = 0;
        while got.len() < steps {
            a.tick(p, &mut out);
            let ons: std::vec::Vec<u8> = out
                .events()
                .iter()
                .filter_map(|e| match *e {
                    Out::On { note, .. } => Some(note),
                    Out::Off { .. } => None,
                })
                .collect();
            if !ons.is_empty() {
                got.push(ons);
            }
            guard += 1;
            assert!(guard < 100_000_000);
        }
        got
    }

    fn seq(pattern: Pattern, octaves: usize, notes: &[u8], steps: usize) -> std::vec::Vec<u8> {
        let p = Params {
            pattern,
            octaves,
            bpm: 240.0,
            division: 5,
            ..Params::default()
        };
        run(&mut arp_with(notes), &p, steps)
            .into_iter()
            .map(|v| v[0])
            .collect()
    }

    // C E G, pressed as G C E so "as played" differs from "up".
    const CEG: [u8; 3] = [67, 60, 64];

    #[test]
    fn deterministic_patterns() {
        use Pattern::*;
        assert_eq!(seq(Up, 1, &CEG, 6), [60, 64, 67, 60, 64, 67]);
        assert_eq!(seq(Down, 1, &CEG, 6), [67, 64, 60, 67, 64, 60]);
        assert_eq!(seq(UpDown, 1, &CEG, 8), [60, 64, 67, 64, 60, 64, 67, 64]);
        assert_eq!(
            seq(UpDownInclusive, 1, &CEG, 8),
            [60, 64, 67, 67, 64, 60, 60, 64]
        );
        assert_eq!(seq(DownUp, 1, &CEG, 6), [67, 64, 60, 64, 67, 64]);
        assert_eq!(seq(AsPlayed, 1, &CEG, 6), [67, 60, 64, 67, 60, 64]);
        assert_eq!(seq(Up, 2, &CEG, 7), [60, 64, 67, 72, 76, 79, 60]);
        assert_eq!(seq(AsPlayed, 2, &CEG, 6), [67, 60, 64, 79, 72, 76]);
        let four = [60, 62, 64, 65];
        assert_eq!(seq(Converge, 1, &four, 5), [60, 65, 62, 64, 60]);
        assert_eq!(seq(Diverge, 1, &four, 5), [64, 62, 65, 60, 64]);
        assert_eq!(seq(Thumb, 1, &four, 7), [60, 62, 60, 64, 60, 65, 60]);
        assert_eq!(seq(Pinky, 1, &four, 7), [60, 65, 62, 65, 64, 65, 60]);
        // One note: every pattern repeats it.
        for pat in Pattern::ALL {
            assert_eq!(seq(pat, 1, &[60], 3), [60, 60, 60], "{pat:?}");
        }
    }

    #[test]
    fn chord_plays_all_notes_and_cycles_octaves() {
        let p = Params {
            pattern: Pattern::Chord,
            octaves: 2,
            bpm: 240.0,
            division: 5,
            ..Params::default()
        };
        let got = run(&mut arp_with(&CEG), &p, 3);
        assert_eq!(got, [vec![60, 64, 67], vec![72, 76, 79], vec![60, 64, 67]]);
    }

    #[test]
    fn random_and_walk_stay_in_range_are_seeded_and_move() {
        let notes: std::vec::Vec<u8> = (60..65).collect();
        let r1 = seq(Pattern::Random, 2, &notes, 200);
        let r2 = seq(Pattern::Random, 2, &notes, 200);
        assert_eq!(r1, r2, "seeded");
        let all: std::vec::Vec<u8> = (60..65).chain(72..77).collect();
        assert!(r1.iter().all(|n| all.contains(n)));
        assert!(r1.windows(2).all(|w| w[0] != w[1]), "no immediate repeat");
        for n in &all {
            assert!(r1.contains(n), "{n} never played");
        }
        let w = seq(Pattern::Walk, 1, &notes, 200);
        assert_eq!(w[0], 60);
        assert!(
            w.windows(2)
                .all(|p| (i16::from(p[1]) - i16::from(p[0])).abs() == 1),
            "walk moves one note at a time: {w:?}"
        );
    }

    /// Sample index of every on and off, for timing tests.
    fn events(p: &Params, notes: &[u8], samples: usize) -> std::vec::Vec<(usize, Out)> {
        let mut a = arp_with(notes);
        let mut out = OutBuf::default();
        let mut v = std::vec::Vec::new();
        for t in 0..samples {
            a.tick(p, &mut out);
            v.extend(out.events().iter().map(|&e| (t, e)));
        }
        v
    }

    #[test]
    fn steps_fall_on_the_sample_grid_without_drift() {
        // 1/16T at 137 BPM: 48000 * 60 / 137 / 6 = 3503.649... samples, not whole.
        let p = Params {
            bpm: 137.0,
            division: 4,
            ..Params::default()
        };
        let step = p.step_samples(FS);
        let ons: std::vec::Vec<usize> = events(&p, &[60], 2_000_000)
            .into_iter()
            .filter(|(_, e)| matches!(e, Out::On { .. }))
            .map(|(t, _)| t)
            .collect();
        assert_eq!(ons[0], 0, "first step on the first sample");
        for (k, &t) in ons.iter().enumerate() {
            let ideal = k as f64 * step;
            assert!(
                (t as f64 - ideal).abs() <= 1.0,
                "step {k} at {t}, ideal {ideal}"
            );
        }
        assert!(ons.len() > 500);
    }

    #[test]
    fn gate_sets_the_note_length_and_100_is_legato() {
        let p = Params {
            bpm: 120.0,
            division: 3, // 6000 samples at 48 kHz
            gate: 0.25,
            ..Params::default()
        };
        let ev = events(&p, &[60], 13_000);
        assert_eq!(
            ev,
            [
                (
                    0,
                    Out::On {
                        note: 60,
                        velocity: 100
                    }
                ),
                (1500, Out::Off { note: 60 }),
                (
                    6000,
                    Out::On {
                        note: 60,
                        velocity: 100
                    }
                ),
                (7500, Out::Off { note: 60 }),
                (
                    12000,
                    Out::On {
                        note: 60,
                        velocity: 100
                    }
                ),
            ]
        );
        let legato = Params { gate: 1.0, ..p };
        let ev = events(&legato, &[60, 64], 12_001);
        let offs: std::vec::Vec<usize> = ev
            .iter()
            .filter(|(_, e)| matches!(e, Out::Off { .. }))
            .map(|(t, _)| *t)
            .collect();
        assert_eq!(offs, [6000, 12000], "a note ends only as the next starts");
    }

    #[test]
    fn swing_lengthens_the_first_step_of_each_pair() {
        let p = Params {
            bpm: 120.0,
            division: 3,
            swing: 0.75,
            ..Params::default()
        };
        let ons: std::vec::Vec<usize> = events(&p, &[60], 24_001)
            .into_iter()
            .filter(|(_, e)| matches!(e, Out::On { .. }))
            .map(|(t, _)| t)
            .collect();
        assert_eq!(ons, [0, 9000, 12000, 21000, 24000]);
    }

    #[test]
    fn release_stops_and_latch_holds_until_a_new_set() {
        let p = Params {
            bpm: 240.0,
            division: 5,
            gate: 1.0,
            ..Params::default()
        };
        let mut a = arp_with(&[60, 64]);
        let mut out = OutBuf::default();
        for _ in 0..10 {
            a.tick(&p, &mut out);
        }
        a.key_up(60, false);
        a.key_up(64, false);
        a.tick(&p, &mut out);
        assert!(
            matches!(out.events(), [Out::Off { .. }]),
            "{:?}",
            out.events()
        );
        assert!(a.sounding().is_empty());

        // Latch: release keeps playing; a new key after all were released replaces the set.
        let latched = Params { latch: true, ..p };
        let mut a = Arp::new(FS, 1);
        a.key_down(60, 100, true);
        a.key_down(64, 100, true);
        a.key_up(60, true);
        a.key_up(64, true);
        let got: std::vec::Vec<u8> = run(&mut a, &latched, 4).into_iter().map(|v| v[0]).collect();
        assert_eq!(got, [60, 64, 60, 64]);
        a.key_down(67, 100, true);
        let got: std::vec::Vec<u8> = run(&mut a, &latched, 3).into_iter().map(|v| v[0]).collect();
        assert_eq!(got, [67, 67, 67]);
        // Unlatching drops the notes no longer held.
        a.key_up(67, true);
        a.unlatch();
        a.tick(&latched, &mut out);
        assert!(a.sounding().is_empty());
    }

    #[test]
    fn notes_added_mid_run_join_the_cycle() {
        let p = Params {
            bpm: 240.0,
            division: 5,
            ..Params::default()
        };
        let mut a = arp_with(&[60, 67]);
        let first: std::vec::Vec<u8> = run(&mut a, &p, 2).into_iter().map(|v| v[0]).collect();
        assert_eq!(first, [60, 67]);
        a.key_down(64, 100, false);
        let next: std::vec::Vec<u8> = run(&mut a, &p, 3).into_iter().map(|v| v[0]).collect();
        assert_eq!(next, [60, 64, 67]);
    }

    #[test]
    fn notes_an_octave_apart_are_played_once_and_random_and_walk_always_move() {
        // {60, 72} over 2 octaves: 60, 72, 84 (72 is in both octaves, played once).
        assert_eq!(seq(Pattern::Up, 2, &[60, 72], 4), [60, 72, 84, 60]);
        let r = seq(Pattern::Random, 2, &[60, 72], 200);
        assert!(
            r.windows(2).all(|w| w[0] != w[1]),
            "random repeated a note: {r:?}"
        );
        let w = seq(Pattern::Walk, 2, &[60, 72], 200);
        let order = [60u8, 72, 84];
        let at = |n: u8| order.iter().position(|&x| x == n).unwrap() as i32;
        assert!(
            w.windows(2).all(|p| (at(p[1]) - at(p[0])).abs() == 1),
            "walk must move one note each step: {w:?}"
        );
    }

    #[test]
    fn spans_over_an_octave_play_in_true_pitch_order() {
        // D-053: Up is strictly ascending pitch over all octaves, not octave by octave.
        assert_eq!(seq(Pattern::Up, 2, &[60, 80], 4), [60, 72, 80, 92]);
        assert_eq!(seq(Pattern::Down, 2, &[60, 80], 4), [92, 80, 72, 60]);
        assert_eq!(seq(Pattern::Converge, 2, &[60, 80], 4), [60, 92, 72, 80]);
        assert_eq!(
            seq(Pattern::Pinky, 2, &[60, 80], 6),
            [60, 92, 72, 92, 80, 92]
        );
        assert_eq!(
            seq(Pattern::Thumb, 2, &[60, 80], 6),
            [60, 72, 60, 80, 60, 92]
        );
        // Near the top: 132 does not exist, so 120 is the highest note.
        assert_eq!(seq(Pattern::Pinky, 2, &[60, 120], 4), [60, 120, 72, 120]);
        assert_eq!(seq(Pattern::Up, 2, &[60, 120], 4), [60, 72, 120, 60]);
    }

    #[test]
    fn chord_steps_through_whole_octave_blocks_near_the_top() {
        let p = Params {
            pattern: Pattern::Chord,
            octaves: 3,
            bpm: 240.0,
            division: 5,
            ..Params::default()
        };
        let got = run(&mut arp_with(&[120, 60]), &p, 4);
        assert_eq!(got, [vec![60, 120], vec![72], vec![84], vec![60, 120]]);
    }

    #[test]
    fn panel_values_convert() {
        let mut l = Panel::default();
        let d = Params::from_panel(&l);
        assert_eq!(d, Params::default());
        l.pattern = 12.0;
        l.octaves = 4.0;
        l.tempo = 240.0;
        l.division = 0.0;
        l.gate = 100.0;
        l.swing = 75.0;
        l.latch = true;
        let p = Params::from_panel(&l);
        assert_eq!(p.pattern, Pattern::Chord);
        assert_eq!((p.octaves, p.division, p.latch), (4, 0, true));
        assert!((p.gate - 1.0).abs() < 1e-9 && (p.swing - 0.75).abs() < 1e-9);
        assert!((p.step_samples(FS) - 12_000.0).abs() < 1e-9);
        l.pattern = f32::NAN;
        assert_eq!(Params::from_panel(&l).pattern, Pattern::Up);
    }
}
