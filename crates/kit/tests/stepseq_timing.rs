//! kit::stepseq timing extensions (S3.2): swing as a warp of time with an interval of its
//! own, ratchet sub-hits, gate-offs from the gate length, ties without a gate-off, and
//! steps of zero length skipped. Times are checked against independent formulas.

use kit::stepseq::{Event, Host, Shape, StepSeq};

const FS: f64 = 48_000.0;

/// Records every event with its time in samples since the start.
struct Rec {
    shape: Shape,
    now: f64,
    begun: Vec<usize>,
    steps: Vec<(usize, f64)>,
    subs: Vec<(u8, f64)>,
    offs: Vec<f64>,
    /// Every event time in the order reported.
    all: Vec<f64>,
}

impl Rec {
    fn new(shape: Shape) -> Self {
        Self {
            shape,
            now: 0.0,
            begun: Vec::new(),
            steps: Vec::new(),
            subs: Vec::new(),
            offs: Vec::new(),
            all: Vec::new(),
        }
    }
}

impl Host for Rec {
    fn begin(&mut self, step: usize) -> Shape {
        self.begun.push(step);
        self.shape
    }
    fn event(&mut self, e: Event) {
        let t = |at: f32| self.now - 1.0 + f64::from(at);
        let at = match e {
            Event::Step { step, at } => {
                self.steps.push((step, t(at)));
                at
            }
            Event::Sub { k, at } => {
                self.subs.push((k, t(at)));
                at
            }
            Event::Off { at } => {
                self.offs.push(t(at));
                at
            }
        };
        self.all.push(t(at));
    }
}

/// Runs `n` samples at `rate` steps per second from a start.
fn run(seq: &mut StepSeq<32>, rec: &mut Rec, rate: f64, n: usize) {
    seq.set_running(true, false);
    seq.set_shape(rec.shape);
    for i in 1..=n {
        rec.now = i as f64;
        seq.tick_with(rate, rec);
    }
}

const STRAIGHT: Shape = Shape {
    ratchet: 1,
    gate: 0.5,
    tie: false,
};

/// Real time (in steps) of straight time `t` (in steps) under swing: pairs of swing
/// intervals `i` stay on the clock; the on-beat takes `share` of the pair.
fn swung(t: f64, i: f64, share: f64) -> f64 {
    let pair = 2.0 * i;
    let k = (t / pair).floor();
    let r = t - k * pair;
    k * pair
        + if r < i {
            r / i * pair * share
        } else {
            pair * share + (r - i) / i * pair * (1.0 - share)
        }
}

#[test]
fn without_swing_steps_and_gates_sit_on_the_grid() {
    let mut s = StepSeq::<32>::new(FS);
    let mut r = Rec::new(STRAIGHT);
    run(&mut s, &mut r, 8.0, 48_000); // 6000 samples a step
    assert_eq!(r.steps.len(), 8, "the 8th lands on the last sample");
    for (k, &(step, t)) in r.steps.iter().enumerate() {
        assert_eq!(step, k + 1);
        assert!((t - 6000.0 * (k + 1) as f64).abs() < 1e-3, "step {k}: {t}");
    }
    // Gate 50 %: an off half-way through every step, the started one included.
    assert_eq!(r.offs.len(), 8);
    for (k, &t) in r.offs.iter().enumerate() {
        assert!(
            (t - 6000.0 * k as f64 - 3000.0).abs() < 1e-3,
            "off {k}: {t}"
        );
    }
}

#[test]
fn the_manuals_swing_example_lands_within_a_sample() {
    // Step 1/8, swing interval 1/8 triplet (2/3 of a step), swing 66 %.
    for share in [0.66, 0.5, 0.25, 0.9] {
        let i = 2.0 / 3.0;
        let mut s = StepSeq::<32>::new(FS);
        s.set_swing(share, i);
        let mut r = Rec::new(STRAIGHT);
        let per_step = 6000.0;
        run(&mut s, &mut r, FS / per_step, 200_000);
        assert!(r.steps.len() >= 30);
        for &(step, t) in &r.steps {
            // Step numbers wrap at 32; count straight time from the start.
            let n = r.steps.iter().position(|x| x.1 == t).unwrap() + 1;
            assert_eq!(step, n % 32);
            let ideal = swung(n as f64, i, share) * per_step;
            assert!(
                (t - ideal).abs() <= 1.0,
                "share {share} step {n}: {t} vs {ideal}"
            );
        }
        // A step that crosses a swing boundary finishes at the other rate: its gate-off
        // (half-way in straight time) follows the warp too.
        for (k, &t) in r.offs.iter().enumerate() {
            let ideal = swung(k as f64 + 0.5, i, share) * per_step;
            assert!(
                (t - ideal).abs() <= 1.0,
                "share {share} off {k}: {t} vs {ideal}"
            );
        }
    }
}

