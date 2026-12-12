# TASKS

Format: `- [ ] ID Title (deps: ID, ID) [HUMAN]` — `[ ]` open, `[x]` done, `[!]` blocked (see BLOCKERS.md).
Rules: PLAN.md §9. Acceptance for every task = the criterion after "—" AND `py -3 tools/check.py` passes.
Tasks with no `deps:` depend on nothing. Do not renumber; append new tasks with new IDs (e.g. P5.2a).

## Phase 0 — Bootstrap
- [x] P0.1 Create repo layout (PLAN §2), Cargo workspace, .gitignore (refs/ ignored) — `cargo build` succeeds
- [x] P0.2 Python venv + requirements.txt (numpy, scipy, soundfile, matplotlib, tomli) (deps: P0.1) — `python -c "import numpy, scipy, soundfile"` works in venv
- [x] P0.3 tools/check.py running fmt, clippy -D warnings, cargo test, pytest, threshold checks (deps: P0.2) — check.py exits 0 on the empty project
- [x] P0.4 render CLI skeleton: patch JSON + events JSON -> silent WAV + metrics JSON (deps: P0.1) — integration test reads WAV, checks sample rate/length
- [x] P0.5 web/ with Vite serving COOP/COEP headers; Playwright + Chromium + WebKit installed (deps: P0.1) — Playwright test asserts `crossOriginIsolated === true`
- [x] P0.6 wasm crate builds for wasm32 with SIMD; size report in reports/ (deps: P0.1) — build command in check.py passes
- [x] P0.7 DECISIONS.md, BLOCKERS.md, PROGRESS.md templates; tests/thresholds.toml with PLAN §6 values (deps: P0.3) — check.py parses thresholds.toml
- [x] P0.8 Phase 0 verifier sign-off (deps: P0.1, P0.2, P0.3, P0.4, P0.5, P0.6, P0.7, P0.5a) — verifier PASS logged in PROGRESS.md

## Phase 1 — Specification
- [x] P1.1 Obtain sources (PLAN §3) into refs/, log in spec/sources.md (deps: P0.8) — sources.md lists each item with status found/not found
- [x] P1.2 SPEC.md: per-voice signal flow and CV routing (deps: P1.1) — section complete, every claim cites a source or a DECISIONS entry
- [x] P1.3 SPEC.md: oscillators (CEM3340 config, sync, FM path, tracking) (deps: P1.1) — as P1.2
- [x] P1.4 SPEC.md: filter (CEM3320 config, feedback, cutoff range, kbd tracking) (deps: P1.1) — as P1.2
- [x] P1.5 SPEC.md: envelopes, VCA, mixer, noise, output stage (deps: P1.1) — as P1.2
- [x] P1.6 SPEC.md: digital side — knob resolution, CV mux/S&H scanning, voice assignment, unison, autotune (deps: P1.1) — as P1.2
- [x] P1.7 spec/controls.json: every panel control with range, taper, resolution, scope; schema + validator test (deps: P1.2, P1.3, P1.4, P1.5, P1.6) — validator passes; no UNVERIFIED without a DECISIONS entry
- [ ] P1.8 Optional user skim of SPEC.md (deps: P1.7) [HUMAN] — read spec/SPEC.md (sections 2-6, about 15 min) and the UNVERIFIED register (§7, decisions D-005..D-011); note anything that contradicts what you know of the instrument in BLOCKERS.md or tell Claude. Non-blocking.
- [x] P1.9 Phase 1 verifier sign-off (deps: P1.7, P1.10, P1.11, P1.12, P1.13) — verifier PASS logged

## Phase 2 — Measurement harness
- [x] P2.1 measure_alias.py + tests (naive saw fails, additive saw passes) (deps: P0.8) — pytest passes
- [x] P2.2 measure_response.py (log-chirp deconvolution) + tests on known IIR filters (deps: P0.8) — pytest passes, error < 0.05 dB on test filters
- [x] P2.3 measure_selfosc.py + tests on synthetic sines (deps: P0.8) — pitch error < 0.5 cent on synthetic input
- [x] P2.4 measure_env.py + tests on synthetic RC curves (deps: P0.8) — time error < 1% on synthetic input
- [x] P2.5 measure_clicks.py + tests (deps: P0.8) — detects injected steps, no false positives on clean sines
- [x] P2.6 fuzz.py driver for render CLI (deps: P0.4) — runs 100 cases against the skeleton
- [x] P2.7 Phase 2 verifier sign-off (deps: P2.1, P2.2, P2.3, P2.4, P2.5, P2.6, P2.4a, P2.4b, P2.5a, P2.5b, P2.5c) — verifier PASS logged

## Phase 3 — DSP infrastructure
- [x] P3.1 Parameter smoother + stepped mode (deps: P2.7) — unit tests; no zipper in click test
- [x] P3.2 Polyphase halfband oversampler 2x/4x (deps: P2.7) — stopband/ripple thresholds met; latency logged
- [x] P3.3 Denormal protection + benchmark (deps: P2.7) — bench result in DECISIONS
- [x] P3.4 Seeded PRNGs: noise, random walk, tolerance profiles (deps: P2.7) — determinism test (same seed = identical output)
- [x] P3.5 Allocation-guard test allocator (deps: P2.7) — test proves it catches a deliberate allocation
- [x] P3.6 Fast tanh/exp2/tan with measured max error (deps: P2.7) — error table in reports/
- [x] P3.7 Phase 3 verifier sign-off (deps: P3.1, P3.2, P3.3, P3.4, P3.5, P3.6) — verifier PASS logged

