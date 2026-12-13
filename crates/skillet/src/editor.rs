//! Pattern editing from the panel (S3.6 KB mode; S3.7 STEP mode) [SM p.24–28][SM p.30]
//! [SM p.42–44].
//!
//! - **Record** (SHIFT + REC in KB mode, sequencer paused): step-write. The first note or
//!   rest goes to step 1, each one after to the next step; the step written is the one
//!   being edited ("blinking"). A new step takes the previous step's gate length
//!   [SM p.27]; a note entered while the previous key is still held ties the previous
//!   step [SM p.25]. RUN/STOP or STEP mode ends recording [SM p.28][SM p.42].
//! - **Step select** (SHIFT + step): that step is edited without advancing; step-write
//!   stops; the same combination again ends editing it [SM p.31][SM p.44].
//! - While a step is edited: notes go into it, ACCENT toggles its accent, REST enters a
//!   rest (step-write) or toggles one (a selected step), and the TEMPO / GLIDE knobs set
//!   its gate length and glide flag, SHIFT + GLIDE its ratchet [SM p.25–28][SM p.43].
//! - SHIFT + page selects the page; SHIFT + SET END, then SHIFT + page and SHIFT + step,
//!   sets the end [SM p.31][SM p.44].
//!
//! - **STEP mode**: with no step edited, a step button turns its step on or off, a page
//!   button selects the page (again: chasing resumes), SET END then a step sets the end,
//!   and KB / STEP rotate the pattern. SHIFT + step edits a step, running or stopped;
//!   while it is edited the buttons are the 13 keys and the arrows the octave
//!   [SM p.33–37][SM p.45].
//!
//! A written step is new: no accent, rest, glide or ratchet until set (D-097).

use crate::pattern::{Pattern, STEPS, Step, TIE};

/// Steps per page.
pub const PAGE_STEPS: usize = 8;

/// Semitones above the octave's low C of the 13 keys: steps 1–8 are the white keys C–C,
/// and the upper row (pages 1–8 … 25–32, SET END) the black keys [SM p.18][SM p.43].
pub const WHITE_KEYS: [u8; 8] = [0, 2, 4, 5, 7, 9, 11, 12];
pub const BLACK_KEYS: [u8; 5] = [1, 3, 6, 8, 10];

/// The panel's octave (1–8): its low C as a MIDI note (octave n is (n − 5) V, note 60 is
/// 0 V, D-087).
pub fn octave_note(octave: u8) -> u8 {
    12 * octave.clamp(1, 8)
}

/// KB or STEP mode [SM p.18][SM p.37].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Kb,
    Step,
}

/// The panel's editing state.
#[derive(Clone, Copy, Debug, Default)]
pub struct Editor {
    pub mode: Mode,
    /// The record function (KB mode).
    pub recording: bool,
    /// Notes and rests advance (the record function until a step is selected).
    pub step_write: bool,
    /// The step being edited.
    pub cursor: Option<usize>,
    /// The page shown (0..4) and whether SHIFT + page has held it (no chasing).
    pub page: usize,
    pub page_held: bool,
    /// SHIFT + SET END was pressed: the next SHIFT + step sets the end.
    pub setting_end: bool,
    /// The save function's destination location (0..64), while it is on [SM p.38].
    pub saving: Option<usize>,
}

impl Editor {
    pub fn start_recording(&mut self) {
        self.recording = true;
        self.step_write = true;
        self.cursor = None;
        self.page = 0;
    }

    /// SHIFT + KB / STEP: the mode; editing and recording end.
    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        self.stop_recording();
        self.setting_end = false;
    }

    /// The page follows the step playing unless a page was selected.
    pub fn chase(&mut self, step: usize) {
        if !self.page_held {
            self.page = (step / PAGE_STEPS).min(STEPS / PAGE_STEPS - 1);
        }
    }

    /// STEP mode, a step button with no step edited: sets the end after SET END,
    /// otherwise turns the step on or off (an off step is a rest) [SM p.33][SM p.37].
    pub fn step_button(&mut self, p: &mut Pattern, k: usize) {
        let i = (self.page * PAGE_STEPS + k).min(STEPS - 1);
        if self.setting_end {
            self.setting_end = false;
            p.set_end(i as u8 + 1);
            return;
        }
        let s = &mut p.steps[i];
        s.rest = !s.rest;
        s.edited = true;
    }

    pub fn stop_recording(&mut self) {
        self.recording = false;
        self.step_write = false;
        self.cursor = None;
    }

    /// Enters a note (`Some(volts)`) or a rest (`None`). Step-write writes the next step
    /// (the first entry step 1); a selected step takes the note, or toggles its rest.
    /// `held` is true when the previous key is still down (a legato tie); `accent` (MIDI
    /// velocity ≥ 96, [SM p.57]) sets the step's accent, None leaves it. The step
    /// written, if any.
    pub fn enter(
        &mut self,
        p: &mut Pattern,
        note_v: Option<f32>,
        held: bool,
        accent: Option<bool>,
    ) -> Option<usize> {
        if self.step_write {
            let prev = self.cursor;
            let i = prev.map_or(0, |c| (c + 1) % STEPS);
            // The previous step's length, as set before any legato tie [SM p.27].
            let gate = prev.map_or(p.steps[i].gate, |c| p.steps[c].gate);
            if let (true, Some(c)) = (held, prev) {
                p.steps[c].gate = TIE;
            }
            let step = Step {
                note_v: note_v.unwrap_or(p.steps[i].note_v),
                gate,
                accent: accent.unwrap_or(false),
                rest: note_v.is_none(),
                glide: false,
                ratchet: 1,
                edited: true,
            };
            p.write(i, step);
            self.cursor = Some(i);
            if !self.page_held {
                self.page = i / PAGE_STEPS;
            }
            return Some(i);
        }
        let c = self.cursor?;
        let s = &mut p.steps[c];
        match note_v {
            Some(v) => {
                s.note_v = v;
                s.rest = false;
                if let Some(a) = accent {
                    s.accent = a;
                }
            }
            None => s.rest = !s.rest,
        }
        s.edited = true;
        Some(c)
    }

    /// SHIFT + step `k` (0..8) on the current page: sets the end after SHIFT + SET END,
    /// otherwise selects that step for editing (or ends editing it). The step selected.
    pub fn shift_step(&mut self, p: &mut Pattern, k: usize) -> Option<usize> {
        let i = (self.page * PAGE_STEPS + k).min(STEPS - 1);
        if self.setting_end {
            self.setting_end = false;
            p.set_end(i as u8 + 1);
            return None;
        }
        self.step_write = false;
        if self.cursor == Some(i) {
            self.cursor = None;
            None
        } else {
            self.cursor = Some(i);
            Some(i)
        }
    }

    /// SHIFT + page `k` (0..4): shows that page and holds it; the same page again resumes
    /// chasing [SM p.44].
    pub fn shift_page(&mut self, k: usize) {
        let k = k.min(STEPS / PAGE_STEPS - 1);
        if self.page_held && self.page == k && !self.setting_end {
            self.page_held = false;
        } else {
            self.page = k;
            self.page_held = true;
        }
    }

    /// The edited step's field setters, for the knobs and buttons.
    pub fn with_step(&self, p: &mut Pattern, f: impl FnOnce(&mut Step)) -> bool {
        match self.cursor {
            Some(c) => {
                f(&mut p.steps[c]);
                p.steps[c].edited = true;
                true
            }
            None => false,
        }
    }
}
