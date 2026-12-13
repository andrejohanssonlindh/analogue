//! C2.10: above a 100 kHz host rate the voice runs at 1x, so its ultrasonic content (the
//! ladder ringing when the VCF EG sweeps a resonant cutoff past 20 kHz) must still be
//! removed: the output matches the oversampled rates' within 1 dB.

use colander::Engine;
use kit::Instrument;

/// The peak of a resonant filter chirp (the loudest case of a random search: +10.4 dB at
/// 100,001 Hz before the fix).
fn chirp_peak(fs: f32, cutoff: f32, note: u8) -> f32 {
    let mut e = Engine::new(fs, 3);
    for (id, v) in [
        ("vco1_level", 2.0),
        ("vco1_wave", 0.0),
        ("vco1_freq", 8.26),
        ("vco1_sub2_level", 1.66),
        ("resonance", 10.0),
        ("cutoff", cutoff),
        ("vcf_eg_amount", 10.0),
        ("vcf_attack", 0.0),
        ("vcf_decay", 0.11),
        ("vca_attack", 0.0),
        ("vca_decay", 10.0),
        ("volume", 10.0),
    ] {
        e.set(id, v);
    }
    Instrument::note_on(&mut e, note, 127);
    let mut x = vec![0.0f32; (fs * 0.3) as usize];
    for c in x.chunks_mut(128) {
        e.process(c);
    }
    x.iter().fold(0.0f32, |m, v| m.max(v.abs()))
}

#[test]
fn resonant_chirps_peak_alike_above_and_below_100_khz() {
    // Both voices run at about 100 kHz: at 2x behind the halfband, at 1x behind the
    // low-pass.
    for (cutoff, note) in [(5.0f32, 40u8), (6.91, 52), (8.0, 64)] {
        let low = chirp_peak(50_001.0, cutoff, note);
        let p = chirp_peak(100_001.0, cutoff, note);
        let db = 20.0 * (p / low).log10();
        println!(
            "cutoff {cutoff}, note {note}: 100,001 Hz {p:.3} vs 50,001 Hz {low:.3} ({db:+.2} dB)"
        );
        assert!(db.abs() <= 1.0, "cutoff {cutoff}: {db:+.2} dB");
        // At 192 kHz (1x) no louder than at 96 kHz (2x, whose halfband still passes up
        // to about 43 kHz).
        let (a, b) = (
            chirp_peak(96_000.0, cutoff, note),
            chirp_peak(192_000.0, cutoff, note),
        );
        println!("  192 kHz {b:.3} vs 96 kHz {a:.3}");
        assert!(b <= a * 1.122, "cutoff {cutoff}: {b} vs {a}");
    }
}
