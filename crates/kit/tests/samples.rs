//! DK4.2: sample slots through `export_wasm!` (ABI 11), with a toy engine holding one
//! slot of 1000 frames in storage it made in new(): the host writes a sample straight into
//! that storage (`inst_sample_room`), says it is in (`inst_sample_loaded`, refused when a
//! value is not finite) and reads a slot back (`inst_sample_frames`, `_rate`, `_ptr`).

use kit::Instrument;
use kit::params::ControlInfo;

const CAP: usize = 1000;

struct Toy {
    l: Vec<f32>,
    r: Vec<f32>,
    frames: usize,
    rate: f32,
    loads: u32,
}

impl Instrument for Toy {
    const ID: &'static str = "toy";
    const PATCH: &'static [ControlInfo] = &[];
    const PATCH_VERSION: u32 = 3;
    const SETTINGS: &'static [&'static str] = &[];
    const SAMPLES: &'static [&'static str] = &["sample"];
    fn new(_rate: f32, _seed: u64) -> Option<Self> {
        Some(Toy {
            l: vec![0.0; CAP],
            r: vec![0.0; CAP],
            frames: 0,
            rate: 0.0,
            loads: 0,
        })
    }
    fn param_count() -> usize {
        0
    }
    fn param_id(_i: usize) -> Option<&'static str> {
        None
    }
    fn is_action(_i: usize) -> bool {
        false
    }
    fn settle(&mut self, _s: f64) {}
    fn set(&mut self, _i: usize, _v: f32) -> bool {
        false
    }
    fn get(&self, _i: usize) -> f32 {
        f32::NAN
    }
    fn load_patch(&mut self, _v: &[f32]) {}
    fn note_on(&mut self, _n: u8, _v: u8) {}
    fn note_off(&mut self, _n: u8) {}
    fn set_settings(&mut self, _v: &[f32]) {}
    fn setting(&self, _k: usize) -> f32 {
        0.0
    }
    fn sample_room(&mut self, k: usize, frames: usize) -> Option<[&mut [f32]; 2]> {
        (k == 0 && frames <= CAP).then(|| [&mut self.l[..frames], &mut self.r[..frames]])
    }
    fn sample_loaded(&mut self, _k: usize, frames: usize, rate: f32) {
        self.frames = frames;
        self.rate = rate;
        self.loads += 1;
    }
    fn sample(&self, k: usize) -> Option<([&[f32]; 2], f32)> {
        (k == 0 && self.frames > 0)
            .then(|| ([&self.l[..self.frames], &self.r[..self.frames]], self.rate))
    }
    fn process(&mut self, out: &mut [f32]) {
        out.fill(0.0);
    }
}

kit::export_wasm!(Toy);

fn toy() -> &'static mut Toy {
    __kit_wasm::state().engine.as_mut().unwrap()
}

#[test]
fn a_sample_goes_into_the_engines_storage_and_reads_back() {
    use __kit_wasm::*;
    assert_eq!(inst_abi_version(), 11);
    assert_eq!(inst_sample_count(), 1);
    // Before init: no room, nothing to read.
    assert!(inst_sample_room(0, 10, 0).is_null());
    assert_eq!(inst_sample_frames(0), 0);
    assert_eq!(inst_init(48_000.0, 0, 0), 1);
    let n = 700;
    let lp = inst_sample_room(0, n, 0);
    let rp = inst_sample_room(0, n, 1);
    // The room is the engine's own storage (nothing is copied or allocated).
    assert_eq!(lp, toy().l.as_mut_ptr());
    assert_eq!(rp, toy().r.as_mut_ptr());
    let (l, r) = unsafe {
        (
            core::slice::from_raw_parts_mut(lp, n as usize),
            core::slice::from_raw_parts_mut(rp, n as usize),
        )
    };
    for i in 0..n as usize {
        l[i] = (i as f32 * 0.01).sin();
        r[i] = -(i as f32) / 1000.0;
    }
    assert_eq!(inst_sample_loaded(0, n, 44_100.0), 1);
    assert_eq!((toy().frames, toy().rate, toy().loads), (700, 44_100.0, 1));
    // Read back: frames, rate and both channels, bit for bit.
    assert_eq!(inst_sample_frames(0), 700);
    assert_eq!(inst_sample_rate(0), 44_100.0);
    let back = |ch: u32| unsafe { core::slice::from_raw_parts(inst_sample_ptr(0, ch), 700) };
    assert!(
        back(0)
            .iter()
            .enumerate()
            .all(|(i, v)| v.to_bits() == (i as f32 * 0.01).sin().to_bits())
    );
    assert!(
        back(1)
            .iter()
            .enumerate()
            .all(|(i, v)| *v == -(i as f32) / 1000.0)
    );
    // Too long, an unknown slot or channel: no room.
    assert!(inst_sample_room(0, CAP as u32 + 1, 0).is_null());
    assert!(inst_sample_room(1, 10, 0).is_null());
    assert!(inst_sample_room(0, 10, 2).is_null());
    assert!(inst_sample_ptr(1, 0).is_null());
    // A value that is not finite: refused, the engine is not told; a bad rate too.
    let l = unsafe { core::slice::from_raw_parts_mut(inst_sample_room(0, 5, 0), 5) };
    l[3] = f32::NAN;
    assert_eq!(inst_sample_loaded(0, 5, 48_000.0), 0);
    assert_eq!(inst_sample_loaded(0, 5, 0.0), 0);
    assert_eq!(inst_sample_loaded(0, CAP as u32 + 1, 48_000.0), 0);
    assert_eq!(toy().loads, 1);
}
