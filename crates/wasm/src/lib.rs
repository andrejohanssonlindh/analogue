//! Thin WASM wrapper around the engine (P10.1). Exports are raw `extern "C"` functions
//! over one engine instance per module instance (one per AudioWorklet), with static
//! buffers in linear memory: no allocator, no wasm-bindgen in the audio path.
//!
//! Interface (ABI 3):
//! - `fivefold_init(rate, seed_lo, seed_hi)` builds the engine with default settings, then
//!   `fivefold_settle(seconds)` warms it up (D-039).
//! - Controls by index: `fivefold_param_count()`, and for each index
//!   `fivefold_param_id_ptr(i)` / `fivefold_param_id_len(i)` (UTF-8 id from
//!   spec/controls.json): programmable controls first (`fivefold_patch_count()` of
//!   them, `PATCH_CONTROLS` order), then live controls, then actions. `fivefold_set(i, v)`
//!   sets one (knobs smoothed, D-041).
//! - Program change: write `fivefold_patch_count()` values (patch order) to
//!   `fivefold_patch_in_ptr()`, then `fivefold_load_patch()`. Values are quantised to
//!   the stored resolution as the render CLI does, and applied without smoothing.
//! - Notes: `fivefold_note_on(note, velocity)`, `fivefold_note_off(note)`,
//!   `fivefold_retune()`.
//! - Settings: `fivefold_set_settings(voices, slop, quality, stepped, a4_hz, velocity,
//!   midi_channel)`, quality 2 or 4.
//! - Read-back (debug hook, P11.4/P11.7): `fivefold_get(i)` is the engine's current
//!   (target) value of control `i`, NaN for an action or unknown index;
//!   `fivefold_setting(k)` is setting `k` after clamping: 0 voices, 1 slop, 2 quality
//!   (2 or 4), 3 stepped, 4 A4 Hz, 5 velocity, 6 MIDI channel; NaN for other `k`.
//! - Audio: `fivefold_process(frames)` renders up to `MAX_FRAMES` mono frames into
//!   `fivefold_out_ptr()`; returns the number rendered.

#![cfg_attr(all(target_arch = "wasm32", not(test)), no_std)]

use core::cell::UnsafeCell;

use engine::params::{self, ACTION_IDS, LIVE_CONTROLS, PATCH_CONTROLS};
use engine::{Engine, Event, Options, Quality, SetResult, Settings};

#[cfg(all(not(test), target_arch = "wasm32"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

/// The engine this wrapper hosts.
pub use engine;

/// Frames per `fivefold_process` call at most (one Web Audio render quantum).
pub const MAX_FRAMES: usize = 128;
const NP: usize = PATCH_CONTROLS.len();
const NL: usize = LIVE_CONTROLS.len();
const NA: usize = ACTION_IDS.len();

/// Module state. WASM runs one thread per instance; native tests serialise access.
struct State {
    engine: Option<Engine>,
    out: [f32; MAX_FRAMES],
    patch_in: [f32; NP],
}

struct Global(UnsafeCell<State>);

// SAFETY: one instance per module instance, called from one thread (the audio thread);
// the native unit tests hold a lock around every use.
unsafe impl Sync for Global {}

static STATE: Global = Global(UnsafeCell::new(State {
    engine: None,
    out: [0.0; MAX_FRAMES],
    patch_in: [0.0; NP],
}));

#[inline]
#[allow(clippy::mut_from_ref)]
fn state() -> &'static mut State {
    // SAFETY: see `Global`; no reference outlives a single exported call.
    unsafe { &mut *STATE.0.get() }
}

#[inline]
fn with_engine<R>(default: R, f: impl FnOnce(&mut Engine) -> R) -> R {
    match state().engine.as_mut() {
        Some(e) => f(e),
        None => default,
    }
}

fn param_id(i: u32) -> Option<&'static str> {
    let i = i as usize;
    if i < NP {
        Some(PATCH_CONTROLS[i].id)
    } else if i < NP + NL {
        Some(LIVE_CONTROLS[i - NP].id)
    } else if i < NP + NL + NA {
        Some(ACTION_IDS[i - NP - NL])
    } else {
        None
    }
}

