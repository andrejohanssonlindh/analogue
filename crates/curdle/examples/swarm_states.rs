//! Prints a voice's order R over time for a few panel settings, and the engine's speed
//! (real-time factor, 4 voices held). `cargo run -p curdle --release --example swarm_states`
use curdle::Engine;
use std::time::Instant;

fn run(label: &str, sets: &[(&str, f32)], notes: &[u8], secs: f32, h: usize) {
    let fs = 48_000.0;
    let mut e = Engine::new(fs, 5);
    for (id, v) in sets {
        e.set(id, *v);
    }
    for &n in notes {
        e.note_on(n, 100);
    }
    let mut buf = vec![0.0f32; 2400];
    let mut line = String::new();
    let steps = (secs / 0.05) as usize;
    let mut f0 = 0.0;
    for s in 0..steps {
        e.process(&mut buf);
        if s % (steps / 12).max(1) == 0 {
            let (r, f, _) = e.voice_state(0, h);
            line += &format!("{r:.2} ");
            f0 = f;
        }
    }
    let rms = (buf.iter().map(|x| x * x).sum::<f32>() / buf.len() as f32).sqrt();
    println!("{label:38} R{h}: {line} f {f0:.1} rms {rms:.3}");
}

fn main() {
    let a = 57;
    for c in [0.0, 1.5, 2.5, 3.5, 5.0, 7.0, 10.0] {
        run(
            &format!("couple {c} (spread 3, heat 1.5)"),
            &[("couple", c)],
            &[a],
            3.0,
            1,
        );
    }
    for sp in [0.0, 6.0, 10.0] {
        run(
            &format!("spread {sp} couple 6"),
            &[("spread", sp), ("couple", 6.0)],
            &[a],
            3.0,
            1,
        );
    }
    for ht in [0.0, 4.0, 7.0, 10.0] {
        run(
            &format!("heat {ht} couple 6"),
            &[("heat", ht), ("couple", 6.0)],
            &[a],
            3.0,
            1,
        );
    }
    for m in 1..=3 {
        run(
            &format!("clusters {} couple 6 (R1)", m + 1),
            &[("clusters", m as f32), ("couple", 6.0)],
            &[a],
            3.0,
            1,
        );
        run(
            &format!("clusters {} couple 6 (Rm)", m + 1),
            &[("clusters", m as f32), ("couple", 6.0)],
            &[a],
            3.0,
            m + 1,
        );
    }
    for t in [3.0, 7.0, 10.0] {
        run(
            &format!("twist {t} couple 6"),
            &[("twist", t), ("couple", 6.0)],
            &[a],
            3.0,
            1,
        );
    }
    run(
        "start 1 couple 1 (melts)",
        &[("start", 10.0), ("couple", 1.0)],
        &[a],
        3.0,
        1,
    );
    run(
        "set 6 couple 8 (slow curdle)",
        &[("set", 6.0), ("couple", 8.0)],
        &[a],
        3.0,
        1,
    );
    run(
        "range -6 couple 8 clicks",
        &[("range", 1.0), ("couple", 8.0), ("grain", 10.0)],
        &[48],
        6.0,
        1,
    );
    // Speed: 4 voices, bond on, clusters 2.
    let fs = 48_000.0;
    let mut e = Engine::new(fs, 1);
    e.set("bond", 10.0);
    e.set("clusters", 1.0);
    for n in [48, 52, 55, 59] {
        e.note_on(n, 100);
    }
    let mut l = vec![0.0f32; 128];
    let mut r = vec![0.0f32; 128];
    let t = Instant::now();
    let blocks = 48_000 * 5 / 128;
    for _ in 0..blocks {
        e.process_stereo(&mut l, &mut r);
    }
    let el = t.elapsed().as_secs_f64();
    println!(
        "4 voices + bond, 5 s: {el:.3} s -> real-time factor {:.1}x",
        5.0 / el
    );
}
