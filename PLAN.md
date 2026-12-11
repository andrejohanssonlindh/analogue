# PLAN — Web emulation of a Prophet-5 rev3

Working name: **Fivefold** (placeholder). Do not use "Prophet", "Sequential" or their logos in the product name, UI or artwork. The panel can match the original's controls and layout, but the product needs its own name and visual styling.

This plan is written for Claude Code running unattended. Read it once in full, then work from `TASKS.md`. `CLAUDE.md` holds the standing rules.

---

## 1. Goal

Build a 5-voice polyphonic synthesiser that runs in a desktop or mobile browser. It should match the Prophet-5 rev3 in two respects:

- **Sound:** oscillators, filter, envelopes, VCAs, mixer, modulation and the differences between voices are modelled from the circuit, not approximated with generic DSP.
- **Function:** every front-panel control exists, does the same thing and has the same range. Knobs stay knobs and switches stay switches. Workflows that relied on menus or button combinations are simplified (program management, tuning, global settings).

### Non-goals (v1)

- Native plugin builds (VST3/CLAP). Keep the DSP core portable so this can be added later, but don't build it.
- Copying factory presets. Write original patches instead.
- Emulating rev3 hardware faults or MIDI implementation bugs.
- Cassette and data-dump compatibility.

### Constraint that shapes the whole plan

**There are no reference recordings.** Validation depends on:

- schematics, service manual and chip datasheets, including current clone datasheets (Alfa AS3320/AS3340, OnChip CEM3340 reissue, CoolAudio V3320)
- SPICE simulation, where models can be built
- analytic references, such as the ideal 4-pole response
- objective measurements of our own output against those references
- a few human listening checkpoints

Keep a `refs/recordings/` slot and an analysis path for recordings, so they can be added later without restructuring.

---

## 2. Architecture

```
fivefold/
  crates/
    dsp/            # no_std-compatible Rust DSP core. No allocation after init.
    engine/         # voices, allocation, modulation routing, patch model
    render/         # native CLI: patch JSON + event JSON -> WAV + metrics JSON
    wasm/           # thin WASM wrapper (raw exports, no wasm-bindgen in the audio path)
  web/
    src/worklet/    # AudioWorkletProcessor that hosts the WASM module
    src/ui/         # panel UI (TypeScript, no heavy framework needed)
    src/app/        # MIDI, presets, settings, audio context lifecycle
    tests/          # Playwright tests (UI, native/WASM parity, smoke)
  spec/
    SPEC.md         # behavioural spec extracted from sources (Phase 1)
    controls.json   # machine-readable control table; single source of truth
    sources.md      # every source consulted, with what was taken from it
  tools/            # Python analysis: measurements, plots, threshold checks
    check.py        # the one command that must pass before a task is marked done
  tests/
    thresholds.toml # numeric acceptance thresholds (Section 6)
    golden/         # golden renders, regenerated only by a logged decision
  reports/          # generated plots and metric summaries per phase
  refs/             # local copies of manuals/datasheets (gitignored), recordings slot
  DECISIONS.md      # every design choice with alternatives and evidence
  BLOCKERS.md       # tasks that failed after the retry budget, with diagnostics
  PROGRESS.md       # one line per completed task: date, ID, result, metric deltas
```

Key choices, already made:

- **Rust core, compiled to native for tests and to WASM for the browser.** The same code runs in both, and parity between them is tested (P10.6).
- **One AudioWorkletProcessor hosts all voices.** The engine processes 128-frame blocks and runs oversampled sections internally.
- **f64 for filter and oscillator state.** f32 is acceptable for buffers between blocks if benchmarks show a gain.
- **Parameters** travel over a SharedArrayBuffer ring buffer. This needs COOP/COEP headers, which the dev server and deployment must set. MessagePort is the fallback when the page isn't cross-origin isolated.
- **Determinism:** all randomness (drift, tolerances, noise) comes from seeded PRNGs, so renders are reproducible and testable.

---

## 3. Sources to obtain (Phase 1)

Find, download into `refs/` (gitignored), and log in `spec/sources.md`:

