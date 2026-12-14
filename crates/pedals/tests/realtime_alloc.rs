//! Allocation guard (CLAUDE.md hard rule) for the pedals' real-time paths: building may
//! allocate; process_audio, set, load_patch and transport may not.

use alloc_guard::{GuardAlloc, count_allocations, is_installed};
use kit::Instrument;
use kit::transport::Transport;

#[global_allocator]
static ALLOC: GuardAlloc = GuardAlloc;

fn exercise<I: Instrument>(name: &str) {
    for fs in [48_000.0f32, 96_000.0] {
        let mut e = I::new(fs, 3).unwrap();
        let patch: Vec<f32> = I::PATCH.iter().map(|c| c.max).collect();
        let inp: Vec<f32> = (0..128).map(|i| (i as f32 * 0.1).sin()).collect();
        let (mut l, mut r) = ([0.0f32; 128], [0.0f32; 128]);
        let t = Transport {
            bpm: 120.0,
            beat: 0.0,
            running: true,
        };
        let (_, n) = count_allocations(|| {
            for i in 0..I::param_count() {
                e.set(i, 0.7);
                e.process_audio([&inp, &inp], [&mut l, &mut r]);
            }
            e.load_patch(&patch);
            e.transport(&t);
            for _ in 0..100 {
                e.process_audio([&inp, &inp], [&mut l, &mut r]);
            }
            // Notes (DK5.2: SPOOL plays them), all its voices and a steal.
            for n in 0..10 {
                e.note_on(48 + n, 100);
                e.process_audio([&inp, &inp], [&mut l, &mut r]);
            }
            for n in 0..10 {
                e.note_off(48 + n);
                e.process_audio([&inp, &inp], [&mut l, &mut r]);
            }
            // Sample slots (TANGLE, SPOOL; TAPE reads only): a load into each, a read back.
            for k in 0..I::SAMPLES.len() {
                if let Some([a, b]) = e.sample_room(k, 4800) {
                    a.fill(0.25);
                    b.fill(0.25);
                    e.sample_loaded(k, 4800, fs);
                }
                e.process_audio([&inp, &inp], [&mut l, &mut r]);
                let _ = e.sample(k);
            }
            // Every port (DK7.1: REEL's channels).
            let ports = [[&inp[..], &inp[..]]; kit::instrument_wasm::MAX_PORTS];
            for _ in 0..10 {
                e.process_ports(&ports[..I::AUDIO_IN / 2], [&mut l, &mut r]);
            }
            let mut m = [0.0f32; 300];
            e.process(&mut m);
        });
        assert_eq!(n, 0, "{name} allocated {n} times at {fs} Hz");
    }
}

#[test]
fn realtime_paths_do_not_allocate() {
    assert!(
        is_installed(),
        "guard allocator not active: the test would prove nothing"
    );
    exercise::<pedals::thru::Thru>("thru");
    exercise::<pedals::sieve::Sieve>("sieve");
    exercise::<pedals::bitcrush::Bitcrush>("bitcrush");
    exercise::<pedals::chorus::Chorus>("chorus");
    exercise::<pedals::reverb::Reverb>("reverb");
    exercise::<pedals::delay::Delay>("delay");
    exercise::<pedals::fray::Fray>("fray");
    exercise::<pedals::tangle::Tangle>("tangle");
    exercise::<pedals::spool::Spool>("spool");
    exercise::<pedals::crumb::Crumb>("crumb");
    exercise::<pedals::tape::Tape>("tape");
    exercise::<pedals::reel::Reel>("reel");
}
