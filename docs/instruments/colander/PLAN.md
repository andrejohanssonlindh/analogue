# Colander — plan

A paraphonic analog voice of two VCOs and four subharmonic oscillators, played by two
4-step sequencers that four rhythm generators clock in polyrhythms, with a 32-point patch
bay, in the browser, built from the instrument kit (`docs/kit/README.md`).

Colander is our own name. It follows a semi-modular polyrhythmic analog synthesizer of
2020, called **the original** here. Its product name, maker name and logo never appear in
the UI, artwork or product name. The panel is already drawn from the owner's manual
(spec/colander/controls.json, task V1); this plan adds the engine.

User request (2026-12-12, U1): plan Colander, Skillet and Whisk, then start.

## 1. Goal and what "done" means

- Playable at `/colander/` on desktop and phone, listed on the lander, and playable in a
  rack slot.
- Voice:
  - two saw/square VCOs, each with two subharmonic oscillators at f/1..f/16;
  - the WAVE switch's three modes, including the pulse modulated by SUB 1;
  - a quantizer with four scales (12-ET, 8-ET, 12-JI, 8-JI);
  - a six-input mixer that distorts near the top;
  - a four-pole transistor-ladder low-pass;
  - two attack-decay envelopes (attack lockout, gate hold, Held);
  - a VCA and VOLUME.
- Pattern section: two 4-step sequencers, four rhythm generators (tempo / 1..16) assigned
  to either or both sequencers, OR/XOR logic, PLAY, RESET (with hold), NEXT, TRIGGER, EG
  modes.
- Clock: TEMPO 20..3000 BPM, external clock edges, MIDI clock.
- MIDI in: notes (play when stopped, transpose when running), the original's CCs,
  channel, start/stop.
- A virtual 32-point patch bay (17 in, 15 out) with its normals and cables.
- Same engineering bar as Fivefold and Kettle:
  - no allocation in `process()`;
  - seeded randomness;
  - reproducible renders;
  - measured acceptance criteria;
  - a verifier PASS per phase.
- Ships in 6 phases (C0–C5). Kit work comes first, so the instrument is mostly
  configuration and two new DSP blocks (the saw/pulse VCO with PWM and the subharmonic
  divider).

## 2. What is known (research, 2026-12-12)

Sources (spec/colander/sources.md):
- [CM] the original's owner's manual, version 1, refs/subh/manual.pdf (58 pages), read in full; PDF page numbers;
- [CS] Sound On Sound review (June 2020);
- [CB] bonedo review (July 2020);
- [CD] CDM first look with the lead designer's interview (May 2020);
- [CF] Synthtopia on firmware 1.1.0 (March 2022).

The facts, with ranges and every jack, are in spec/colander/SPEC.md. 30 items are
UNVERIFIED (SPEC §5), each with a provisional value and a DECISIONS entry to write in C1.
The short version:

### Oscillators and subharmonic dividers
- Two VCOs, sawtooth relaxation cores [CD]. VCO FREQ spans four octaves, C4 262 Hz (CCW) to C8 4186 Hz (CW) [CM p.17][CM p.18]. 1 V/oct inputs −5..+5 V; the VCO 1 input is normalled to VCO 2 [CM p.30].
- The knob, sequencer and MIDI path stops near 10 kHz; the CV inputs do not [CM p.27].
- Two subs per VCO, each f / N with N = 1..16 from a stepped knob (CW = /1) [CM p.17–p.19]. The circuit is a voltage-controlled divide-by-N, waveshaped into saw or pulse [CD]: subs are phase-locked to their VCO.
- SUB inputs set N for both subs of a VCO, −5..+5 V [CM p.30][CM p.32]. CCs 103–106 split 0..127 into 16 equal bands [CM p.41][CM p.42].
- WAVE (per VCO, acts on the VCO and both subs): square / VCO pulse with SUB 1 saw PWM and saw subs / saw [CM p.18][CM p.19]. PWM inputs: −5..+5 V = 1..99 % duty, VCO and subs [CM p.31][CM p.32].
- Outputs 10 Vpp for each of the six oscillators, before the mixer [CM p.31][CM p.33].

