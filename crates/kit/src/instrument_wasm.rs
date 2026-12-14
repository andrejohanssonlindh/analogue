//! `export_wasm!(Type)`: the raw WASM exports for an [`crate::Instrument`] (ABI 11).
//!
//! One engine per module instance (one per AudioWorklet), static buffers in linear
//! memory, no allocator, no wasm-bindgen. The host (web/src/kit/worklet/processor.ts)
//! uses these names for every instrument:
//! - `inst_abi_version()`, `inst_init(rate, seed_lo, seed_hi)` (1 = ok), `inst_settle(s)`
//! - `inst_param_count()`, `inst_patch_count()`, `inst_param_id_ptr(i)` / `_len(i)`
//! - `inst_set(i, v)` (1 = applied), `inst_get(i)` (NaN for actions)
//! - `inst_patch_in_ptr()` + `inst_load_patch()` (program change; 0 if a value is not
//!   finite, nothing changed)
//! - `inst_note_on(note, velocity)`, `inst_note_off(note)`, `inst_midi_realtime(status)`,
//!   `inst_midi_message(status, data)` (data = d1 | d2 << 8; ABI 8)
//! - `inst_setting_count()`, `inst_settings_in_ptr()` + `inst_apply_settings()`,
//!   `inst_setting(k)`
//! - `inst_indicator_count()`, `inst_indicator(k)` (read-only states for the page)
//! - `inst_jack_in_count()`, `inst_jack_out_count()`, `inst_set_cable(inp, out)` (out < 0
//!   removes the cable), `inst_cable(inp)` (-1 = none)
//! - `inst_data_count()`, `inst_data_len(k)`, `inst_data_ptr()` + `inst_set_data(k)` (1 =
//!   applied; 0 if a value is not finite or outside the block's range) and
//!   `inst_get_data(k)` (copies the block there, returns its length; ABI 8, J5)
//! - `inst_jack_out(k)` (volts now, NaN = none), `inst_set_jack_external(inp, v)`,
//!   `inst_clear_jack_external(inp)` (an input driven from outside; ABI 9, R2a)
//! - `inst_audio_in_channels()` (0, or 2 per port: DK7.1), `inst_audio_out_channels()`
//!   (1 or 2), `inst_audio_in_ptr()` (ABI 10, DK0.1): the input's left channel at the
//!   pointer, the right one `MAX_FRAMES` floats after it, then each further port's two
//!   (channel c at c × `MAX_FRAMES`); the output is laid out as one port
//! - `inst_transport(bpm, beat, running)` (the host's transport for the next block; beat
//!   is an f64; ABI 10, DK0.3)
//! - `inst_sample_count()`, `inst_sample_room(k, frames, ch)` (a pointer into the
//!   engine's own storage for channel `ch` of slot `k`, null if refused) then
//!   `inst_sample_loaded(k, frames, rate)` (1 = taken; 0 if a value is not finite);
//!   `inst_sample_frames(k)`, `inst_sample_rate(k)`, `inst_sample_ptr(k, ch)` read a slot
//!   back (ABI 11, DK4.2)
//! - `inst_out_ptr()`, `inst_process(frames)` (at most `MAX_FRAMES` frames per channel)

/// ABI version of `export_wasm!`; bumped when the exports change.
pub const ABI_VERSION: u32 = 11;
/// Frames per `inst_process` call at most (one Web Audio render quantum).
pub const MAX_FRAMES: usize = 128;
/// Most stereo audio inputs (ports) an engine may have (DK7.1).
pub const MAX_PORTS: usize = 8;
/// Most global settings an instrument may have.
pub const MAX_SETTINGS: usize = 16;

/// The longest data block (the size of the exchange buffer).
pub const fn max_data_len(blocks: &[crate::params::DataBlock]) -> usize {
    let mut n = 0;
    let mut i = 0;
    while i < blocks.len() {
        if blocks[i].len > n {
            n = blocks[i].len;
        }
        i += 1;
    }
    n
}