/// ABI version of the exported interface; bumped when exports change.
#[unsafe(no_mangle)]
pub extern "C" fn fivefold_abi_version() -> u32 {
    3
}

/// Build the engine (default settings). Returns 1 on success, 0 for a bad rate.
#[unsafe(no_mangle)]
pub extern "C" fn fivefold_init(sample_rate: f32, seed_lo: u32, seed_hi: u32) -> u32 {
    if !(8_000.0..=384_000.0).contains(&sample_rate) {
        return 0;
    }
    let seed = (u64::from(seed_hi) << 32) | u64::from(seed_lo);
    let s = state();
    s.engine = Some(Engine::with_options(
        f64::from(sample_rate),
        Options {
            seed,
            ..Options::default()
        },
    ));
    s.out = [0.0; MAX_FRAMES];
    1
}

/// Power-on warm-up (D-039): run the engine for `seconds`, output discarded.
#[unsafe(no_mangle)]
pub extern "C" fn fivefold_settle(seconds: f32) {
    with_engine((), |e| e.settle(f64::from(seconds.max(0.0))));
}

#[unsafe(no_mangle)]
pub extern "C" fn fivefold_param_count() -> u32 {
    (NP + NL + NA) as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn fivefold_patch_count() -> u32 {
    NP as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn fivefold_param_id_ptr(i: u32) -> *const u8 {
    param_id(i).map_or(core::ptr::null(), str::as_ptr)
}

#[unsafe(no_mangle)]
pub extern "C" fn fivefold_param_id_len(i: u32) -> u32 {
    param_id(i).map_or(0, |s| s.len() as u32)
}

/// Set control `i` (see the module docs). Returns 1 if applied, 0 if unknown.
#[unsafe(no_mangle)]
pub extern "C" fn fivefold_set(i: u32, value: f32) -> u32 {
    let Some(id) = param_id(i) else { return 0 };
    if !value.is_finite() {
        return 0;
    }
    with_engine(0, |e| u32::from(e.set(id, value) != SetResult::Unknown))
}

#[unsafe(no_mangle)]
pub extern "C" fn fivefold_patch_in_ptr() -> *mut f32 {
    state().patch_in.as_mut_ptr()
}

/// Program change from the values at `fivefold_patch_in_ptr()`. Returns 1, or 0 if a
/// value is not finite (the patch is then left unchanged).
#[unsafe(no_mangle)]
pub extern "C" fn fivefold_load_patch() -> u32 {
    let s = state();
    if s.patch_in.iter().any(|v| !v.is_finite()) {
        return 0;
    }
    let Some(e) = s.engine.as_mut() else { return 0 };
    let mut patch = *e.patch();
    let mut live = engine::Live::default();
    for (c, &v) in PATCH_CONTROLS.iter().zip(s.patch_in.iter()) {
        params::set(&mut patch, &mut live, c.id, params::quantise(c, v));
    }
    e.set_patch(&patch);
    1
}

#[unsafe(no_mangle)]
pub extern "C" fn fivefold_note_on(note: u32, velocity: u32) {
    with_engine((), |e| {
        e.handle(Event::NoteOn {
            note: note.min(127) as u8,
            velocity: velocity.min(127) as u8,
        })
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn fivefold_note_off(note: u32) {
    with_engine((), |e| {
        e.handle(Event::NoteOff {
            note: note.min(127) as u8,
        })
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn fivefold_retune() {
    with_engine((), |e| e.handle(Event::Retune));
}

/// Read-back of control `i` (debug hook): the engine's current target value.
#[unsafe(no_mangle)]
pub extern "C" fn fivefold_get(i: u32) -> f32 {
    let Some(id) = param_id(i) else {
        return f32::NAN;
    };
    with_engine(f32::NAN, |e| {
        params::get(e.patch(), e.live(), id).unwrap_or(f32::NAN)
    })
}

/// Read-back of setting `k` (debug hook); see the module docs for the order.
#[unsafe(no_mangle)]
pub extern "C" fn fivefold_setting(k: u32) -> f32 {
    with_engine(f32::NAN, |e| {
        let s = e.settings();
        match k {
            0 => s.voices as f32,
            1 => s.slop,
            2 => match s.quality {
                Quality::Standard => 2.0,
                Quality::High => 4.0,
            },
            3 => f32::from(u8::from(s.stepped)),
            4 => s.a4_hz,
            5 => f32::from(u8::from(s.velocity)),
            6 => f32::from(s.midi_channel),
            _ => f32::NAN,
        }
    })
}

/// Global settings (P9.3); values are clamped to their ranges.
#[unsafe(no_mangle)]
pub extern "C" fn fivefold_set_settings(
    voices: u32,
    slop: f32,
    quality: u32,
    stepped: u32,
    a4_hz: f32,
    velocity: u32,
    midi_channel: u32,
) {
    with_engine((), |e| {
        let s = Settings {
            voices: voices as usize,
            slop,
            quality: if quality == 2 {
                Quality::Standard
            } else {
                Quality::High
            },
            stepped: stepped != 0,
            a4_hz,
            velocity: velocity != 0,
            midi_channel: midi_channel.min(16) as u8,
        };
        e.set_settings(&s);
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn fivefold_out_ptr() -> *const f32 {
    state().out.as_ptr()
}

/// Render `frames` (at most `MAX_FRAMES`) into the output buffer; returns the count.
/// Silence before `fivefold_init`.
#[unsafe(no_mangle)]
pub extern "C" fn fivefold_process(frames: u32) -> u32 {
    let n = (frames as usize).min(MAX_FRAMES);
    let s = state();
    match s.engine.as_mut() {
        Some(e) => e.process(&mut s.out[..n]),
        None => s.out[..n].fill(0.0),
    }
    n as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// The exports share one global instance; tests take turns.
    static LOCK: Mutex<()> = Mutex::new(());

    fn id(i: u32) -> &'static str {
        let p = fivefold_param_id_ptr(i);
        let n = fivefold_param_id_len(i) as usize;
        // SAFETY: the pointer and length describe a 'static str.
        core::str::from_utf8(unsafe { core::slice::from_raw_parts(p, n) }).unwrap()
    }

    fn index(name: &str) -> u32 {
        (0..fivefold_param_count())
            .find(|&i| id(i) == name)
            .unwrap()
    }

    fn out(n: usize) -> Vec<f32> {
        // SAFETY: the output buffer holds MAX_FRAMES floats.
        unsafe { core::slice::from_raw_parts(fivefold_out_ptr(), n) }.to_vec()
    }

    fn render(seconds: f32) -> Vec<f32> {
        let mut y = Vec::new();
        let mut left = (seconds * 48_000.0) as u32;
        while left > 0 {
            let n = fivefold_process(left.min(128));
            y.extend(out(n as usize));
            left -= n;
        }
        y
    }

    fn rms(y: &[f32]) -> f32 {
        (y.iter().map(|v| v * v).sum::<f32>() / y.len() as f32).sqrt()
    }

    #[test]
    fn abi_and_control_table() {
        let _g = LOCK.lock().unwrap();
        assert_eq!(fivefold_abi_version(), 3);
        assert!(!engine::DSP_VERSION.is_empty());
        let n = fivefold_param_count();
        assert_eq!(n as usize, NP + NL + NA);
        assert_eq!(fivefold_patch_count() as usize, NP);
        // Every id is a controls.json id the engine accepts, in table order.
        for i in 0..NP as u32 {
            assert_eq!(id(i), PATCH_CONTROLS[i as usize].id);
        }
        assert_eq!(id(n - 1), "retune");
        assert!(fivefold_param_id_ptr(n).is_null());
        assert_eq!(fivefold_param_id_len(n), 0);
    }

    #[test]
    fn silent_before_init_then_plays() {
        let _g = LOCK.lock().unwrap();
        state().engine = None;
        assert_eq!(fivefold_process(128), 128);
        assert!(out(128).iter().all(|&v| v == 0.0));
        assert_eq!(fivefold_set(0, 1.0), 0);
        assert_eq!(fivefold_init(1.0, 0, 0), 0);
        assert_eq!(fivefold_init(48_000.0, 1, 0), 1);
        fivefold_settle(0.5);
        assert_eq!(fivefold_process(500), 128);
        fivefold_note_on(60, 100);
        let y = render(0.5);
        assert!(y.iter().all(|v| v.is_finite()));
        assert!(rms(&y[12_000..]) > 0.02, "rms {}", rms(&y[12_000..]));
        fivefold_note_off(60);
        fivefold_set(index("amp_release"), 0.0);
        let y = render(1.0);
        assert!(rms(&y[36_000..]) < 1e-3);
    }

    #[test]
    fn set_and_load_patch_match_engine() {
        let _g = LOCK.lock().unwrap();
        // Through the exports.
        fivefold_init(48_000.0, 7, 0);
        let p = fivefold_patch_in_ptr();
        for (i, c) in PATCH_CONTROLS.iter().enumerate() {
            // SAFETY: patch_in holds NP floats.
            unsafe { *p.add(i) = c.default };
        }
        // A program with a raised cutoff (3.31 quantises to code 40 = 3.3333).
        let cut = PATCH_CONTROLS
            .iter()
            .position(|c| c.id == "filter_cutoff")
            .unwrap();
        unsafe { *p.add(cut) = 3.31 };
        assert_eq!(fivefold_load_patch(), 1);
        fivefold_set_settings(5, 1.0, 4, 0, 440.0, 0, 0);
        fivefold_set(index("volume"), 8.0);
        fivefold_settle(0.2);
        fivefold_note_on(57, 100);
        let a = render(0.3);
        // Directly on the engine.
        let mut e = Engine::with_options(
            48_000.0,
            Options {
                seed: 7,
                ..Options::default()
            },
        );
        let mut patch = engine::Patch::default();
        let mut live = engine::Live::default();
        params::set(&mut patch, &mut live, "filter_cutoff", 40.0 / 12.0);
        e.set_patch(&patch);
        e.set("volume", 8.0);
        e.settle(0.2);
        e.handle(Event::NoteOn {
            note: 57,
            velocity: 100,
        });
        let mut b = vec![0.0f32; a.len()];
        for chunk in b.chunks_mut(128) {
            e.process(chunk);
        }
        assert_eq!(a, b);
        // A non-finite value is refused and changes nothing.
        unsafe { *p.add(cut) = f32::NAN };
        assert_eq!(fivefold_load_patch(), 0);
        assert_eq!(fivefold_set(index("volume"), f32::INFINITY), 0);
    }

    #[test]
    fn settings_and_retune() {
        let _g = LOCK.lock().unwrap();
        fivefold_init(48_000.0, 3, 0);
        fivefold_set_settings(8, 0.0, 2, 1, 442.0, 1, 3);
        let s = *state().engine.as_ref().unwrap().settings();
        assert_eq!(s.voices, 8);
        assert_eq!(s.quality, Quality::Standard);
        assert!(s.stepped && s.velocity);
        assert_eq!((s.a4_hz, s.midi_channel), (442.0, 3));
        fivefold_note_on(60, 64);
        fivefold_retune();
        assert_eq!(
            state().engine.as_ref().unwrap().voice_state(0),
            (None, false)
        );
        assert_eq!(fivefold_set(index("retune"), 1.0), 1);
    }

    #[test]
    fn read_back_controls_and_settings() {
        let _g = LOCK.lock().unwrap();
        assert_eq!(fivefold_init(48_000.0, 1, 0), 1);
        let cut = (0..fivefold_param_count())
            .find(|&i| id(i) == "filter_cutoff")
            .unwrap();
        assert_eq!(fivefold_set(cut, 3.5), 1);
        assert!((fivefold_get(cut) - 3.5).abs() < 1e-6);
        assert!(fivefold_get(fivefold_param_count() - 1).is_nan()); // retune: an action
        assert!(fivefold_get(9999).is_nan());
        fivefold_set_settings(3, 0.5, 2, 1, 500.0, 1, 7);
        let got: Vec<f32> = (0..7).map(|k| fivefold_setting(k)).collect();
        assert_eq!(got, vec![3.0, 0.5, 2.0, 1.0, 466.0, 1.0, 7.0]); // A4 clamped
        assert!(fivefold_setting(7).is_nan());
    }
}
