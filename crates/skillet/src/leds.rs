//! The panel's lights (S5.1) as indicator values, in the kit's LED "bits" code: 3 bits a
//! light from light 0 in the lowest bits, colour 0–3 (off, red, green, yellow) and a
//! blink bit [SM p.17–18][SM p.25–28]. SPEC §1.7 Indicators, §5 row 47 (D-107).
//!
//! - OCTAVE / LOCATION: KB mode shows the octave, one red light [SM p.17]. While a step
//!   is edited or recorded, or in STEP mode, the page lights green, and lights 5–8 show
//!   the edited step's glide, ratchet > 1, accent and rest in green [SM p.25]. For a
//!   second after a change they show the gate length in red (lights 1..n), the ratchet in
//!   yellow (1..n) [SM p.26–28] or the clock division in green [SM p.21].
//! - Steps: while a step is edited, the page's steps up to the end light and the edited
//!   one blinks [SM p.25–26]. In STEP mode, steps that are on light, and the playing one
//!   blinks. Otherwise the playing step lights while the sequencer runs.
//! - Tempo: red on the internal clock, green on an external one, lit 50 ms from each
//!   step; solid yellow while recording or editing [SM p.18][SM p.25].

use crate::editor::{Editor, Mode, PAGE_STEPS};
use crate::pattern::{Pattern, STEPS};

pub const RED: u32 = 1;
pub const GREEN: u32 = 2;
pub const YELLOW: u32 = 3;
pub const BLINK: u32 = 4;
const BITS: u32 = 3;

/// A temporary display on the OCTAVE / LOCATION lights.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flash {
    Gate(u8),
    Ratchet(u8),
    Division(u8),
}

/// How long a temporary display stays, seconds (UNVERIFIED, row 47).
pub const FLASH_S: f32 = 1.0;
/// How long the tempo light stays lit from a step, seconds (UNVERIFIED, row 47).
pub const TEMPO_S: f32 = 0.05;

fn pack(lights: [u32; 8]) -> u32 {
    lights
        .iter()
        .enumerate()
        .fold(0, |a, (i, &c)| a | (c << (BITS * i as u32)))
}

fn bar(n: u8, colour: u32) -> [u32; 8] {
    core::array::from_fn(|i| if i < usize::from(n) { colour } else { 0 })
}

/// What the lights read from.
pub struct View<'a> {
    pub editor: &'a Editor,
    pub pattern: &'a Pattern,
    pub octave: u8,
    pub running: bool,
    pub playing: usize,
    pub flash: Option<Flash>,
}

impl View<'_> {
    fn editing(&self) -> bool {
        self.editor.cursor.is_some() || self.editor.recording
    }

    /// The OCTAVE / LOCATION lights.
    pub fn location(&self) -> u32 {
        if let Some(f) = self.flash {
            return pack(match f {
                Flash::Gate(n) => bar(n, RED),
                Flash::Ratchet(n) => bar(n, YELLOW),
                // Divisions 1..8 (D-095's order) light 1..n.
                Flash::Division(n) => bar(n, GREEN),
            });
        }
        let mut l = [0u32; 8];
        if self.editing() || self.editor.mode == Mode::Step {
            l[self.editor.page.min(3)] = GREEN;
            if let Some(c) = self.editor.cursor {
                let s = self.pattern.steps[c.min(STEPS - 1)];
                for (k, on) in [s.glide, s.ratchet > 1, s.accent, s.rest]
                    .into_iter()
                    .enumerate()
                {
                    if on {
                        l[4 + k] = GREEN;
                    }
                }
            }
        } else {
            l[usize::from(self.octave.clamp(1, 8) - 1)] = RED;
        }
        pack(l)
    }

    /// The 8 step lights for the page shown (colour 1 = lit).
    pub fn steps(&self) -> u32 {
        let base = self.editor.page.min(3) * PAGE_STEPS;
        let len = self.pattern.len();
        let l: [u32; 8] = core::array::from_fn(|k| {
            let i = base + k;
            let playing = self.running && i == self.playing;
            if let Some(c) = self.editor.cursor {
                if i == c {
                    RED | BLINK
                } else if i < len {
                    RED
                } else {
                    0
                }
            } else if self.editor.mode == Mode::Step {
                let on = i < len && !self.pattern.steps[i].rest;
                match (on, playing) {
                    (_, true) => RED | BLINK,
                    (true, false) => RED,
                    _ => 0,
                }
            } else if playing {
                RED
            } else {
                0
            }
        });
        pack(l)
    }

    /// The tempo light: `lit` from the step clock; `external` clock source.
    pub fn tempo(&self, lit: bool, external: bool) -> u32 {
        if self.editing() {
            YELLOW
        } else if lit {
            if external { GREEN } else { RED }
        } else {
            0
        }
    }
}
