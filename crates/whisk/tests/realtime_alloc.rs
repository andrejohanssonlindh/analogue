//! Allocation guard (CLAUDE.md hard rule) for Whisk's real-time paths.
use alloc_guard::{GuardAlloc, count_allocations, is_installed};
use kit::Instrument;
use whisk::{BLOCK_FRAMES, Engine};

#[global_allocator]
static ALLOC: GuardAlloc = GuardAlloc;

#[test]
fn realtime_paths_do_not_allocate() {
    assert!(
        is_installed(),
        "guard allocator not active: the test would prove nothing"
    );
    for fs in [48_000.0f32, 96_000.0, 192_000.0] {
        let mut e = <Engine as Instrument>::new(fs, 7).unwrap();
        let mut block = [0.0f32; BLOCK_FRAMES];
        let patch: Vec<f32> = whisk::params::PATCH_CONTROLS
            .iter()
            .map(|c| c.max)
            .collect();
        let (_, n) = count_allocations(|| {
            Instrument::note_on(&mut e, 48, 120);
            for i in 0..<Engine as Instrument>::param_count() {
                Instrument::set(&mut e, i, 7.0);
                e.process(&mut block);
            }
            // Every button released again: the panel's release actions.
            for i in 0..<Engine as Instrument>::param_count() {
                Instrument::set(&mut e, i, 0.0);
                e.process(&mut block);
            }
            // BUFFER: a 1 s hold saves, a tap recalls, + RESET held clears; RESET IN recalls.
            let blocks = (fs as usize).div_ceil(BLOCK_FRAMES) + 1;
            for ids in [&["buffer"][..], &["buffer", "reset"][..]] {
                for id in ids {
                    e.set(id, 1.0);
                }
                for _ in 0..blocks {
                    e.process(&mut block);
                }
                for id in ids {
                    e.set(id, 0.0);
                }
                e.process(&mut block);
                e.set("buffer", 1.0);
                e.process(&mut block);
                e.set("buffer", 0.0);
                e.process(&mut block);
            }
            Instrument::set_settings(&mut e, &[0.0, 0.0, 1.0]);
            Instrument::set_jack_external(&mut e, whisk::jacks::IN_RESET, Some(5.0));
            e.process(&mut block);
            e.load_patch(&patch);
            Instrument::set_settings(&mut e, &[3.0, 1.0, 1.0]);
            for i in 0..whisk::jacks::INPUTS {
                Instrument::set_cable(&mut e, i, Some((i * 5) % whisk::jacks::OUTPUTS));
            }
            Instrument::set_cable(&mut e, 0, None);
            Instrument::set_jack_external(&mut e, 1, Some(2.0));
            for _ in 0..50 {
                e.process(&mut block);
            }
            Instrument::midi_message(&mut e, 0xB0, 123, 0);
            // W3.10: MIDI clock, transport and Song Position.
            for status in [0xFA, 0xF8, 0xF8, 0xFC, 0xFB, 0xF8] {
                Instrument::midi_realtime(&mut e, status);
                e.process(&mut block);
            }
            Instrument::midi_message(&mut e, 0xF2, 0, 0);
            Instrument::note_on(&mut e, 67, 90);
            e.process(&mut block);
            Instrument::note_off(&mut e, 48);
            for k in 0..<Engine as Instrument>::INDICATORS.len() {
                let _ = Instrument::indicator(&e, k);
            }
            // W3.8: programs' data blocks, out and in.
            let mut seq = [0.0f32; 41];
            let mut buf = [0.0f32; 39];
            e.data(0, &mut seq);
            e.data(1, &mut buf);
            e.set_data(0, &seq);
            e.set_data(1, &buf);
            seq.fill(f32::NAN);
            e.set_data(0, &seq);
            e.process(&mut block);
        });
        assert_eq!(n, 0, "{n} allocations at {fs} Hz");
    }
}

/// W3.1, W3.2: the sequencer core on every path a clock or a button takes.
#[test]
fn the_sequencers_do_not_allocate() {
    let mut s = whisk::seq::Sequencers::new(3);
    let (_, n) = count_allocations(|| {
        s.set_running(true);
        for r in &mut s.rows {
            r.set_corrupt(9.0);
            r.flip_now();
            r.press_length();
            r.press_bit_shift();
            r.rotate_back();
            r.set_write_offset(1);
            r.set_flip_held(true);
            r.set_volts(2, 1.5);
        }
        for i in 0..1000 {
            let _ = s.clock(i % 2);
        }
        s.set_chain(true);
        for k in 0..2 {
            s.press_bit_shift(k);
            s.flip_now(k);
            s.rotate_back(k);
        }
        for i in 0..1000 {
            let _ = s.clock(i % 2);
        }
        s.reset();
        s.set_running(false);
        s.advance();
        s.set_chain(false);
        s.advance();
    });
    assert_eq!(n, 0, "{n} allocations");
}