## Phase 4 — Oscillators
- [x] P4.1 Exponential converter with tracking error model (deps: P3.7, P1.9) — tuning ±1 cent at slop 0
- [x] P4.2 Saw core, pulse comparator, triangle — naive reference versions (deps: P4.1) — waveform shape tests
- [x] P4.3 Band-limiting candidate A: 4th-order polyBLEP/BLAMP (deps: P4.2) — alias report generated
- [x] P4.4 Band-limiting candidate B: minBLEP tables (deps: P4.2) — alias report generated
- [x] P4.5 Band-limiting candidate C: 2x oversampled polyBLEP (deps: P4.2) — alias report generated
- [x] P4.6 Choose method on alias metrics + CPU; DECISIONS entry (deps: P4.3, P4.4, P4.5) — alias thresholds met by chosen method
- [x] P4.7 Hard sync with fractional-position BLEP (deps: P4.6) — sync alias threshold met
- [x] P4.8 FM input (poly-mod/wheel-mod path per SPEC) (deps: P4.6) — poly-mod alias threshold met
- [x] P4.9 Osc B Lo Freq and keyboard-off modes (deps: P4.6) — range tests per controls.json
- [x] P4.10 Drift, random start phase, tolerances (slop) (deps: P4.6, P3.4) — drift magnitude within spec at slop 1; zero at slop 0
- [x] P4.11 Phase 4 report (alias plots per PLAN §5 P4) + verifier sign-off (deps: P4.7, P4.8, P4.9, P4.10, P4.12, P4.13) — verifier PASS logged
- [x] P4.12 Verifier fix: allocation-guard test covers the Phase 4 real-time paths (oscillator steps, pitch path, drift, converter) (deps: P4.10) — realtime.allocations_in_process 0
- [x] P4.13 Verifier fix: D-016 FM threshold scope states the hardware reason (OSC A has no triangle) (deps: P4.8) — D-016 and osc-polymod.json updated

## Phase 5 — Filter
- [x] P5.1 Linear ZDF 4-pole with global feedback (deps: P3.7, P1.9) — linear response threshold met
- [x] P5.2 Nonlinear OTA stages + feedback saturation, NR solver (deps: P5.1) — stable under fuzz; converges within iteration cap
- [x] P5.3 Linearised (Mystran-style) solver (deps: P5.1) — stable under fuzz
- [x] P5.4 Reference NR at 8x; compare P5.2 vs P5.3 accuracy + CPU; DECISIONS entry (deps: P5.2, P5.3) — solver threshold met by chosen solver
- [x] P5.5 Resonance behaviour: passband loss, self-osc threshold/amplitude, noise start (deps: P5.4) — self-osc pitch threshold met
- [x] P5.5a Asymmetric section term so passband THD is predominantly second harmonic [S10 p4; D-020, D-022] (deps: P5.5) — 2nd harmonic dominant at high drive; filter.selfosc and filter.solver thresholds still met
- [x] P5.6 Cutoff control law: CV, kbd tracking, env amount, mod inputs; per-sample coefficients (deps: P5.4) — audio-rate cutoff FM test: no instability, alias ≤ sync threshold
- [x] P5.6a Full-depth audio-rate cutoff FM alias (-24 dB at 4x, poly-mod 100 %, RESONANCE 6.5; D-024): try a lower cutoff clamp with level compensation or band-limiting the cutoff CV (deps: P5.6) — full-depth in-band alias <= -60 dB at 4x, or DECISIONS entry with measured trade-offs
- [x] P5.7 Per-voice filter tolerances (deps: P5.5, P3.4) — spread matches slop setting
- [x] P5.8 SPICE cross-check attempt (ngspice behavioural OTA cascade) (deps: P5.5) — comparison report, or BLOCKERS entry if not credible
- [x] P5.9 Oversampling factor 2x vs 4x measurement; DECISIONS entry (deps: P5.6) — report generated
- [x] P5.9a Filter CPU: NR ladder at 4x is 648 ns per voice per 48 kHz output sample (D-028); cut per-sample coefficient cost, saturator cost, SIMD across voices (deps: P5.9) — 4x filter <= 42 ns per voice per output sample in a native benchmark (40 % of the cpu.native_realtime_factor budget) with all filter thresholds still met, or DECISIONS entry with measured trade-offs
- [x] P5.10 Build web/audition/filter.html with rendered examples (deps: P5.6) — page loads in Playwright, all audio files present
- [x] P5.10a Audition renders fed oscillator volts (saw 0-10 V) into the voice-unit filter input: 5-10x overdrive plus a DC offset; convert to voice units, re-render (deps: P5.10) — raw RESONANCE 0 sweep peak 0.8-1.5 voice units; drive clips step by the drive factor
- [x] P5.11 User listens to filter audition, writes refs/listening-notes.md (deps: P5.10) [HUMAN] — open https://andrejohanssonlindh.github.io/analogue/audition/filter.html (or `npm --prefix web run dev`, then http://localhost:5173/audition/filter.html); 13 clips with spectrograms and what to listen for; write notes under one heading per clip id.
- [x] P5.12a Verifier finding: audio-rate cutoff FM test lost its near-self-oscillation coverage when D-026 moved the threshold to 8; test RESONANCE relative to RES_KNOB_SELF_OSC (deps: P5.6a, P5.7) — FM threshold met at 95 % of threshold; DECISIONS entry
- [x] P5.12 Phase 5 verifier sign-off (deps: P5.7, P5.8, P5.9, P5.10, P5.12a) — verifier PASS logged
- [x] P5.13 Apply listening notes from refs/listening-notes.md; re-run Phase 5 metrics (deps: P5.11, P5.12) — each note answered in DECISIONS; thresholds still met