1. Prophet-5 rev3 service manual and schematics (voice board, control board, power supply).
2. Prophet-5 owner's manual (rev3 era) and, for comparison, the rev4 manual.
3. Datasheets: CEM3340 (VCO), CEM3320 (VCF), CEM3310 (envelope), and the VCA chip used on the rev3 voice board (confirm from the schematic). Also the modern clone datasheets (AS3340, AS3320, V3320), which are often clearer.
4. DSP literature:
   - V. Zavalishin, *The Art of VA Filter Design* (ZDF/TPT)
   - A. Huovilainen, "Non-linear digital implementation of the Moog ladder filter" (DAFx 2004)
   - S. D'Angelo & V. Välimäki, "An improved virtual analog model of the Moog ladder filter" (ICASSP 2013)
   - E. Brandt, "Hard sync without aliasing" (minBLEP, ICMC 2001)
   - V. Välimäki et al. on polyBLEP/polyBLAMP
   - Teemu Voipio ("mystran") on the linearised nonlinear-ZDF solver (KVR forum)
5. Anything published on rev3 internals: the CV multiplexer and sample-and-hold scanning, knob digitisation resolution, autotune behaviour, voice assignment.

If a source can't be found, log that in `sources.md` and continue with the best available substitute. Never invent a figure. If a value is unknown, mark it `UNVERIFIED` in `SPEC.md` and choose a value with a stated rationale in `DECISIONS.md`.

---

## 4. Preliminary control list (verify every item in Phase 1)

This list is from general knowledge and **must be checked against the rev3 manuals**. Corrections go into `spec/controls.json`, and the UI and engine are both generated from that file.

- **Poly-Mod:** Filter Env amount, Osc B amount; destinations Freq A, PW A, Filter.
- **LFO:** Frequency; shape switches Saw / Triangle / Square.
- **Wheel-Mod:** Source mix (LFO ↔ Noise); destinations Freq A, Freq B, PW A, PW B, Filter.
- **Oscillator A:** Frequency (semitone-stepped), Sync, Saw, Pulse, Pulse Width.
- **Oscillator B:** Frequency, Fine, Saw, Triangle, Pulse, Pulse Width, Lo Freq, Keyboard on/off.
- **Mixer:** Osc A, Osc B, Noise.
- **Filter:** Cutoff, Resonance, Env Amount, Keyboard tracking (check whether rev3 has on/off or off/half/full); ADSR.
- **Amplifier:** ADSR.
- **Glide:** Rate. **Unison:** on/off. **Release:** check whether rev3 has a release switch. **Master tune / volume.**
- **Programs:** bank/group/program selection, Record, Preset/Manual, Edit. The UI replaces these (Section 8).
- **Tune:** autotune button. Emulate as a "retune" action that resets drift accumulators.

Panel facts to extract for each control:

- range in physical units (Hz, seconds, semitones)
- taper (linear, log, or the curve a DAC table imposes)
- **stored resolution** (rev3 digitises knob positions; find the bit depth per parameter)
- whether the control is per-voice or global

---

## 5. Phases

Each task in `TASKS.md` references a phase and has an acceptance command. A phase is done when all its tasks are `[x]` and the verifier subagent has signed it off (Section 9).

### Phase 0 — Bootstrap

- Cargo workspace; WASM target installed; Python venv with numpy, scipy, soundfile, matplotlib, tomli.
- `render` CLI skeleton that outputs silence with correct WAV headers.
- `tools/check.py` runs: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, Python analysis tests, threshold checks, and the web tests once they exist. It writes a short summary.
- Set up `web/` with Vite, serving COOP/COEP headers.
- Install Playwright with Chromium. WebKit is also needed later for Safari-engine checks.
- Create `DECISIONS.md`, `BLOCKERS.md` and `PROGRESS.md` with their templates.

### Phase 1 — Specification

