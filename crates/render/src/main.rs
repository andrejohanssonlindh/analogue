//! Native render CLI. Arguments and WAV output arrive in P0.4.

fn main() {
    println!(
        "render {} (engine dsp {})",
        env!("CARGO_PKG_VERSION"),
        engine::DSP_VERSION
    );
}
