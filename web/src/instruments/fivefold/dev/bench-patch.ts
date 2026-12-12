// P10.5: the CPU benchmark patch, the same as FULL_MOD in
// crates/engine/examples/engine_bench.rs (tests/python/test_p10_bench_patch.py keeps them
// equal): 5 voices, 4x filter, all waveforms, poly-mod and wheel-mod to every destination.

export const BENCH_PATCH: [string, number][] = [
  ["osc_a_saw", 1.0],
  ["osc_a_pulse", 1.0],
  ["osc_a_sync", 1.0],
  ["osc_b_saw", 1.0],
  ["osc_b_tri", 1.0],
  ["osc_b_pulse", 1.0],
  ["mix_osc_b", 7.0],
  ["mix_noise", 3.0],
  ["filter_cutoff", 5.0],
  ["filter_resonance", 7.0],
  ["filter_env_amount", 5.0],
  ["filter_kbd", 1.0],
  ["filter_attack", 3.0],
  ["filter_decay", 6.0],
  ["filter_sustain", 4.0],
  ["pmod_osc_b", 4.0],
  ["pmod_filt_env", 4.0],
  ["pmod_freq_a", 1.0],
  ["pmod_pw_a", 1.0],
  ["pmod_filter", 1.0],
  ["wmod_freq_a", 1.0],
  ["wmod_freq_b", 1.0],
  ["wmod_pw_a", 1.0],
  ["wmod_pw_b", 1.0],
  ["wmod_filter", 1.0],
  ["wmod_source_mix", 3.0],
  ["lfo_freq", 6.0],
  ["lfo_tri", 1.0],
  ["lfo_saw", 1.0],
  ["mod_wheel", 0.3],
];

/** Notes held during the benchmark (the first five of engine_bench's list). */
export const BENCH_NOTES = [48, 55, 60, 64, 67];