### Quantizer
- QUANTIZE, shared by both VCOs: off, 12-ET, 8-ET, 12-JI, 8-JI [CM p.20][CB]. VCO FREQ and the STEP knobs move in scale steps [CM p.17][CM p.25].
- Only the 8-JI example scale is given (1/1, 9/8, 5/4, 4/3, 3/2, 5/3, 15/8, 2/1) [CM p.16]. 8-ET degrees, 12-JI ratios, root and what exactly is quantized are UNVERIFIED.
- The SEQ jacks follow the quantizer unless QUANTIZE is held [CM p.20].

### Two 4-step sequencers
- Sequencer 1 belongs to VCO 1 and its subs, sequencer 2 to VCO 2 [CM p.25]. STEP knobs are centred offsets [CM p.25].
- SEQ OCT (shared) sets ±5 / ±2 / ±1 octaves per knob [CM p.27].
- ASSIGN buttons OSC / SUB 1 / SUB 2 in any combination: OSC shifts the VCO (subs follow), SUB n shifts that sub's integer [CM p.25][CM p.26].
- SEQ outputs −5..+5 V, SEQ CLK outputs 0..+5 V [CM p.35][CM p.36]. Not chainable [CS].

### Four rhythm generators and the polyrhythm routing
- TEMPO 0.333..50 Hz (20..3000 BPM at 1 PPQ) [CM p.24]. CLOCK input overrides TEMPO; MIDI clock overrides both, at 4 PPQ [CM p.24][CM p.36].
- Four generators each divide the clock by 1..16 (CW = /1) [CM p.29], CV-controllable [CM p.34][CM p.35]. Each has SEQ 1 and SEQ 2 buttons [CM p.29].
- A sequencer advances on the OR of its generators, or the XOR (exactly one) by CC 113 [CM p.43]. A sequencer with no generator does not move [CM p.25].
- Every step of either sequencer triggers both EGs when EG is on [CM p.28][CM p.55]. The pattern repeats on a shared downbeat [CM p.10].

### Filter (a ladder like Kettle's)
- What the manual states: a four-pole, −24 dB/oct transistor-ladder low-pass, low-pass only; CUTOFF 20 Hz..20 kHz; RESONANCE self-oscillates at maximum with the cutoff lowered and "chirps" on the way [CM p.15][CM p.22][CM p.56].
- CUTOFF input ±5 oct over ±5 V [CM p.33].
- One review puts self-oscillation above about 2 o'clock [CS]; another hears bass loss with resonance [CB].
- That is the same topology as Kettle's `dsp::ladder_bjt` (LP mode, no HP). Only the resonance law and drive differ (UNVERIFIED).

### Envelopes and VCA
- VCF EG and VCA EG, attack 1 ms..10 s, decay 5 ms..10 s [CM p.23][CM p.24].
- Not restartable during the attack; a gate holds at the peak; a trigger runs straight into the decay [CM p.23][CS].
- VCF EG AMT is bipolar [CM p.23]. EG outputs 0..+8 V [CM p.32][CM p.34].
- EG button: off (steps do not trigger), on, Held (both EGs open) [CM p.28][CM p.29]. TRIGGER: a trigger with EG on, a gate with EG off, ignored in Held [CM p.27][CM p.28][CF].
- VCA input 0..+8 V sums with the VCA EG; VOLUME sits after the VCA and feeds both the line out and the VCA jack (10 Vpp) [CM p.31][CM p.32][CM p.55].
- The mixer distorts warmly with sources near maximum [CM p.20][CS].

### MIDI
- In only, over the bay's MIDI IN jack [CM p.36]. Clock (4 PPQ) [CM p.24].
- Notes as an offset from C4 on both VCOs [CM p.41]. While running (firmware 1.1.0), notes transpose the sequence; CC 91 sets note priority [CF]. No pitch bend [CB].
- CCs: VCO frequencies 14-bit ±2.5 oct, the four SUB FREQs, the four EG times 14-bit, rhythm logic [CM p.41–p.43].
- Channel 1..16/All and transport on/off by SysEx [CM p.43]. Fine tune ±50 cents, global [CM p.40].

### Patch bay
- 32 points: 17 inputs, 15 outputs, in an 8 × 4 grid [CM p.6][CM p.30][CM p.56]. Ranges, functions and normals: SPEC §3.
- Three normals: VCO 2 input ← the VCO 1 input's signal; each PWM input ← its VCO's SUB 1 saw (only with WAVE in the middle); CLOCK input ← the internal clock [CM p.18][CM p.19][CM p.24][CM p.30].
- The MIDI IN "jack" carries MIDI, not CV.

