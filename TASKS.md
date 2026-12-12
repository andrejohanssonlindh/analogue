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
- [ ] V3 (feature, kit) Readout curves for shaped tapers: a `squared` and an `audio` value curve (schema, gen_patch, web/src/kit/ui/format.ts physical(), kit::law) so Skillet's VCO MOD AMOUNT reads its squared taper and VOLUME its −40 dB-at-10 % taper; a knob law with an `off_at_min` flag so GLIDE at 0 reads "off" (S1.6 non-blocking 1) (deps: S1.6) — format tests show 0.25 oct/V at centre for vco_mod_amount, about −22 dB for volume at centre, "off" for glide 0; kit law test
- [x] K1.1a Check Kettle's UNVERIFIED values (spec/kettle/SPEC.md, controls.json) against the original's manual, now in refs/kettle/ (model task; deps: K1.1)
- [x] U1 Look at the rack (/rack/) and the Skillet, Colander and Whisk panels; comment, and pick the next step [HUMAN] (deps: R1, V1) — user, 2026-12-12: the new style is good; latching buttons still old style; Run/Trigger/Advance should be one push-button style (Run with a light, labels below); Skillet, Colander and Whisk spacing uneven; cable readout to become a dropdown like programs; plan all three, then start; work through the night
- [x] R2a (feature, kit) External jack values, ABI 9: a kit::patchbay input can be driven from outside the engine (reads as patched); `Instrument::jack_out(k)` and `set_jack_external(inp, Option<f32>)`; WASM `inst_jack_out`, `inst_set_jack_external`, `inst_clear_jack_external`; Kettle implements them (deps: R1, U1) — Rust tests: an external value at an input acts as a cable carrying it and clearing restores the internal cable or normal; jack_out equals the engine's outputs; Kettle renders and parity unchanged — PatchBay ext values (NaN = none, manual PartialEq by bits); trait jack_out/set_jack_external; ABI 9 exports; Kettle + Engine::is_patched; tests: kit patchbay, kettle patchbay external trigger (0 V stops hits, 5 pulses give 5 hits), kettle-wasm exports
- [x] R2b (feature, kit) One worklet for several engines: a host processor with one WASM instance and one output per engine, commands and events addressed by engine, cross-engine cables applied once per block (each output's last value held at the input for the next block) (deps: R2a) — Playwright (audio, chromium): two Kettles in one host, a cable from engine 1's output to engine 2's input changes engine 2's sound; removing it restores it; per-engine events and debug read back independently — processor EngineCore + "kit-rack" RackProcessor; Synth.createIn/connect/disconnect; kit/audio/host.ts EngineHost; host-audio.spec (no cable rms < 1e-4, cable > 0.01, removed < 1e-4, run read back [1, 0])
- [x] R2c (feature) The rack on the shared host: Kettle slots in one worklet, cables dragged between slots' bays, drawn across the middle, kept in the rack's saved state (deps: R2b) — Playwright: drag a cable from slot 1 to slot 2, it is drawn and saved and survives a reload; removing it; same-slot cables unchanged — rack/cables.ts RackCables; kit PatchBayView onForeignDrop (a drag onto another bay's jack no longer patches the same id here); rack.cables.v1; one plug per input; rack-cables.spec 4 + rack-cables-audio.spec 1
- [x] R2 Cables between rack modules: one engine host for the rack's modules (one worklet, CV passed between engines each block), drawn across the middle (deps: R1, U1, R2a, R2b, R2c) — done through R2a–R2c
- [x] R3 Rack: MIDI in per slot (several of one instrument done in R3a), a floating keyboard aimed at a slot (deps: R1, U1) — a MIDI channel select per playable slot (off/all/1–16, rack.midi.v1), each Kettle slot its own NoteRouter; kit MidiInput.onMessage/onUnplug for pages that route; floating KeyboardStrip on the Keys slot (rack.keyboard.v1); rack-midi.spec 2 tests × 2 browsers
- [x] R4 Rack themes: panel and knob colours chosen per module or for the rack (the CSS variables of D-075) (deps: R1, U1) — rack/themes.ts: Black, Silver, Navy, Cream, Graphite as kit CSS variables set inline on each slot's panel and bay; a rack select and a per-slot select ("Rack theme" = follow the rack), rack.theme.v1; rack-theme.spec: rack/slot/reload behaviour, axe WCAG clean for every theme (D-086)

## Overnight plan (user request 2026-12-12, after U1)
- [x] L3 Push buttons in the desktop look: latching buttons and momentary buttons as round caps with the label below, a light only on latching ones; Kettle's Run/Trigger/Advance alike (deps: L2) — Run/Trigger/Advance one push style, only Run lit (kettle.spec)
- [x] L4 Patch bay cable list as a dropdown ("Cables: n"), status line for screen readers only, in the desktop look (deps: L2) — patch bay option menu; Kettle page and rack use it (kettle-patchbay.spec)
- [x] L5 Panels at the original's places: controls.json `layout` (panel size, bay start) and per-control `at` (mm), measured from the manuals' vector drawings; the kit panel draws them to scale; phones keep swipe pages (deps: L3) — kit panel draws `at` to scale; phones keep swipe pages (panel-layout.spec, D-077)
- [x] L6 Kettle, Skillet, Colander and Whisk measured and drawn at their places; the rack sized to fit four (deps: L5) — Kettle 42/44, Skillet 43, Colander 56, Whisk 45 placed; rack fits 3440 × 1392 (panel-layout.spec)
- [x] S0 Skillet PLAN and SPEC from the owner's manual (deps: V1) — docs/instruments/skillet/PLAN.md, spec/skillet/SPEC.md: 46 tasks, 34 UNVERIFIED rows
- [x] C0 Colander PLAN and SPEC from the owner's manual (deps: V1) — docs/instruments/colander/PLAN.md, spec/colander/SPEC.md: 35 tasks, 30 UNVERIFIED rows
- [x] W0 Whisk PLAN and SPEC from the owner's manual (deps: V1) — docs/instruments/whisk/PLAN.md, spec/whisk/SPEC.md: 37 tasks, 36 UNVERIFIED rows
- [x] L7 Kettle's Pink/White and Clock Scale placed in free panel space, no strip under the face (user request) (deps: L6) — Pink/White at (148.0, 40.5) mm, Clock Scale (small) at (18.6, 108.8) mm; no strip (panel-layout.spec, D-078)
- [x] N1 Merge the three plans into TASKS.md, shared kit work first (deps: S0, C0, W0) — one shared kit phase J (J1–J11) replaces the three phase-0 kit lists; C0.4, C0.5 (clock dividers), W0.6 (seed) stay; 97 instrument tasks queued
- [x] R3a Several of one instrument in the rack (user request): programs view without page-unique ids, any module in any number of slots (deps: R1) — programs view id suffix; no single-instance limit; keys follow the last slot touched (rack.spec, D-079)

## Shared kit for Skillet, Colander and Whisk — Phase J (feature; merged from the three plans' phase 0, N1)
- [x] J1 kit::gate and kit::law: Kettle's Schmitt gate (2.5 V / 1 V hysteresis, sub-sample edge time, optional minimum slope) and its panel value laws with the controls.json cross-check move into crates/kit; a Pulse generator (length in seconds, rate-independent); Kettle uses them (from S0.5, C0.1, W0.1, W0.2) (deps: N1) — Kettle renders and parity bit-identical; kit unit tests for edges, hysteresis and pulse length at 44.1/48/96 kHz — kit::gate (Gate, Pulse), kit::law with check_laws; Kettle on them
- [x] J2 kit::midiclock: 24-ppqn follower with START (first tick = downbeat), CONTINUE, STOP; ticks per step from a table, including non-integer counts (1/64 = 1.5, dotted 1/64 = 2.25) from a tempo estimate between ticks; analog clock at N PPQN; optional auto-switch to MIDI with a timeout; Kettle's SCALE moves onto it (from S0.4, C0.2, W0.1) (deps: N1) — Kettle's midi clock tests unchanged; scripted clocks at 60/120/240 BPM land every division within one sample — kit::midiclock; Kettle's MIDI clock on it (midi_clock tests unchanged); fractional ticks land within 1e-3 tick
- [x] J3 kit::mono: a held-note stack (16) with last/low/high priority, legato flag, return to the latest held note on release (from S0.5, C0.6) (deps: N1) — unit tests for each priority and release order — kit::mono MonoNotes (last/low/high, 16 held, legato)
- [x] J4 WASM ABI 8: MIDI channel messages to the engine (`midi_message(status, d1, d2)`: pitch bend, CC with 14-bit pairing helper, channel pressure, program change) and Song Position; processor.ts and midi.ts forward them on the set channel; render `midi` event takes 1–3 bytes (from S0.2, C0.6, W0.3) (deps: N1) — ABI tests in Rust and the worklet; Fivefold and Kettle parity green; a test engine sees a pitch-bend and a CC from a render file — ABI 8 inst_midi_message; kit::midicc (Cc14, bend, song_position); render `midi` with data (checked); midi.ts forwards CC/PC/pressure/bend/song position (cli.rs, input.spec, kit tests/data_blocks.rs toy engine)
- [x] J5 Patch format v3: named data blocks declared by the instrument (`Instrument::DATA`, `data_len`, `data`, `set_data`) for sequencer memory and engine state, in the Python, Rust and web patch models and the ABI; the render CLI and parity renderer apply them; v1/v2 patches still load (from S0.3, W0.3) (deps: J4) — round trips; wrong lengths and non-finite values refused; Fivefold and Kettle patches unchanged — DataBlock + Instrument::DATA/data/set_data; inst_data_* exports; v3 `data` in patch_model.py, render patch.rs, web patch.ts; render CLI and wasm_render apply them (test_j5_patch_data, kit tests/data_blocks.rs, kit-patch.spec)
- [x] J6 Panel buttons: momentary buttons as parameters (1 while held; several pointers at once; Space/Enter down/up; release on blur), cycling buttons with a light row, tri-state buttons (blinking third state), long-press second functions with a keyboard path (from S0.1, C0.7) (deps: L3) — Playwright desktop and phone: two pointers hold two buttons; keyboard paths; axe clean — ControlDef `button` {mode, touch_latch} and `hold`; panel paramButton/momentary/pressable; web/dev/kit.html test page; buttons.spec 22 pass chromium+webkit incl. phone and axe
- [x] J5a (feature, kit) Programs view saves and loads data blocks: save reads `getData` for every block into the patch, load calls `setData`; export/import keep them (deps: J5) — programs.spec round trip on a toy or the first instrument with data; Fivefold and Kettle programs unchanged — Program.data; store save/saveAs/export/import/persist carry it; ProgramsView opts.data (a DataHost the page owns: get/set), onLoad gets data, edited flag compares data (dataDiffer); programs-data.spec on the toy; Fivefold/Kettle programs specs unchanged
- [x] J7 kit/ui/leds.ts: rows of lights from indicator values (off, colours, steady or blinking; head and length bits), CSS-variable colours, optional click-to-toggle; Kettle's step lights move onto it (from S0.6, W0.5, C0.7) (deps: L5) — Kettle step-light tests unchanged; each light announces its state; a vitest table maps indicator codes — kit/ui/leds.ts LedRow (index/span/bits, announcements, onClick, at, CSS-variable colours); Kettle step lights on it; leds.spec (code table in Playwright, no vitest in the repo)
- [x] J8 Patch bay: a jack that takes no cable (MIDI IN on the original's bay), drawn with its light, refusing cables by drag and keyboard (from W0.6, C0.7) (deps: L4) — Playwright refusal by drag, tap and keyboard; Rust bay ignores it — JackDef `cable: false`: socket with light, bay.light(); refused by drag/tap/keyboard/program; patch models leave it out; Colander and Whisk MIDI In marked; nocable.spec, test_j8_nocable
- [x] J9 kit::quantize: scales as cent tables (equal and just), nearest-degree snapping with a root, ties to the lower note, unquantized pass-through (from C0.5, W0.4) (deps: N1) — property tests: always on the scale ±1e-4 V, idempotent, monotone, transpose = shift — kit::quantize Scale (cent tables, root, ties down); on-scale, idempotent, monotone, transpose tests
- [x] J10 dsp::ladder_bjt LadderConfig (LP onset, k at full, drive scale, HP window) as D-062 planned, plus the non-resonant HP option (resonance adds low end, not a peak at cutoff); Kettle passes its constants (from C0.3, Skillet S2 HP) (deps: N1) — Kettle ladder tests and renders bit-identical; a config with onset 0.7 self-oscillates from 0.7; HP option measured — dsp::ladder_bjt LadderConfig, HpResonance Window/Flat; default = D-062 exactly; flat HP −49 dB at 250 Hz r 0, −6.2 dB at 100 Hz r 1
- [x] J12 (feature, kit) Phase J follow-ups from the verifier (non-blocking): a midiclock test in samples at 60/120/240 BPM through `tick_period()` (worst measured 0.118 samples); a ladder_bjt test that onset 0.7 sustains at r 0.72 and decays at r 0.69; Kettle passes its D-062 constants through LadderConfig explicitly (deps: J2, J10) — tests pass; Kettle renders bit-identical — midiclock step times within 1 sample at 60/120/240 BPM; ladder onset 0.7 decays at 0.69, sustains at 0.72; Kettle passes LadderConfig::default() explicitly
- [ ] J13 (feature) When the first engine reads MIDI messages, data blocks or a no-cable jack (S2.6, C-phase engine): a render-file test that a bend/CC reaches `midi_message`; its realtime_alloc test drives `midi_message`, `set_data` and `data`; its Rust bay ignores the `cable: false` jack (deps: S2.6) — tests pass — progress: Skillet's render test sends a bend through `midi_message` and its realtime_alloc test drives it; data blocks wait for S3.1, no Skillet jack is `cable: false`
- [x] J11 Phase J verifier sign-off, feature mode (deps: J1, J2, J3, J4, J5, J6, J7, J8, J9, J10) — verifier PASS logged — verifier FAIL (J1 scope, kit naming) fixed in 32a97e2; re-run PASS

## Skillet — Phase S0 (docs/instruments/skillet/PLAN.md §4)
- [x] S0.0 Review and approve the Skillet plan (docs/instruments/skillet/PLAN.md) [HUMAN] (deps: S0) — user asked to plan and start, 2026-12-12

## Skillet — Phase S1 (docs/instruments/skillet/PLAN.md §4)
- [x] S1.1 (model) spec/skillet/SPEC.md from the manual and one review, sources.md rows, §5 UNVERIFIED list with provisional values (deps: S0.0) — written with the plan, 2026-12-12; 34 UNVERIFIED rows
- [x] S1.2 (model) DECISIONS entry for the voice UNVERIFIED rows 1–20 of SPEC §5 (VCO, LFO, noise, mixer, cutoff and resonance laws, HP derivation, drive, mod depths, EG tapers and curves, VCA, volume and output, glide, accent): measured or derived numbers where any exist (e.g. the LFO law against [SM p.50]), options considered, choice (deps: S1.1) — entry present; every row 1–20 names it — D-083: rows 1–20 adopted with reasons; LFO law derived against [SM p.50] (centre 5.92 Hz, ±5 V gives 0.185/189 Hz vs 0.18/190); HP tap mix derived; SPEC §5 rows name D-083
- [x] S1.3 (model) DECISIONS entry for the sequencer, jack and MIDI UNVERIFIED rows 21–34 (VC MIX, thresholds, tempo law, initial division and end step, swing scale, ratchet gates, playback order, ASSIGN pulses, random, transpose reference, note priority, CC 64/5) (deps: S1.1) — entry present; every row 21–34 names it — D-084: rows 21–34 adopted; swing scale reconciles p.20 and p.29 (on-beat share 0.5 + 0.5a, p.21's 66 % = a +0.32); SPEC §5 rows name D-084
- [x] S1.4 (model) controls.json engine form (after V1's panel-position work lands): drop `preview`; value curves, units and scopes for every control from SPEC/§5; momentary buttons (S0.1); hidden live parameters for the shifted functions (swing amount, swing interval, clock division, live ratchet, octave); jack ranges, units and normals from SPEC §3; setup values as settings; run gen_patch for skillet (deps: S1.2, S1.3, J6, J5) — controls lint and the generated-files test pass for skillet; preview schema test still passes for colander and whisk — engine form: 48 controls (14 knob laws citing D-083/D-084, 19 momentary buttons (20 after S1.6: run_stop is a momentary button too), 5 shifted live controls in a "shifted" strip, octave D-087), 32 jacks with ranges/units/normals; sources.md ID table (SM, SS); Skillet in INSTRUMENTS with engine=False (ENGINES for WASM/renders/fuzz), crates/skillet with params.rs; kit Kind::Button; setup pages become engine settings in S2.6/S3 (noted in controls.json); test_s14_skillet_controls.py
- [x] S1.5 (model) tests/python/test_s1_controls.py: every jack range and normal matches SPEC §3, every UNVERIFIED value in controls.json cites its DECISIONS entry, sources resolve to sources.md (deps: S1.4) — tests pass — tests/python/test_s1_controls.py: the 32 jacks of SPEC §3 by name and direction, ranges parsed from the table, the four normals; UNVERIFIED controls cite a decision SPEC §5 names; sources resolve
- [x] S1.6 Phase S1 verifier sign-off, hardware mode (deps: S1.2, S1.3, S1.4, S1.5) — verifier PASS logged — FAIL then PASS: run_stop was latching (blocking), now a momentary button; fixed too: VCO MOD in / MULT ranges UNVERIFIED (D-090, §5 row 36), stricter jack-range test, D-083 row 18 wording, swing_interval note. Readout curves for squared/audio tapers → V3

## Skillet — Phase S2 (docs/instruments/skillet/PLAN.md §4)
- [x] S2.1 (model) dsp::ladder_bjt HP variant for this original (SPEC §1.5, §5 row 12), an option beside Kettle's HP (deps: S1.2) — at resonance 0: HP slope 24±1.5 dB/oct and no peak > 1 dB; response at fc/4 rises with resonance by ≥ 6 dB at full; peak at the cutoff with resonance; at minimum cutoff flat ±1 dB from 50 Hz to 10 kHz; LP self-oscillates from 0.8 of the travel with THD < 3 %; Kettle's ladder tests and renders unchanged; fuzz-stable — dsp::ladder_bjt HpResonance::InputTaps (x − 4y1 + 6y2 − 4y3 + y4 with the LP law): r 0 slope 23.5 dB/oct, no peak (−0.17 dB); fc/4 +49 dB from r 0 to 1; +12 dB peak at fc at r 0.6; flat ±1 dB 100 Hz–10 kHz at 20 Hz cutoff (50 Hz is −2.58 dB by the 4-pole law, D-088); stable; LP and Kettle's default unchanged
- [x] S2.2 (model) VCO: saw/pulse on dsp::blosc, PWM 2–98 % knob and modulation to 0/100 % (silent), 1 V/oct with KB 0 V = C4, FREQUENCY span, linear FM (deps: S1.2) — tracking < 5 cents over 6 octaves at slop 0; ±5 V at the jack gives 8 Hz and 8 kHz ±3 %; FM depth 0 exact; PW 0 % and 100 % silent; aliasing below −60 dBFS at 4 kHz saw at 48 kHz (2x as the engine runs it) — crates/skillet/src/vco.rs on dsp::blosc::VoiceOsc, ±5 V saw/pulse: tracking ±0.01 cent −3..+3 V; ±5 V = 8.18 Hz / 8.37 kHz (D-089: the manual's rounded 8 Hz–8 kHz within 5 %); FM 0 exact, not through zero; duty within 1 %, 0/100 % a fixed level; 4 kHz saw at 2x worst non-harmonic −134 dB
- [x] S2.3 (model) LFO (triangle/square, rate law of §5 row 6, 600 Hz ceiling, band-limited square), white noise, MIX crossfade with MIX CV and AC coupling, VC mixer (MIX 1 0 V / MIX 2 +5 V normals) and mult (deps: S1.2) — knob ends 0.1 and 350 Hz ±10 %; CV ±5 V at centre gives 0.18 and 190 Hz ±10 %; square alias < −60 dBFS at 300 Hz; noise flat ±1 dB 50 Hz–10 kHz; VC MIX unpatched 0..+5 V linear ±1 % — crates/skillet/src/modsrc.rs: LFO 0.100–350.0 Hz on the knob, 0.185–189.3 Hz for ±5 V at centre, 600 Hz ceiling, square high while the triangle rises, 300 Hz square alias −87.9 dB; noise 1.7 V RMS flat ±1 dB 50 Hz–10 kHz; MIX/VC MIX linear crossfades, VC MIX unpatched 0..5 V within 1 %; 5 Hz AC coupling
- [x] S2.4 (model) EG and VCA: attack 1.25 ms–3 s and decay 1.25 ms–7 s on the §5 taper; SUSTAIN ON (ASR, legato, no retrigger on overlapping notes) and OFF (AD, decay at attack end or release, retrigger); EG 0..+7.5 V; VCA ON/EG with VCA CV ranges; VOLUME (deps: S1.2) — tools/measure_env on EG traces: range ends within ±10 %; legato/retrigger cases as engine tests; VCA CV 0..+8 V in EG mode and ±5 V in ON mode per §5 row 17 — crates/skillet/src/eg.rs: attack 1.26 ms / 3.015 s, decay (to −40 dB) 1.25 ms / 6.998 s at the knob ends, exponential taper; ON holds, legato without retrigger, retrigger from the current level; OFF decays at the attack's end or the gate's fall, retriggers; VCA 1 at 7.5 V, CV 1/7.5 per V, ON ±5 V, clamp 1.1; VOLUME −40 dB at 10 %. Measured in Rust on the EG directly; renders through measure_env are S2.7
- [x] S2.5 (model) Modulation routing and performance: VCO MOD source/amount/dest with the VCO MOD jack normal to the EG; VCF MOD source/amount/polarity; glide (RC lag, knob time, per-step flag input); accent (VCF + VCA, §5 row 20) (deps: S2.2, S2.3, S2.4) — polarity − lowers the cutoff by the EG; glide time within ±10 % of §5; glide off gives an exact step; accent raises the peak by the decided amount; mod amount 0 gives exactly no modulation — crates/skillet/src/mods.rs: VCO MOD squared taper (1 oct/V or 0.1 duty/V at full), VCF MOD linear with polarity (− gives −7.5 V from the EG at full), amount 0 exact; glide RC τ 1.01 ms / 54.8 ms / 3.013 s, off is an exact step; accent +1 V cutoff and ×1.4 gain through 2 ms. The jack normal (VCO MOD ← EG) is wired in S2.6
- [x] S2.6 (model) crates/skillet engine + kit::Instrument + crates/skillet-wasm: voice wiring at 2x/4x as Kettle, live play from notes through kit::mono, KB/GATE/EG signals, MIDI note map (0 = −5 V, 120 = +5 V, 121–127 fold), pitch bend ±1 oct with RPN 0..12, tools/instruments.py entry, fuzz settings, parity cases (deps: S2.1, S2.5, J4, J1, J3) — render CLI plays a note; allocation guard green; WASM real-time factor ≥ 10; fuzz clean; native = WASM — crates/skillet/src/engine.rs (voice at 4x/2x/1x, last-note mono, GATE jack OR-ed, MIDI note map with the 121–127 fold, bend ±1 oct and RPN 0, all-notes-off; voice jacks wired with the MIX 2 = +5 V and VCO MOD ← EG normals; sequencer jacks take cables and wait for S3/S4), jacks.rs, map.rs (laws checked against controls.json and the modules; kit check_laws skips identity laws), crates/skillet-wasm (107 kB, RTF 22.5 in Node, test_s2_wasm_rtf), render CLI note + bend test, parity 2 cases max diff 0.0, fuzz 150 cases 0 failures (fuzz sets momentary buttons as controls; actions are scope "action"), allocation guard 0 at 48/96/192 kHz; indicators gate, kb_v, eg_v; settings: midi_channel (the setup pages come with S3.10)
- [ ] S2.7 (model) Render-level measurements and headroom: EG and glide ends on renders; LP self-oscillation pitch follows the cutoff; worst-case patch (pulse 2 %, MIX at noise, full resonance, EG +7.5 oct to cutoff, accent) set so no patch clips (deps: S2.6) — ends within ±10 %; peak ≤ 1.0 over 500 random patches with notes
- [ ] S2.8 Phase S2 verifier sign-off, hardware mode (deps: S2.6, S2.7) — verifier PASS logged

## Skillet — Phase S3 (docs/instruments/skillet/PLAN.md §4)
- [ ] S3.1 (model) Pattern model and memory in crates/skillet: 32 steps (note V, gate 1–8/8 with 8 = tie, accent, rest, glide, ratchet 1–4), end step, clock division, swing amount and interval; 8 × 8 locations; initialize (−1 V, 50 %, end per §5 row 27), restore, set-end fill rule (edited steps restored), rotate left/right; playback order forward/reverse/pendulum/random (seeded); exposed as a data block (S0.3) (deps: S2.6, J5, S1.3) — unit tests citing [SM p.41][SM p.44][SM p.45]; no allocation
- [ ] S3.2 (feature, kit) kit::stepseq timing extensions: per-step length from swing (amount and an interval independent of the step; a step crossing a swing boundary finishes at the other rate), ratchet sub-hits 1–4, gate-off times from gate length, ties without gate-off; sub-sample times (deps: S0.0, S1.3) — the manual's example (step 1/8, swing interval 1/8T, 66 %) reproduced within ±1 sample; −100 % plays only off-beats and +100 % only on-beats; ratchet 2 hits at half the step; Kettle's stepseq tests unchanged
- [ ] S3.3 (model) Internal clock and MIDI clock: TEMPO 20–300 BPM (§5 row 24), 24 divisions, swing applied; MIDI clock through kit::midiclock with TEMPO as divider; START from step 1, STOP on the last step, CONTINUE on the next step; follow-clock and follow-start/stop settings; RUN/STOP restarts the internal clock after MIDI stops (deps: S3.1, S3.2, J2) — scripted 24-ppqn clocks: steps on the expected ticks for all 24 divisions; internal steps on the grid ±1 sample at 20, 120 and 300 BPM
- [ ] S3.4 (model) TEMPO jack: CV, Single Clock Advance (1 V/ms slope rule, ratchets follow the clock), Analog Clock at the setup PPQN, Step Address CV; ±5 V or 0..5 V range; priority analog > MIDI > internal; pre-arm (KB + STEP + RUN/STOP) (deps: S3.3, J1, J3) — engine tests per mode; a slow ramp does not clock; priority cases; step address hits each step's voltage band
- [ ] S3.5 (model) Transport and performance: RUN/STOP pause and resume from the next step, RESET, HOLD; RUN/STOP, RESET and HOLD jacks (3.2 V, level semantics, last action wins, a clock on RUN/STOP steps); live accent, mute and ratchet; live transpose from keys and MIDI (reference §5 row 32, effective on key press); delay pattern change and load saved timing (deps: S3.3) — engine tests citing [SM p.29][SM p.30][SM p.38][SM p.57]
- [ ] S3.6 (model) KB mode: octave buttons (8 octaves, octave n low C = n − 5 V), live play with the sequencer stopped, SHIFT + REC step-write (notes and rests advance, tie by legato, gate length carried from the previous step, accent/rest/glide/ratchet on the blinking step), SHIFT + step select (stopped: the note sounds), pages, SET END, RUN/STOP exits (deps: S3.1, S3.5, J6) — the KB-mode tutorial [SM p.25–28] replayed as button/knob events gives the 8-step pattern it describes (notes, gates, tie 2→3, glide on 3, rest 5, ratchet 2 on 6, tie 7→8, gate 4/8 on 8)
- [ ] S3.7 (model) STEP mode: step buttons toggle rests, page buttons with LED chasing, SET END + step, KB/STEP rotate, SHIFT + step edit while running or stopped (note from keys, gate, accent, rest, glide, ratchet) (deps: S3.6) — the STEP-mode tutorial [SM p.33–36] replayed gives its pattern (end 8, rests 5 and 8, G on step 2 tied, glide on 3, accents 1/4/7, ratchet 2 on 6) and three KB presses rotate the rests
- [ ] S3.8 (model + feature) Pattern and bank select (PATTERN, SHIFT + PATTERN, step buttons, arrows), save (SHIFT + RUN/STOP held 1 s, destination, confirm/cancel), restore, initialize, save modes manual/auto/write-protect; shifted knob functions (TEMPO: gate length while editing, swing with SHIFT, division with KB/STEP; GLIDE: glide flag while editing, ratchet with SHIFT, swing interval with KB/STEP) without chase, DECISIONS entry (browser translation) (deps: S3.6, S3.7) — engine tests per combination citing the manual page; Playwright: SHIFT held turns the TEMPO knob widget into swing and back
- [ ] S3.9 (model) MIDI in: notes play, transpose or enter steps by state; velocity ≥ 96 sets accent while editing; program change 1–64 selects patterns and 71–86 the ASSIGN mode; CC 5, 64, 65 (§5 row 34); channel pressure and CC 1/2/4/7 kept for ASSIGN; MIDI LED indicator (deps: S3.6, S3.7) — engine tests per message; Playwright through the fake MIDI input: program change 3 selects pattern 3
- [ ] S3.10 (feature) Setup as settings: ASSIGN source, MIDI channel, TEMPO jack mode, clock in/out PPQN, save mode and the seven on/off options with the manual's defaults [SM p.62]; settings sheet form; within MAX_SETTINGS (deps: S3.4, S3.9) — settings round trip; defaults match SPEC §2.5; render `--setting` accepts each with strict ranges
- [ ] S3.11 Phase S3 verifier sign-off (hardware mode for S3.1, S3.3–S3.9; feature mode for S3.2, S3.10) (deps: S3.1–S3.10) — verifier PASS logged

## Skillet — Phase S4 (docs/instruments/skillet/PLAN.md §4)
- [ ] S4.1 (model) 18 × 14 jacks through kit::patchbay in controls.json order: ranges and scaling from SPEC §3, the four normals, GATE input combined per §5 row 22, KB/GATE/EG/VCA/VCF/VCO/LFO/NOISE/VC MIX/MULT outputs (deps: S2.6, S3.5) — every normal reproduced unpatched and broken when patched; each input's ±5 V (or stated range) spans what SPEC §3 says (engine tests)
- [ ] S4.2 (model) ASSIGN output, 16 sources: accent pulse, clocks at the clock-out PPQN, /2, /4, step ramp/saw/triangle over the pattern length, step random (seeded), step-1 trigger, MIDI velocity/pressure/bend/CC 1/2/4/7 as ±5 V; Accent Out CV Only (deps: S4.1, S3.9) — engine tests per source citing [SM p.53]
- [ ] S4.3 (feature, kit) Dummy plug: kit::patchbay input plugged with no source reads 0 V; patch format `cables` value "none" for it (Python, Rust, web models); patchbay.ts lets a plug be dropped without a source (deps: J5) — round trip; Kettle patches unchanged; Playwright drop and remove of a dummy plug
- [ ] S4.4 (model) The manual's patch recipes as engine tests: VCF → EXT. AUDIO in HP with RESONANCE 0 resonates and self-oscillates as MIX rises [SM p.15]; LP, RESONANCE and MIX full, dummy plug in EXT. AUDIO, KB → CUTOFF plays a sine that follows the keys (§5 row 10) [SM p.15]; PULSE → EXT. AUDIO with SAW selected blends both [SM p.12]; VC MIX as a 0..+5 V source [SM p.52] (deps: S4.1, S4.3) — each recipe's stated behaviour measured; one-sample cable delay effect on the feedback recipes recorded
- [ ] S4.5 (feature) Skillet's bay on the page and in the rack: the 8 × 4 grid in the original's order, inverted output legends, circled gate inputs, cables and dummy plugs saved in programs (deps: S4.1, S4.3, S5.1) — Playwright desktop and phone; patch round trip
- [ ] S4.6 Phase S4 verifier sign-off (hardware mode for S4.1, S4.2, S4.4; feature mode for S4.3, S4.5) (deps: S4.1–S4.5) — verifier PASS logged

## Skillet — Phase S5 (docs/instruments/skillet/PLAN.md §4)
- [ ] S5.1 (feature) /skillet/ page: panel with momentary buttons, LEDs through kit/ui/leds.ts (8 tri-colour OCTAVE / LOCATION, 8 step, tempo, MIDI) from indicators, computer keys on the 13-key layout, lander entry, playable rack module, settings (S3.10, slop) (deps: J7, S3.8, S3.10, K0.3) — generic UI specs green for Skillet; Playwright: SHIFT + REC then keys record steps and the step LEDs follow; MIDI clock through the fake input moves the LEDs; the rack plays Skillet beside Kettle
- [ ] S5.2 (feature) Pattern memory persistence: the 64 locations kept in localStorage and restored at load, export/import of the whole memory as a file; a program carries the active pattern and its timing (data block); DECISIONS entry (deps: S5.1, S3.8) — Playwright: save to bank 2 pattern 5, reload, select it, same steps; bad files refused
- [ ] S5.3 (feature, extended) Step view: optional 32-step grid (note, gate, accent, rest, glide, ratchet), editable, mirroring the engine's pattern; behind the Extended setting (deps: S5.2) — Playwright: an edit in the grid changes the render-relevant data block; axe clean; 44 px targets on phones
- [ ] S5.4 (feature) Factory bank: 12 programs including the nine patch sheets of [SM p.65–67] (re-created from the drawings under our own names) and pattern demos for bass, percussion and the HP resonance patch (deps: S5.2, S4.5) — listening page renders them; no clipping; loudness within ±3 LU of the median
- [ ] S5.5 Listening session: Skillet programs, filter LP/HP sweeps, accent and glide, the sequencer [HUMAN] (deps: S5.4) — user notes in PROGRESS. How: open /skillet/listen/ (or locally `npm --prefix web run dev`, then http://localhost:5173/skillet/listen/); play each render and press Play live; then on /skillet/ load the sequencer bass program, press Start audio and RUN/STOP, turn CUTOFF and RESONANCE, flip VCF MODE. Tell Claude what sounds wrong or right
- [ ] S5.6 (feature, extended, optional) Web MIDI out of KB/GATE as notes through the kit's NoteOut (the original has no MIDI out [SS]) (deps: S5.1) — Playwright with a mock MIDI output
- [ ] S5.7 Skillet verifier sign-off (deps: S5.1, S5.2, S5.4, S4.6, S3.11) — verifier PASS logged

## Colander — Phase C0 (docs/instruments/colander/PLAN.md §4)
- [x] C0.0 Review and approve the Colander plan (docs/instruments/colander/PLAN.md) [HUMAN] (deps: C0) — user asked to plan all three and start, 2026-12-12
- [ ] C0.4 (feature) Envelope options: gate hold (attack, hold at peak, decay on release), attack lockout (edges ignored during attack), held state (attack then hold until released), in dsp::decay_env or a sibling dsp::ad_env (deps: C0.0) — Kettle envelope tests and renders bit-identical; unit tests for each option, including a gate that ends during the attack
- [ ] C0.5 (feature) kit::clockdiv: K dividers 1..16 of a pulse stream with reset and OR/XOR merge per target (the quantizer is J9) (deps: N1) — unit tests: /2 and /3 under OR advance on pulses 0, 2, 3, 4, 6; under XOR on 2, 3, 4 (not 0, 6)
- [ ] C0.8 Phase C0 verifier sign-off, feature mode (deps: C0.4, C0.5, J9, J11) — verifier PASS logged

## Colander — Phase C1 (docs/instruments/colander/PLAN.md §4)
- [ ] C1.1 (model) spec/colander/controls.json to an engine table: value laws from SPEC §1–§2 (and the §5 provisional values), QUANTIZE / SEQ OCT / EG / ASSIGN / rhythm SEQ buttons as stored stepped controls (feature decision: programs keep them), jacks with ranges and normals, "preview" removed; gen_patch writes crates/colander/src/params.rs, the init patch and the web table (deps: J1, L6) — controls lint passes for colander; test_c1_controls: every jack range and normal equals SPEC §3; gen_patch --check clean
- [ ] C1.2 (model) DECISIONS entries for SPEC §5 rows 1–10 and 30 (pitch, subs, PWM, quantizer, tolerances), each with the provisional value and the reason (deps: C1.1) — every row cites its entry; SPEC §5 "Settled in" column filled
- [ ] C1.3 (model) DECISIONS entries for SPEC §5 rows 11–29 (mixer, ladder, envelopes, VCA, output, clock, rhythm, triggers, gates, MIDI) (deps: C1.1) — as C1.2
- [ ] C1.4 Phase C1 verifier sign-off, hardware mode (deps: C1.1, C1.2, C1.3) — verifier PASS logged

## Colander — Phase C2 (docs/instruments/colander/PLAN.md §4)
- [ ] C2.1 (model) dsp::saw_vco on dsp::blosc: saw and pulse at ±5 V, PW 1..99 % over −5..+5 V, exact 1 V/oct (deps: C1.2) — tracking < 5 cents over C2..C9 at slop 0; duty 1 % and 99 % ±0.5 % at ∓5 V; alias of a 4 kHz saw at 48 kHz 4x below −60 dBFS
- [ ] C2.2 (model) dsp::subdiv: divide-by-N (1..16) of a VCO's phase, phase-locked, band-limited saw and pulse sharing the VCO's PW, new N at the reload (deps: C2.1) — for N = 1..16 the sub's period is exactly N VCO periods (no drift over 10 s); a divisor change lands at the sub-cycle boundary; alias of /1 at 4 kHz below −60 dBFS
- [ ] C2.3 (model) Oscillator section: WAVE modes (square / PWM-from-SUB-1 / saw on VCO and subs), PWM inputs and normal, sub divisor from knob + SUB input + sequencer step (deps: C2.2) — unit tests per SPEC §1 and the D-entries: each WAVE mode's three waveforms; a patched PWM input breaks the normal; ±5 V at the SUB input reaches /1 and /16 from the knob centre
- [ ] C2.4 (model) Pitch path: VCO FREQ law, kit::quantize with the four scales, SEQ OCT step span, MIDI transpose slot, fine tune, the 10 kHz internal ceiling, CV inputs after it, VCO 1 input normalled to VCO 2 (deps: C2.1, C0.5, J9, C1.2) — knob ends C4 and C8 within 1 cent; every quantize mode gives its scale within 1 cent over C4..C8; ±1/±2/±5 octave step spans; the internal path stops at 10 kHz, the CV input passes it
- [ ] C2.5 (model) Mixer and filter: six linear levels into the saturating sum, ladder LP with Colander's LadderConfig, CUTOFF law and input, VCF EG amount (deps: J10, C1.3) — slope 24 ± 1.5 dB/oct; self-oscillation from the D-entry point, a sine within 3 % of the cutoff (THD < 3 %); CUTOFF input 1 V/oct within 2 %; 400 random settings bounded
- [ ] C2.6 (model) Envelopes and VCA: two AD envelopes with attack lockout, gate hold and Held; VCA from EG + VCA input; VOLUME after the VCA to both outputs (deps: C0.4, C1.3) — attack 1 ms/10 s and decay 5 ms/10 s ends within ±10 % (tools/measure_env.py); a trigger during attack is ignored; Held holds both EGs at peak
- [ ] C2.7 (model) crates/colander engine + kit::Instrument + crates/colander-wasm; register in tools/instruments.py, render CLI, fuzz and parity (deps: C2.3, C2.4, C2.5, C2.6, C1.1) — render CLI renders a held note; allocation guard green; fuzz 1,000 cases clean; WASM real-time factor ≥ 8 (six oscillators, ladder at 4x)
- [ ] C2.8 (model) Render-level measurements: sub ratios f/N on renders for N = 1..16 on both VCOs, envelope range ends, the output peak with all six sources at full (deps: C2.7) — ratios within 0.1 cent; envelope ends within ±10 %; peak ≤ 1.0 over 500 random patches
- [ ] C2.9 Phase C2 verifier sign-off, hardware mode (deps: C2.8) — verifier PASS logged

## Colander — Phase C3 (docs/instruments/colander/PLAN.md §4)
- [ ] C3.1 (model) Clock: TEMPO 0.333..50 Hz, CLOCK input edges override it, MIDI clock (6 ticks per pulse, kit::midiclock) overrides both; CLOCK out only while playing (deps: C2.7, J2) — pulses on the grid ±1 sample at 20 and 3000 BPM; source priority tests; no CLOCK out while stopped
- [ ] C3.2 (model) Rhythm generators: four kit::clockdiv dividers (knob + RHYTHM input), SEQ 1 / SEQ 2 assignment, OR/XOR logic, reset to the downbeat (deps: C3.1, C0.5, J9) — the generators /2, /3, /5, /7 on one sequencer repeat after exactly 210 pulses; XOR per the D-entry; RHYTHM input ±5 V from the knob centre reaches /1 and /16
- [ ] C3.3 (model) Sequencers: two StepSeq<4> on the rhythm pulses, STEP knobs through SEQ OCT and QUANTIZE, ASSIGN OSC / SUB 1 / SUB 2, SEQ and SEQ CLK outputs (with the hold modes), step indicators (deps: C3.2, C2.4) — scripted patterns give the expected pitch per step; a SUB-assigned step changes the divisor by the D-entry amount; SEQ outputs ±1/±2/±5 V and ±5 V when decoupled
- [ ] C3.4 (model) Transport and triggers: PLAY button and jack, RESET trigger and gate hold (NEXT while held), NEXT, TRIGGER button by EG mode, EG off/on/Held, the trigger merge into both EGs, TRIGGER out 1 ms (deps: C3.3, C2.6) — engine tests for each sentence of SPEC §2 Transport; Held ignores TRIGGER (1.1.0); TRIGGER out pulse 5 V 1 ms
- [ ] C3.5 (feature) MIDI: notes (stopped: both VCOs from C4, gate the EGs, kit::notes priority; running: transpose), the CC table (14-bit VCO frequencies, SUB FREQ bands, EG times, CC 113, CC 91), START/STOP/CONTINUE, channel and transport settings (deps: C3.4, J3, J4) — engine tests per SPEC §4 (CC 103 value 0 → /16, 127 → /1; CC 4/36 at 16383 → +2.5 oct); a scripted 24-ppqn clock steps on the expected ticks
- [ ] C3.6 Phase C3 verifier sign-off (deps: C3.1, C3.2, C3.3, C3.4, C3.5) — verifier PASS logged

## Colander — Phase C4 (docs/instruments/colander/PLAN.md §4)
- [ ] C4.1 (feature) Colander jacks on kit::patchbay (17 in × 15 out): normals (VCO 2 ← VCO 1 input, PWM ← SUB 1 saw in WAVE middle, CLOCK ← internal), the scalings of SPEC §3 and the D-entries, gate inputs through kit::gate, MIDI IN as a no-cable jack (deps: C3.4) — every normal reproduced unpatched and broken by a 0 V cable; each input moves its target by the stated amount; allocation guard covers set_cable
- [ ] C4.2 (feature) The bay on the Colander page: the 8 × 4 grid at the original's positions, cables in the patch (format v2), the MIDI IN light (deps: C4.1, C5.1, J6, J7, J8) — Playwright desktop and phone; patch round trip with cables
- [ ] C4.3 Phase C4 verifier sign-off (deps: C4.1, C4.2) — verifier PASS logged

## Colander — Phase C5 (docs/instruments/colander/PLAN.md §4)
- [ ] C5.1 (feature) /colander/ page: panel in the desktop look at the original's places, step lights, QUANTIZE and SEQ OCT LED rows, ASSIGN and rhythm SEQ lights, EG tri-state, PLAY light, long-press functions; lander entry; playable in a rack slot; Settings: MIDI channel, transport, note priority, rhythm logic, fine tune (deps: C3.5, J6, J7, J8, K0.3) — generic UI specs green for Colander; Playwright: fake-MIDI start + clock moves the step lights; long-press QUANTIZE decouples the SEQ outputs (debug hook)
- [ ] C5.2 (feature) 12 factory programs with our own names: chords from sub ratios, polyrhythm riffs, a filter-ping kick, drones, PWM pads, just-intonation chords (deps: C5.1, C4.2) — listening page renders them; no clipping; loudness within ±3 LU of the median
- [ ] C5.3 Listening session: Colander programs, sub chords in each quantize mode, filter chirp and self-oscillation [HUMAN] (deps: C5.2) — user notes in PROGRESS; open /colander/listen/ (Pages or `npm --prefix web run dev`), play each render and live; on /colander/ load a program, Start audio, PLAY, turn the SUB FREQ and RHYTHM knobs and CUTOFF/RESONANCE
- [ ] C5.4 Colander verifier sign-off (deps: C5.1, C5.2, C4.3, C3.6) — verifier PASS logged

## Whisk — Phase W0 (docs/instruments/whisk/PLAN.md §4)
- [x] W0.0 Review and approve the Whisk plan (docs/instruments/whisk/PLAN.md): name, scope, browser translations [HUMAN] (deps: V1) — user asked to plan all three and start, 2026-12-12
- [ ] W0.6 (feature) The seed setting: a kit settings helper for a seed field with a "New seed" button; the engine's random streams start from it (deps: N1) — Playwright: the seed persists and Reset restores it; two renders with one seed are identical
- [ ] W0.7 Phase W0 verifier sign-off, feature mode (deps: W0.6, J8, J11) — verifier PASS logged

## Whisk — Phase W1 (docs/instruments/whisk/PLAN.md §4)
- [ ] W1.1 DECISIONS entry for the voice unknowns of SPEC §5 rows 1–21 (ranges, depths, laws, wavefolder and filter models, envelope curve, trigger-mix law, output level), each with options, the manual facts it must meet and the choice (model) (deps: W0.0) — every row 1–21 points at the entry; SPEC §5 updated with the entry number
- [ ] W1.2 DECISIONS entry for the sequencer, clock and MIDI unknowns of SPEC §5 rows 22–36 (thresholds, tempo, pulse widths, random distribution, CORRUPT law, read/write order, BIT FLIP sampling, held CV, CV RANGE law, scale note sets, unipolar map, chained length, buffer contents, MIDI division table, transpose reference) (model) (deps: W0.0) — every row 22–36 points at the entry
- [ ] W1.3 spec/whisk/controls.json from preview to engine form: value laws and units from W1.1/W1.2, resolution, scope, jacks with ranges, normals and the data kind; `preview` removed; gen_patch for whisk; register whisk in tools/instruments.py (model) (deps: W1.1, W1.2, J1, W0.6, J8) — controls lint passes for whisk; gen_patch outputs current; the panel positions added after V1 are kept unchanged
- [ ] W1.4 Phase W1 verifier sign-off, hardware mode (deps: W1.3) — verifier PASS logged

## Whisk — Phase W2 (docs/instruments/whisk/PLAN.md §4)
- [ ] W2.1 dsp::tzfm sine VCO with thru-zero linear FM, and the triangle MOD VCO on dsp::blosc with reset-while-high sync (model) (deps: W1.1) — VCO 1 V/oct tracking < 5 cents over 6 oct at slop 0; knob ends within ±5 % of 20 Hz/5 kHz and the D-entry MOD VCO ends; with TZFM at every depth the carrier's fundamental stays within 1 cent of the unmodulated pitch (FM ratio 1:1 and 2:1); FM depth 0 exact; alias < −60 dBFS for a 5 kHz carrier at the maximum index at 48 kHz
- [ ] W2.2 dsp::ringmod, dsp::tilt noise and the saturating mixer (model) (deps: W1.1) — ring of two sines: carriers suppressed > 40 dB, sum and difference present; noise tone slopes at the knob ends and noon within ±0.5 dB/oct of the D-entry (Welch PSD, 50 Hz–10 kHz); a 5 V sine at noon passes at unity ±0.1 dB with THD < 1 %; THD rises monotonically above noon; mixer output bounded by the D-entry limit
- [ ] W2.3 dsp::wavefold: smooth folder with BIAS, ADAA plus oversampling (model) (deps: W1.1) — FOLD 0 and BIAS 0: THD < 1 %; harmonic count rises monotonically with FOLD; BIAS 0: even harmonics < −60 dB; BIAS ≠ 0: even harmonics > −40 dB; transfer curve C1-continuous (no breakpoints: second difference bounded); alias < −60 dBFS for a 1 kHz sine at full fold at 48 kHz; fuzz-stable
- [ ] W2.4 dsp::svf2: 2-pole state-variable LP/BP with morph (model) (deps: W1.1) — LP slope 12 ± 1 dB/oct, BP skirts 6 ± 1 dB/oct; LP DC gain independent of RESONANCE within 0.5 dB; at maximum resonance the impulse response decays (no self-oscillation) and the peak height matches the D-entry Q ±10 %; cutoff ends 20 Hz/20 kHz ±10 %; FILTER MODE at noon = the mean of LP and BP; stable under audio-rate cutoff modulation (fuzz)
- [ ] W2.5 Envelopes, trigger mix, VCAs and BLEND: dsp::decay_env options (zero attack, no velocity-decay scaling; Kettle unchanged), linear VCA variant, BLEND crossfade (model) (deps: W1.1) — decay times at the knob ends within ±10 % of the D-entry (10 ms, > 5 s); attack < 1 sample; EG TRIG MIX velocities at CCW/noon/CW and for coincident triggers per D-entry; VCA at 8 V = unity ±0.1 dB, 0 V silent (< −90 dB); Kettle decay_env tests unchanged
- [ ] W2.6 crates/whisk engine, kit::Instrument, WASM crate, ORDER routing, U MIX, output stage, render and parity entries (model) (deps: W2.1, W2.2, W2.3, W2.4, W2.5, W1.3) — render CLI: the initialized panel (p.12) plus TRIGGER gives a decaying sine; ORDER engine tests (each routing reproduces the SPEC §1 signal order); allocation guard green; WASM real-time factor ≥ 10; native = WASM
- [ ] W2.7 Render-level measurements and headroom: tools/measure_env.py on EG1/EG2 renders at the knob ends; VCO and cutoff ends on renders; worst-case patch peak (model) (deps: W2.6) — times within ±10 %; peak ≤ 1.0 full scale over 500 random patches with sequencer hits (engine test)
- [ ] W2.8 Phase W2 verifier sign-off, hardware mode (deps: W2.7) — verifier PASS logged

## Whisk — Phase W3 (docs/instruments/whisk/PLAN.md §4)
- [ ] W3.1 Bit sequencer core (crates/whisk/src/seq.rs): two rows of 8 bits with voltages, play and write heads, LENGTH, BIT SHIFT with rotate-back, BIT FLIP (press, held, jack per D-entry), RESET, ADVANCE disabled while running, seeded voltage streams (model) (deps: W2.6, W1.2) — unit tests for every SPEC §2 statement with its page; same seed and events give identical voltages; another seed differs; allocation-free
- [ ] W3.2 CORRUPT: law per D-entry on the write head, a fixed number of draws per pass (model) (deps: W3.1) — Monte-Carlo over 100k passes: value-change p 0.25 ± 0.01 at noon and 0.50 ± 0.01 at full; flip p 0 below noon and 0.50 ± 0.01 at full; CCW leaves the pattern unchanged over 10k steps; moving the knob does not change later draws of the stream
- [ ] W3.3 Chain mode and offsets: 16-step chain, BIT SHIFT 1 rotates all 16 bits, BIT SHIFT 2 moves the SEQ2 play head, snap; write-head offset +1 and reset; chained length per D-entry (model) (deps: W3.1) — unit tests per SPEC §2 Chain and Write head statements
- [ ] W3.4 Quantizer and CV path on kit::quantize: CV RANGE law, the 16 modes, SEQ AMT at QTZ = 1 V/oct, unipolar setting, held CV on off bits (model) (deps: W3.1, J9) — every quantized output on its scale ±1 cent; VCO at QTZ follows SEQ1 CV within 5 cents (render); CV RANGE at 9 o'clock spans the D-entry range ±10 %; unipolar map per D-entry
- [ ] W3.5 Clocks and triggers: TEMPO clock on kit::stepseq, CLOCK 1/2 normals, CLOCK and SEQ TRIG outputs, EG TRIG MIX into TRIGGER, EG2 TRIG take-over (model) (deps: W3.1, W2.5, J1, J2) — steps on the grid ±1 sample at the tempo ends; CLOCK 2 follows a cable at CLOCK 1; patched EG2 TRIG: TRIGGER fires EG1 only; pulse widths per D-entry
- [ ] W3.6 BUFFER save/recall/clear and the RESET IN mode (model) (deps: W3.3) — save then CORRUPT then recall restores bits, voltages, lengths, offsets, chain and QTZ mode exactly; clear per D-entry; RESET IN recall mode recalls on a rising edge
- [ ] W3.7 MIDI: clock with division 1–16 and the 5 s fallback on kit::midiclock, CLOCK jacks override MIDI, Start/Stop/Continue/Song Position 0, Note On transpose and stopped-trigger, channel OMNI/1–16 (model) (deps: W3.5, J1, J2, J4, J5) — scripted streams: steps on the expected ticks for every division; internal clock resumes 5 s (in samples) after the last MIDI message; a CLOCK 1 cable wins over MIDI; note 67 in Major shifts the root 7 semitones; a note while running does not trigger; wrong-channel notes ignored
- [ ] W3.8 Sequencer state in programs: STATE through W0.3 (bits, voltages, lengths, offsets, rotation, chain, QTZ mode, buffer); indicators for the bit lights (bitmasks) (feature) (deps: W3.6, J4, J5) — v3 round trip; with CORRUPT 0 a program renders identically under any seed; with CORRUPT > 0 renders are identical per seed; allocation guard covers state, indicators and every action
- [ ] W3.9 Phase W3 verifier sign-off, hardware mode for W3.1–W3.7 and feature mode for W3.8 (deps: W3.2, W3.3, W3.4, W3.6, W3.7, W3.8) — verifier PASS logged

## Whisk — Phase W4 (docs/instruments/whisk/PLAN.md §4)
- [ ] W4.1 crates/whisk/src/jacks.rs: 20 in × 12 out on kit::patchbay with every normal of SPEC §3 (VCW IN / VCF IN following ORDER, EG1 → FOLD/CUTOFF through EG1/CV AMT, EG2 → both VCA CVs, ring → U MIX 1, internal clock → CLOCK 1 → CLOCK 2, TRIGGER line → EG2 TRIG), jack scaling and thresholds per W1.2 (deps: W3.5, W1.3) — engine tests: every normal reproduced unpatched and broken when patched, for all three ORDER positions; outputs stay in their SPEC ranges over fuzz
- [ ] W4.2 Patches from the manual's tips: MOD VCO → BIT FLIP 1, EG2 → BIT FLIP 1, SEQ1 TRIG → VCO 1V/OCT, an external CV into a VCA CV, U MIX as a submix into VCW IN [WM pp.24, 50–51] (deps: W4.1, W3.8) — each renders without NaN, DC or runaway, reproducibly per seed; native = WASM with cables
- [ ] W4.3 Phase W4 verifier sign-off, feature mode (deps: W4.1, W4.2) — verifier PASS logged

## Whisk — Phase W5 (docs/instruments/whisk/PLAN.md §4)
- [ ] W5.1 /whisk/ page and rack slot on the live engine: panel from controls.json, bay with the data MIDI jack, bit lights on kit/ui/leds.ts, transport buttons, lander entry, the rack's Whisk slot plays (deps: W3.8, W4.1, J7, W0.6, J8) — generic UI specs green for Whisk; Playwright: Run moves the play-head light; TRIGGER sounds (meter above −40 dBFS); the rack slot plays on the shared audio context
- [ ] W5.2 Sequencer strip and settings: QTZ mode selector, write-head offset/reset, chain offset/snap, length and rotate reset, Save/Recall/Clear buffer, keyboard combos; settings for MIDI channel, MIDI clock division, CV polarity, RESET IN mode and seed (deps: W5.1) — Playwright for each control and setting; fake MIDI clock moves the lights; fake MIDI notes on the set channel transpose and (stopped) trigger
- [ ] W5.3 12 factory programs with sequencer states: the manual's ten patch ideas (pp.48–53) under our own names (one contains the product name), plus a kick/percussion kit and a slow evolving drone (deps: W5.2, W4.2) — listening page renders them; no clipping; loudness within ±3 LU of the median; no protected names
- [ ] W5.4 Listening session: Whisk programs, the wavefolder (FOLD and BIAS sweeps), the filter (LP→BP, resonance) and CORRUPT drift [HUMAN] (deps: W5.3) — user notes in PROGRESS. How: open /whisk/listen/ (locally `npm --prefix web run dev`, then http://localhost:5173/whisk/listen/), play each render and press Play live; on /whisk/ load a program, Run, and turn FOLD, BIAS, CUTOFF, FILTER MODE and CORRUPT. Tell Claude what sounds wrong or right.
- [ ] W5.5 Whisk verifier sign-off (deps: W5.1, W5.2, W5.3, W4.3, W3.9) — verifier PASS logged