## Phase 6 — Envelopes and VCAs
- [x] P6.1 CEM3310 ADSR model with overshoot target, retrigger from current level (deps: P3.7, P1.9) — envelope threshold met
- [x] P6.2 Release switch behaviour (if present per SPEC) (deps: P6.1) — test per SPEC
- [x] P6.3 VCA curve, bleed, saturation (deps: P3.7, P1.9) — tests per SPEC values
- [x] P6.4 Click behaviour matches SPEC (clicks only where hardware clicks) (deps: P6.1, P6.3) — click test passes
- [x] P6.4a Click cases at several sine phases; worst over phases (deps: P6.4) — events shifted 0, 1/8, 1/4, 3/8 cycle; test asserts at every phase
- [x] P6.4b Smooth-settings click criteria from the phase-worst measurement; amend D-032 (deps: P6.4a) — D-032 amendment
- [x] P6.5 Phase 6 verifier sign-off (deps: P6.2, P6.4, P6.4b) — verifier PASS logged

## Phase 7 — Mixer, noise, output
- [x] P7.1 Mixer with rev3 stage saturation (deps: P3.7, P1.9) — drive-level tests per SPEC
- [x] P7.2 Noise source spectrum per schematic (deps: P3.4, P1.9) — spectrum test
- [x] P7.3 Output AC coupling, level calibration, optional hiss (deps: P3.7, P1.9) — DC test, level test
- [x] P7.3a Output high-pass state without the f32 dead band; hiss PSD rate-independent (deps: P7.3) — DC 0.1-7 vu decays < 1e-6 at 10 s at 44.1/48/96 kHz
- [x] P7.3b DC test over rates and levels; D-033 evidence amended (deps: P7.3a) — dc_is_blocked sweep
- [x] P7.2a AudioNoise rate-independence test; mixer/D-034 noise-level wording (deps: P7.2) — band power within 2 % at 44.1/96 vs 48 kHz
- [x] P7.1a Mixer saw-peak value 1.884 in test and D-034 (deps: P7.1) — test centred on 1.8842
- [x] P7.4 Phase 7 verifier sign-off (deps: P7.1, P7.2, P7.3, P7.3b, P7.2a, P7.1a) — verifier PASS logged

## Phase 8 — Modulation and performance
- [x] P8.1 LFO: rate range, shapes, shape combinations per SPEC (deps: P4.11) — range/shape tests
- [x] P8.2 Wheel-mod routing (deps: P8.1, P7.2) — routing tests per controls.json
- [x] P8.3 Poly-mod routing at audio rate (deps: P4.11, P5.12, P6.5) — routing tests + alias threshold (re-measure cutoff FM at 95 % of the self-oscillation threshold; margin 0.4 dB, D-030)
- [x] P8.4 Pitch bend, glide (exponential RC in CV) (deps: P4.11) — glide time tests
- [x] P8.5 Voice assignment + unison per SPEC (deps: P1.9, P3.7) — scripted note sequences give expected voice indices
- [x] P8.6 Phase 8 verifier sign-off (deps: P8.2, P8.3, P8.4, P8.5, P8.6a, P8.6b, P8.6c) — verifier PASS logged

## Phase 9 — Engine and patches
- [x] P9.1 Engine: N voices (default 5), full per-voice chain wired (deps: P8.6, P7.4) — full-patch renders pass fuzz (1,000 cases)
- [x] P9.2 Patch model generated from controls.json, versioned JSON, init patch (deps: P9.1) — round-trip test
- [x] P9.3 Global settings (PLAN §5 P9) (deps: P9.1) — each setting has a test
- [x] P9.4 Retune action (deps: P9.1) — drift reset test
- [x] P9.5 Native CPU benchmark (deps: P9.1, P5.9a) — native CPU threshold met
- [x] P9.6 Phase 9 verifier sign-off (deps: P9.2, P9.3, P9.4, P9.5, P9.2a) — verifier PASS logged

## Phase 10 — Web runtime
- [x] P10.1 WASM build of engine, SIMD, size-optimised (deps: P9.6, P0.6) — build passes; size logged
- [x] P10.2 AudioWorkletProcessor hosting WASM; SAB ring buffer + MessagePort fallback (deps: P10.1, P0.5) — Playwright: tone plays (non-silent output) in both modes
- [x] P10.3 Audio context lifecycle incl. iOS unlock, 44.1/48/96 kHz (deps: P10.2) — Playwright tests at each rate (Chromium + WebKit)
- [x] P10.4 Web MIDI (where supported) + computer keyboard + on-screen keyboard (deps: P10.2) — Playwright tests for keyboard input; MIDI tested with a virtual input if available, else BLOCKERS note
- [x] P10.5 CPU meter in worklet (deps: P10.2) — reports values; WASM desktop CPU threshold met
- [x] P10.6 Native/WASM parity test (deps: P10.2) — parity threshold met
- [x] P10.7 Phase 10 verifier sign-off (deps: P10.3, P10.4, P10.5, P10.6, P10.8) — verifier PASS logged