### Browser translations (our design, feature tasks)
- **Press-and-hold functions** become long-press on the button, plus a keyboard path (Shift+Enter) and a Settings entry. They are: QUANTIZE hold (SEQ jacks unquantized), SEQ OCT hold (SEQ jacks at ±5), EG hold (Held), and OSC 1 + OSC 2 held (fine-tune mode).
- **Fine tune** is a setting with a slider, not a hidden TEMPO-knob mode. The panel gesture may come later.
- **SysEx-only options** (MIDI channel, transport on/off) and the CC-only options (rhythm logic CC 113, note priority CC 91) become Settings. The CCs still work.
- **MIDI IN jack** is drawn in the bay but takes no cable. Web MIDI replaces it, and its LED blinks on MIDI input.
- **Programs.** The original has no memory [CB]. Colander stores programs in the kit's program list. Controls the original keeps outside a patch (QUANTIZE, SEQ OCT, button states) are stored too (feature decision in C1.1), because the manual's patch charts include them [CM p.44–p.48].
- **CCs that "replace the knob until the knob moves"** [CM p.41] set the control itself, so the panel shows the value. The VCO frequency CCs are an offset added to the knob, as stated.
- **Rack.** Colander takes a rack slot like Kettle (R1). Cables between rack modules wait for R2.

## 3. Architecture (reuse first)

| Need | Kit part | New work |
|---|---|---|
| WASM host, worklet, settings, storage, programs, lander, rack | `web/src/kit/*`, `crates/kit` `export_wasm!` | none |
| Parameter table, patch format v2 with cables | `tools/gen_patch.py --instrument`, `kit::params`, `programs/patch.ts` | none |
| Render CLI, fuzz, parity | `crates/render`, `tools/fuzz.py`, `tools/parity_report.py` | one `INSTRUMENTS`/`CASES`/`SETTINGS_MAKERS` line each |
| VCOs | `dsp::blosc` (BLEP saw and pulse, PW) | a thin `dsp::saw_vco` (saw + pulse, PW 1..99 % from volts, ±5 V, exact 1 V/oct), as `dsp::vco` wraps `blosc` for triangle/square |
| Subharmonic oscillators | — | **new** `dsp::subdiv`: divide-by-N of a VCO's phase, phase-locked, band-limited saw/pulse, N applied at the reload |
| Quantizer | — | **new kit part** `kit::quantize`: scale tables in cents (ET and JI), nearest degree, root |
| Mixer saturation, output stage | `dsp::softsat` (`saturate`, `soft_limit`) | none |
| Ladder filter | `dsp::ladder_bjt` (LP mode) | **kit change**: resonance law, drive and HP window become a `LadderConfig`, as D-062 planned for a second user. Kettle passes its current constants; its renders stay bit-identical |
| Envelopes | `dsp::decay_env` (AD, RC, retrigger from current level) | **kit change**: options for a gate hold (attack–hold–decay), attack lockout and a held state, in `decay_env` or a sibling `dsp::ad_env`. Kettle's behaviour unchanged |
| Sequencers | `kit::stepseq::StepSeq<N>` (external `clock` edges, `advance`, reset) | none: two `StepSeq<4>` clocked by the rhythm generators |
| Rhythm generators | — | **new kit part** `kit::clockdiv`: K integer dividers (1..16) of a pulse stream, reset to phase 0, per-target OR/XOR merge with one advance per pulse |
| Clock source, MIDI clock | Kettle's `midi_realtime` tick counter (D-066) | **move into the kit**: `kit::midiclock` (ticks per pulse, START/CONTINUE/STOP, first tick = downbeat). Kettle uses 24/12/8/6/4/3, Colander 6 |
| Gate inputs, trigger outputs | `crates/kettle/src/jacks.rs` `Gate` (2.5 V / 1 V hysteresis) | **move into the kit**: `kit::gate` (`Gate`, plus a `Pulse` generator for 1 ms trigger outputs and clock pulses) |
| Panel value laws | `crates/kettle/src/map.rs` `Law` + the JSON check | **move into the kit**: `kit::law` and a shared test helper that checks every law against controls.json |
| MIDI notes | `kit::Instrument::note_on/off`, `web/src/kit/input/midi.ts` | **new kit part** `kit::notes::MonoNotes`: held-note stack with low/high/last priority (shared with any mono instrument) |
| MIDI CC | — (the web layer turns CC1/CC64 into wheel and pedal) | **kit change**: `Instrument::midi_cc(cc, value)` with an empty default (WASM ABI 8), `midi.ts` forwards CCs on the channel, `kit::cc14` pairs MSB/LSB |
| Patch bay | `kit::patchbay::PatchBay<17, 15>`, `ui/patchbay.ts` with `pos` grid | **kit option**: a jack that takes no cable (MIDI IN), drawn with a status light |
| Panel buttons | `ui/panel.ts` kinds `button`, `switch` (+ L3 push-button look) | **kit change**: a cycling button with an LED row (QUANTIZE: 4 LEDs, SEQ OCT: 3), a tri-state button (EG: off / on / blinking Held), long-press second functions, indicator-driven lights |
| Page lights | indicators (`kit::Instrument::INDICATORS`) | step lights 2 × 4, PLAY, EG state, quantize and SEQ OCT LEDs, MIDI LED |