#[test]
fn full_swing_plays_only_on_beats_or_only_off_beats() {
    for (share, plays_odd) in [(1.0, false), (0.0, true)] {
        let mut s = StepSeq::<32>::new(FS);
        s.set_swing(share, 1.0); // the swing interval is the step
        let mut r = Rec::new(STRAIGHT);
        run(&mut s, &mut r, 10.0, 48_000);
        // Steps 1..: every one begins (the pattern moves on), only one parity sounds.
        assert!(r.begun.len() >= 9, "{:?}", r.begun);
        let played: Vec<usize> = r.steps.iter().map(|x| x.0).collect();
        assert!(played.len() >= 4);
        assert!(
            played.iter().all(|s| (s % 2 == 1) == plays_odd),
            "share {share}: {played:?}"
        );
        // Each one lasts two steps: 9600 samples apart.
        for w in r.steps.windows(2) {
            assert!(
                (w[1].1 - w[0].1 - 9600.0).abs() < 1e-3,
                "share {share}: {w:?}"
            );
        }
    }
}

#[test]
fn ratchets_divide_the_step_and_ties_hold_the_last_sub_note() {
    let mut s = StepSeq::<32>::new(FS);
    let shape = Shape {
        ratchet: 2,
        gate: 0.5,
        tie: false,
    };
    let mut r = Rec::new(shape);
    run(&mut s, &mut r, 10.0, 4800 * 3);
    // Ratchet 2: a sub-hit half-way through each step, offs at 1/4 and 3/4.
    let subs: Vec<f64> = r.subs.iter().map(|x| x.1).collect();
    assert_eq!(r.subs[0].0, 1);
    for (k, t) in subs.iter().enumerate() {
        assert!(
            (t - 4800.0 * k as f64 - 2400.0).abs() < 1e-3,
            "sub {k}: {t}"
        );
    }
    for (k, t) in r.offs.iter().enumerate() {
        assert!(
            (t - 1200.0 - 2400.0 * k as f64).abs() < 1e-3,
            "off {k}: {t}"
        );
    }
    // Ratchet 4 with a tie: offs only before the 2nd, 3rd and 4th sub-notes, none at the
    // step's end (the last sub-note is held into the next step).
    let mut s = StepSeq::<32>::new(FS);
    let tied = Shape {
        ratchet: 4,
        gate: 1.0,
        tie: true,
    };
    let mut r = Rec::new(tied);
    run(&mut s, &mut r, 10.0, 4799);
    assert_eq!(r.subs.iter().map(|x| x.0).collect::<Vec<_>>(), [1, 2, 3]);
    assert_eq!(r.offs.len(), 3);
    for (o, s) in r.offs.iter().zip(&r.subs) {
        assert!(
            (o - s.1).abs() < 1e-9,
            "the off comes with the next sub-note"
        );
    }
    // A plain tie: no offs at all.
    let mut s = StepSeq::<32>::new(FS);
    let mut r = Rec::new(Shape {
        ratchet: 1,
        gate: 1.0,
        tie: true,
    });
    run(&mut s, &mut r, 10.0, 48_000);
    assert!(r.offs.is_empty() && r.subs.is_empty());
    assert_eq!(r.steps.len(), 10);
}

#[test]
fn events_come_in_time_order_at_audio_rates_and_odd_settings() {
    for (rate, share, i, ratchet) in [
        (700.0, 0.8, 0.37, 3u8),
        (3000.0, 0.1, 2.5, 4),
        (12.0, 0.66, 1.0 / 3.0, 2),
    ] {
        let mut s = StepSeq::<32>::new(FS);
        s.set_swing(share, i);
        let mut r = Rec::new(Shape {
            ratchet,
            gate: 0.75,
            tie: false,
        });
        run(&mut s, &mut r, rate, 20_000);
        assert!(r.all.iter().all(|t| t.is_finite() && *t >= 0.0));
        for w in r.all.windows(2) {
            assert!(w[1] >= w[0] - 1e-6, "rate {rate}: out of order {w:?}");
        }
        // Every step that sounded had all its sub-hits.
        assert!(r.subs.len() + 4 >= r.steps.len() * (ratchet as usize - 1));
    }
}

#[test]
fn the_plain_tick_ignores_swing() {
    let mut s = StepSeq::<32>::new(FS);
    s.set_swing(0.9, 1.0);
    s.set_running(true, false);
    let mut n = 0usize;
    let first = loop {
        n += 1;
        if let Some(h) = s.tick(10.0) {
            break n as f64 - 1.0 + f64::from(h.at);
        }
    };
    assert!((first - 4800.0).abs() < 1e-6, "{first}");
}

#[test]
fn waiting_plays_the_steps_events_and_holds_at_its_end() {
    let mut s = StepSeq::<32>::new(FS);
    s.set_wait(true);
    let mut r = Rec::new(Shape {
        ratchet: 2,
        gate: 0.5,
        tie: false,
    });
    run(&mut s, &mut r, 10.0, 48_000);
    assert!(r.steps.is_empty() && r.begun.is_empty(), "no next step");
    assert_eq!(r.subs.len(), 1);
    assert_eq!(r.offs.len(), 2);
    // Released, the next step comes at once (the held step is over).
    s.set_wait(false);
    r.now = 48_001.0;
    s.tick_with(10.0, &mut r);
    assert_eq!(r.steps.len(), 1);
}
