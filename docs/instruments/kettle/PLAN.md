# Kettle — plan

A monophonic analog percussion synthesizer with an 8-step sequencer and a patch bay, in
the browser, built from the instrument kit (`docs/kit/README.md`).

Kettle is our own name. Two instruments inform the design:
- the voice and filter follow a well-known semi-modular analog percussion synth of 2018;
- the extra features follow a lower-cost clone of it from 2021.

Product names, maker names and logos of either never appear in the UI, artwork or
product name. This document refers to them as **the original** and **the clone**.

User request (2026-12-12):
- the original's filter;
- the clone's added features.

## 1. Goal and what "done" means

- Playable at `/kettle/` on desktop and phone, listed on the lander.
- Voice:
  - two VCOs;
  - white/pink noise;
  - a 4-pole transistor-ladder filter with LP and HP modes;
  - three decay envelopes;
  - a VCA.
- Sequencer: 8 steps of pitch and velocity, with tempo, run/stop, trigger and advance.
- A virtual 24-point patch bay with normalled connections and cables.
- Clone additions:
  - MIDI clock in with a clock scale (multiply/divide, triplets);
  - MIDI channel;
  - pink/white noise;
  - play the voice from keys and MIDI notes while the sequencer is stopped.
- Same engineering bar as Fivefold:
  - no allocation in `process()`;
  - seeded randomness;
  - reproducible renders;
  - measured acceptance criteria;
  - a verifier PASS per phase.
- Ships in about **6 phases of 2–5 tasks**, not 15. Kit work comes first so the instrument itself is mostly configuration and DSP.

## 2. What is known (research, 2026-12-12)

Sources:
- [V] voltpages spec sheet: https://ogabrielluiz.github.io/voltpages/modules/moog-music--dfam/
- [S] Sound On Sound review: https://www.soundonsound.com/reviews/moog-dfam
- [T] retailer spec: https://www.thomannmusic.com/moog_dfam.htm
- [G] gearnews hands-on with the clone: https://www.gearnews.com/first-look-behringer-edge-groove-machine
- [B] bonedo review of the clone: https://www.bonedo.de/artikel/behringer-edge-test/
- [A] synthanatomy on the clone: https://synthanatomy.com/?p=60233

The original's manual was not readable from the mirror tried (HTTP 403). Task K1.1 asks
the user to put it in `refs/`.

Everything below is a public spec-sheet fact. Circuit-level facts are **UNVERIFIED** and
must be settled in DECISIONS.md:
- envelope curve shapes;
- the VCO core;
- how the ladder's HP mode is derived;
- output level.

### The original (voice and filter we model)
- **VCOs**:
  - 2 VCOs, triangle or square each [V][S][T];
  - FREQUENCY about 10 octaves [V][S];
  - 1 V/oct CV inputs, −5..+5 V [V].
- **FM and sync**:
  - 1→2 FM is linear, VCO 1 into VCO 2 [V];
  - hard sync of VCO 2 to VCO 1 [V][S].
- **VCO EG**:
  - one VCO DECAY, from audio rate to several seconds [V];
  - bipolar EG AMOUNT per VCO, noon = 0 [V].
- **SEQ PITCH MOD switch**: VCO 1 & 2 / off / VCO 2 [V][S].
- **Mixer**:
  - VCO 1 LEVEL, VCO 2 LEVEL, NOISE/EXT LEVEL [V];
  - square sounds louder than triangle [V];
  - mixer levels at maximum mildly saturate the filter [S].
- **Filter** — 4-pole transistor ladder, LP/HP switch, 24 dB/oct, cutoff 20 Hz–20 kHz [V][T]:
  - LP self-oscillates to a sine past about 3 o'clock resonance [V][S];
  - HP self-oscillates near 1 kHz at maximum resonance [V];
  - HP is "more like a basic EQ" than a smooth sweep [S];
  - NOISE/VCF MOD knob modulates the cutoff with noise, or attenuates the VCF MOD jack when patched [V].
- **VCF EG**: decay about 10 ms–10 s, bipolar amount [V].
- **VCA EG**:
  - attack FAST 1 ms / SLOW 100 ms [V][S];
  - VCA DECAY (range not stated);
  - VOLUME.
- **Velocity**: sets the amplitude of all three envelopes and slightly their decay time [V]. Velocity 0 silences a step [V].
- **Sequencer** — 8 steps of PITCH (about ±5 V) and VELOCITY (0–5 V) [V][S]:
  - TEMPO about 0.7–700 Hz per step, 1 V/oct TEMPO input [V];
  - RUN/STOP; ADVANCE steps without triggering; TRIGGER fires the envelopes without advancing [V][S];
  - an external clock on ADV/CLOCK overrides TEMPO [V][S].
