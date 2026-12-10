//! Allocation-guard test (P3.5; CLAUDE.md hard rule): no real-time path allocates.
//! Every `process()`-path function is run under the counting allocator after its
//! objects are built; the total goes to reports/metrics/realtime.json as
//! `realtime.allocations_in_process` (threshold: max 0). Extend this test whenever a
//! new real-time path is added.

use alloc_guard::{GuardAlloc, count_allocations, is_installed};
use dsp::oversample::{Factor, Oversampler};
use dsp::rng::{RandomWalk, WhiteNoise};
use dsp::smooth::{Smoother, Steps};
use engine::{BLOCK_FRAMES, Engine, Event};

#[global_allocator]
static ALLOC: GuardAlloc = GuardAlloc;

fn guarded(name: &str, total: &mut Vec<(String, usize)>, f: impl FnOnce()) {
    let (_, n) = count_allocations(f);
    total.push((name.to_string(), n));
}

#[test]
fn realtime_paths_do_not_allocate() {
    assert!(
        is_installed(),
        "guard allocator not active: the test would prove nothing"
    );
    let mut results = Vec::new();

    // Engine.
    let mut engine = Engine::new(48_000.0);
    let mut block = [0.0f32; BLOCK_FRAMES];
    guarded("engine.handle+process", &mut results, || {
        engine.handle(Event::NoteOn {
            note: 60,
            velocity: 100,
        });
        for _ in 0..100 {
            engine.process(&mut block);
        }
        engine.handle(Event::NoteOff { note: 60 });
        engine.process(&mut block);
    });

    // Smoother, smooth and stepped.
    let mut s = Smoother::new(0.0);
    s.set_time(48_000.0, 0.005);
    s.set_ramp(BLOCK_FRAMES as u32);
    guarded("smoother", &mut results, || {
        for i in 0..100 {
            s.set_target((i % 7) as f32 / 7.0);
            s.fill(&mut block);
        }
        s.set_steps(Some(Steps {
            min: 0.0,
            max: 1.0,
            levels: 128,
        }));
        s.set_target(0.3);
        s.fill(&mut block);
    });

    // Oversampler, every factor, up and down.
    let mut hi = [0.0f32; 4 * BLOCK_FRAMES];
    for f in [Factor::X1, Factor::X2, Factor::X4] {
        let mut os = Oversampler::new(f);
        let n = BLOCK_FRAMES * f.ratio();
        guarded(&format!("oversampler {f:?}"), &mut results, || {
            for _ in 0..50 {
                os.upsample(&block, &mut hi[..n]);
                os.downsample(&hi[..n], &mut block);
            }
        });
    }

    // Random sources.
    let mut noise = WhiteNoise::new(1);
    let mut walk = RandomWalk::new(2, 0.1, 1.0, 1000.0);
    guarded("noise+walk", &mut results, || {
        for _ in 0..100 {
            noise.fill_uniform(&mut block);
            block[0] += noise.gaussian() + walk.next_value();
        }
    });

    let total: usize = results.iter().map(|(_, n)| n).sum();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../reports/metrics");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("realtime.json"),
        format!("{{\n  \"realtime.allocations_in_process\": {total}\n}}\n"),
    )
    .unwrap();
    assert_eq!(total, 0, "allocations in real-time paths: {results:?}");
}
