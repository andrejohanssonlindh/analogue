//! J4, J5: MIDI messages and data blocks through `export_wasm!` (ABI 8), with a toy
//! instrument: the engine sees pitch bend and a 14-bit CC; data blocks count, lengths, set
//! (finite, in range) and read back.

use kit::Instrument;
use kit::midicc::{Cc14, bend};
use kit::params::{ControlInfo, DataBlock};

const DATA: [DataBlock; 2] = [
    DataBlock {
        id: "steps",
        len: 4,
        min: -5.0,
        max: 5.0,
        default: 0.5,
        memory: false,
    },
    DataBlock {
        id: "flags",
        len: 2,
        min: 0.0,
        max: 255.0,
        default: 1.0,
        memory: false,
    },
];

struct Toy {
    steps: [f32; 4],
    bend: f32,
    cutoff: Cc14,
}

impl Instrument for Toy {
    const ID: &'static str = "toy";
    const PATCH: &'static [ControlInfo] = &[];
    const PATCH_VERSION: u32 = 3;
    const SETTINGS: &'static [&'static str] = &[];
    const DATA: &'static [DataBlock] = &DATA;
    fn new(_rate: f32, _seed: u64) -> Option<Self> {
        Some(Toy {
            steps: [0.5; 4],
            bend: 0.0,
            cutoff: Cc14::new(5),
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
    fn data(&self, k: usize, out: &mut [f32]) {
        match k {
            0 => out[..4].copy_from_slice(&self.steps),
            _ => out[..2].fill(1.0),
        }
    }
    fn set_data(&mut self, k: usize, v: &[f32]) {
        if k == 0 {
            self.steps.copy_from_slice(v);
        }
    }
    fn midi_message(&mut self, status: u8, d1: u8, d2: u8) {
        match status {
            0xE0 => self.bend = bend(d1, d2),
            0xB0 => {
                self.cutoff.control(d1, d2);
            }
            _ => {}
        }
    }
    fn process(&mut self, out: &mut [f32]) {
        out.fill(self.steps[0]);
    }
}

kit::export_wasm!(Toy);

fn toy() -> &'static mut Toy {
    __kit_wasm::state().engine.as_mut().unwrap()
}

#[test]
fn blocks_set_and_read_back_through_the_exports_and_midi_reaches_the_engine() {
    use __kit_wasm::*;
    assert_eq!(inst_data_count(), 2);
    assert_eq!(
        (inst_data_len(0), inst_data_len(1), inst_data_len(2)),
        (4, 2, 0)
    );
    // Before init nothing applies.
    assert_eq!(inst_get_data(0), 0);
    assert_eq!(inst_init(48_000.0, 0, 0), 1);
    let buf = |n: usize| unsafe { core::slice::from_raw_parts_mut(inst_data_ptr(), n) };
    assert_eq!(inst_get_data(0), 4);
    assert_eq!(buf(4), &[0.5; 4]);
    buf(4).copy_from_slice(&[1.0, -5.0, 5.0, 2.25]);
    assert_eq!(inst_set_data(0), 1);
    buf(4).fill(0.0);
    assert_eq!(inst_get_data(0), 4);
    assert_eq!(buf(4), &[1.0, -5.0, 5.0, 2.25]);
    // Out of range, non-finite or unknown: refused, nothing changes.
    for bad in [6.0, f32::NAN, f32::INFINITY] {
        buf(4).copy_from_slice(&[0.0, 0.0, 0.0, bad]);
        assert_eq!(inst_set_data(0), 0);
    }
    assert_eq!(inst_set_data(7), 0);
    assert_eq!(inst_get_data(0), 4);
    assert_eq!(buf(4), &[1.0, -5.0, 5.0, 2.25]);
    assert_eq!(inst_get_data(1), 2);
    assert_eq!(&buf(4)[..2], &[1.0, 1.0]);
    // J4: channel messages (status, d1 | d2 << 8) reach midi_message.
    inst_midi_message(0xE0, 0x7F | (0x7F << 8));
    assert_eq!(toy().bend, 1.0);
    inst_midi_message(0xB0, 5 | (64 << 8));
    inst_midi_message(0xB0, 37 | (3 << 8));
    assert_eq!(toy().cutoff.value(), (64 << 7) | 3);
}