- Collect the sources (Section 3).
- Write `spec/SPEC.md`:
  - signal flow per voice
  - CV routing: poly-mod, wheel-mod, LFO, pitch bend, glide
  - voice assignment rules and unison behaviour
  - digital scanning: CV mux and sample-and-hold rate, knob resolution
  - envelope behaviour (CEM3310 curves, retrigger, time ranges from component values)
  - filter (CEM3320 configuration in the rev3 circuit: feedback path, input level, cutoff range from capacitor values, keyboard tracking scale)
  - oscillators (CEM3340 configuration: waveshapes, sync wiring, FM input, tracking)
  - mixer levels, noise source character, output stage
- Write `spec/controls.json` (Section 4).
- Deliverable check: every control in `controls.json` has range, taper, resolution and scope, and none is left `UNVERIFIED` without a `DECISIONS.md` entry.
- **HUMAN H1 (optional, non-blocking):** the user may skim `SPEC.md`. Don't wait for it; continue.

### Phase 2 — Measurement harness (before any real DSP)

Build the analysers first, then prove they work on known signals:

- `tools/measure_alias.py`: for a periodic input with known f0, measures power outside ±N bins of each harmonic in 20 Hz–16 kHz relative to the fundamental. A naive saw must fail the thresholds and an additive band-limited saw must pass.
- `tools/measure_response.py`: frequency response from swept-sine or log-chirp deconvolution, at a given input level.
- `tools/measure_selfosc.py`: pitch (cents vs target) and amplitude of self-oscillation.
- `tools/measure_env.py`: envelope segment times and curve shapes from rendered gate tests.
- `tools/measure_clicks.py`: discontinuity detection (high-passed derivative spikes) on note events and parameter jumps.
- `tools/fuzz.py`: random patches and event streams. Asserts no NaN or Inf, bounded peak, and no DC runaway.
- Unit tests for every analyser, using synthetic inputs with known answers.

### Phase 3 — DSP infrastructure

- Parameter smoothing (one-pole, per sample), plus an optional "rev3 stepped" mode that quantises to the stored resolution.
- Oversampling: polyphase halfband FIR stages, cascadable to 2× and 4×. Target stopband ≥ 100 dB with passband ripple ≤ 0.01 dB to 18 kHz at 48 kHz. Measure latency and record it.
- Denormal protection: tiny noise or offset injection; benchmark with and without.
- Seeded PRNGs: white noise, filtered random walk for drift, and per-voice tolerance profiles generated from a seed.
- Allocation guard: a test-only global allocator that panics if anything allocates inside `process()`.
- Fast math for `tanh`, `exp2` and `tan` (prewarp), each with a measured maximum error. Use the exact functions wherever the approximation error shows up in metrics.

### Phase 4 — Oscillators (CEM3340 model)

- Exponential converter: 1V/oct with modelled tracking error at the extremes, using values from the datasheet and schematic.
- Saw core with finite reset time; pulse from a comparator on the saw (PW sets the threshold); triangle for Osc B.
- Band-limiting: implement **three** candidates and choose by measurement:
  1. 4th-order polyBLEP/BLAMP
  2. minBLEP tables
  3. 2×-oversampled 2nd-order polyBLEP

  Choose on alias metrics and CPU per voice, and record the comparison in `DECISIONS.md`.
- Hard sync (Osc A synced to Osc B): reset at the fractional sample position with BLEP correction of the step.
- FM input for poly-mod and wheel-mod. Confirm from the schematic whether poly-mod frequency modulation enters through the exponential converter (expected) or linearly.
- Osc B Lo Freq mode (LFO range) and keyboard-off mode.
- Analog behaviour: slow per-voice drift (seeded random walk, a few cents, adjustable via a global "slop" setting), random start phase, per-voice tolerance offsets.
- Report: alias plots at f0 = 110, 440, 1760, 3520 and 7040 Hz for each waveform, sync ratios 1:1.5 to 1:8, and poly-mod FM depths at 0, 25, 50 and 100%.

### Phase 5 — Filter (CEM3320 in the rev3 configuration)

Build it in stages, each with its own tests:

1. **Linear ZDF 4-pole** (TPT one-poles with global feedback, solved in closed form). It must match the analytic prototype `H(s) = 1 / ((1 + s/ωc)^4 + k)` within thresholds.
2. **Nonlinear stages.** Model the OTA input nonlinearity (tanh of the differential input) per stage, and the saturation in the feedback path, per the CEM3320 internal structure and the rev3 circuit. The resulting implicit equations need a solver, so implement both:
   - (a) Newton–Raphson, warm-started from the previous sample, iterating to a tolerance with a cap on iterations
   - (b) Mystran-style linearisation (each tanh replaced by a gain taken from the previous state)

   Compare accuracy against a high-iteration NR reference at 8× oversampling, then compare CPU. Record the choice.
3. **Resonance behaviour from the rev3 circuit:**
   - passband gain loss as resonance increases (confirm the rev3 amount)
   - self-oscillation threshold and amplitude
   - noise injection so self-oscillation starts from silence
4. **Cutoff control law:** CV → cutoff from the exponential converter, keyboard tracking scale, envelope amount, poly-mod and wheel-mod inputs. Recompute coefficients per sample so audio-rate cutoff modulation is correct.
5. **Per-voice tolerances:** cutoff offset and resonance scale, seeded.
6. **SPICE cross-check (attempt, don't block):** if ngspice is available, build a behavioural OTA-cascade model from the AS3320/CEM3320 datasheet and compare large-signal responses (drive sweeps, resonance sweeps). If it can't be built credibly, log this in `BLOCKERS.md` and rely on stages 1–5.
7. Oversampling factor: 2× default, 4× for "high quality". Measure the difference and record it.

- **HUMAN H2 (non-blocking; notes are applied in P5.13 whenever they arrive):** build `web/audition/filter.html` with a set of rendered examples: cutoff sweeps at several resonances, self-oscillation glides, drive levels, and a resonant bass line. The user listens and notes anything that sounds wrong in `refs/listening-notes.md`.

### Phase 6 — Envelopes and VCAs

- CEM3310 ADSR: exponential RC segments. Attack aims at a target above full scale (take the ratio from the datasheet or circuit). Retrigger continues from the current level. Time ranges come from the component values; verify them against the owner's manual.
- Release behaviour, including the release switch if rev3 has one.
- VCA response curve, bleed (small; taken from the datasheet's off-attenuation), and mild saturation at high levels.
- Click behaviour: the hardware clicks with very fast attack and release on some signals. Reproduce that, and don't add clicks anywhere the hardware wouldn't produce them.

### Phase 7 — Mixer, noise, output

- Mixer summing with the saturation characteristic of the rev3 mixer stage, if the circuit has one. The Osc A/B/Noise levels into the filter set how hard the filter is driven, which is a large part of the sound.
- Noise source: spectrum per the schematic (the white noise generator and any filtering).
- Output: AC coupling (high-pass at the corner frequency set by the output coupling capacitor), output level calibration, optional hiss floor.

### Phase 8 — Modulation and performance controls

- LFO: rate range, the three shapes and their combinations (check whether shapes can be summed on rev3), and whether the LFO is free-running (global).
- Wheel-mod: noise/LFO source mix scaled by the mod wheel, to the five destinations.
- Poly-mod: per-voice filter envelope and Osc B, to Freq A, PW A and Filter, at audio rate.
- Pitch bend range, glide (rate range and curve: the RC glide is exponential in CV), unison (all voices on one note, with stacked tolerances).
- Voice assignment per the spec (rotation, reassignment of the same note, note stealing). Test against scripted note sequences with expected voice indices.

### Phase 9 — Engine and patches

- `engine` crate: 5 voices by default. Voice count is a setting (1–10) for CPU tuning on mobile, with 5 as the reference.
- Patch model generated from `controls.json`, serialised as JSON with a version field, plus an init patch.
- Global settings: slop amount, stepped-knob mode, oversampling quality, voice count, tuning reference, MIDI channel, velocity on/off (rev3 has none; off by default).
- "Retune" action: resets drift and calibrates per-voice offsets back to the residual errors autotune would leave.

### Phase 10 — Web runtime

1. WASM build with SIMD enabled, size-optimised; no allocation in the audio path.
2. AudioWorkletProcessor: loads WASM, processes 128-frame quanta, reads the parameter ring buffer, posts meter and CPU data at a low rate.
3. Audio context lifecycle: start on user gesture, resume after the page is hidden, iOS unlock, handle sample-rate changes (44.1, 48 and 96 kHz must all work).
4. Web MIDI where supported (Chromium-based browsers); fall back to the on-screen keyboard and the computer keyboard.
5. CPU meter: time spent per quantum, measured in the worklet, shown in the UI.
6. **Native/WASM parity test:** render the same patches and events through the native CLI and through WASM in headless Chromium (OfflineAudioContext). Max absolute difference ≤ 1e-5 with identical seeds, or explain the difference in `DECISIONS.md`.

### Phase 11 — UI

- The panel is generated from `controls.json`. Its layout follows the original's sections and order. Knobs are rotary knobs; switches are toggles or latching buttons.
- Knob interaction: vertical drag, a modifier key or two-finger drag for fine adjustment, double-click or double-tap for default, mouse wheel, keyboard arrows when focused. Show the value in physical units on hover or touch.
- Simplified replacements for menu-diving:
  - **Programs:** a searchable list of named presets with save, rename, duplicate, import/export JSON, and an "edited" indicator against the stored version. This replaces bank/group/number and Record.
  - **Settings sheet:** global settings (Phase 9) on one screen.
  - **Retune:** a single button.
- Mobile layout: landscape-first. Each panel section is a page you swipe between, or the whole panel zooms and pans; choose one, prototype it and record the choice. Touch targets ≥ 44 px. Keyboard strip with octave shift.
- Accessibility: every control is focusable, has an ARIA role and label, and announces its value.
- Playwright tests: screenshots at desktop (1440×900) and mobile (844×390, 390×844) viewports; every control in `controls.json` is present and changes the matching engine parameter (check via a debug hook).

### Phase 12 — Presets

- Write at least 24 original patches that exercise the features: poly-mod bells and sync leads, resonant basses, pads using slop, unison leads, noise percussion, Lo Freq Osc B as a modulator.
- Render each to `reports/presets/` as a check for NaN, clipping and level consistency (loudness within ±3 LU of the set's median, unless intended).

### Phase 13 — Hardening and performance

- Fuzzing: 10,000 random patches with random event streams, 1 s each, plus 50 extreme-modulation patches at 10 s each. Zero failures.
- Long-run stability: a 60-minute render of a held chord with slow modulation. No drift beyond the slop setting, and no growth in DC or level.
- Profile native and WASM; use SIMD across voices where it pays off; add an automatic quality fallback (4× → 2× oversampling) when the CPU meter exceeds budget.

### Phase 14 — Final verification

- The verifier subagent runs a full pass (Section 9) against `SPEC.md`, `thresholds.toml` and `TASKS.md`.
- Write `REPORT.md`: what was built, metric tables with plots, every `DECISIONS.md` entry summarised, open items from `BLOCKERS.md`, and known differences from the hardware.
- **HUMAN H3:** test on the user's phone (perform the CPU meter check, touch UI, audio start, MIDI if relevant).
- **HUMAN H4:** final listening session using `web/audition/index.html`, which contains all preset renders plus live play.

---

## 6. Numeric thresholds (initial values for `tests/thresholds.toml`)

These are starting targets. A threshold may be changed only with a `DECISIONS.md` entry that gives the measured value, the reason, and what was tried first. Never loosen a threshold to make a task pass without that entry.

All values are at 48 kHz unless stated.

| Area | Metric | Target |
|---|---|---|
| Oscillator alias | Saw/pulse, f0 ≤ 1 kHz: alias power in 20 Hz–16 kHz relative to fundamental | ≤ −90 dB |
| | f0 ≤ 4 kHz | ≤ −70 dB |
| | f0 ≤ 8 kHz | ≤ −50 dB |
| Sync / poly-mod | Sync ratios ≤ 1:8 and poly-mod FM ≤ 50%, f0 ≤ 2 kHz | ≤ −60 dB |
| Oversampler | Stopband attenuation / passband ripple to 18 kHz | ≥ 100 dB / ≤ 0.01 dB |
| Filter (linear) | Small-signal (−60 dBFS) response vs analytic prototype, 20 Hz–16 kHz, cutoffs 100 Hz–10 kHz, k ∈ {0, 1, 2, 3} | ±0.5 dB |
| Filter (self-osc) | Pitch vs cutoff control law, 50 Hz–10 kHz | ±5 cents after calibration |
| Filter (solver) | Chosen solver vs reference NR (8×, tight tolerance), drive and resonance sweeps | ≤ −60 dB error energy |
| Envelopes | Segment times vs spec curves across the full range | ±5% |
| Tuning | Pitch accuracy with slop = 0, C0–C8 | ±1 cent |
| Stability | Fuzz cases with NaN/Inf/runaway | 0 |
| Real-time safety | Allocations inside `process()` | 0 |
| Parity | Native vs WASM max abs difference | ≤ 1e-5 |
| CPU (native) | 5 voices, 4× filter OS, full modulation, one core of the dev PC | ≥ 5× real time (re-based from 40×, D-043) |
| CPU (WASM, desktop Chromium) | Same patch | ≥ 3× real time (re-based from 15×, D-043) |
| CPU (mobile) | Time per 128-frame quantum on the user's phone at 2× OS | ≤ 50% of the quantum (HUMAN H3) |

---

## 7. Analog behaviour: what to model and how much

All of these are seeded and scaled by a single global **slop** setting (0 = ideal, 1 = typical rev3, up to 2 = worn). Defaults come from the spec where possible and are otherwise logged as decisions.

- Oscillator drift: slow random walk, a few cents at slop = 1.
- Per-voice static tolerances: oscillator tuning residual, filter cutoff offset, resonance scale, envelope time scale, VCA gain.
- Random start phase of free-running oscillators.
- CV scanning: if rev3 refreshes CVs through a mux with sample-and-hold, model the update rate and the small stepping it causes. Make it switchable if it turns out to be audible and annoying.
- Knob resolution: "stepped" mode reproduces the stored resolution; the default is smooth. Record which is the default.

---

## 8. UI rule set (from the user)

- Anything that is a knob on the hardware stays a knob, in the same place, with the same range and label.
- Anything that required menu-diving or button combinations is replaced by a direct, simpler control (programs list, settings sheet, retune button).
- Visual styling is original: no copied logo, wordmark or trade dress. Use the same layout logic, with our own look.

---

## 9. How the run is organised (for Claude Code)

- **TASKS.md** is the queue. Format: `- [ ] P5.2 Title (deps: P5.1) [HUMAN]`. Status marks: `[ ]` open, `[x]` done, `[!]` blocked.
- **Picking work:** always take the first open task whose dependencies are all `[x]` and that isn't tagged HUMAN. Tasks in different phases with satisfied dependencies may be interleaved.
- **Done means:** the task's acceptance criterion passes, `python tools/check.py` passes, a commit is made with the task ID in the message, and a line is added to `PROGRESS.md`.
- **Retry budget:** at most 3 substantially different approaches per task. After that, write diagnostics to `BLOCKERS.md`, mark the task `[!]`, and move on to the next runnable task.
- **Human tasks:** prepare everything the human needs (audition pages, instructions in the task line), then continue with other runnable work. Stop only when nothing runnable remains.
- **Stop hook:** `.claude/hooks/stop_gate.py` blocks stopping while runnable tasks remain, and tells Claude which task is next. It stops forcing continuation after a cap (default 300 continuations) as a safety limit.
- **Verifier subagent** (`.claude/agents/verifier.md`): runs at the end of every phase. It hasn't seen the implementation discussion; it reads `SPEC.md`, `thresholds.toml`, the phase's tasks and the code, reruns the checks itself, and reports pass/fail with evidence. A phase is signed off only on a pass, which is recorded in `PROGRESS.md`.
- **Context hygiene:** long runs span many context windows. Everything needed to resume lives in `TASKS.md`, `PROGRESS.md`, `DECISIONS.md` and `BLOCKERS.md`. Re-read them after any compaction.