The new kit parts (`quantize`, `clockdiv`, `midiclock`, `gate`, `law`, `notes`, `cc14`,
the CC export, the cycling/tri-state/long-press buttons, the no-cable jack) are written
instrument-neutral and added to `docs/kit/README.md`. Skillet (a mono semi-modular with a
sequencer and MIDI) and Whisk (two sequencers, a quantizer) can use most of them. N1 should
merge these with the same needs in their plans into one shared kit phase.

## 4. Phases

The process follows CLAUDE.md:
- model tasks are proven against SPEC facts or a DECISIONS entry;
- feature tasks are proven by tests;
- run the full check once per commit;
- run the verifier once per phase.

Every task line says **(model)** or **(feature)**. The lines are in TASKS.md format, ready for N1 to merge.

### C0 — Kit prerequisites (feature)
```
- [x] C0.0 Review and approve the Colander plan (docs/instruments/colander/PLAN.md) [HUMAN] (deps: C0) — user asked to plan all three and start, 2026-12-12
- [ ] C0.1 (feature) kit::gate and kit::law: move Kettle's Gate (2.5 V / 1 V hysteresis) and panel Law with its controls.json check into crates/kit; add a Pulse generator (length in seconds, rate-independent); Kettle uses them (deps: C0.0) — Kettle renders bit-identical; kit unit tests for Gate edges, Pulse length at 44.1/48/96 kHz, Law against a test spec
- [ ] C0.2 (feature) kit::midiclock: 24-ppqn tick counter with ticks per pulse, START (first tick = downbeat), CONTINUE, STOP, moved out of Kettle's midi_realtime (D-066) (deps: C0.0) — Kettle's midi_clock tests pass unchanged; kit test: 6 ticks per pulse gives pulses on ticks 0, 6, 12, …
- [ ] C0.3 (feature) dsp::ladder_bjt LadderConfig (LP onset, k at full, drive scale, HP window) as D-062 planned; Kettle passes its constants (deps: C0.0) — Kettle ladder tests and renders bit-identical; a test config with onset 0.7 self-oscillates from 0.7 and rings down at 0.67
- [ ] C0.4 (feature) Envelope options: gate hold (attack, hold at peak, decay on release), attack lockout (edges ignored during attack), held state (attack then hold until released), in dsp::decay_env or a sibling dsp::ad_env (deps: C0.0) — Kettle envelope tests and renders bit-identical; unit tests for each option, including a gate that ends during the attack
- [ ] C0.5 (feature) kit::clockdiv and kit::quantize: K dividers 1..16 of a pulse stream with reset and OR/XOR merge per target; scale tables in cents with nearest-degree snapping and a root (deps: C0.0) — unit tests: /2 and /3 under OR advance on pulses 0, 2, 3, 4, 6; under XOR on 2, 3, 4 (not 0, 6); every table round-trips its degrees within 0.01 cent; no allocation
- [ ] C0.6 (feature) MIDI CC and mono notes: Instrument::midi_cc with an empty default (WASM ABI 8, processor.ts too), midi.ts forwards CCs on the set channel, render event {"type": "cc"}, kit::cc14 MSB/LSB pairing, kit::notes::MonoNotes with low/high/last priority (deps: C0.0) — kit tests; Fivefold and Kettle WASM parity green; a Playwright fake-MIDI CC reaches a test engine
- [ ] C0.7 (feature) Panel buttons in the kit: a cycling button with an LED row, a tri-state button (blinking third state), long-press second functions with a keyboard path, lights from indicators; a patch-bay jack that takes no cable, with a light (deps: C0.0, L3) — Playwright desktop and phone, axe clean, generic UI specs green for every instrument
- [ ] C0.8 Phase C0 verifier sign-off, feature mode (deps: C0.1, C0.2, C0.3, C0.4, C0.5, C0.6, C0.7) — verifier PASS logged
```