## Phase 11 — UI
- [x] P11.1 Panel generated from controls.json, original styling, rev3 layout logic (deps: P10.7) — every control present (Playwright)
- [x] P11.2 Knob interaction: drag, fine mode, double-tap default, wheel, arrows, value readout (deps: P11.1) — Playwright interaction tests
- [x] P11.3 Programs list replacing bank/group/record (save, rename, duplicate, import/export, edited flag) (deps: P11.1, P9.2) — Playwright tests
- [x] P11.4 Settings sheet + Retune button (deps: P11.1, P9.3, P9.4) — Playwright tests
- [x] P11.5 Mobile layout: prototype swipe-sections vs zoom/pan, choose, DECISIONS entry (deps: P11.2) — screenshots at mobile viewports; touch targets ≥ 44 px
- [x] P11.6 Accessibility: focus, roles, labels, value announcements (deps: P11.2) — automated a11y check (axe) passes
- [x] P11.7 Control-to-engine wiring test for every control (deps: P11.2) — Playwright + debug hook: each control changes its parameter
- [x] P11.8a Osc B Frequency readout follows Lo Freq: Hz on the linear 0.09–46 Hz mapping (D-017), re-rendered when Lo Freq changes or a program loads (verifier P11.8 finding) (deps: P11.7) — Playwright
- [x] P11.8 Phase 11 verifier sign-off (deps: P11.3, P11.4, P11.5, P11.6, P11.7, P11.8a) — verifier PASS logged

## Phase 12 — Presets
- [x] P12.1 Write ≥ 24 original patches covering PLAN §5 P12 list (deps: P9.6) — all load; renders in reports/presets/
- [x] P12.2 Level consistency and clipping check (deps: P12.1) — within ±3 LU of median unless noted

## Phase 13 — Hardening and performance
- [x] P13.1 Full fuzz: 10,000 random + 50 extreme cases (deps: P9.6) — 0 failures
- [x] P13.2 60-minute stability render (deps: P9.6) — no DC/level growth; drift within slop
- [x] P13.3 Profiling + SIMD across voices where it pays off (deps: P10.7) — before/after numbers in DECISIONS
- [x] P13.4 Automatic quality fallback on CPU overload (deps: P10.5) — Playwright test with simulated overload
- [x] P13.4a Fallback test "no fallback without overload" fails in WebKit CI on 4 of 8 commits (quality 2 instead of 4): log meter reports from start, check the governor against them, decide whether start-up reports should count (deps: P13.4) — CI web-audio green on 3 consecutive pushes, DECISIONS entry if the governor changes

## Phase 14 — Final verification
- [x] P14.1 Build web/audition/index.html (all preset renders + live play) (deps: P11.8, P12.2) — page loads, all files present
- [x] P14.2 Verifier full pass over SPEC, thresholds, TASKS (deps: P13.1, P13.2, P13.3, P13.4, P14.1) — verifier PASS logged
- [x] P14.2a D-051 rationale: the worklet times quanta with Date.now() (1 ms), so peaks are whole ms; restate the late-quantum evidence and log the meter clock in the fallback test (deps: P14.2) — D-051 amended, `meter timer` logged
- [x] P14.2b D-005 says MASTER TUNE's centre adds 0 V; point to D-012/D-039 (+0.071 semitone) (deps: P14.2) — D-005 note added
- [x] P14.2c reports/metrics/cpu.json and reports/cpu-bench.json predate D-050; re-measure (deps: P14.2) — 7.84x High, 10.47x Standard
- [x] P14.3 REPORT.md (PLAN §5 P14) (deps: P14.2) — file exists with all sections
- [ ] P14.4 User tests on phone: audio start, touch UI, CPU meter ≤ 50% at 2x OS (deps: P14.3) [HUMAN]
- [ ] P14.5 User final listening session (deps: P14.3) [HUMAN]
- [x] P14.6 Computer keyboard key map as a setting: learn keys by position in the settings sheet, swap on conflict, persist, used by the listening page (user request for a non-standard layout) (deps: P11.4, P10.4) — Playwright tests (keymap.spec.ts), axe clean
- [x] P14.7 FM bell programs play at different pitches per key (user, Tine Clang C3/D3/E3): sync Osc A to Osc B, keep brightness and level (deps: P12.2) — pitch spread <= 0.5 semitone over C3-C4 test, levels within 3 LU, D-052
- [x] P14.8 Computer keys play the keys shown: one octave for the computer keyboard and the on-screen strip (Z / X move the strip, its buttons move the computer keys), computer-key letters on the strip (user report) (deps: P14.6) — Playwright tests in keymap.spec.ts, axe clean

