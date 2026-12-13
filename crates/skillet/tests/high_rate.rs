//! S5.1b: above a 100 kHz host rate the voice runs at 1x, so its ultrasonic content (a
//! resonant filter swept past 20 kHz by the EG) must still be removed: the output
//! matches 50,001 Hz (the voice at 2x, about the same rate) within 1 dB.

use kit::Instrument;
use skillet::Engine;

fn chirp_peak(fs: f32, cutoff: f32, note: u8, highpass: f32) -> f32 {
    chirp_peak_with(fs, cutoff, note, highpass, &[])
}

fn chirp_peak_with(fs: f32, cutoff: f32, note: u8, highpass: f32, extra: &[(&str, f32)]) -> f32 {
    let mut e = Engine::new(fs, 3);
    for &(id, v) in [
        ("vco_pulse", 1.0),
        ("mix", 0.0),
        ("vcf_cutoff", cutoff),
        ("vcf_resonance", 10.0),
        ("vcf_highpass", highpass),
        ("vcf_mod_eg", 1.0),
        ("vcf_mod_amount", 10.0),
        ("eg_attack", 0.0),
        ("eg_decay", 1.0),
        ("eg_sustain", 0.0),
        ("volume", 10.0),
    ]
    .iter()
    .chain(extra)
    {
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
    for (cutoff, note, hp) in [
        (3.0f32, 40u8, 0.0),
        (5.0, 52, 0.0),
        (7.0, 64, 0.0),
        (5.0, 52, 1.0),
    ] {
        let low = chirp_peak(50_001.0, cutoff, note, hp);
        let p = chirp_peak(100_001.0, cutoff, note, hp);
        let db = 20.0 * (p / low).log10();
        println!(
            "cutoff {cutoff}, note {note}, hp {hp}: 100,001 Hz {p:.3} vs 50,001 Hz {low:.3} ({db:+.2} dB)"
        );
        assert!(db.abs() <= 1.0, "cutoff {cutoff}, hp {hp}: {db:+.2} dB");
    }
    // The loudest case of 200 random resonant patches before the fix (+10.5 dB): the
    // cutoff fully open, the ladder self-oscillating above 20 kHz, sustain full.
    let open = [
        ("vco_frequency", 2.27),
        ("mix", 4.28),
        ("eg_sustain", 1.0),
        ("vc_mix", 10.0),
    ];
    let low = chirp_peak_with(50_001.0, 10.0, 45, 0.04, &open);
    let p = chirp_peak_with(100_001.0, 10.0, 45, 0.04, &open);
    let db = 20.0 * (p / low).log10();
    println!("cutoff open: 100,001 Hz {p:.3} vs 50,001 Hz {low:.3} ({db:+.2} dB)");
    assert!(db.abs() <= 1.0, "cutoff open: {db:+.2} dB");
}
