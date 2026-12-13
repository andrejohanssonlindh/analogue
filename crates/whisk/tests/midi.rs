//! W3.7: MIDI clock, transport and notes (SPEC §2 MIDI, D-117 rows 35–36, D-133). The
//! channel filter is the host's (the kit's Web MIDI input, as for Colander): the engine
//! receives only the set channel's notes, so that part is W5.2's browser test.

use kit::Instrument;
use whisk::{Engine, jacks, map};

const FS: f32 = 8_000.0;

fn engine() -> Engine {
    let mut e = Engine::new(FS, 13);
    e.set("tempo", 10.0);
    e
}

fn frames(e: &mut Engine, n: usize, jack: usize, trace: &mut Vec<f32>) {
    let mut o = [0.0f32; 1];
    for _ in 0..n {
        e.process(&mut o);
        trace.push(e.jack_out(jack));
    }
}

fn rises(trace: &[f32]) -> Vec<usize> {
    let mut last = 0.0;
    let mut out = Vec::new();
    for (i, &v) in trace.iter().enumerate() {
        if v >= 2.5 && last < 2.5 {
            out.push(i);
        }
        last = v;
    }
    out
}

const TICK: usize = 40; // samples per MIDI tick: 8.33 beats/s at 24 ppqn

#[test]
fn steps_land_on_the_expected_ticks_for_every_division() {
    // [WM p.37, p.47], D-117 row 35: START, then the first tick is the downbeat. Each bit
    // holds its own voltage, so SEQ1 CV changes exactly at each step.
    for d in 0..16 {
        let tps = usize::from(map::MIDI_TICKS_PER_STEP[d]);
        let mut e = engine();
        e.set_midi_division(d);
        e.set("seq1_cv_range", 10.0);
        e.set_qtz_mode(0);
        for i in 0..8 {
            e.sequencers_mut().rows[0].set_bit(i, true);
            e.sequencers_mut().rows[0].set_volts(i, i as f32 - 3.5);
        }
        e.midi_realtime(0xFA);
        let mut trace = Vec::new();
        let ticks = 3 * tps + 1;
        for _ in 0..ticks {
            e.midi_realtime(0xF8);
            frames(&mut e, TICK, jacks::OUT_SEQ_CV[0], &mut trace);
        }
        let mut last = 0.0;
        let mut steps = Vec::new();
        for (i, &v) in trace.iter().enumerate() {
            if v != last {
                steps.push(i);
            }
            last = v;
        }
        let want: Vec<usize> = (0..=3).map(|k| k * tps * TICK).collect();
        assert_eq!(steps, want, "division {} ({tps} ticks)", d + 1);
    }
}

#[test]
fn midi_clock_drives_clock_out_and_the_internal_clock_resumes_5_s_after_the_last_message() {
    // [WM p.47]: any MIDI clock takes over; no MIDI message for 5 s returns to TEMPO.
    let mut e = engine(); // TEMPO 40 steps/s: a clock every 200 samples
    e.set("run", 1.0);
    let mut trace = Vec::new();
    frames(&mut e, 10, jacks::OUT_CLOCK, &mut trace);
    let mut last_msg = 0;
    for _ in 0..(6 * 4) {
        e.midi_realtime(0xF8);
        last_msg = trace.len();
        frames(&mut e, TICK, jacks::OUT_CLOCK, &mut trace);
    }
    // A note 3 s after the last tick keeps MIDI as the master for 5 s more.
    frames(&mut e, (3.0 * FS) as usize, jacks::OUT_CLOCK, &mut trace);
    e.note_on(60, 100);
    last_msg = last_msg.max(trace.len());
    frames(&mut e, (5.5 * FS) as usize, jacks::OUT_CLOCK, &mut trace);
    let r = rises(&trace);
    let midi: Vec<usize> = r
        .iter()
        .copied()
        .filter(|&i| i > 10 && i < last_msg)
        .collect();
    // One MIDI step per 6 ticks (the default division).
    assert!(midi.windows(2).all(|w| w[1] - w[0] == 6 * TICK), "{midi:?}");
    let timeout = (5.0 * FS) as usize;
    let quiet = r
        .iter()
        .filter(|&&i| i > 10 + 24 * TICK && i <= last_msg + timeout)
        .count();
    assert_eq!(quiet, 0, "no TEMPO clock while MIDI is the master");
    let back: Vec<usize> = r
        .iter()
        .copied()
        .filter(|&i| i > last_msg + timeout)
        .collect();
    assert!(!back.is_empty());
    assert!(
        back[0] <= last_msg + timeout + 201,
        "{} vs {}",
        back[0],
        last_msg + timeout
    );
}

#[test]
fn a_clock_1_cable_wins_over_midi() {
    // [WM p.45, p.47].
    let mut e = engine();
    for i in 0..8 {
        e.sequencers_mut().rows[0].set_bit(i, true);
    }
    e.midi_realtime(0xFA);
    let mut o = [0.0f32; 1];
    let (mut seq, mut clock) = (Vec::new(), Vec::new());
    for n in 0..(48 * TICK) {
        if n % TICK == 0 {
            e.midi_realtime(0xF8);
        }
        let v = if n % 100 < 50 { 5.0 } else { 0.0 };
        e.set_jack_external(jacks::IN_CLOCK[0], Some(v));
        e.process(&mut o);
        seq.push(e.jack_out(jacks::OUT_SEQ_TRIG[0]));
        clock.push(e.jack_out(jacks::OUT_CLOCK));
    }
    let s = rises(&seq);
    assert!(
        s.windows(2).all(|w| w[1] - w[0] == 100),
        "SEQ1 on the cable: {s:?}"
    );
    let c = rises(&clock);
    assert!(
        c.windows(2).all(|w| w[1] - w[0] == 6 * TICK),
        "CLOCK out on MIDI: {c:?}"
    );
}