## Phase 15 — Extended features (post-original, user request 2026-12-12)
Not on the rev3. Hidden until Settings → Extended features is on (D-053).
- [x] P15.1 D-053 entry; arp section and controls in spec/controls.json (scope "extended", not stored in programs), schema + validation, regenerated params.rs / controls.ts (deps: P14.8) — gen_patch --check, controls validation, test_p1_controls pass
- [x] P15.2 Arpeggiator core crates/engine/src/arp.rs: 13 patterns (up, down, up-down, up-down incl., down-up, as played, random, random walk, converge, diverge, thumb, pinky, chord), 1-4 octaves, tempo 40-240 BPM, divisions 1/4..1/32 incl. triplets, gate, swing, latch; seeded (deps: P15.1) — Rust unit tests for every pattern, step timing exact to the sample, gate and swing lengths
- [x] P15.3 Engine integration: keys go to the arp when it is on, voices otherwise; switching on/off hands held keys over; no allocation in process (deps: P15.2) — engine tests + allocation guard; render CLI renders an arp via set events
- [x] P15.4 Settings → Extended features (off by default) shows the Arpeggiator pane; off turns the arp off and hides it; pane in the panel and the mobile section strip (deps: P15.3, P11.4) — Playwright: hidden by default, unlock shows it, arp plays; wiring and a11y tests cover the pane
- [x] P15.5a Arp note list in true pitch order: distinct notes, ascending across octaves (spans over 12 semitones, clipping at 127); Up/Down/Converge/Diverge/Thumb/Pinky on it; Random never repeats a note, Walk always moves; D-053 amended (verifier P15.5 findings 1, 2) (deps: P15.4) — unit tests {60,72}x2, {60,80}x2, {60,120}x2
- [x] P15.5b Chord steps through real octave blocks (notes above 127 dropped per block) (verifier finding 3) (deps: P15.5a) — unit test {60,120}x3 = [60,120],[72],[84]
- [x] P15.5c Arp-on handover releases every gated voice, not only the first 16 keys (verifier finding 4); drop unused Arp::clear (finding 8) (deps: P15.4) — engine test: 17 keys held, arp on, all released, no voice gated
- [x] P15.5d Render-CLI arp test: set events arp_on, tempo, division; onsets on the step grid in the WAV (verifier finding 6) (deps: P15.4) — pytest
- [x] P15.5e Mobile: extended-on variants of the swipe-page and 44 px target tests cover the Arpeggiator page (verifier finding 7) (deps: P15.4) — Playwright
- [x] P15.5f cpu.spec real-time factor measured without the parallel suite's load (2.77-2.99 in the full run, 3.13-4.25 alone, since P14.7); DECISIONS entry (verifier finding 9) (deps: P15.4) — check.py web-test green
- [x] P15.5g WASM real-time factor measured in its own Playwright invocation (web/bench, playwright.cpu.config.ts, check.py step web-cpu); D-055 corrected (verifier P15.5 second pass: 2.99/3.01/3.05 inside the run, 3.77-3.83 alone) (deps: P15.5f) — 5 consecutive suite + web-cpu rounds each >= 3.0, values logged
- [x] P15.5 Phase 15 verifier sign-off (deps: P15.1, P15.2, P15.3, P15.4, P15.5a, P15.5b, P15.5c, P15.5d, P15.5e, P15.5f, P15.5g) — verifier PASS logged

## Meta — process and kit (user request 2026-12-12)
- [x] M1 Lighter process: check.py about 4 min (parallel pytest, test opt-level 2), fuzz streams per control, scoped verifier, stop-hook quiet window, CLAUDE.md model/feature tasks (D-056) (deps: P15.5) — cargo test 125 s → 6 s; pytest 420 s → 153 s
- [x] M2 Instrument kit: crates/kit (Instrument trait, export_wasm! ABI 4, alloc, arp), web/src/kit + web/src/instruments/fivefold, docs/kit/README.md (D-057) (deps: M1) — Fivefold suites green unchanged
- [x] M3 Lander at /, Fivefold at /fivefold/ (deps: M2) — lander.spec.ts and pages.spec.ts pass
- [x] M4 Kettle plan: docs/instruments/kettle/PLAN.md, phases K0–K5 below (deps: M2) — plan written from cited sources

## Kettle — Phase K0: kit prerequisites (feature; docs/instruments/kettle/PLAN.md §4)
- [x] K0.0 Review and approve the Kettle plan (docs/instruments/kettle/PLAN.md): name, scope, the clone features taken [HUMAN] (deps: M4) — user says go
- [x] K0.1 gen_patch.py per instrument (spec/<id>/controls.json → crate params.rs, init patch, web control table); Fivefold outputs unchanged except params.rs taking ControlInfo/Kind/quantise from kit::params (deps: M2, K0.0) — test: Fivefold outputs current, a three-control test spec generates all three files
- [x] K0.2 Render CLI and build_wasm.py take --instrument; fuzz.py and WASM parity run per instrument (deps: K0.1) — Fivefold renders bit-identical to before; parity test parametrized
- [x] K0.3 Generic Playwright UI specs (panel, settings, programs, a11y, mobile) parametrized over the lander's instruments (deps: M3, K0.0) — suite green for Fivefold through the parametrized specs
- [x] K0.4 Phase K0 verifier sign-off, feature mode (deps: K0.1, K0.2, K0.3) — verifier PASS logged
- [x] K0.5 Verifier follow-ups: strict integer/choice settings (kit::Instrument::setting_step) with the setting named in errors; parity cases take named settings; Octave-down click tested again; doc fixes (deps: K0.4) — cli test rejects voices=2.5, quality=3, stepped=0.5, midi_channel=3.7; parity green with a named-settings case

