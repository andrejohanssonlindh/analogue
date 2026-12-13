//! The panel's sequencer buttons and their combos (W3.5a, SPEC §2, D-131).
//!
//! A combo is a held button plus a press [WM p.37]. A held button that can start a combo
//! (BIT SHIFT, LENGTH) acts on its own when it is released, and only if no combo used
//! it; the other buttons act on their press, unless the press completes a combo.
//!
//! - LENGTH k: shorten; LENGTH k + RESET: back to 8.
//! - BIT SHIFT k: rotate (chained: SEQ1 rotates the chain, SEQ2 moves its head);
//!   BIT SHIFT k + RESET: rotate back (chained SEQ2: snap).
//! - BIT SHIFT k + ADVANCE: write head one ahead; BIT SHIFT k + ADVANCE + RESET: back.
//! - BIT SHIFT 1 + BIT FLIP 1 / LENGTH 1: quantizer mode up / down.
//! - BIT SHIFT 2 + BIT FLIP 2 / LENGTH 2: MIDI clock division up / down.
//! - BIT FLIP k: flip at once; held (not in a combo), flip at every clock.
//! - RESET, ADVANCE: on their own.
//!
//! - BUFFER held 1 s: save; a shorter press: recall; BUFFER + RESET held 1 s: clear
//!   (W3.6). A RESET pressed with BUFFER held is the clear's, never a RESET.
//!
//! Holds are counted in frames, so they last the same at any sample rate.

/// The buttons' states in one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Buttons {
    pub length: [bool; 2],
    pub bit_shift: [bool; 2],
    pub bit_flip: [bool; 2],
    pub reset: bool,
    pub advance: bool,
    pub buffer: bool,
}

impl Buttons {
    /// Each button pressed in either.
    pub fn or(self, o: Buttons) -> Buttons {
        let or2 = |a: [bool; 2], b: [bool; 2]| [a[0] || b[0], a[1] || b[1]];
        Buttons {
            length: or2(self.length, o.length),
            bit_shift: or2(self.bit_shift, o.bit_shift),
            bit_flip: or2(self.bit_flip, o.bit_flip),
            reset: self.reset || o.reset,
            advance: self.advance || o.advance,
            buffer: self.buffer || o.buffer,
        }
    }
}

/// What the buttons ask for; `usize` is the sequencer (0 or 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Length(usize),
    LengthReset(usize),
    BitShift(usize),
    RotateBack(usize),
    Flip(usize),
    WriteAhead(usize),
    WriteBack(usize),
    Reset,
    Advance,
    QtzUp,
    QtzDown,
    DivisionUp,
    DivisionDown,
    Save,
    Recall,
    Clear,
}

/// The decoder: the previous frame's buttons and which held buttons a combo used.
#[derive(Clone, Copy, Debug)]
pub struct Panel {
    prev: Buttons,
    shift_used: [bool; 2],
    length_used: [bool; 2],
    /// A BIT FLIP press that completed a combo: no flipping while it is held.
    flip_used: [bool; 2],
    /// BUFFER: frames held, frames held with RESET, and whether this hold has acted.
    hold_frames: u32,
    buffer_frames: u32,
    clear_frames: u32,
    buffer_used: bool,
}

impl Panel {
    /// A decoder whose long holds last `hold_frames` frames.
    pub fn new(hold_frames: u32) -> Self {
        Self {
            prev: Buttons::default(),
            shift_used: [false; 2],
            length_used: [false; 2],
            flip_used: [false; 2],
            hold_frames: hold_frames.max(1),
            buffer_frames: 0,
            clear_frames: 0,
            buffer_used: false,
        }
    }

    /// One frame: the actions in order to `act`. Returns the BIT FLIP buttons held for
    /// flipping at the clocks.
    pub fn update(&mut self, now: Buttons, mut act: impl FnMut(Action)) -> [bool; 2] {
        let prev = self.prev;
        let down = |a: bool, b: bool| a && !b;
        for k in 0..2 {
            if down(now.bit_shift[k], prev.bit_shift[k]) {
                self.shift_used[k] = false;
            }
            if down(now.length[k], prev.length[k]) {
                if now.bit_shift[k] {
                    act(if k == 0 {
                        Action::QtzDown
                    } else {
                        Action::DivisionDown
                    });
                    self.shift_used[k] = true;
                    self.length_used[k] = true;
                } else {
                    self.length_used[k] = false;
                }
            }
            if down(now.bit_flip[k], prev.bit_flip[k]) {
                if now.bit_shift[k] {
                    act(if k == 0 {
                        Action::QtzUp
                    } else {
                        Action::DivisionUp
                    });
                    self.shift_used[k] = true;
                    self.flip_used[k] = true;
                } else {
                    act(Action::Flip(k));
                    self.flip_used[k] = false;
                }
            }
        }
        if down(now.advance, prev.advance) {
            let mut combo = false;
            for k in 0..2 {
                if now.bit_shift[k] {
                    act(Action::WriteAhead(k));
                    self.shift_used[k] = true;
                    combo = true;
                }
            }
            if !combo {
                act(Action::Advance);
            }
        }
        if down(now.buffer, prev.buffer) {
            self.buffer_used = false;
            self.buffer_frames = 0;
            self.clear_frames = 0;
        }
        if now.buffer {
            self.buffer_frames = self.buffer_frames.saturating_add(1);
            if now.reset {
                self.buffer_used = true;
                self.clear_frames = self.clear_frames.saturating_add(1);
                if self.clear_frames == self.hold_frames {
                    act(Action::Clear);
                }
            } else {
                self.clear_frames = 0;
                if self.buffer_frames >= self.hold_frames && !self.buffer_used {
                    act(Action::Save);
                    self.buffer_used = true;
                }
            }
        }
        if down(prev.buffer, now.buffer) && !self.buffer_used {
            act(Action::Recall);
        }
        if down(now.reset, prev.reset) && !now.buffer {
            let mut combo = false;
            for k in 0..2 {
                if now.bit_shift[k] {
                    act(if now.advance {
                        Action::WriteBack(k)
                    } else {
                        Action::RotateBack(k)
                    });
                    self.shift_used[k] = true;
                    combo = true;
                }
                if now.length[k] {
                    act(Action::LengthReset(k));
                    self.length_used[k] = true;
                    combo = true;
                }
            }
            if !combo {
                act(Action::Reset);
            }
        }
        for k in 0..2 {
            if down(prev.bit_shift[k], now.bit_shift[k]) && !self.shift_used[k] {
                act(Action::BitShift(k));
            }
            if down(prev.length[k], now.length[k]) && !self.length_used[k] {
                act(Action::Length(k));
            }
        }
        self.prev = now;
        [
            now.bit_flip[0] && !self.flip_used[0],
            now.bit_flip[1] && !self.flip_used[1],
        ]
    }
}
