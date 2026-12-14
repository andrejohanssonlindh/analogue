//! The kit's audio test engine ([`kit::probe::Probe`]) as a WASM module (DK0.1): the desk
//! host's browser tests patch audio through it. Built by tools/build_wasm.py to
//! web/public/wasm/probe.wasm.

#![cfg_attr(all(target_arch = "wasm32", not(test)), no_std)]

#[cfg(all(not(test), target_arch = "wasm32"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

kit::export_wasm!(kit::probe::Probe);

#[cfg(test)]
mod tests {
    use super::__kit_wasm::*;
    use kit::instrument_wasm::MAX_FRAMES;

    /// ABI 10: audio written at `inst_audio_in_ptr` (left, then right `MAX_FRAMES`
    /// later) comes back at `inst_out_ptr` in the same layout.
    #[test]
    fn audio_crosses_the_exports() {
        assert_eq!(inst_abi_version(), 10);
        assert_eq!(inst_init(48_000.0, 1, 0), 1);
        assert_eq!(
            (inst_audio_in_channels(), inst_audio_out_channels()),
            (2, 2)
        );
        let inp = inst_audio_in_ptr();
        for i in 0..MAX_FRAMES {
            // SAFETY: the input buffer holds 2 * MAX_FRAMES floats.
            unsafe {
                *inp.add(i) = i as f32 / 128.0;
                *inp.add(MAX_FRAMES + i) = -(i as f32) / 256.0;
            }
        }
        assert_eq!(inst_process(128), 128);
        let out = inst_out_ptr();
        for i in 0..MAX_FRAMES {
            // SAFETY: the output buffer holds 2 * MAX_FRAMES floats.
            let (l, r) = unsafe { (*out.add(i), *out.add(MAX_FRAMES + i)) };
            assert_eq!(l, i as f32 / 128.0);
            assert_eq!(r, -(i as f32) / 256.0);
        }
        // The impulse action through `inst_set` (index 2) lands on the next block's first sample.
        assert_eq!(inst_set(2, 1.0), 1);
        inst_process(64);
        // SAFETY: as above.
        assert_eq!(unsafe { *out }, 1.0);
        // DK0.3: the transport reaches the engine (the probe reports it).
        inst_transport(96.0, 3.5, 1);
        assert_eq!(
            (inst_indicator(1), inst_indicator(2), inst_indicator(3)),
            (3.5, 96.0, 1.0)
        );
        inst_transport(f32::NAN, 9.0, 0);
        assert_eq!(inst_indicator(1), 3.5, "a non-finite transport is ignored");
    }
}