## Kettle — Phase K1: spec (model)
- [x] K1.1 Put the original's user manual PDF into refs/kettle/; optional reference recordings of single hits at noted settings [HUMAN] (deps: M4) — manual downloaded at the user's request on 2026-12-12 (refs/kettle/manual.pdf, 44 pages); no recordings
- [x] K1.2 spec/kettle/SPEC.md and controls.json: every control and the 24 jacks from PLAN §2 with ranges, curves, sources; UNVERIFIED list with provisional values and DECISIONS entries (deps: K0.1) — controls lint passes for kettle
- [x] K1.3 Phase K1 verifier sign-off, hardware mode (deps: K1.2) — verifier PASS logged
- [x] K1.4 Verifier follow-ups: SPEC normals (VCF MOD), RUN button vs RUN gate, citation fixes, a §5 UNVERIFIED list, taper convention in D-058, stepped selectors' levels, controls lint ignores the table header and sources not obtained, jack ranges and normals tested (deps: K1.3) — test_k1_controls 7 passed

## Kettle — Phase K2: voice (model)
- [x] K2.1 dsp::ladder_bjt transistor ladder LP/HP, ZDF, tanh stages, oversampled (deps: K1.2) — slope 24±1.5 dB/oct; LP self-osc sine THD < 3 %; HP self-osc per spec/D-entry; alias < −60 dBFS at 4x; fuzz-stable
- [x] K2.2 VCOs (tri/square, linear 1→2 FM, hard sync), pink/white noise, mixer with filter-input saturation (deps: K1.2) — tracking < 5 cents over 6 oct at slop 0; FM depth 0 exact; pink slope −3±0.5 dB/oct
- [x] K2.3 dsp::decay_env: VCO/VCF/VCA decay envelopes, VCA attack 1/100 ms, velocity scaling (deps: K1.2) — decay times ±10 % of spec; velocity 0 silent
- [x] K2.4 crates/kettle engine + kit::Instrument + WASM crate (deps: K2.1, K2.2, K2.3, K0.2) — render CLI hit; allocation guard green; WASM real-time factor ≥ 10
- [x] K2.4a Render-level envelope measurement: tools/measure_env.py on Kettle renders (VCA gain, VCF and VCO envelope traces) for decay ends and both VCA attacks (deps: K2.4) — times within ±10 % of spec/D-058
- [x] K2.5 Phase K2 verifier sign-off, hardware mode (deps: K2.4) — verifier PASS logged
- [x] K2.6 Verifier follow-ups: SPEC output level and §5 rows (noise level, ladder drive, noise-mod depth), noise-mod depth independent of the host rate, dsp modules no longer name the instrument or cite its sources, engine test that velocity scales all three envelopes, D-058/D-060/D-062/D-063 wording (deps: K2.5) — kettle tests green
- [x] K2.7 Measurement gaps: envelope range ends on renders (VCO 1 ms and 6 s, VCF and VCA 10 s); Welch PSD slope of the real pink output at 192 kHz (deps: K2.5) — within ±10 % and −3±0.5 dB/oct
- [x] K2.8 Output headroom: the worst-case patch (all levels full, both squares, HP, VCF EG +8 oct, FM full) peaks at 1.30 full scale; set the output scale or a soft limit so no patch clips (deps: K2.5) — peak ≤ 1.0 over 500 random patches with sequencer hits (engine test)

## Kettle — Phase K3: sequencer and clock
- [x] K3.1 kit::stepseq: 8 steps, tempo 0.7–700 Hz/step, run/stop, advance, trigger, seq pitch routing, fractional phase (deps: K2.4) — steps on the grid ±1 sample at 120 BPM and at 700 Hz
- [x] K3.2 MIDI clock in with SCALE (1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32; D-059) and start/stop/continue (clone feature) (deps: K3.1) — scripted 24 ppqn clock: steps on expected ticks for every SCALE
- [x] K3.3 Play mode: sequencer stopped, keys and MIDI notes play the voice; MIDI channel setting (deps: K3.1) — engine tests (the Playwright part moved to K5.1)
- [x] K3.4 Phase K3 verifier sign-off (deps: K3.1, K3.2, K3.3) — verifier PASS logged
- [x] K3.5 Verifier follow-ups: decide ADV/CLOCK vs MIDI clock (no double stepping) with a test; CONTINUE and a RUN/STOP gate start restore the current step's PITCH/VELOCITY outputs; allocation guard covers clock_source=1 and midi_realtime; seeded reproducibility with the sequencer running; unit test that handleMidi routes clock/start/continue/stop (deps: K3.4) — tests green
- [x] K5.0 Kit code names no instrument: keymap storage key, coi.ts and fallback.ts take the instrument id (Fivefold keeps its existing storage key so saved key maps survive) (deps: M2) — kit grep clean; Fivefold key map still loads

## Kettle — Phase K4: patch bay (feature, kit)
- [x] K4.1 kit::patchbay: 15 in × 9 out matrix with normals, patched input breaks its normal, per-sample, no allocation (deps: K2.4) — every normal reproduced unpatched and broken when patched
- [x] K4.1a Cables in the patch: format v2 `cables` map in the Python, Rust and web patch models; kit Instrument jack API (JACKS_IN/OUT, set_cable, cable) with WASM ABI 7; render CLI and the WASM parity renderer apply them (deps: K4.1) — round trips, bad cables refused, a cable in a patch file changes the render, native = WASM
- [x] K4.2 web kit/ui/patchbay.ts: cables by drag and by keyboard, saved in the patch (format v2 for Kettle) (deps: K4.1, K4.1a, K5.1) — Playwright desktop and phone; patch round trip
- [x] K4.3 Phase K4 verifier sign-off (deps: K4.1, K4.2) — verifier PASS logged
- [x] K4.4 Verifier follow-ups: web patch model refuses `"cables": null`; touch-drag Playwright test; kit README lists the optional Instrument parts; unplugging a gate input reads 0 V (RUN/STOP stops, a re-patched trigger gets its edge); Synth.setCables sends only changes; check.py does not call its own report outputs dirty (verifier.md follows); key map migration names no instrument (deps: K4.3) — tests green