### C1 — Spec (model)
```
- [ ] C1.1 (model) spec/colander/controls.json to an engine table: value laws from SPEC §1–§2 (and the §5 provisional values), QUANTIZE / SEQ OCT / EG / ASSIGN / rhythm SEQ buttons as stored stepped controls (feature decision: programs keep them), jacks with ranges and normals, "preview" removed; gen_patch writes crates/colander/src/params.rs, the init patch and the web table (deps: C0.1, L6) — controls lint passes for colander; test_c1_controls: every jack range and normal equals SPEC §3; gen_patch --check clean
- [ ] C1.2 (model) DECISIONS entries for SPEC §5 rows 1–10 and 30 (pitch, subs, PWM, quantizer, tolerances), each with the provisional value and the reason (deps: C1.1) — every row cites its entry; SPEC §5 "Settled in" column filled
- [ ] C1.3 (model) DECISIONS entries for SPEC §5 rows 11–29 (mixer, ladder, envelopes, VCA, output, clock, rhythm, triggers, gates, MIDI) (deps: C1.1) — as C1.2
- [ ] C1.4 Phase C1 verifier sign-off, hardware mode (deps: C1.1, C1.2, C1.3) — verifier PASS logged
```

### C2 — Voice incl. subharmonic dividers (model)
```
- [ ] C2.1 (model) dsp::saw_vco on dsp::blosc: saw and pulse at ±5 V, PW 1..99 % over −5..+5 V, exact 1 V/oct (deps: C1.2) — tracking < 5 cents over C2..C9 at slop 0; duty 1 % and 99 % ±0.5 % at ∓5 V; alias of a 4 kHz saw at 48 kHz 4x below −60 dBFS
- [ ] C2.2 (model) dsp::subdiv: divide-by-N (1..16) of a VCO's phase, phase-locked, band-limited saw and pulse sharing the VCO's PW, new N at the reload (deps: C2.1) — for N = 1..16 the sub's period is exactly N VCO periods (no drift over 10 s); a divisor change lands at the sub-cycle boundary; alias of /1 at 4 kHz below −60 dBFS
- [ ] C2.3 (model) Oscillator section: WAVE modes (square / PWM-from-SUB-1 / saw on VCO and subs), PWM inputs and normal, sub divisor from knob + SUB input + sequencer step (deps: C2.2) — unit tests per SPEC §1 and the D-entries: each WAVE mode's three waveforms; a patched PWM input breaks the normal; ±5 V at the SUB input reaches /1 and /16 from the knob centre
- [ ] C2.4 (model) Pitch path: VCO FREQ law, kit::quantize with the four scales, SEQ OCT step span, MIDI transpose slot, fine tune, the 10 kHz internal ceiling, CV inputs after it, VCO 1 input normalled to VCO 2 (deps: C2.1, C0.5, C1.2) — knob ends C4 and C8 within 1 cent; every quantize mode gives its scale within 1 cent over C4..C8; ±1/±2/±5 octave step spans; the internal path stops at 10 kHz, the CV input passes it
- [ ] C2.5 (model) Mixer and filter: six linear levels into the saturating sum, ladder LP with Colander's LadderConfig, CUTOFF law and input, VCF EG amount (deps: C0.3, C1.3) — slope 24 ± 1.5 dB/oct; self-oscillation from the D-entry point, a sine within 3 % of the cutoff (THD < 3 %); CUTOFF input 1 V/oct within 2 %; 400 random settings bounded
- [ ] C2.6 (model) Envelopes and VCA: two AD envelopes with attack lockout, gate hold and Held; VCA from EG + VCA input; VOLUME after the VCA to both outputs (deps: C0.4, C1.3) — attack 1 ms/10 s and decay 5 ms/10 s ends within ±10 % (tools/measure_env.py); a trigger during attack is ignored; Held holds both EGs at peak
- [ ] C2.7 (model) crates/colander engine + kit::Instrument + crates/colander-wasm; register in tools/instruments.py, render CLI, fuzz and parity (deps: C2.3, C2.4, C2.5, C2.6, C1.1) — render CLI renders a held note; allocation guard green; fuzz 1,000 cases clean; WASM real-time factor ≥ 8 (six oscillators, ladder at 4x)
- [ ] C2.8 (model) Render-level measurements: sub ratios f/N on renders for N = 1..16 on both VCOs, envelope range ends, the output peak with all six sources at full (deps: C2.7) — ratios within 0.1 cent; envelope ends within ±10 %; peak ≤ 1.0 over 500 random patches
- [ ] C2.9 Phase C2 verifier sign-off, hardware mode (deps: C2.8) — verifier PASS logged
```

