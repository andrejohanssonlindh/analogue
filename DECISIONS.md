# DECISIONS

Every design choice with the alternatives and the evidence. Unknown hardware values
(`UNVERIFIED` in spec/SPEC.md) are resolved here with a rationale. Threshold changes
and golden-file regenerations need an entry here first.

## Index
<!-- One line per entry: - D-001 Title (task ID) -->
- D-001 Fuzz failure limits: peak and DC runaway (P2.6)
- D-002 Click detector scope: smooth sources only (P2.5)
- D-003 Parameter smoother: linear input ramp per control block before the one-pole (P3.1)
- D-004 Denormal protection: offset injection (P3.3)

---

<!-- Entry format:
## D-### Title (task ID, YYYY-MM-DD)
Options considered: ...
Evidence: measured numbers / plots in reports/...
Choice and reason: ...
-->

## D-001 Fuzz failure limits: peak and DC runaway (P2.6, 2026-12-10)
Options considered: (a) peak limit at 1.0 (full scale); (b) 2.0 (+6 dBFS); (c) no peak
limit, NaN/Inf only. DC: (a) mean over whole render; (b) mean over a trailing window.
Evidence: the skeleton renders silence, so no measured engine output exists yet. PLAN §5
P2 asks for "bounded peak" and "no DC runaway" without numbers.
Choice and reason: peak <= 2.0 linear: resonant filter and mixer drive can legitimately
exceed full scale before the output stage is calibrated (P7.3); 2.0 still catches
runaway. DC: |mean| <= 0.1 over the trailing 0.1 s, so a slow ramp or stuck offset at the
end of a render fails while transients early on do not. Revisit both at P7.3 (output
level calibration) with measured preset peaks; tightening needs no entry, loosening does.

## D-002 Click detector scope: smooth sources only (P2.5, 2026-12-10)
Options considered:
1. Short-term linear predictor (order 32) with an absolute floor only. Clean sines
   passed, but a 5 ms raised-cosine fade gave a -88 dBFS detection, and a band-limited
   saw at 110 Hz gave a "click" at every reset (110 per second, about -3.5 dBFS).
2. Short-term plus long-term (period-ago, 9 then 25 interpolation taps) predictor;
   click = both fail. Then added: a robust refit, a "no history" flag for the first
   period after silence, and suppression of the echo one lag after each click. Clean
   saws passed, but a step on a saw still gave echoes up to +2.3 dB above the source,
   two clicks one period apart brought back about 10 edge detections, and a faded-in
   saw was flagged at its edges. Each fix exposed a new failure: too fragile to rely on.
3. Short-term predictor only, robust refit limited to at most 2% outlier rows, relative
   floor -60 dB re the local RMS over +/-20 ms; steep band-limited waveforms (saw,
   pulse) are declared out of scope.
Evidence (tools/tests/test_measure_clicks.py, 23 tests): clean sines 50 Hz-10 kHz,
3-note chord, gated sine, sine + -60 dB noise and silence have their worst residual
7.5 dB (noise) to 200 dB below the threshold. A step of 1e-3 (-60 dBFS) on a 0.5 sine
or chord is 9-12.5 dB above it and is located within 1 ms. Gain jumps, phase resets,
abrupt sine onsets and two separate clicks are all found. A band-limited saw reports
one click per period, which a test documents.
Addendum (P2.5a, verifier P2 finding 3): the out-of-scope set is wider than saw and
pulse. Measured on 1 s at 48 kHz: a band-limited triangle at 110 Hz gives 220
detections (both slope corners each period); 110 Hz and 440 Hz saws through a 4-pole
Butterworth low-pass give one detection per period at 3 kHz and 6 kHz cutoff and none
at 300 Hz, 1 kHz and 2 kHz. Valid click-test sources: sines, or a saw low-passed at
2 kHz or below. Tests pin the triangle count and the 2 kHz / 3 kHz boundary.
Correction (P2.5b, verifier P2 re-check): the "2 kHz or below" claim was wrong. It was
tested only without clicks. With one real step, saws low-passed at 1-2 kHz give 19-74
detections (110-440 Hz), and an 82.4 Hz saw at 2 kHz / 44.1 kHz gives 27 even when
clean. Recommended sources are now only those passing a clean test and a one-step
test (0 detections clean; exactly 1 within 1 ms for steps of 1e-3, 3e-3 and 1e-2;
f0 82.4, 110, 220, 440, 880 Hz at 44.1 and 48 kHz): a sine, and a saw through a 4-pole
Butterworth low-pass at 300 Hz. Both pass all 20 combinations, which a test pins.
Second correction (P2.5c, verifier P2 second re-check): the 300 Hz low-passed saw is
withdrawn too. The P2.5b test only varied f0 and sample rate, with small steps at one
position. Counterexamples (verifier): at 82.4 Hz, 44.1 kHz a 0.015 step gives extra
detections at 9 of 9 positions (8 detections at 0.6123 s, 7 false ones at -71.6 dBFS
one period apart); a x1.1 gain jump fails at 6/12 phases (82.4 Hz) and 2/12 (110 Hz)
at 44.1 kHz; a random-phase generator failed 23 of 300 trials: 19 at 41-150 Hz, and 4
near-silent sources below the detector floor, which do not count against it.
Recommended source is now the sine only. Test: f0 82.4, 110, 220, 440, 880 Hz at
44.1 and 48 kHz; clean gives 0 detections; steps 1e-3, 3e-3, 1e-2, 0.015, 0.03, 0.1 at
5 positions and a x1.1 gain jump at 8 phases each give exactly 1 detection within 1 ms
(all pass). The 300 Hz saw counterexample is pinned as invalid.
Choice and reason: option 3. The clicks the project needs to test are envelope and VCA
transitions (P6.4) and parameter zipper (P3.1); a sine source is enough for both and
gives a detector with large, predictable margins. The relative floor of -60 dB below
the programme level is a masking judgement, not a hardware fact; revisit it if the P6
audition or listening notes show audible clicks that it misses.

