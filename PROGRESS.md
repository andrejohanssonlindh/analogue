# PROGRESS

<!-- Run summary (written when no runnable task remains): what is done, what is blocked,
which HUMAN tasks are waiting. -->

One line per completed task: `YYYY-MM-DD ID result key-metrics`.

2026-12-10 P0.1 PASS workspace (dsp, engine, render, wasm) builds; fmt/clippy -D warnings/test clean (3 unit tests); tools/check.py not yet present (created in P0.3)
2026-12-10 P0.2 PASS .venv (Python 3.12) with numpy 2.5.5, scipy 1.18.1, soundfile 0.14.0 (libsndfile 1.2.2), matplotlib 3.11.2, tomli 2.5.0, pytest 9.2.0 pinned; tools/tests 3 passed
2026-12-10 P0.3 PASS tools/check.py (fmt, clippy -D warnings, cargo test, pytest, thresholds, web-test when web/ exists) exits 0; 13 pytest; threshold breach verified to give exit 1; metrics format reports/metrics/*.json, thresholds min/max leaves
2026-12-10 P0.4 PASS render CLI: patch+events JSON -> mono f32 WAV + metrics JSON (peak, rms, dc, non_finite); sample-accurate event split in 128-frame blocks; 4 integration tests (SR 44.1k/48k, length, bad input); soundfile reads output
2026-12-10 P0.5 PASS web/ Vite 8.4.2 + TS 7.0.2 with COOP/COEP on dev+preview; Playwright 1.66.0, Chromium 160 + WebKit 27.2; crossOriginIsolated true on both (4 tests); check.py web-test step on; fixed check.py Windows exe lookup (npm.cmd)
2026-12-10 P0.6 PASS wasm32-unknown-unknown build, profile wasm-release (opt s, fat LTO, panic abort), +simd128 via .cargo/config.toml; 335 bytes, simd128 in target_features; check.py wasm-build + wasm-report steps; reports/wasm-size.json; 5 new pytest
2026-12-10 P0.7 PASS DECISIONS.md, BLOCKERS.md, PROGRESS.md templates; tests/thresholds.toml with all 17 PLAN §6 thresholds (each with conditions note), pinned by test_thresholds.py; check.py parses 17 thresholds; report writers forced to LF
2026-12-10 P2.6 PASS tools/fuzz.py: seeded cases (random, chord overflow, burst, edges, empty) at 44.1/48/96 kHz; checks exit, length, NaN/Inf, peak <= 2.0, trailing DC <= 0.1 (D-001); 100 cases x 1 s on release render: 0 failures in 2.2 s; 7 pytest
2026-12-10 P0.5a PASS Playwright project pages-chromium: production build with base /analogue/ served by a Pages-like static server (no COOP/COEP): loads, all assets under base, 0 failed requests, 0 console errors, reports message-port fallback; Pages deploy of 879e7c8 green, live asset 200
2026-12-10 P0.8 PASS verifier Phase 0: PASS (check.py exit 0; P0.1-P0.7 + P0.5a each re-run with negative tests in a scratch clone; thresholds.toml 17/17 match PLAN §6; no loosening; live Pages deploy at HEAD green)
2026-12-10 P2.1 PASS tools/measure_alias.py (Kaiser b=20, N=2^17, guard 3.7 Hz, 20 Hz-16 kHz vs fundamental): naive saw 110/440/1760/3520/7040 Hz = -25.7/-19.6/-13.7/-10.8/-7.6 dB (fails all thresholds), additive saw ~-163 dB (passes); injected tone at -40/-80/-100 dB read within 0.2 dB; integer-period f0 rejected; 18 pytest
2026-12-10 P2.2 PASS tools/measure_response.py (exp. sweep 5 Hz-22.8 kHz, 5 s, Farina inverse filter, raised-cosine pre-window, reference-normalised): Butterworth LP 100/1k/10k, HP, Q=30 peak, k=3 4-pole prototype, gain+delay: max err 0.003 dB to -160 dB, 0.027 dB below; x+0.1x^3 at A=0.5 reads linear gain within 0.05 dB (harmonics separated); 10 pytest. Attempt 1 (hard window cut) gave 7.5 dB error in deep stopband
2026-12-10 P2.3 PASS tools/measure_selfosc.py (FFT coarse + complex demod, Kaiser FIR, weighted phase-slope fit): worst pitch error 1.9e-9 cent pure, 4.5e-9 cent tanh-saturated, 1.7e-3 cent with -50 dB noise + decay, 50 Hz-10 kHz (limit 0.5 cent); amplitude error 1e-10 dB; 21 pytest
2026-12-10 P2.4 PASS tools/measure_env.py (RC exponential fits per segment, attack with fixed start level and free overshoot target, peak from curve intersection): tau 0.2 ms-5 s, worst rel. error 4e-12 clean, 3e-4 with -80 dB noise (limit 1%); retrigger from 0.3 and gate-off-during-attack handled; 20 pytest
2026-12-10 P2.5 PASS tools/measure_clicks.py (order-32 linear predictor, robust refit <=2% rows, threshold max(10 sigma, -100 dBFS, -60 dB re local RMS +/-20 ms)): 0 false positives on sines 50 Hz-10 kHz, chord, gated sine, sine+noise, silence (worst margin 7.5 dB); 1e-3 steps found 9-12.5 dB above threshold within 1 ms; gain jump, phase reset, abrupt onset, two clicks found; 23 pytest. Third approach; saw/pulse sources out of scope (D-002)
