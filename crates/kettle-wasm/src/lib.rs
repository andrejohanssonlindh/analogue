//! Kettle as a WASM module. The exports come from the shared kit (`kit::export_wasm!`,
//! ABI 8, `inst_*` names; see crates/kit/src/instrument_wasm.rs). Settings order:
//! MIDI channel, clock source (`kettle::Engine`'s `SETTINGS`).

#![cfg_attr(all(target_arch = "wasm32", not(test)), no_std)]

#[cfg(all(not(test), target_arch = "wasm32"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

pub use kettle;

kit::export_wasm!(kettle::Engine);