/// Generate the WASM exports for an engine type implementing [`crate::Instrument`].
/// Use once, in the instrument's `cdylib` crate: `kit::export_wasm!(engine::Engine);`
#[macro_export]
macro_rules! export_wasm {
    ($ty:ty) => {
        mod __kit_wasm {
            use super::*;
            use core::cell::UnsafeCell;

            const NP: usize = <$ty as $crate::Instrument>::PATCH_COUNT;
            const NS: usize = <$ty as $crate::Instrument>::SETTINGS.len();
            const _: () = assert!(NS <= $crate::instrument_wasm::MAX_SETTINGS);
            const AIN: usize = <$ty as $crate::Instrument>::AUDIO_IN;
            const AOUT: usize = <$ty as $crate::Instrument>::AUDIO_OUT;
            const _: () = assert!(
                AIN % 2 == 0 && AIN <= 2 * $crate::instrument_wasm::MAX_PORTS,
                "AUDIO_IN is 0 or 2 per port, at most MAX_PORTS ports"
            );
            /// Input channels in the buffer: at least one port's, so the pointer is valid.
            const AINB: usize = if AIN == 0 { 2 } else { AIN };
            const _: () = assert!(AOUT == 1 || AOUT == 2, "AUDIO_OUT is 1 or 2");
            const MAXF: usize = $crate::instrument_wasm::MAX_FRAMES;
            const ND: usize =
                $crate::instrument_wasm::max_data_len(<$ty as $crate::Instrument>::DATA);

            pub struct State {
                pub engine: Option<$ty>,
                /// Left (or mono) output, then the right one (`MAXF` each).
                pub out: [f32; 2 * MAXF],
                /// Each port's left input, then its right one (`MAXF` each).
                pub audio_in: [f32; AINB * MAXF],
                pub patch_in: [f32; NP],
                pub settings_in: [f32; NS],
                pub data: [f32; ND],
            }
            struct Global(UnsafeCell<State>);
            // SAFETY: one instance per module instance, called from one thread (the audio
            // thread); native tests serialise access.
            unsafe impl Sync for Global {}
            static STATE: Global = Global(UnsafeCell::new(State {
                engine: None,
                out: [0.0; 2 * MAXF],
                audio_in: [0.0; AINB * MAXF],
                patch_in: [0.0; NP],
                settings_in: [0.0; NS],
                data: [0.0; ND],
            }));

            #[inline]
            #[allow(clippy::mut_from_ref)]
            pub fn state() -> &'static mut State {
                // SAFETY: see `Global`; no reference outlives a single exported call.
                unsafe { &mut *STATE.0.get() }
            }
            #[inline]
            fn with<R>(default: R, f: impl FnOnce(&mut $ty) -> R) -> R {
                match state().engine.as_mut() {
                    Some(e) => f(e),
                    None => default,
                }
            }
            fn id(i: u32) -> Option<&'static str> {
                <$ty as $crate::Instrument>::param_id(i as usize)
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn inst_abi_version() -> u32 {
                $crate::instrument_wasm::ABI_VERSION
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_init(rate: f32, seed_lo: u32, seed_hi: u32) -> u32 {
                let seed = (u64::from(seed_hi) << 32) | u64::from(seed_lo);
                let s = state();
                s.engine = <$ty as $crate::Instrument>::new(rate, seed);
                s.out = [0.0; 2 * MAXF];
                s.audio_in = [0.0; AINB * MAXF];
                u32::from(s.engine.is_some())
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_settle(seconds: f32) {
                with((), |e| {
                    <$ty as $crate::Instrument>::settle(e, f64::from(seconds.max(0.0)))
                });
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_param_count() -> u32 {
                <$ty as $crate::Instrument>::param_count() as u32
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_patch_count() -> u32 {
                NP as u32
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_param_id_ptr(i: u32) -> *const u8 {
                id(i).map_or(core::ptr::null(), str::as_ptr)
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_param_id_len(i: u32) -> u32 {
                id(i).map_or(0, |s| s.len() as u32)
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_set(i: u32, value: f32) -> u32 {
                if !value.is_finite() {
                    return 0;
                }
                with(0, |e| {
                    u32::from(<$ty as $crate::Instrument>::set(e, i as usize, value))
                })
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_get(i: u32) -> f32 {
                with(f32::NAN, |e| {
                    <$ty as $crate::Instrument>::get(e, i as usize)
                })
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_patch_in_ptr() -> *mut f32 {
                state().patch_in.as_mut_ptr()
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_load_patch() -> u32 {
                let s = state();
                if s.patch_in.iter().any(|v| !v.is_finite()) {
                    return 0;
                }
                match s.engine.as_mut() {
                    Some(e) => {
                        <$ty as $crate::Instrument>::load_patch(e, &s.patch_in);
                        1
                    }
                    None => 0,
                }
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_note_on(note: u32, velocity: u32) {
                with((), |e| {
                    <$ty as $crate::Instrument>::note_on(
                        e,
                        note.min(127) as u8,
                        velocity.min(127) as u8,
                    )
                });
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_note_off(note: u32) {
                with((), |e| {
                    <$ty as $crate::Instrument>::note_off(e, note.min(127) as u8)
                });
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_midi_realtime(status: u32) {
                with((), |e| {
                    <$ty as $crate::Instrument>::midi_realtime(e, status.min(255) as u8)
                });
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_midi_message(status: u32, data: u32) {
                with((), |e| {
                    <$ty as $crate::Instrument>::midi_message(
                        e,
                        status.min(255) as u8,
                        (data & 0x7F) as u8,
                        ((data >> 8) & 0x7F) as u8,
                    )
                });
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_jack_out(k: u32) -> f32 {
                with(f32::NAN, |e| {
                    <$ty as $crate::Instrument>::jack_out(e, k as usize)
                })
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_set_jack_external(inp: u32, v: f32) {
                with((), |e| {
                    <$ty as $crate::Instrument>::set_jack_external(e, inp as usize, Some(v))
                })
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_clear_jack_external(inp: u32) {
                with((), |e| {
                    <$ty as $crate::Instrument>::set_jack_external(e, inp as usize, None)
                })
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_data_count() -> u32 {
                <$ty as $crate::Instrument>::DATA.len() as u32
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_data_len(k: u32) -> u32 {
                <$ty as $crate::Instrument>::data_len(k as usize) as u32
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_data_ptr() -> *mut f32 {
                state().data.as_mut_ptr()
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_set_data(k: u32) -> u32 {
                let s = state();
                let Some(b) = <$ty as $crate::Instrument>::DATA.get(k as usize) else {
                    return 0;
                };
                let v = &s.data[..b.len];
                if v.iter().any(|x| !x.is_finite() || *x < b.min || *x > b.max) {
                    return 0;
                }
                match s.engine.as_mut() {
                    Some(e) => {
                        <$ty as $crate::Instrument>::set_data(e, k as usize, v);
                        1
                    }
                    None => 0,
                }
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_sample_count() -> u32 {
                <$ty as $crate::Instrument>::SAMPLES.len() as u32
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_sample_room(k: u32, frames: u32, ch: u32) -> *mut f32 {
                with(
                    core::ptr::null_mut(),
                    |e| match <$ty as $crate::Instrument>::sample_room(
                        e,
                        k as usize,
                        frames as usize,
                    ) {
                        Some(room) if (ch as usize) < 2 => room[ch as usize].as_mut_ptr(),
                        _ => core::ptr::null_mut(),
                    },
                )
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_sample_loaded(k: u32, frames: u32, rate: f32) -> u32 {
                with(0, |e| {
                    if !(rate.is_finite() && rate > 0.0) {
                        return 0;
                    }
                    let (k, n) = (k as usize, frames as usize);
                    let Some(room) = <$ty as $crate::Instrument>::sample_room(e, k, n) else {
                        return 0;
                    };
                    if room.iter().any(|c| c.iter().any(|x| !x.is_finite())) {
                        return 0;
                    }
                    <$ty as $crate::Instrument>::sample_loaded(e, k, n, rate);
                    1
                })
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_sample_frames(k: u32) -> u32 {
                with(0, |e| {
                    <$ty as $crate::Instrument>::sample(e, k as usize)
                        .map_or(0, |(s, _)| s[0].len() as u32)
                })
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_sample_rate(k: u32) -> f32 {
                with(0.0, |e| {
                    <$ty as $crate::Instrument>::sample(e, k as usize).map_or(0.0, |(_, r)| r)
                })
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_sample_ptr(k: u32, ch: u32) -> *const f32 {
                with(
                    core::ptr::null(),
                    |e| match <$ty as $crate::Instrument>::sample(e, k as usize) {
                        Some((s, _)) if (ch as usize) < 2 => s[ch as usize].as_ptr(),
                        _ => core::ptr::null(),
                    },
                )
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_get_data(k: u32) -> u32 {
                let s = state();
                let n = <$ty as $crate::Instrument>::data_len(k as usize);
                match s.engine.as_ref() {
                    Some(e) if n > 0 => {
                        <$ty as $crate::Instrument>::data(e, k as usize, &mut s.data[..n]);
                        n as u32
                    }
                    _ => 0,
                }
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_setting_count() -> u32 {
                NS as u32
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_settings_in_ptr() -> *mut f32 {
                state().settings_in.as_mut_ptr()
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_apply_settings() {
                let s = state();
                if let Some(e) = s.engine.as_mut() {
                    <$ty as $crate::Instrument>::set_settings(e, &s.settings_in);
                }
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_setting(k: u32) -> f32 {
                with(f32::NAN, |e| {
                    <$ty as $crate::Instrument>::setting(e, k as usize)
                })
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_indicator_count() -> u32 {
                <$ty as $crate::Instrument>::INDICATORS.len() as u32
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_indicator(k: u32) -> f32 {
                with(f32::NAN, |e| {
                    <$ty as $crate::Instrument>::indicator(e, k as usize)
                })
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_jack_in_count() -> u32 {
                <$ty as $crate::Instrument>::JACKS_IN.len() as u32
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_jack_out_count() -> u32 {
                <$ty as $crate::Instrument>::JACKS_OUT.len() as u32
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_set_cable(inp: u32, out: i32) {
                with((), |e| {
                    <$ty as $crate::Instrument>::set_cable(
                        e,
                        inp as usize,
                        usize::try_from(out).ok(),
                    )
                });
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_cable(inp: u32) -> i32 {
                with(-1, |e| {
                    <$ty as $crate::Instrument>::cable(e, inp as usize).map_or(-1, |o| o as i32)
                })
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_out_ptr() -> *const f32 {
                state().out.as_ptr()
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_audio_in_channels() -> u32 {
                AIN as u32
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_audio_out_channels() -> u32 {
                AOUT as u32
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_transport(bpm: f32, beat: f64, running: u32) {
                if !bpm.is_finite() || !beat.is_finite() {
                    return;
                }
                let t = $crate::transport::Transport {
                    bpm,
                    beat,
                    running: running != 0,
                };
                with((), |e| <$ty as $crate::Instrument>::transport(e, &t));
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_audio_in_ptr() -> *mut f32 {
                state().audio_in.as_mut_ptr()
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn inst_process(frames: u32) -> u32 {
                let n = (frames as usize).min(MAXF);
                let s = state();
                let (ol, or) = s.out.split_at_mut(MAXF);
                match s.engine.as_mut() {
                    Some(e) => {
                        let mut ports: [[&[f32]; 2]; $crate::instrument_wasm::MAX_PORTS] =
                            [[&[], &[]]; $crate::instrument_wasm::MAX_PORTS];
                        for (p, port) in ports.iter_mut().enumerate().take(AIN / 2) {
                            let c = 2 * p * MAXF;
                            *port = [&s.audio_in[c..c + n], &s.audio_in[c + MAXF..c + MAXF + n]];
                        }
                        <$ty as $crate::Instrument>::process_ports(
                            e,
                            &ports[..AIN / 2],
                            [&mut ol[..n], &mut or[..n]],
                        );
                        if AOUT == 1 {
                            or[..n].copy_from_slice(&ol[..n]);
                        }
                    }
                    None => {
                        ol[..n].fill(0.0);
                        or[..n].fill(0.0);
                    }
                }
                n as u32
            }
        }
        pub use __kit_wasm::*;
    };
}
