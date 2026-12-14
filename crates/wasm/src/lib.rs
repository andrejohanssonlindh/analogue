//! The Fivefold engine as a WASM module (P10.1). The exports come from the shared kit
//! (`kit::export_wasm!`, ABI 9, `inst_*` names; see crates/kit/src/instrument_wasm.rs),
//! so the web host loads every instrument the same way. Settings order: voices, slop,
//! quality (2 or 4), stepped, A4 Hz, velocity, MIDI channel (`Engine`'s `SETTINGS`).

#![cfg_attr(all(target_arch = "wasm32", not(test)), no_std)]

#[cfg(all(not(test), target_arch = "wasm32"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

/// The engine this module hosts.
pub use engine;

kit::export_wasm!(engine::Engine);

#[cfg(test)]
mod tests {
    use super::*;
    use engine::params::{self, ACTION_IDS, LIVE_CONTROLS, PATCH_CONTROLS};
    use engine::{Engine, Event, Options, Quality};
    const NP: usize = PATCH_CONTROLS.len();
    const NL: usize = LIVE_CONTROLS.len();
    const NA: usize = ACTION_IDS.len();

    fn set_settings(v: [f32; 7]) {
        // SAFETY: the settings buffer holds the engine's 7 settings.
        unsafe { core::slice::from_raw_parts_mut(inst_settings_in_ptr(), 7) }.copy_from_slice(&v);
        inst_apply_settings();
    }
    use std::sync::Mutex;

    /// The exports share one global instance; tests take turns.
    static LOCK: Mutex<()> = Mutex::new(());

    fn id(i: u32) -> &'static str {
        let p = inst_param_id_ptr(i);
        let n = inst_param_id_len(i) as usize;
        // SAFETY: the pointer and length describe a 'static str.
        core::str::from_utf8(unsafe { core::slice::from_raw_parts(p, n) }).unwrap()
    }

    fn index(name: &str) -> u32 {
        (0..inst_param_count()).find(|&i| id(i) == name).unwrap()
    }

    fn out(n: usize) -> Vec<f32> {
        // SAFETY: the output buffer holds MAX_FRAMES floats.
        unsafe { core::slice::from_raw_parts(inst_out_ptr(), n) }.to_vec()
    }

    fn render(seconds: f32) -> Vec<f32> {
        let mut y = Vec::new();
        let mut left = (seconds * 48_000.0) as u32;
        while left > 0 {
            let n = inst_process(left.min(128));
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
        assert_eq!(inst_abi_version(), 10);
        assert_eq!(inst_setting_count(), 7);
        assert!(!engine::DSP_VERSION.is_empty());
        let n = inst_param_count();
        assert_eq!(n as usize, NP + NL + NA);
        assert_eq!(inst_patch_count() as usize, NP);
        // Every id is a controls.json id the engine accepts, in table order.
        for i in 0..NP as u32 {
            assert_eq!(id(i), PATCH_CONTROLS[i as usize].id);
        }
        assert_eq!(id(n - 1), "retune");
        assert!(inst_param_id_ptr(n).is_null());
        assert_eq!(inst_param_id_len(n), 0);
    }

    #[test]
    fn silent_before_init_then_plays() {
        let _g = LOCK.lock().unwrap();
        state().engine = None;
        assert_eq!(inst_process(128), 128);
        assert!(out(128).iter().all(|&v| v == 0.0));
        assert_eq!(inst_set(0, 1.0), 0);
        assert_eq!(inst_init(1.0, 0, 0), 0);
        assert_eq!(inst_init(48_000.0, 1, 0), 1);
        inst_settle(0.5);
        assert_eq!(inst_process(500), 128);
        inst_note_on(60, 100);
        let y = render(0.5);
        assert!(y.iter().all(|v| v.is_finite()));
        assert!(rms(&y[12_000..]) > 0.02, "rms {}", rms(&y[12_000..]));
        inst_note_off(60);
        inst_set(index("amp_release"), 0.0);
        let y = render(1.0);
        assert!(rms(&y[36_000..]) < 1e-3);
    }

    #[test]
    fn set_and_load_patch_match_engine() {
        let _g = LOCK.lock().unwrap();
        // Through the exports.
        inst_init(48_000.0, 7, 0);
        let p = inst_patch_in_ptr();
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
        assert_eq!(inst_load_patch(), 1);
        set_settings([5.0, 1.0, 4.0, 0.0, 440.0, 0.0, 0.0]);
        inst_set(index("volume"), 8.0);
        inst_settle(0.2);
        inst_note_on(57, 100);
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
        assert_eq!(inst_load_patch(), 0);
        assert_eq!(inst_set(index("volume"), f32::INFINITY), 0);
    }

    #[test]
    fn settings_and_retune() {
        let _g = LOCK.lock().unwrap();
        inst_init(48_000.0, 3, 0);
        set_settings([8.0, 0.0, 2.0, 1.0, 442.0, 1.0, 3.0]);
        let s = *state().engine.as_ref().unwrap().settings();
        assert_eq!(s.voices, 8);
        assert_eq!(s.quality, Quality::Standard);
        assert!(s.stepped && s.velocity);
        assert_eq!((s.a4_hz, s.midi_channel), (442.0, 3));
        inst_note_on(60, 64);
        inst_set(index("retune"), 1.0);
        assert_eq!(
            state().engine.as_ref().unwrap().voice_state(0),
            (None, false)
        );
        assert_eq!(inst_set(index("retune"), 1.0), 1);
    }

    #[test]
    fn read_back_controls_and_settings() {
        let _g = LOCK.lock().unwrap();
        assert_eq!(inst_init(48_000.0, 1, 0), 1);
        let cut = (0..inst_param_count())
            .find(|&i| id(i) == "filter_cutoff")
            .unwrap();
        assert_eq!(inst_set(cut, 3.5), 1);
        assert!((inst_get(cut) - 3.5).abs() < 1e-6);
        assert!(inst_get(inst_param_count() - 1).is_nan()); // retune: an action
        assert!(inst_get(9999).is_nan());
        set_settings([3.0, 0.5, 2.0, 1.0, 500.0, 1.0, 7.0]);
        let got: Vec<f32> = (0..7).map(|k| inst_setting(k)).collect();
        assert_eq!(got, vec![3.0, 0.5, 2.0, 1.0, 466.0, 1.0, 7.0]); // A4 clamped
        assert!(inst_setting(7).is_nan());
    }
}
