//! Whisk as a WASM module. The exports come from the shared kit (`kit::export_wasm!`,
//! `inst_*` names; see crates/kit/src/instrument_wasm.rs). Settings order: MIDI channel
//! (`whisk::Engine`'s `SETTINGS`).

#![cfg_attr(all(target_arch = "wasm32", not(test)), no_std)]

#[cfg(all(not(test), target_arch = "wasm32"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

pub use whisk;

kit::export_wasm!(whisk::Engine);

#[cfg(test)]
mod tests {
    use super::__kit_wasm::*;

    /// A note crosses the exports and triggers both envelopes.
    #[test]
    fn a_note_crosses_the_exports() {
        assert_eq!(inst_init(48_000.0, 1, 0), 1);
        inst_process(128);
        assert_eq!(state().engine.as_ref().unwrap().eg_volts().1, 0.0);
        inst_note_on(60, 100);
        inst_process(128);
        assert!(state().engine.as_ref().unwrap().eg_volts().1 > 7.0);
    }
}
