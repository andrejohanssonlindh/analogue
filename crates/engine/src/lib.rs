//! Engine: voices, voice allocation, modulation routing and the patch model.

#![cfg_attr(not(test), no_std)]

/// Version of the DSP core this engine is built against.
pub const DSP_VERSION: &str = dsp::VERSION;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_dsp_core() {
        assert_eq!(DSP_VERSION, dsp::VERSION);
    }
}
