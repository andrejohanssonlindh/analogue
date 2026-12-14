//! DK7.1: audio ports through `export_wasm!`. An engine may take several stereo audio
//! inputs (`AUDIO_IN` = 2 × ports): channel c of the input buffer is at `c × MAX_FRAMES`
//! (port p's left at 2p, its right at 2p + 1), and `Instrument::process_ports` sees each
//! port apart. A toy engine with three ports writes port 0 + 10 × port 1 + 100 × port 2.

use kit::Instrument;
use kit::instrument_wasm::MAX_FRAMES;
use kit::params::ControlInfo;

struct Toy;

impl Instrument for Toy {
    const ID: &'static str = "toy";
    const PATCH: &'static [ControlInfo] = &[];
    const PATCH_VERSION: u32 = 3;
    const SETTINGS: &'static [&'static str] = &[];
    const AUDIO_IN: usize = 6;
    const AUDIO_OUT: usize = 2;
    fn new(_rate: f32, _seed: u64) -> Option<Self> {
        Some(Toy)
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
        f32::NAN
    }
    fn process(&mut self, out: &mut [f32]) {
        out.fill(-1.0);
    }
    fn process_ports(&mut self, inp: &[[&[f32]; 2]], out: [&mut [f32]; 2]) {
        assert_eq!(inp.len(), 3);
        let [l, r] = out;
        for i in 0..l.len() {
            l[i] = inp[0][0][i] + 10.0 * inp[1][0][i] + 100.0 * inp[2][0][i];
            r[i] = inp[0][1][i] + 10.0 * inp[1][1][i] + 100.0 * inp[2][1][i];
        }
    }
}

kit::export_wasm!(Toy);

#[test]
fn each_port_reaches_the_engine_apart() {
    assert_eq!(inst_init(48_000.0, 0, 0), 1);
    assert_eq!(inst_audio_in_channels(), 6);
    let inp = unsafe { core::slice::from_raw_parts_mut(inst_audio_in_ptr(), 6 * MAX_FRAMES) };
    for (c, v) in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0].into_iter().enumerate() {
        inp[c * MAX_FRAMES..(c + 1) * MAX_FRAMES].fill(v);
    }
    assert_eq!(inst_process(64), 64);
    let out = unsafe { core::slice::from_raw_parts(inst_out_ptr(), 2 * MAX_FRAMES) };
    // Left: 1 + 10 × 3 + 100 × 5; right: 2 + 10 × 4 + 100 × 6.
    assert!(out[..64].iter().all(|&x| x == 531.0));
    assert!(out[MAX_FRAMES..MAX_FRAMES + 64].iter().all(|&x| x == 642.0));
}
