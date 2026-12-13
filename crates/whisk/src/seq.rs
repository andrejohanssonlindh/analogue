//! The bit sequencers (W3.1): two rows of 8 bits, each bit with a stored voltage, a play
//! head and a write head (SPEC §2, D-117 rows 25 and 27–29, D-128).
//!
//! - A bit flipped on draws a new voltage, uniform on −5..+5 V, from the row's seeded
//!   stream; a bit flipped off keeps it until it is flipped on again (D-117 row 25).
//! - A clock advances the play head and reads it (trigger when the bit is on; the CV is
//!   the last on bit's voltage, so an off bit is a rest, row 29), then the write head
//!   writes: a held BIT FLIP or a high BIT FLIP jack flips the bit there (row 28). With
//!   the heads together a change is heard on the next pass (row 27).
//! - After RESET or ADVANCE the next clock plays the bit shown without moving first, so
//!   bit 1 plays on the first clock after a reset (D-128).
//! - LENGTH counts 8 down to 1 and back to 8; the heads loop within it. BIT SHIFT rotates
//!   the bits inside LENGTH one to the right (the last wraps to bit 1) with their
//!   voltages; rotate-back undoes the rotations since the last LENGTH change (D-128).
//!
//! - CORRUPT (W3.2, D-117 row 26) acts at the write head on every clock: the bit flips
//!   with p_flip (together with BIT FLIP: one flip if either asks), else an on bit takes
//!   a new voltage with p_change. Each write takes exactly three draws from the row's
//!   CORRUPT stream (change, flip, the new voltage), whatever the knob, so moving it never
//!   shifts later draws.
//!
//! - CHAIN SEQ (W3.3, D-117 row 33, D-129) joins the rows into one sequence: SEQ1's
//!   LENGTH bits, then SEQ2's. Each sequencer keeps its own head on its own clock over
//!   the chained steps, its own BIT FLIP and CORRUPT; the two heads start together.
//!   BIT SHIFT 1 rotates all chained bits, BIT SHIFT 2 moves SEQ2's head, BIT SHIFT 2 +
//!   RESET snaps it to SEQ1's. The rows' own heads wait, and resume when unchained.
//!
//! The quantizer and CV RANGE (W3.4), the clocks (W3.5)
//! and the buffer (W3.6) build on this. Fixed-size state only: no allocation.

use dsp::rng::Rng;

/// Bits per row.
pub const STEPS: usize = 8;
/// The random voltages' range, ± volts (D-117 row 25).
pub const VOLTS: f32 = 5.0;

/// One clock's result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Out {
    /// The play head reached an on bit.
    pub trig: bool,
    /// The last on bit's voltage (0 V before any).
    pub cv: f32,
}

#[derive(Clone, Debug)]
pub struct Row {
    bits: u8,
    volts: [f32; STEPS],
    length: u8,
    play: u8,
    write_offset: u8,
    /// Right rotations since the last LENGTH change, modulo LENGTH.
    rotation: u8,
    /// The next clock plays the bit shown (after a reset or an advance).
    fresh: bool,
    held_cv: f32,
    flip_held: bool,
    flip_jack: bool,
    p_change: f32,
    p_flip: f32,
    /// The write head's bit and voltage before the last clock's write.
    last_write: (bool, f32),
    rng: Rng,
    corrupt_rng: Rng,
}

impl Row {
    /// Row `index` (0 for SEQ1, 1 for SEQ2) with its voltage stream from `seed`.
    pub fn new(seed: u64, index: u64) -> Self {
        Self {
            bits: 0,
            volts: [0.0; STEPS],
            length: STEPS as u8,
            play: 0,
            write_offset: 0,
            rotation: 0,
            fresh: true,
            held_cv: 0.0,
            flip_held: false,
            flip_jack: false,
            p_change: 0.0,
            p_flip: 0.0,
            last_write: (false, 0.0),
            rng: Rng::stream(seed, 100 + index),
            corrupt_rng: Rng::stream(seed, 200 + index),
        }
    }

    pub fn bit(&self, i: usize) -> bool {
        i < STEPS && self.bits >> i & 1 == 1
    }

    /// The bits as a mask, bit 1 in the lowest place.
    pub fn bits(&self) -> u8 {
        self.bits
    }

    pub fn volts(&self, i: usize) -> f32 {
        self.volts[i.min(STEPS - 1)]
    }

    pub fn length(&self) -> usize {
        usize::from(self.length)
    }