#[test]
fn start_stop_continue_and_song_position_zero() {
    // [WM p.47].
    let mut e = engine();
    let mut sink = Vec::new();
    e.midi_realtime(0xFA);
    for _ in 0..20 {
        e.midi_realtime(0xF8);
        frames(&mut e, TICK, jacks::OUT_CLOCK, &mut sink);
    }
    assert!(e.sequencers().running());
    let head = e.sequencers().rows[0].play_head();
    assert_eq!(head, 3, "downbeat then a step every 6 ticks");
    e.midi_realtime(0xFC);
    frames(&mut e, 1, jacks::OUT_CLOCK, &mut sink);
    assert!(!e.sequencers().running());
    for _ in 0..12 {
        e.midi_realtime(0xF8);
        frames(&mut e, TICK, jacks::OUT_CLOCK, &mut sink);
    }
    assert_eq!(
        e.sequencers().rows[0].play_head(),
        head,
        "stopped: ticks move nothing"
    );
    e.midi_realtime(0xFB);
    frames(&mut e, 1, jacks::OUT_CLOCK, &mut sink);
    assert!(e.sequencers().running());
    for _ in 0..6 {
        e.midi_realtime(0xF8);
        frames(&mut e, TICK, jacks::OUT_CLOCK, &mut sink);
    }
    assert_eq!(
        e.sequencers().rows[0].play_head(),
        head + 1,
        "CONTINUE goes on"
    );
    e.midi_message(0xF2, 5, 0);
    frames(&mut e, 1, jacks::OUT_CLOCK, &mut sink);
    assert_eq!(
        e.sequencers().rows[0].play_head(),
        head + 1,
        "other positions ignored"
    );
    e.midi_message(0xF2, 0, 0);
    frames(&mut e, 1, jacks::OUT_CLOCK, &mut sink);
    assert_eq!(e.sequencers().rows[0].play_head(), 0, "position 0 resets");
    // START while running resets too.
    for _ in 0..12 {
        e.midi_realtime(0xF8);
        frames(&mut e, TICK, jacks::OUT_CLOCK, &mut sink);
    }
    assert_ne!(e.sequencers().rows[0].play_head(), 0);
    e.midi_realtime(0xFA);
    frames(&mut e, 1, jacks::OUT_CLOCK, &mut sink);
    assert_eq!(e.sequencers().rows[0].play_head(), 0);
}

#[test]
fn note_67_in_major_shifts_the_root_7_semitones() {
    // D-117 row 36: note 60 = no transpose; the SEQ CV jacks carry it.
    let mut e = engine();
    e.set("seq1_cv_range", 10.0);
    let s = e.sequencers_mut();
    s.rows[0].set_bit(0, true);
    s.rows[0].set_volts(0, 6.0 / 12.0); // F sharp: F in C major, F sharp in G major
    e.set("run", 1.0);
    let mut cv = Vec::new();
    frames(&mut e, 4, jacks::OUT_SEQ_CV[0], &mut cv);
    assert!((cv[3] - 5.0 / 12.0).abs() < 1e-5, "{}", cv[3]);
    e.note_on(60, 100);
    frames(&mut e, 2, jacks::OUT_SEQ_CV[0], &mut cv);
    assert!((e.transpose_v()).abs() < 1e-6);
    e.note_on(67, 100);
    frames(&mut e, 2, jacks::OUT_SEQ_CV[0], &mut cv);
    assert!((e.transpose_v() - 7.0 / 12.0).abs() < 1e-6);
    assert!(
        (cv.last().unwrap() - 6.0 / 12.0).abs() < 1e-5,
        "{}",
        cv.last().unwrap()
    );
    // Mode 1 ignores it.
    e.set_qtz_mode(0);
    frames(&mut e, 2, jacks::OUT_SEQ_CV[0], &mut cv);
    assert!((cv.last().unwrap() - 6.0 / 12.0).abs() < 1e-6);
}

#[test]
fn a_note_triggers_only_while_stopped() {
    // [WM p.47].
    let mut e = engine();
    e.set("eg1_decay", 10.0);
    e.set("tempo", 0.0);
    e.set("run", 1.0);
    let mut sink = Vec::new();
    frames(&mut e, 10, jacks::OUT_EG1, &mut sink);
    e.note_on(64, 100);
    frames(&mut e, 10, jacks::OUT_EG1, &mut sink);
    assert_eq!(e.eg_volts().0, 0.0, "running: a note does not trigger");
    e.set("run", 0.0);
    frames(&mut e, 1, jacks::OUT_EG1, &mut sink);
    e.note_on(64, 100);
    frames(&mut e, 10, jacks::OUT_EG1, &mut sink);
    assert!(e.eg_volts().0 > 7.0);
}
