//! Skillet as a WASM module. The exports come from the shared kit (`kit::export_wasm!`,
//! ABI 9, `inst_*` names; see crates/kit/src/instrument_wasm.rs). Settings order: MIDI
//! channel (`skillet::Engine`'s `SETTINGS`).

#![cfg_attr(all(target_arch = "wasm32", not(test)), no_std)]

#[cfg(all(not(test), target_arch = "wasm32"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

pub use skillet;

kit::export_wasm!(skillet::Engine);

#[cfg(test)]
mod tests {
    use super::__kit_wasm::*;
    use skillet::jacks::{IN_GATE, OUT_GATE, OUTPUTS};

    /// A note plays through the exports; a gate driven from outside holds the gate and
    /// clears; jack values cross the boundary.
    #[test]
    fn a_note_and_jack_values_cross_the_exports() {
        assert_eq!(inst_init(48_000.0, 1, 0), 1);
        inst_note_on(60, 100);
        inst_process(128);
        assert_eq!(inst_jack_out(OUT_GATE as u32), 5.0);
        inst_note_off(60);
        inst_process(128);
        assert_eq!(inst_jack_out(OUT_GATE as u32), 0.0);
        assert!(inst_jack_out(OUTPUTS as u32).is_nan());
        inst_set_jack_external(IN_GATE as u32, 5.0);
        inst_process(128);
        assert_eq!(inst_jack_out(OUT_GATE as u32), 5.0);
        inst_clear_jack_external(IN_GATE as u32);
        inst_process(128);
        assert_eq!(inst_jack_out(OUT_GATE as u32), 0.0);
        assert!(!state().engine.as_ref().unwrap().is_patched(IN_GATE));
    }
}
