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
//! Chaining (W3.3), the quantizer and CV RANGE (W3.4), the clocks (W3.5)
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
        let w = self.write_head();
        let (u_change, u_flip) = (self.corrupt_rng.next_f32(), self.corrupt_rng.next_f32());
        let v_new = self.corrupt_rng.next_bipolar() * VOLTS;
        let on = self.bit(w);
        self.last_write = (on, self.volts[w]);
        if self.flip_held || self.flip_jack || u_flip < self.p_flip {
            if on {
                self.bits &= !(1 << w);
            } else {
                self.bits |= 1 << w;
                self.volts[w] = v_new;
            }
        } else if on && u_change < self.p_change {
            self.volts[w] = v_new;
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

/// SEQ1 and SEQ2 with the shared transport.
#[derive(Clone, Debug)]
pub struct Sequencers {
    pub rows: [Row; 2],
    running: bool,
}

impl Sequencers {
    pub fn new(seed: u64) -> Self {
        Self {
            rows: [Row::new(seed, 0), Row::new(seed, 1)],
            running: false,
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
        self.rows[k.min(1)].clock()
    }

    /// RESET: both play heads to bit 1.
    pub fn reset(&mut self) {
        for r in &mut self.rows {
            r.reset();
        }
    }

    /// ADVANCE: both sequencers' heads one bit ahead; disabled while running [WM p.36].
    pub fn advance(&mut self) {
        if !self.running {
            for r in &mut self.rows {
                r.advance();
            }
        }
    }
}
