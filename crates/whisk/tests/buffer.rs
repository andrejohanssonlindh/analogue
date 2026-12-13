//! W3.6: BUFFER save, recall and clear, and the RESET IN mode (SPEC §2 BUFFER, D-117
//! row 34, D-132).

use kit::Instrument;
use whisk::seq::Snapshot;
use whisk::{Engine, jacks};

const FS: f32 = 8_000.0;

fn engine() -> Engine {
    let mut e = Engine::new(FS, 11);
    e.set("tempo", 10.0);
    e
}

fn run_frames(e: &mut Engine, n: usize) {
    let mut o = vec![0.0f32; n];
    e.process(&mut o);
}

fn hold(e: &mut Engine, ids: &[&str], seconds: f32) {
    for id in ids {
        e.set(id, 1.0);
        run_frames(e, 1);
    }
    run_frames(e, (seconds * FS) as usize);
    for id in ids.iter().rev() {
        e.set(id, 0.0);
        run_frames(e, 1);
    }
}

/// A pattern of every kind of state the buffer keeps.
fn pattern(e: &mut Engine) {
    let s = e.sequencers_mut();
    for (k, bits) in [[0usize, 2, 5], [1, 3, 7]].iter().enumerate() {
        for &i in bits {
            s.rows[k].set_bit(i, true);
        }
    }
    s.rows[0].set_volts(2, 1.25);
    s.rows[0].set_length(6);
    s.rows[1].set_write_offset(1);
    e.set("chain_seq", 1.0);
    e.set_qtz_mode(9);
    run_frames(e, 1);
}

fn state(e: &Engine) -> (Snapshot, usize) {
    (e.sequencers().snapshot(), e.qtz_mode())
}

#[test]
fn save_then_corrupt_then_recall_restores_everything_exactly() {
    // [WM p.17, p.35]: hold 1 s to save; a short press reloads.
    let mut e = engine();
    pattern(&mut e);
    let saved = state(&e);
    assert!(saved.0.chained);
    hold(&mut e, &["buffer"], 1.05);
    assert_eq!(state(&e), saved, "saving changes nothing");
    // CORRUPT at full while running, then everything else moved by hand.
    e.set("corrupt_1", 10.0);
    e.set("corrupt_2", 10.0);
    e.set("run", 1.0);
    run_frames(&mut e, 2 * FS as usize);
    e.set("run", 0.0);
    e.set("chain_seq", 0.0);
    e.set_qtz_mode(1);
    e.sequencers_mut().rows[1].set_length(3);
    run_frames(&mut e, 1);
    assert_ne!(state(&e), saved);
    hold(&mut e, &["buffer"], 0.1);
    run_frames(&mut e, 10);
    assert_eq!(state(&e), saved);
    assert!(
        e.sequencers().chained(),
        "the switch follows the recalled chain status"
    );
}

#[test]
fn a_short_press_with_nothing_saved_changes_nothing() {
    let mut e = engine();
    pattern(&mut e);
    let before = state(&e);
    hold(&mut e, &["buffer"], 0.5);
    assert_eq!(state(&e), before);
}

#[test]
fn a_hold_saves_at_one_second_and_its_release_recalls_nothing() {
    let mut e = engine();
    pattern(&mut e);
    let saved = state(&e);
    e.set("buffer", 1.0);
    run_frames(&mut e, (1.01 * FS) as usize);
    // Changed while BUFFER is still held: the release must not recall.
    e.sequencers_mut().rows[0].set_bit(7, true);
    let changed = state(&e);
    e.set("buffer", 0.0);
    run_frames(&mut e, 2);
    assert_eq!(state(&e), changed);
    hold(&mut e, &["buffer"], 0.1);
    assert_eq!(state(&e), saved);
}

#[test]
fn buffer_reset_held_clears_the_sequence_and_keeps_the_buffer() {
    // [WM p.13, p.37], D-117 row 34: all bits off, mode 1, offsets 0.
    let mut e = engine();
    pattern(&mut e);
    let saved = state(&e);
    hold(&mut e, &["buffer"], 1.05);
    tap_advance(&mut e);
    let head = e.sequencers().play_head(0);
    hold(&mut e, &["buffer", "reset"], 1.05);
    let (snap, mode) = state(&e);
    assert_eq!(snap.bits, [0, 0]);
    assert_eq!(snap.write_offsets, [0, 0]);
    assert_eq!(mode, 0, "Unquantized");
    assert_eq!(
        e.sequencers().play_head(0),
        head,
        "the combo is not a RESET"
    );
    hold(&mut e, &["buffer"], 0.1);
    assert_eq!(state(&e), saved, "the buffer survives a clear");
}

#[test]
fn buffer_reset_released_early_does_nothing() {
    let mut e = engine();
    pattern(&mut e);
    tap_advance(&mut e);
    let before = (state(&e), e.sequencers().play_head(0));
    hold(&mut e, &["buffer", "reset"], 0.5);
    assert_eq!((state(&e), e.sequencers().play_head(0)), before);
}

fn tap_advance(e: &mut Engine) {
    e.set("advance", 1.0);
    run_frames(e, 1);
    e.set("advance", 0.0);
    run_frames(e, 1);
}

#[test]
fn reset_in_recalls_the_buffer_only_in_its_recall_mode() {
    // SPEC §2 settings: RESET IN resets to bit 1 (default), or resets and recalls.
    for recall in [false, true] {
        let mut e = engine();
        pattern(&mut e);
        let saved = state(&e);
        hold(&mut e, &["buffer"], 1.05);
        e.sequencers_mut().rows[0].set_bit(4, true);
        let changed = state(&e);
        tap_advance(&mut e);
        e.set_settings(&[0.0, 0.0, if recall { 1.0 } else { 0.0 }]);
        e.set_jack_external(jacks::IN_RESET, Some(0.0));
        run_frames(&mut e, 2);
        e.set_jack_external(jacks::IN_RESET, Some(5.0));
        run_frames(&mut e, 2);
        assert_eq!(e.sequencers().play_head(0), 0);
        assert_eq!(state(&e), if recall { saved } else { changed });
    }
}