    pub fn play_head(&self) -> usize {
        usize::from(self.play)
    }

    pub fn write_offset(&self) -> usize {
        usize::from(self.write_offset)
    }

    pub fn write_head(&self) -> usize {
        (usize::from(self.play) + usize::from(self.write_offset)) % self.length()
    }

    /// Sets a stored voltage (a program's state), clamped to ±`VOLTS`.
    pub fn set_volts(&mut self, i: usize, v: f32) {
        if i < STEPS && v.is_finite() {
            self.volts[i] = v.clamp(-VOLTS, VOLTS);
        }
    }

    /// The CORRUPT knob (0..10).
    pub fn set_corrupt(&mut self, k: f32) {
        (self.p_change, self.p_flip) = crate::map::corrupt_probabilities(k);
    }

    /// The write head's bit and voltage before the last clock's write.
    pub fn last_write(&self) -> (bool, f32) {
        self.last_write
    }

    /// Sets a bit; off to on draws a new voltage.
    pub fn set_bit(&mut self, i: usize, on: bool) {
        if i >= STEPS || self.bit(i) == on {
            return;
        }
        if on {
            self.volts[i] = self.rng.next_bipolar() * VOLTS;
        }
        self.bits ^= 1 << i;
    }

    fn flip(&mut self, i: usize) {
        let on = !self.bit(i);
        self.set_bit(i, on);
    }

    /// BIT FLIP pressed: the bit at the write head flips at once (running or stopped).
    pub fn flip_now(&mut self) {
        self.flip(self.write_head());
    }

    /// BIT FLIP held: one flip per clock at the write head.
    pub fn set_flip_held(&mut self, held: bool) {
        self.flip_held = held;
    }

    /// The BIT FLIP jack's level (a gate): one flip per clock while high.
    pub fn set_flip_jack(&mut self, high: bool) {
        self.flip_jack = high;
    }

    /// The write head's offset from the play head: 0 (together) or 1 (one ahead).
    pub fn set_write_offset(&mut self, offset: usize) {
        self.write_offset = offset.min(1) as u8;
    }

    /// LENGTH pressed: one bit shorter; after 1 back to 8.
    pub fn press_length(&mut self) {
        let n = if self.length <= 1 {
            STEPS as u8
        } else {
            self.length - 1
        };
        self.set_length(usize::from(n));
    }

    /// LENGTH + RESET: back to 8.
    pub fn reset_length(&mut self) {
        self.set_length(STEPS);
    }

    /// Sets LENGTH (1..8); the play head wraps into it; rotations count from here.
    pub fn set_length(&mut self, n: usize) {
        self.length = n.clamp(1, STEPS) as u8;
        self.play %= self.length;
        self.rotation = 0;
    }

    /// BIT SHIFT: the bits inside LENGTH rotate one to the right, the last wrapping to
    /// bit 1, with their voltages.
    pub fn press_bit_shift(&mut self) {
        self.rotate_right(1);
        self.rotation = (self.rotation + 1) % self.length;
    }

    /// BIT SHIFT + RESET: the rotations since the last LENGTH change undone.
    pub fn rotate_back(&mut self) {
        let n = self.length();
        self.rotate_right(n - usize::from(self.rotation) % n);
        self.rotation = 0;
    }

    fn rotate_right(&mut self, k: usize) {
        let n = self.length();
        let k = k % n;
        if k == 0 {
            return;
        }
        let (bits, volts) = (self.bits, self.volts);
        for (i, &v) in volts.iter().enumerate().take(n) {
            let j = (i + k) % n;
            let on = bits >> i & 1;
            self.bits = (self.bits & !(1 << j)) | on << j;
            self.volts[j] = v;
        }
    }

    /// The write at the write head: BIT FLIP (held or jack) or CORRUPT's flip, else
    /// CORRUPT's value change of an on bit; three draws whatever happens.
    fn write(&mut self) {
        let d = self.draw();
        self.last_write = self.apply(self.write_head(), d);
    }

    /// This sequencer's write decision: three draws, whatever the outcome.
    fn draw(&mut self) -> Write {
        let (u_change, u_flip) = (self.corrupt_rng.next_f32(), self.corrupt_rng.next_f32());
        let v_new = self.corrupt_rng.next_bipolar() * VOLTS;
        Write {
            flip: self.flip_held || self.flip_jack || u_flip < self.p_flip,
            change: u_change < self.p_change,
            v_new,
        }
    }