## D-003 Parameter smoother: linear input ramp per control block before the one-pole (P3.1, 2026-12-11)
Options considered:
1. One-pole lag on the block-rate target (PLAN §5 Phase 3 "one-pole, per sample").
2. One-pole lag after a linear ramp of its input to each new target over the control
   block (`Smoother::set_ramp(block_len)`).
3. Two cascaded one-poles (continuous slope without knowing the block length).
Evidence (tests/python/test_p3_zipper.py, crates/dsp/examples/zipper.rs; 440 Hz sine,
gain knob updated every 128 samples; detector tools/measure_clicks.py):
- No smoothing: 149 detections, worst 50.4 dB over threshold.
- Option 1, 5 ms: up to 4 detections per render at 44.1/48 kHz depending on sine
  phase, worst +6.4 dB (stepped mode, 32 levels); an instantaneous 0.4 jump at a sine
  peak gives +16 dB, still +6.8 dB with 20 ms. Each block update is a step in the
  one-pole input, so the output slope has a corner at every update.
- Option 2, 5 ms (and 2 ms): 0 detections over 3 sample rates x smooth/128/32 levels x
  8 phases x (gesture path, instantaneous jump); worst margin -18 dB (2 ms, jump,
  44.1 kHz) and -25 dB at 5 ms.
Choice and reason: option 2. It keeps PLAN's per-sample one-pole and removes the slope
corners, so the output is free of zipper with tens of dB of margin. Option 3 would
also work but changes the step response shape (S-curve) for every parameter; the ramp
only acts within one control block. Ramp 0 keeps option 1 behaviour available. The
smoothing time (5 ms in the test) is a tuning value, not a hardware fact; per-parameter
times are set when the engine uses the smoother.

## D-004 Denormal protection: offset injection (P3.3, 2026-12-11)
Options considered:
1. None.
2. Flush: set recursive state with |x| < 1e-20 to 0 every sample (`dsp::denormal::flush`).
3. Offset injection: add 1e-18 (about -360 dBFS) at the input of recursive structures
   (`dsp::denormal::OFFSET`), so their state settles at a normal value.
4. Hardware flush-to-zero (x86 MXCSR FTZ/DAZ): not available in WebAssembly, which
   requires IEEE subnormals, so it cannot protect the browser build; not used.
Evidence: crates/dsp/examples/denormal_bench.rs, output in reports/denormal-bench.json.
Resonant 4-pole filter (k = 3.5), 8 voices, 10 s at 48 kHz, ns per voice-sample, median
of 5 runs, native release build on an AMD Ryzen 7 5800X:
- decay (impulse then silence; 92.6% of unprotected state values are
  subnormal): none 1.45, flush 3.663, offset 1.204
- signal (continuous noise, no subnormals): none 1.412, flush 3.769,
  offset 1.412
Repeated runs of the unprotected decay ranged 1.40-2.24 ns (1.15-1.9x the offset case);
this CPU's subnormal penalty is mild, and other CPUs may be slower. Unit tests
(crates/dsp/src/denormal.rs) show the unprotected decay reaching subnormals and both
protections preventing them.
Choice and reason: option 3. It is free when signal is present (same time as no
protection) and the fastest on decays; flush costs about 2.6x on every sample because the
per-sample compare-and-select slows the loop. Offset injection keeps lowpass-type
state normal; a structure that blocks DC (a highpass) can still decay into subnormals,
so such a stage uses `flush` on its own state. The WASM cost is not measured here; it
is covered by the P10 CPU benchmarks.