- **Patch bay**: 24 points, 15 in and 9 out [V][T]:
  - inputs: TRIGGER, VCA CV, VELOCITY, VCA DECAY, EXT AUDIO, VCF DECAY, NOISE LEVEL, VCO DECAY, VCF MOD, VCO 1 CV, 1→2 FM AMT, VCO 2 CV, TEMPO, RUN/STOP, ADV/CLOCK;
  - outputs: VCA, VCA EG, VCF EG, VCO EG, VCO 1, VCO 2, TRIGGER, VELOCITY, PITCH;
  - ranges per jack in [V].

### The clone (features we take)
- MIDI in/out over DIN and USB [G][B]:
  - the sequencer syncs to MIDI clock [G][B][A];
  - MIDI channel set by DIP switch [G].
- Clock **SCALE**: doubles, halves, quarters or makes triplets of the clock [B]; quarter notes to 32nd triplets [G].
- Noise **pink/white** switch [G][B][A]. One review calls it a timbre the original lacks [G].
- Chromatic play when the sequencer is stopped; pitch and velocity sent as MIDI. Both come only from a summary of [B] and are UNVERIFIED as clone facts. We adopt them as our own feature design (feature tasks), not as hardware facts.
- Reviews describe the clone's filter as less warm. That is the reason for the user's request; we model the original's.

### Browser translations (our design, feature tasks)
- Patch bay: drag a cable from an output to an input. A patched input breaks its normal, as on the hardware [V]. Cables are part of the patch.
- MIDI: Web MIDI in for clock, notes, transport (start/stop/continue) and channel. MIDI out of the step pitch/velocity is optional (K5.4).
- EXT AUDIO input: off by default. Optional microphone/line input later; not in scope.

## 3. Architecture (reuse first)

| Need | Kit part | New work |
|---|---|---|
| WASM host, worklet, settings, storage, programs, lander | `web/src/kit/*`, `crates/kit` `export_wasm!` | none |
| Panel knobs/switches/buttons | `kit/ui/panel.ts` | panel grid CSS; step rows are two sections of 8 knobs |
| Parameter table, patch format | `tools/gen_patch.py` | parametrize by instrument (K0.1) |
| Render CLI, fuzz, parity | `crates/render`, `tools/fuzz.py` | generic over `kit::Instrument` (K0.2) |
| VCO | `dsp::blosc` (BLEP triangle/pulse, sync, FM) | linear-FM input for VCO 2 if the existing FM is exponential (check) |
| Ladder filter | — | **new** `dsp::ladder_bjt`: transistor ladder, tanh per stage, ZDF, LP/HP, oversampled by `dsp::oversample` |
| Decay envelopes | — | **new** `dsp::decay_env` (AD with fast/slow attack; curve UNVERIFIED) |
| Noise | `dsp::rng::WhiteNoise` | pink filter (Paul Kellet or Voss), **new** small module |
| Sequencer, clock, MIDI clock scale | `kit::arp` clock code (f64 step accumulation) | **new** `kit::stepseq` (8–N steps, internal/external clock, scale) — reusable for later instruments |
| Patch bay | — | **new** kit part: `kit::patchbay` (fixed jack matrix with normals, Rust) + `web/src/kit/ui/patchbay.ts` (cables) |

New kit parts (`stepseq`, `patchbay`, `ladder_bjt`, `decay_env`, pink noise) are written
instrument-neutral and added to `docs/kit/README.md`, so the next drum or semi-modular
instrument gets them for free.

## 4. Phases

The process follows CLAUDE.md:
- model tasks are proven against the facts in §2 or a DECISIONS entry;
- feature tasks are proven by tests;
- run the full check once per commit;
- run the verifier once per phase.

### K0 — Kit prerequisites (feature)
- K0.1 `gen_patch.py` takes an instrument: `spec/<id>/controls.json` → `crates/<id>/src/params.rs`, `spec/<id>/init_patch.json`, `web/src/instruments/<id>/controls.generated.ts`. Fivefold's outputs stay unchanged, except that its params.rs takes the shared types from `kit::params`; its renders stay bit-identical.
- K0.2 Render CLI and `build_wasm.py` take `--instrument`. `fuzz.py` and the WASM parity test run per instrument.
- K0.3 Playwright: the generic UI specs (panel, settings, programs, a11y, mobile) are parametrized over the instruments the lander lists.
- K0.4 Verifier sign-off.

### K1 — Spec (model)
- K1.1 [HUMAN] Put the original's user manual PDF in `refs/kettle/`. Optional: reference recordings (single hits at known settings), if you have access to the hardware.
- K1.2 Write `spec/kettle/SPEC.md` and `spec/kettle/controls.json`:
  - every panel control and jack from §2, with ranges, curves and sources;
  - UNVERIFIED items listed, each with a provisional value and a DECISIONS entry.

  Acceptance: the controls lint test passes for `spec/kettle/controls.json`.