    /// Applies a write decision to bit `i`; returns the bit and voltage before it.
    fn apply(&mut self, i: usize, w: Write) -> (bool, f32) {
        let before = (self.bit(i), self.volts[i]);
        if w.flip {
            self.put(i, !before.0, w.v_new);
        } else if before.0 && w.change {
            self.volts[i] = w.v_new;
        }
        before
    }

    /// Sets bit `i`; turning it on stores `v`.
    fn put(&mut self, i: usize, on: bool, v: f32) {
        if on {
            if !self.bit(i) {
                self.volts[i] = v;
            }
            self.bits |= 1 << i;
        } else {
            self.bits &= !(1 << i);
        }
    }

    /// RESET: the play head to bit 1; the write offset stays.
    pub fn reset(&mut self) {
        self.play = 0;
        self.fresh = true;
    }

    /// ADVANCE: both heads one bit ahead.
    pub fn advance(&mut self) {
        self.play = (self.play + 1) % self.length;
        self.fresh = true;
    }

    /// One clock: the play head advances and reads, then the write head writes.
    pub fn clock(&mut self) -> Out {
        if self.fresh {
            self.fresh = false;
        } else {
            self.play = (self.play + 1) % self.length;
        }
        let p = self.play_head();
        let trig = self.bit(p);
        if trig {
            self.held_cv = self.volts[p];
        }
        self.write();
        Out {
            trig,
            cv: self.held_cv,
        }
    }
}

/// What BUFFER keeps of the sequencers (D-117 row 34): bits with their voltages, lengths,
/// write-head offsets and CHAIN SEQ. The quantizer mode is kept by the engine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snapshot {
    pub bits: [u8; 2],
    pub volts: [[f32; STEPS]; 2],
    pub lengths: [u8; 2],
    pub write_offsets: [u8; 2],
    pub chained: bool,
}

/// Values of a `Snapshot` in a data block (D-134): bits (0/1) of SEQ1 then SEQ2, their
/// voltages, 8 − LENGTH each, the write offsets, CHAIN SEQ.
pub const SNAPSHOT_VALUES: usize = 2 * STEPS + 2 * STEPS + 2 + 2 + 1;

/// A data-block value rounded and clamped to `0..=max` (NaN → 0).
fn whole(v: f32, max: u8) -> u8 {
    if v.is_nan() {
        0
    } else {
        libm::roundf(v).clamp(0.0, f32::from(max)) as u8
    }
}

impl Snapshot {
    /// Writes `SNAPSHOT_VALUES` values, relative to the power-on state (all 0).
    pub fn write(&self, out: &mut [f32]) {
        let n = 2 * STEPS;
        for k in 0..2 {
            for i in 0..STEPS {
                out[k * STEPS + i] = f32::from((self.bits[k] >> i) & 1);
                out[n + k * STEPS + i] = self.volts[k][i];
            }
            out[2 * n + k] = f32::from(STEPS as u8 - self.lengths[k]);
            out[2 * n + 2 + k] = f32::from(self.write_offsets[k]);
        }
        out[2 * n + 4] = f32::from(u8::from(self.chained));
    }

    /// Reads `SNAPSHOT_VALUES` values; out-of-range values are clamped, NaN is 0.
    pub fn read(v: &[f32]) -> Self {
        let n = 2 * STEPS;
        let mut s = Snapshot {
            bits: [0; 2],
            volts: [[0.0; STEPS]; 2],
            lengths: [STEPS as u8; 2],
            write_offsets: [0; 2],
            chained: false,
        };
        for k in 0..2 {
            for i in 0..STEPS {
                s.bits[k] |= whole(v[k * STEPS + i], 1) << i;
                let x = v[n + k * STEPS + i];
                s.volts[k][i] = if x.is_nan() {
                    0.0
                } else {
                    x.clamp(-VOLTS, VOLTS)
                };
            }
            s.lengths[k] = STEPS as u8 - whole(v[2 * n + k], STEPS as u8 - 1);
            s.write_offsets[k] = whole(v[2 * n + 2 + k], 1);
        }
        s.chained = whole(v[2 * n + 4], 1) == 1;
        s
    }
}

/// One write's decision, drawn by the sequencer whose head writes.
#[derive(Clone, Copy, Debug)]
struct Write {
    flip: bool,
    change: bool,
    v_new: f32,
}

