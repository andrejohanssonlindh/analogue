//! Thin WASM wrapper around the engine. Exports are raw `extern "C"` functions.

#![cfg_attr(all(target_arch = "wasm32", not(test)), no_std)]

#[cfg(all(not(test), target_arch = "wasm32"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

/// The engine this wrapper hosts.
pub use engine;

/// ABI version of the exported interface; bumped when exports change.
#[unsafe(no_mangle)]
pub extern "C" fn fivefold_abi_version() -> u32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_version_is_one() {
        assert_eq!(fivefold_abi_version(), 1);
        assert!(!engine::DSP_VERSION.is_empty());
    }
}
