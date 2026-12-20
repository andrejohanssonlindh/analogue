//! Curdle as a WASM module. The exports come from the shared kit (`kit::export_wasm!`,
//! `inst_*` names; see crates/kit/src/instrument_wasm.rs). Settings order: voices
//! (`curdle::Engine`'s `SETTINGS`).

#![cfg_attr(all(target_arch = "wasm32", not(test)), no_std)]

#[cfg(all(not(test), target_arch = "wasm32"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

pub use curdle;

kit::export_wasm!(curdle::Engine);

#[cfg(test)]
mod tests {
    use super::__kit_wasm::*;

    /// A note crosses the exports and sounds on both sides.
    #[test]
    fn a_note_crosses_the_exports() {
        assert_eq!(inst_init(48_000.0, 1, 0), 1);
        assert_eq!(inst_audio_out_channels(), 2);
        inst_note_on(60, 100);
        let mut peak = 0.0f32;
        for _ in 0..40 {
            inst_process(128);
            peak = peak.max(state().engine.as_ref().unwrap().voice_state(0, 1).1);
        }
        assert!(peak > 200.0, "voice 0 plays near C4: {peak} Hz");
    }
}