/// SEQ1 and SEQ2 with the shared transport and CHAIN SEQ.
#[derive(Clone, Debug)]
pub struct Sequencers {
    pub rows: [Row; 2],
    running: bool,
    chained: bool,
    /// The heads' positions over the chained steps.
    cpos: [u8; 2],
    cfresh: [bool; 2],
    /// Chained right rotations, and the chained length they count over.
    crot: u8,
    crot_len: u8,
}

impl Sequencers {
    pub fn new(seed: u64) -> Self {
        Self {
            rows: [Row::new(seed, 0), Row::new(seed, 1)],
            running: false,
            chained: false,
            cpos: [0; 2],
            cfresh: [true; 2],
            crot: 0,
            crot_len: 0,
        }
    }

    pub fn chained(&self) -> bool {
        self.chained
    }

    pub fn snapshot(&self) -> Snapshot {
        let [a, b] = &self.rows;
        Snapshot {
            bits: [a.bits, b.bits],
            volts: [a.volts, b.volts],
            lengths: [a.length, b.length],
            write_offsets: [a.write_offset, b.write_offset],
            chained: self.chained,
        }
    }

    /// BUFFER recall: the snapshot's pattern; the play heads stay (wrapped into the
    /// lengths) and the rotations count from here (D-132).
    pub fn restore(&mut self, s: &Snapshot) {
        for (k, r) in self.rows.iter_mut().enumerate() {
            r.bits = s.bits[k];
            r.volts = s.volts[k];
            r.set_length(usize::from(s.lengths[k]));
            r.set_write_offset(usize::from(s.write_offsets[k]));
        }
        self.set_chain(s.chained);
        self.crot = 0;
    }

    /// The rotations a program keeps (D-134): each row's since its LENGTH changed, and the
    /// chained ones.
    /// The chained count only while it counts over the current chained length: after a
    /// LENGTH change it is stale, and rotate-back would ignore it (W3.10).
    pub fn rotations(&self) -> [u8; 3] {
        let crot = if usize::from(self.crot_len) == self.chain_length() {
            self.crot
        } else {
            0
        };
        [self.rows[0].rotation, self.rows[1].rotation, crot]
    }

    /// A program's state: the pattern and rotations; every head on bit 1 and the held CVs
    /// at 0 V, so a program plays the same whatever ran before (D-134).
    pub fn load(&mut self, s: &Snapshot, rotations: [u8; 3]) {
        self.restore(s);
        for (k, r) in self.rows.iter_mut().enumerate() {
            r.rotation = rotations[k] % r.length;
            r.held_cv = 0.0;
        }
        self.crot_len = self.chain_length() as u8;
        self.crot = rotations[2] % self.crot_len;
        self.reset();
    }

    /// Where sequencer `k`'s play and write heads are, as (row, bit).
    pub fn heads(&self, k: usize) -> ((usize, usize), (usize, usize)) {
        let k = k.min(1);
        if self.chained {
            (self.cell(self.play_head(k)), self.cell(self.write_head(k)))
        } else {
            (
                (k, self.rows[k].play_head()),
                (k, self.rows[k].write_head()),
            )
        }
    }

    /// BUFFER + RESET: every bit off and both write offsets 0 (D-117 row 34).
    pub fn clear(&mut self) {
        for r in &mut self.rows {
            r.bits = 0;
            r.write_offset = 0;
        }
    }

    /// CHAIN SEQ: on, both heads start together at the first chained step.
    pub fn set_chain(&mut self, on: bool) {
        if on && !self.chained {
            self.cpos = [0; 2];
            self.cfresh = [true; 2];
            self.crot = 0;
        }
        self.chained = on;
    }

    /// SEQ1's LENGTH plus SEQ2's (D-117 row 33).
    pub fn chain_length(&self) -> usize {
        self.rows[0].length() + self.rows[1].length()
    }

    /// Chained step `p` as (row, bit).
    fn cell(&self, p: usize) -> (usize, usize) {
        let l1 = self.rows[0].length();
        if p < l1 { (0, p) } else { (1, p - l1) }
    }

    /// Sequencer `k`'s play head: a chained step while chained, else its row's bit.
    pub fn play_head(&self, k: usize) -> usize {
        let k = k.min(1);
        if self.chained {
            usize::from(self.cpos[k]) % self.chain_length()
        } else {
            self.rows[k].play_head()
        }
    }

    /// Sequencer `k`'s write head (play head plus its write offset).
    pub fn write_head(&self, k: usize) -> usize {
        let k = k.min(1);
        if self.chained {
            (self.play_head(k) + self.rows[k].write_offset()) % self.chain_length()
        } else {
            self.rows[k].write_head()
        }
    }

