//! Engine: voices, voice allocation, modulation routing and the patch model.
//!
//! Skeleton (P0.4): accepts events and produces silence. The voice chain is wired in P9.1.

#![cfg_attr(not(test), no_std)]

pub mod alloc;

/// Version of the DSP core this engine is built against.
pub const DSP_VERSION: &str = dsp::VERSION;

/// Frames per processing block; matches one Web Audio render quantum.
pub const BLOCK_FRAMES: usize = 128;

/// A performance event applied at the start of the next `process` call.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    NoteOn { note: u8, velocity: u8 },
    NoteOff { note: u8 },
}

/// The synthesiser engine. All memory is owned at construction; `process` never allocates.
pub struct Engine {
    sample_rate: f64,
}

impl Engine {
    /// Creates an engine for the given output sample rate in Hz.
    pub fn new(sample_rate: f64) -> Self {
        Self { sample_rate }
    }

    pub fn sample_rate(&self) -> f64 {
        self.sample_rate
    }

    /// Applies an event. Call between `process` calls at the event's sample position.
    pub fn handle(&mut self, _event: Event) {}

    /// Renders `out.len()` mono frames.
    pub fn process(&mut self, out: &mut [f32]) {
        out.fill(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_dsp_core() {
        assert_eq!(DSP_VERSION, dsp::VERSION);
    }

    #[test]
    fn skeleton_renders_silence() {
        let mut e = Engine::new(48_000.0);
        e.handle(Event::NoteOn {
            note: 60,
            velocity: 100,
        });
        let mut buf = [1.0f32; BLOCK_FRAMES];
        e.process(&mut buf);
        assert!(buf.iter().all(|&s| s == 0.0));
        assert_eq!(e.sample_rate(), 48_000.0);
    }
}