### C3 — Sequencers, rhythm, clock, MIDI (model + feature)
```
- [ ] C3.1 (model) Clock: TEMPO 0.333..50 Hz, CLOCK input edges override it, MIDI clock (6 ticks per pulse, kit::midiclock) overrides both; CLOCK out only while playing (deps: C2.7, C0.2) — pulses on the grid ±1 sample at 20 and 3000 BPM; source priority tests; no CLOCK out while stopped
- [ ] C3.2 (model) Rhythm generators: four kit::clockdiv dividers (knob + RHYTHM input), SEQ 1 / SEQ 2 assignment, OR/XOR logic, reset to the downbeat (deps: C3.1, C0.5) — the generators /2, /3, /5, /7 on one sequencer repeat after exactly 210 pulses; XOR per the D-entry; RHYTHM input ±5 V from the knob centre reaches /1 and /16
- [ ] C3.3 (model) Sequencers: two StepSeq<4> on the rhythm pulses, STEP knobs through SEQ OCT and QUANTIZE, ASSIGN OSC / SUB 1 / SUB 2, SEQ and SEQ CLK outputs (with the hold modes), step indicators (deps: C3.2, C2.4) — scripted patterns give the expected pitch per step; a SUB-assigned step changes the divisor by the D-entry amount; SEQ outputs ±1/±2/±5 V and ±5 V when decoupled
- [ ] C3.4 (model) Transport and triggers: PLAY button and jack, RESET trigger and gate hold (NEXT while held), NEXT, TRIGGER button by EG mode, EG off/on/Held, the trigger merge into both EGs, TRIGGER out 1 ms (deps: C3.3, C2.6) — engine tests for each sentence of SPEC §2 Transport; Held ignores TRIGGER (1.1.0); TRIGGER out pulse 5 V 1 ms
- [ ] C3.5 (feature) MIDI: notes (stopped: both VCOs from C4, gate the EGs, kit::notes priority; running: transpose), the CC table (14-bit VCO frequencies, SUB FREQ bands, EG times, CC 113, CC 91), START/STOP/CONTINUE, channel and transport settings (deps: C3.4, C0.6) — engine tests per SPEC §4 (CC 103 value 0 → /16, 127 → /1; CC 4/36 at 16383 → +2.5 oct); a scripted 24-ppqn clock steps on the expected ticks
- [ ] C3.6 Phase C3 verifier sign-off (deps: C3.1, C3.2, C3.3, C3.4, C3.5) — verifier PASS logged
```

### C4 — Patch bay (feature)
```
- [ ] C4.1 (feature) Colander jacks on kit::patchbay (17 in × 15 out): normals (VCO 2 ← VCO 1 input, PWM ← SUB 1 saw in WAVE middle, CLOCK ← internal), the scalings of SPEC §3 and the D-entries, gate inputs through kit::gate, MIDI IN as a no-cable jack (deps: C3.4) — every normal reproduced unpatched and broken by a 0 V cable; each input moves its target by the stated amount; allocation guard covers set_cable
- [ ] C4.2 (feature) The bay on the Colander page: the 8 × 4 grid at the original's positions, cables in the patch (format v2), the MIDI IN light (deps: C4.1, C5.1, C0.7) — Playwright desktop and phone; patch round trip with cables
- [ ] C4.3 Phase C4 verifier sign-off (deps: C4.1, C4.2) — verifier PASS logged
```