    /// BIT FLIP `k` pressed: flips the bit at its write head at once.
    pub fn flip_now(&mut self, k: usize) {
        let k = k.min(1);
        if !self.chained {
            return self.rows[k].flip_now();
        }
        let (r, i) = self.cell(self.write_head(k));
        let v = self.rows[k].rng.next_bipolar() * VOLTS;
        let on = !self.rows[r].bit(i);
        self.rows[r].put(i, on, v);
    }

    /// BIT SHIFT `k`: chained, SEQ1's rotates all chained bits and SEQ2's moves SEQ2's
    /// head one step; else the row's own rotation.
    pub fn press_bit_shift(&mut self, k: usize) {
        let k = k.min(1);
        if !self.chained {
            return self.rows[k].press_bit_shift();
        }
        let l = self.chain_length();
        if k == 0 {
            if usize::from(self.crot_len) != l {
                self.crot = 0;
                self.crot_len = l as u8;
            }
            self.rotate_chain(1);
            self.crot = ((usize::from(self.crot) + 1) % l) as u8;
        } else {
            self.cpos[1] = ((usize::from(self.cpos[1]) + 1) % l) as u8;
        }
    }

    /// BIT SHIFT `k` + RESET: chained, SEQ1's rotates the chained bits back and SEQ2's
    /// snaps SEQ2's head to SEQ1's; else the row's rotate-back.
    pub fn rotate_back(&mut self, k: usize) {
        let k = k.min(1);
        if !self.chained {
            return self.rows[k].rotate_back();
        }
        let l = self.chain_length();
        if k == 0 {
            if usize::from(self.crot_len) == l {
                self.rotate_chain(l - usize::from(self.crot) % l);
            }
            self.crot = 0;
        } else {
            self.cpos[1] = self.cpos[0];
            self.cfresh[1] = self.cfresh[0];
        }
    }

    fn rotate_chain(&mut self, k: usize) {
        let l = self.chain_length();
        let mut cells = [(false, 0.0f32); 2 * STEPS];
        for (p, c) in cells.iter_mut().enumerate().take(l) {
            let (r, i) = self.cell(p);
            *c = (self.rows[r].bit(i), self.rows[r].volts[i]);
        }
        for (p, &(on, v)) in cells.iter().enumerate().take(l) {
            let (r, i) = self.cell((p + k) % l);
            let row = &mut self.rows[r];
            row.bits = (row.bits & !(1 << i)) | u8::from(on) << i;
            row.volts[i] = v;
        }
    }

    pub fn running(&self) -> bool {
        self.running
    }

    /// RUN/STOP: neither starting nor stopping resets [WM p.34].
    pub fn set_running(&mut self, on: bool) {
        self.running = on;
    }

    /// One clock of sequencer `k` (0 or 1).
    pub fn clock(&mut self, k: usize) -> Out {
        let k = k.min(1);
        if !self.chained {
            return self.rows[k].clock();
        }
        let l = self.chain_length();
        let mut p = usize::from(self.cpos[k]) % l;
        if self.cfresh[k] {
            self.cfresh[k] = false;
        } else {
            p = (p + 1) % l;
        }
        self.cpos[k] = p as u8;
        let (r, i) = self.cell(p);
        let trig = self.rows[r].bit(i);
        if trig {
            self.rows[k].held_cv = self.rows[r].volts[i];
        }
        let d = self.rows[k].draw();
        let (wr, wi) = self.cell(self.write_head(k));
        let before = self.rows[wr].apply(wi, d);
        self.rows[k].last_write = before;
        Out {
            trig,
            cv: self.rows[k].held_cv,
        }
    }

    /// RESET: both play heads to bit 1.
    pub fn reset(&mut self) {
        for r in &mut self.rows {
            r.reset();
        }
        self.cpos = [0; 2];
        self.cfresh = [true; 2];
    }

    /// ADVANCE: both sequencers' heads one bit ahead; disabled while running [WM p.36].
    pub fn advance(&mut self) {
        if self.running {
            return;
        }
        if self.chained {
            let l = self.chain_length();
            for k in 0..2 {
                self.cpos[k] = ((usize::from(self.cpos[k]) + 1) % l) as u8;
                self.cfresh[k] = true;
            }
        } else {
            for r in &mut self.rows {
                r.advance();
            }
        }
    }
}
