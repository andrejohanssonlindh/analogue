//! Kettle as a WASM module. The exports come from the shared kit (`kit::export_wasm!`,
//! ABI 9, `inst_*` names; see crates/kit/src/instrument_wasm.rs). Settings order:
//! MIDI channel, clock source (`kettle::Engine`'s `SETTINGS`).

#![cfg_attr(all(target_arch = "wasm32", not(test)), no_std)]

#[cfg(all(not(test), target_arch = "wasm32"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

pub use kettle;

kit::export_wasm!(kettle::Engine);

#[cfg(test)]
mod tests {
    use super::__kit_wasm::*;
    use kettle::jacks::{IN_VCA_CV, OUT_VCA, OUTPUTS};

    /// R2a (ABI 9): jack values cross the module boundary: outputs read back as the
    /// engine's, an input driven from outside reads as patched and clears.
    #[test]
    fn jack_values_cross_the_exports() {
        assert_eq!(inst_init(48_000.0, 1, 0), 1);
        inst_process(128);
        let e = state().engine.as_ref().unwrap();
        assert_eq!(
            inst_jack_out(OUT_VCA as u32).to_bits(),
            e.outputs()[OUT_VCA].to_bits()
        );
        assert!(inst_jack_out(OUTPUTS as u32).is_nan());
        inst_set_jack_external(IN_VCA_CV as u32, 3.0);
        assert!(state().engine.as_ref().unwrap().is_patched(IN_VCA_CV));
        inst_clear_jack_external(IN_VCA_CV as u32);
        assert!(!state().engine.as_ref().unwrap().is_patched(IN_VCA_CV));
    }
}