## Kettle — Phase K5: page, presets, ship
- [x] K5.1 /kettle/ page: panel grid, step rows with current-step lights, transport, lander entry, settings (MIDI channel, clock source; slop deferred, D-069) (deps: K3.1, K0.3, K5.0) — generic UI specs green for Kettle; a Playwright test sends MIDI start + clock through the fake MIDI input and sees the step lights move; Playwright: with the sequencer stopped, computer keys and fake-MIDI notes on the set channel play the voice (K3.3), notes on another channel do not
- [x] K5.2 12 factory programs (kick, snare, toms, noise hats, bass line, FM clang, filter melody) on the listening page (deps: K5.1, K4.2) — no clipping; loudness within ±3 LU of the median
- [ ] K5.3 Listening session: Kettle programs and filter sweeps/self-oscillation [HUMAN] (deps: K5.2) — user notes in PROGRESS. How: open https://andrejohanssonlindh.github.io/analogue/kettle/listen/ (or locally `npm --prefix web run dev`, then http://localhost:5173/kettle/listen/); play each render and press Play live. For the filter, open /kettle/, load "Filter Melody" (self-oscillation) or "Ringing Toms", press Start audio and Run, then turn VCF Cutoff and Resonance and flip HP. Tell Claude what sounds wrong or right; notes go into PROGRESS.
- [x] K5.4 Optional: Web MIDI out of step pitch/velocity (deps: K3.2) — Playwright with a mock MIDI output
- [x] K5.4a K5 verifier fixes: MIDI out off sends and tracks nothing (stops included); a note ends on its own channel; only running hits are sent (no echo loop through MIDI in); notes end when audio stops or the page hides; Synth.setCables retries a dropped event; allocation guard covers set_cable/indicator (deps: K5.4) — Playwright and engine tests
- [x] K5.5 Kettle verifier sign-off (deps: K5.1, K5.2, K4.3, K3.4) — verifier PASS logged
- [x] K5.6 MIDI out port: Settings choose one output by name or all outputs (K5 verifier non-blocking) (deps: K5.4a) — Playwright with two mock outputs