### K2 — Voice (model)
- K2.1 `dsp::ladder_bjt` with LP and HP modes. Acceptance:
  - 24 dB/oct slope within ±1.5 dB/oct;
  - LP self-oscillation is a sine at the cutoff (THD < 3 %) from the resonance point the spec gives;
  - HP at maximum resonance oscillates and its pitch follows the spec value (near 1 kHz) or the D-entry;
  - aliasing below −60 dBFS at 4x for a 5 kHz self-oscillating tone at 48 kHz;
  - stable for every control setting (fuzz).
- K2.2 VCOs, FM, sync, noise and mixer:
  - VCO 2 linear FM from VCO 1;
  - hard sync;
  - triangle/square;
  - pink/white noise;
  - mixer saturation into the filter.

  Acceptance:
  - 1 V/oct tracking error < 5 cents over 6 octaves at slop 0;
  - linear FM at depth 0 is exactly the unmodulated pitch;
  - pink noise slope −3 dB/oct ±0.5 between 50 Hz and 10 kHz.
- K2.3 Envelopes and VCA. Acceptance:
  - three decay envelopes with ranges per spec, and VCA attack 1 ms / 100 ms;
  - velocity scales the amplitude of all three envelopes;
  - velocity 0 is silent;
  - decay times measured with `tools/measure_env` within ±10 %.
- K2.4 `crates/kettle` engine plus `kit::Instrument` impl and WASM crate. Acceptance:
  - render CLI renders a hit;
  - allocation guard green;
  - real-time factor ≥ 10 in WASM.

### K3 — Sequencer and clock (model + feature)
- K3.1 `kit::stepseq`:
  - 8 steps;
  - internal tempo 0.7–700 Hz per step, exponential;
  - RUN/STOP, ADVANCE (no trigger), TRIGGER (no advance);
  - SEQ PITCH MOD routing.

  Acceptance: steps land on the sample grid ±1 sample at 120 BPM and at audio rate (700 Hz).
- K3.2 External clock (feature, from the clone):
  - MIDI clock in with SCALE: 1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32 (D-059);
  - MIDI start/stop/continue.

  Acceptance: a scripted 24-ppqn clock gives steps on the expected ticks for every SCALE value.
- K3.3 Play mode (feature): with the sequencer stopped, keys and MIDI notes play the voice: pitch from the note, velocity from the note velocity. The MIDI channel setting applies. Acceptance: tests.

### K4 — Patch bay (feature, kit)
- K4.1 `kit::patchbay`:
  - a fixed matrix of 15 inputs × 9 outputs plus normals;
  - a patched input replaces its normal;
  - cable values are per-sample signals;
  - no allocation.

  Acceptance: every normal from §2 is reproduced unpatched, and patching breaks it (engine tests).
- K4.2 `web/src/kit/ui/patchbay.ts`:
  - jacks drawn on the panel; drag from an output to an input; tap to remove;
  - keyboard accessible: select a jack, then a target;
  - cables saved in the patch (patch format version 2 for Kettle).

  Acceptance: Playwright on desktop and phone sizes; patch round-trip test.

### K5 — Page, presets, ship (feature)
- K5.1 The `/kettle/` page:
  - panel grid, step rows with current-step lights, transport buttons;
  - lander entry;
  - settings: MIDI channel, clock source (internal/MIDI), slop.
- K5.2 Factory programs: 12 patterns covering kick, snare, toms, hats from noise, a bass line, FM clang and a self-oscillating filter melody.

  Acceptance: the listening page renders them; no clipping; loudness within ±3 LU of the median.
- K5.3 [HUMAN] Listening session: Kettle programs and the filter (LP/HP sweeps, self-oscillation).
- K5.4 Optional: Web MIDI out of the step pitch/velocity (clone feature, UNVERIFIED as a clone fact).
- K5.5 Verifier sign-off for the instrument.

## 5. Risks and decisions to expect

- **Ladder HP mode.** How the original derives HP from a ladder is UNVERIFIED.
  - Options: (a) HP = input − LP, a 1-pole-style complement per stage; (b) a true 4-pole HP by swapping the stage roles.
  - Pick using the spec facts: it self-oscillates near 1 kHz at maximum resonance, and it reads as "a basic EQ".
  - Record the choice in a DECISIONS entry.
- **Envelope curves and VCO core.** UNVERIFIED. Start from RC exponentials (as Fivefold's CEM3310 model) and decide in DECISIONS. Reference recordings (K1.1) would settle them.
- **Audio-rate sequencer** (up to 700 Hz steps): the step clock must be sample-accurate with sub-sample phase, or the "sequencer as oscillator" patch aliases. `kit::stepseq` keeps a fractional phase for that reason.
- **Patch bay UI on phones.** Cables need large targets. Fall back to a list view ("VCO 2 → VCF MOD") on narrow screens if dragging tests fail.
