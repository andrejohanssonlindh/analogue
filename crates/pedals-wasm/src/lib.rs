//! One desk pedal as a WASM module (DK3.1): the cargo feature names the pedal. Built by
//! tools/build_wasm.py, once per pedal, to web/public/wasm/pedal-<id>.wasm.

// Built on std (DK3.3): its allocator serves the delay lines pedals allocate once, when
// they are made (never in the real-time paths); the host re-reads memory if it grows.

#[cfg(feature = "thru")]
kit::export_wasm!(pedals::thru::Thru);
#[cfg(feature = "sieve")]
kit::export_wasm!(pedals::sieve::Sieve);
#[cfg(feature = "bitcrush")]
kit::export_wasm!(pedals::bitcrush::Bitcrush);
#[cfg(feature = "chorus")]
kit::export_wasm!(pedals::chorus::Chorus);
#[cfg(feature = "reverb")]
kit::export_wasm!(pedals::reverb::Reverb);
#[cfg(feature = "delay")]
kit::export_wasm!(pedals::delay::Delay);
#[cfg(feature = "fray")]
kit::export_wasm!(pedals::fray::Fray);
#[cfg(feature = "tangle")]
kit::export_wasm!(pedals::tangle::Tangle);
#[cfg(feature = "spool")]
kit::export_wasm!(pedals::spool::Spool);
#[cfg(feature = "crumb")]
kit::export_wasm!(pedals::crumb::Crumb);
#[cfg(feature = "tape")]
kit::export_wasm!(pedals::tape::Tape);
#[cfg(feature = "reel")]
kit::export_wasm!(pedals::reel::Reel);

#[cfg(all(test, feature = "thru"))]
mod tests {
    use super::__kit_wasm::*;
    use kit::instrument_wasm::MAX_FRAMES;

    /// The test pedal through the exports: stereo in, the same out; bypass (index 1) too.
    #[test]
    fn thru_crosses_the_exports() {
        assert_eq!(inst_init(48_000.0, 1, 0), 1);
        assert_eq!(
            (inst_audio_in_channels(), inst_audio_out_channels()),
            (2, 2)
        );
        let inp = inst_audio_in_ptr();
        for bypass in [0.0, 1.0] {
            assert_eq!(inst_set(1, bypass), 1);
            for i in 0..MAX_FRAMES {
                // SAFETY: the input buffer holds 2 * MAX_FRAMES floats.
                unsafe {
                    *inp.add(i) = (i as f32 * 0.37).sin();
                    *inp.add(MAX_FRAMES + i) = -(i as f32 * 0.11).cos();
                }
            }
            assert_eq!(inst_process(128), 128);
            let out = inst_out_ptr();
            for i in 0..2 * MAX_FRAMES {
                // SAFETY: both buffers hold 2 * MAX_FRAMES floats.
                let (a, b) = unsafe { (*inp.add(i), *out.add(i)) };
                assert_eq!(a.to_bits(), b.to_bits(), "sample {i}, bypass {bypass}");
            }
        }
    }
}