## Added tasks
- [x] P0.5a Pages workflow builds web/ with Vite base `/analogue/`; deployed site loads (deps: P0.5) — Actions deploy green; Playwright smoke test against the built site with that base path passes
- [x] P10.8 Cross-origin isolation on GitHub Pages (Pages cannot set COOP/COEP): service-worker header shim, MessagePort fallback when isolation fails (deps: P10.2, P0.5a) — Playwright on a static server without COOP/COEP headers: `crossOriginIsolated === true` after reload, or fallback path plays audio
- [x] P9.2a fuzz.py generates patches from spec/controls.json (random values within each control's range, plus extremes) (deps: P9.2, P2.6) — fuzz test asserts every generated patch validates against the patch model
- [x] P2.4a Envelope meter: noise-robust attack/decay split (verifier P2 finding 1) (deps: P2.4) — 5 CASES x seeds 0-19 at -100/-90/-80 dB noise: no exception, time error < 1%; -70 dB meets it or has a documented bound
- [x] P2.4b Envelope meter: curve-shape output, normalised fit residual per segment (verifier P2 finding 2; PLAN §5 P2) (deps: P2.4a) — linear-segment ADSR returns without exception with a large residual; RC curves give a residual at the noise floor
- [x] P2.5a Click detector scope: add band-limited triangle and low-passed saws to D-002 and the docstring, with a test pinning them (verifier P2 finding 3) (deps: P2.5) — test passes; D-002 updated
- [x] P2.5b Click detector: recommend only click-test sources that pass an injected-step test (verifier P2 re-check finding) (deps: P2.5a) — for each recommended source, f0 82.4/110/220/440/880 Hz at 44.1 and 48 kHz: clean gives 0 detections, one step gives exactly 1 within 1 ms
- [x] P2.5c Click detector: recommend sine only; record low-passed-saw counterexamples (verifier P2 second re-check) (deps: P2.5b) — sine, f0 82.4-880 Hz at 44.1/48 kHz: clean 0 detections; steps 1e-3..0.1 (incl. 0.015, 0.03) at 5 positions and a x1.1 gain jump at 8 phases each give exactly 1 detection within 1 ms
- [x] P1.10 Choose rev 3.0/3.1 (SD334) or rev 3.2 (SD354) for the PCB 3 wheel-mod and master-summer circuit; DECISIONS entry; update SPEC §1/§2.5, D-008 master tune and pitch wheel, controls.json, sheet lists (verifier P1 finding 1) (deps: P1.7) — lint tests pass; SPEC cites SD354 where used; §1 says S2 sections 10 and 12 were checked
- [x] P1.11 Fix D-008 poly-mod filter scaling (ratio 1.82/0.332 = 5.5) and add a test that cross-checks depth constants against the resistor ratios (verifier P1 finding 2) (deps: P1.7) — test passes
- [x] P1.12 Verifier P1 minor notes: D-006 arithmetic, S3 page cite, D-005 wording, D-008 wheel-mod ratio wording, sources.md read status and S8, AMPLIFIER CV IN wording, switch resolution field, osc_a_sync sources (deps: P1.7) — lint and controls tests pass
- [x] P1.13 Verifier P1 run 2 fixes: wheel-mod PW derived from resistors (38.4 %), R4357 designator, PW summer topology resolved, master tune centred on TUNE reference (−0.68…+0.82 st), D-008/D-012 wording (deps: P1.11) — test_p1_routing.py 7 tests pass
- [x] P8.6a D-038 amendment: D-030's prescribed knee fallback measured (0.2 fs soft knee, no smoother: −42.82 dB) and recorded as the reason for the smoother (deps: P8.3) — D-038 states it
- [x] P8.6b D-038: 2x is the shipped overload fallback (D-028, P13.4, H3); record the smoother's 2x effect on sine FM (−57.08 → −50.84) and the P-MOD path (−27.31 → −51.76) and the choice to keep it (deps: P8.3) — D-038 states it
- [x] P8.6c SPEC §7 register rows for wheel-mod noise level (D-037), P-MOD swing/env limits and cutoff smoother (D-038), bend knee (D-036) (deps: P8.2, P8.3, P8.4) — rows present
- [x] P5.8a Real ngspice run (user approved installing ngspice, 2026-12-11): install ngspice from the official release, build a behavioural OTA-cascade netlist and compare with the continuous-time model of D-027 (deps: P5.8) — comparison report in reports/, or DECISIONS entry if not credible
- [x] P5.13a Listening guide: clean vs exaggerated defect pairs with simple digital tones (aliasing, zipper, clicks, DC thump, clipping, stepped glide) and natural wobbles (beating, resonance ringing), on Pages (deps: P5.11) — tests/python/test_guide_audition.py and Playwright pass

## Layout and rack (user request, 2026-12-12)
- [x] L1 Compact Kettle on wide screens: fixed-size module (panel sections in two rows, patch bay beside it), programs as a dropdown (kit option), no on-screen keyboard on Kettle (D-074) — Playwright green; module 1553×385 px at 3440×1300
- [x] L2 Desktop look in the kit: scale knobs, toggle levers (Kettle's 7 switches incl. the 3-way Seq Pitch, directions from the manual), values under the knobs as a setting, tempo in BPM, the bay in the original's grid (D-075)
- [x] R1 Rack page: four slots 2 × 2, filled from a picker and kept across reloads, bays facing the middle, Kettle playable on one shared audio context (D-075)
- [x] V1 Panel-only Skillet, Colander and Whisk from the owners' manuals: preview controls.json, schema, web tables, shown in the rack (D-075)
- [x] K1.1a Check Kettle's UNVERIFIED values (spec/kettle/SPEC.md, controls.json) against the original's manual, now in refs/kettle/ (model task; deps: K1.1)
- [x] U1 Look at the rack (/rack/) and the Skillet, Colander and Whisk panels; comment, and pick the next step [HUMAN] (deps: R1, V1) — user, 2026-12-12: the new style is good; latching buttons still old style; Run/Trigger/Advance should be one push-button style (Run with a light, labels below); Skillet, Colander and Whisk spacing uneven; cable readout to become a dropdown like programs; plan all three, then start; work through the night
- [ ] R2 Cables between rack modules: one engine host for the rack's modules (one worklet, CV passed between engines each block), drawn across the middle (deps: R1, U1)
- [ ] R3 Rack: several of one instrument (programs view without page-unique ids), MIDI in per slot, a floating keyboard aimed at a slot (deps: R1, U1)
- [ ] R4 Rack themes: panel and knob colours chosen per module or for the rack (the CSS variables of D-075) (deps: R1, U1)

## Overnight plan (user request 2026-12-12, after U1)
- [x] L3 Push buttons in the desktop look: latching buttons and momentary buttons as round caps with the label below, a light only on latching ones; Kettle's Run/Trigger/Advance alike (deps: L2) — Run/Trigger/Advance one push style, only Run lit (kettle.spec)
- [x] L4 Patch bay cable list as a dropdown ("Cables: n"), status line for screen readers only, in the desktop look (deps: L2) — patch bay option menu; Kettle page and rack use it (kettle-patchbay.spec)
- [x] L5 Panels at the original's places: controls.json `layout` (panel size, bay start) and per-control `at` (mm), measured from the manuals' vector drawings; the kit panel draws them to scale; phones keep swipe pages (deps: L3) — kit panel draws `at` to scale; phones keep swipe pages (panel-layout.spec, D-077)
- [x] L6 Kettle, Skillet, Colander and Whisk measured and drawn at their places; the rack sized to fit four (deps: L5) — Kettle 42/44, Skillet 43, Colander 56, Whisk 45 placed; rack fits 3440 × 1392 (panel-layout.spec)
- [x] S0 Skillet PLAN and SPEC from the owner's manual (deps: V1) — docs/instruments/skillet/PLAN.md, spec/skillet/SPEC.md: 46 tasks, 34 UNVERIFIED rows
- [x] C0 Colander PLAN and SPEC from the owner's manual (deps: V1) — docs/instruments/colander/PLAN.md, spec/colander/SPEC.md: 35 tasks, 30 UNVERIFIED rows
- [x] W0 Whisk PLAN and SPEC from the owner's manual (deps: V1) — docs/instruments/whisk/PLAN.md, spec/whisk/SPEC.md: 37 tasks, 36 UNVERIFIED rows
- [ ] N1 Merge the three plans into TASKS.md, shared kit work first (deps: S0, C0, W0)
