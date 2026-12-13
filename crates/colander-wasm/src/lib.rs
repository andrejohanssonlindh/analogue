//! Colander as a WASM module. The exports come from the shared kit (`kit::export_wasm!`,
//! `inst_*` names; see crates/kit/src/instrument_wasm.rs). Settings order: MIDI channel,
//! fine tune (`colander::Engine`'s `SETTINGS`).

#![cfg_attr(all(target_arch = "wasm32", not(test)), no_std)]

#[cfg(all(not(test), target_arch = "wasm32"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

pub use colander;

kit::export_wasm!(colander::Engine);

#[cfg(test)]
mod tests {
    use super::__kit_wasm::*;

    /// A note plays through the exports and its gate shows in the indicator.
    #[test]
    fn a_note_crosses_the_exports() {
        assert_eq!(inst_init(48_000.0, 1, 0), 1);
        inst_note_on(60, 100);
        inst_process(128);
        assert!(state().engine.as_ref().unwrap().gate());
        inst_note_off(60);
        inst_process(128);
        assert!(!state().engine.as_ref().unwrap().gate());
    }
}
