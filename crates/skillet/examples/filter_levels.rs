//! Output levels of the filter's self-oscillation, LP and HP, across resonance and
//! cutoff, for D-091: `cargo run -p skillet --release --example filter_levels`.
use skillet::{Engine, jacks};

fn main() {
    for hp in [0.0, 1.0] {
        for res in [6.0f32, 8.0, 10.0] {
            for cut in [0.0f32, 2.0, 5.0, 8.0, 10.0] {
                let mut e = Engine::new(48_000.0, 1);
                for (id, v) in [
                    ("vcf_highpass", hp),
                    ("vcf_resonance", res),
                    ("vcf_cutoff", cut),
                    ("vcf_mod_amount", 0.0),
                    ("vca_on", 1.0),
                    ("volume", 10.0),
                ] {
                    e.set(id, v);
                }
                e.note_on(48, 100);
                let mut buf = [0.0f32; 1];
                let (mut vcf, mut out) = (0.0f32, 0.0f32);
                for i in 0..48_000 {
                    e.process(&mut buf);
                    if i > 24_000 {
                        vcf = vcf.max(e.outputs()[jacks::OUT_VCF].abs());
                        out = out.max(buf[0].abs());
                    }
                }
                println!("hp {hp} res {res} cutoff {cut}: VCF peak {vcf:.2} V, output {out:.3}");
            }
        }
    }
}