### C5 — Page, presets, ship (feature)
```
- [ ] C5.1 (feature) /colander/ page: panel in the desktop look at the original's places, step lights, QUANTIZE and SEQ OCT LED rows, ASSIGN and rhythm SEQ lights, EG tri-state, PLAY light, long-press functions; lander entry; playable in a rack slot; Settings: MIDI channel, transport, note priority, rhythm logic, fine tune (deps: C3.5, C0.7, K0.3) — generic UI specs green for Colander; Playwright: fake-MIDI start + clock moves the step lights; long-press QUANTIZE decouples the SEQ outputs (debug hook)
- [ ] C5.2 (feature) 12 factory programs with our own names: chords from sub ratios, polyrhythm riffs, a filter-ping kick, drones, PWM pads, just-intonation chords (deps: C5.1, C4.2) — listening page renders them; no clipping; loudness within ±3 LU of the median
- [ ] C5.3 Listening session: Colander programs, sub chords in each quantize mode, filter chirp and self-oscillation [HUMAN] (deps: C5.2) — user notes in PROGRESS; open /colander/listen/ (Pages or `npm --prefix web run dev`), play each render and live; on /colander/ load a program, Start audio, PLAY, turn the SUB FREQ and RHYTHM knobs and CUTOFF/RESONANCE
- [ ] C5.4 Colander verifier sign-off (deps: C5.1, C5.2, C4.3, C3.6) — verifier PASS logged
```

Counts: C0 9 (8 open), C1 4, C2 9, C3 6, C4 3, C5 4 — 35 tasks, 6 of them sign-offs and 1 HUMAN.

## 5. Risks and decisions to expect

- **Sub divider band-limiting and timing.** A sub at f/N reset by the VCO's own cycles must stay band-limited at /1 (up to 10 kHz) and at the saw's reset. A divisor change mid-cycle must not click unless the hardware would. Divider-based subs that "glitch" are plausible on hardware too. Decide where N reloads (SPEC §5 row 6) in C1; a recording would settle it.
- **CPU.** Six oscillators, PWM and a 4x ladder: about 1.5x Kettle's voice. If the WASM real-time factor falls under 8, run the subs at 2x (they are BLEP-corrected anyway) or share one oversampler for both VCOs' subs. Measure in C2.7 before optimizing.
- **Quantizer details.** 8-ET degrees, 12-JI ratios, the root, and whether the quantizer sees the knob + step sum or each part are all UNVERIFIED and audible: they decide which chords the original makes. Recordings of the four modes would settle them. Until then, the D-entries say so and the listening session (C5.3) checks them by ear.
- **SUB and RHYTHM CV scaling, sequencer-to-sub mapping.** Not stated. They decide how patches from the manual's charts sound. Provisional: 16 steps over 10 V, as the CC bands.
- **Envelope lockout semantics.** The attack lockout plus gate hold plus Held have corner cases: a gate ending in the attack; Held entered mid-decay; TRIGGER in Held before and after 1.1.0. Write them as tests in C0.4/C2.6 and pick 1.1.0 behaviour (DECISIONS).
- **TRIGGER out sources.** The manual's drawing and text disagree (SPEC §2). A D-entry picks the text.
- **MIDI clock takeover.** The original follows a MIDI clock whenever it is present [CM p.24]. Kettle chose a setting to stop a stray DAW clock taking over (D-066). Colander should share that decision: auto-follow (the original) with a setting to ignore MIDI clock. This is a feature decision in C3.5.
- **Firmware version.** The manual is version 1; firmware 1.1.0 changed SEQ CLK phase, TRIGGER in Held and note transpose [CF]. Colander takes 1.1.0 where it is documented (one DECISIONS entry).
- **Kit changes touching Kettle.** The moves in C0.1–C0.4 must keep Kettle bit-identical. Each task's acceptance says so; the goldens and parity tests are the guard.
- **Long-press on phones.** A long press competes with scrolling and the swipe pages. Keep the Settings path for every hold function, so no function depends on the gesture alone.
- **Controls.json concurrency.** Another task (L5/L6) is adding panel positions to controls.json. C1.1 waits for L6, so the two do not edit the file at once.
