//! Two or three voices held with BOND: their measured mean frequencies' interval, cents.
use curdle::Engine;

fn main() {
    for (label, notes, bond) in [
        ("third ET 400 -> 5:4 386.3", vec![60u8, 64], 0.0f32),
        ("third ET 400 -> 5:4 386.3", vec![60, 64], 5.0),
        ("third ET 400 -> 5:4 386.3", vec![60, 64], 10.0),
        ("fifth ET 700 -> 3:2 702.0", vec![60, 67], 10.0),
        ("min7 ET 1000 -> 7:4 968.8 / 16:9", vec![60, 70], 10.0),
        ("triad C E G", vec![48, 52, 55], 10.0),
    ] {
        let mut e = Engine::new(48_000.0, 3);
        e.set("couple", 6.0);
        e.set("bond", bond);
        for &n in &notes {
            e.note_on(n, 100);
        }
        let mut buf = vec![0.0f32; 4800];
        let mut fsum = vec![0.0f64; notes.len()];
        let mut cnt = 0.0;
        for s in 0..60 {
            e.process(&mut buf);
            if s >= 30 {
                for (v, f) in fsum.iter_mut().enumerate() {
                    *f += f64::from(e.voice_state(v, 1).1);
                }
                cnt += 1.0;
            }
        }
        let f: Vec<f64> = fsum.iter().map(|x| x / cnt).collect();
        let cents: Vec<String> = f
            .iter()
            .skip(1)
            .map(|x| format!("{:.1}", 1200.0 * (x / f[0]).log2()))
            .collect();
        println!(
            "{label:36} bond {bond:4}: f {:?} intervals {:?} bonds {:?}",
            f.iter()
                .map(|x| (x * 10.0).round() / 10.0)
                .collect::<Vec<_>>(),
            cents,
            e.bonds()
        );
    }
}
