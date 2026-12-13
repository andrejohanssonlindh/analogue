# Whisk — plan

A semi-modular analog synthesizer in the browser, built from the instrument kit
(`docs/kit/README.md`). Its voice has two parallel paths, a wavefolder and a filter. It is
played by two generative bit sequencers.

Whisk is our own name. It follows a 2024 desktop "parallel generative" analog synthesizer.
Its product name, maker name and logo never appear in the UI, artwork or product name.
This document calls it **the original**. Its owner's manual is `refs/laby/manual.pdf`
(62 pages, text dump `refs/laby/manual.txt`, gitignored). The facts are in
`spec/whisk/SPEC.md`, the citations in `spec/whisk/sources.md`, and the panel in
`spec/whisk/controls.json` (preview form since V1).

User request (2026-12-12): plan Skillet, Colander and Whisk, then start.

## 1. Goal and what "done" means

- Playable at `/whisk/` on desktop and phone, listed on the lander, and live in the rack (`/rack/`) in place of the panel-only preview.
- **Voice:**
  - a sine VCO with thru-zero FM from a wide-range triangle MOD VCO;
  - a ring modulator;
  - variable-tone noise;
  - a saturating four-channel mixer;
  - a smooth voltage-controlled wavefolder with BIAS;
  - a 2-pole state-variable filter morphing LP→BP;
  - the ORDER switch (parallel / VCW→VCF / VCF→VCW);
  - two VCAs on EG2, the BLEND crossfader, VOLUME and a utility mixer;
  - two decay-only envelopes with EG TRIG MIX.
- **Sequencers:**
  - two 8-bit generative sequencers with stored random voltages, play and write heads, LENGTH, BIT SHIFT, BIT FLIP and CORRUPT;
  - CHAIN to 16 steps, a 16-mode quantizer, BUFFER, RESET and ADVANCE;
  - internal TEMPO, per-sequencer clock inputs, and MIDI clock with division and the 5 s fallback;
  - MIDI Start/Stop/Continue/Song Position 0, and Note On transpose and keyboard play.
- **Patch bay:** the 32-point bay (20 in, 12 out) with every normal of SPEC §3, including the ORDER-dependent audio normals.
- **Seeded randomness:**
  - every random draw (bit-flip voltages, CORRUPT) comes from seeded streams;
  - a render is reproducible from its seed and events;
  - the page keeps a seed setting with a "new seed" action.
- Same engineering bar as Fivefold and Kettle:
  - no allocation in `process()`;
  - measured acceptance criteria;
  - a verifier PASS per phase.
- Ships in 6 phases (W0–W5). Kit work comes first; Kettle's sequencer and clock helpers move into the kit, where Skillet and Colander use them too.

## 2. What is known (research, 2026-12-12)

Sources (spec/whisk/sources.md):
- [WM] the owner's manual, primary;
- [WS] the Sound On Sound review (Aug 2024);
- [WR] the MusicRadar review (Jul 2024).

No circuit-level source exists. SPEC §1–§3 hold the facts with page citations. SPEC §5
lists 36 UNVERIFIED items, each with a provisional value. In short:

### Voice (SPEC §1)
- **VCO:** sine, ~20 Hz–~5 kHz [WM p.25].
- **MOD VCO:** triangle, LO to ~1.3 kHz [WM p.26], down to LFO rates [WR]; sync resets while high [WM p.39].
- **FM:** thru-zero from the MOD VCO into the VCO, keeping the VCO in tune [WM p.19, p.26].
- **Modulation:** each VCO has a bipolar EG1 AMT and a SEQ AMT that tracks the quantized sequence at full (QTZ) [WM pp.25–26].
- **Ring and noise:** ring modulation of the two VCOs [WM p.27]; noise with a TONE control [WM p.28].
- **Mixer:** each channel is unity at noon [WS] and overdrives above noon [WM pp.27–28].
- **Wavefolder:** a diode-transistor hybrid with smoothed breakpoints [WM p.28].
  - FOLD runs from clean to maximum [WM p.29].
  - BIAS adds ± DC offset for asymmetric folding [WM p.21, p.30].
  - Fold CV = FOLD knob + EG1/CV AMT × (FOLD jack ← EG1) + SEQ1 AMT × SEQ1 CV [WM p.59].
- **Filter:** 2-pole state-variable, LP↔BP crossfade, ~20 Hz–~20 kHz [WM pp.30–31].
  - Resonance goes up to *near* self-oscillation [WM p.31] and does not cut the low end [WM p.22].
  - Cutoff CV = knob + EG1/CV AMT × (CUTOFF jack ← EG1) + SEQ2 AMT × SEQ2 CV [WM p.59].
- **ORDER:** three routings [WM p.33]. The switch selects the normals of VCW IN and VCF IN [WM p.59].
- **VCAs and BLEND:** two VCAs on EG2 (VCA CV jacks normalled to EG2, 0..+8 V) [WM pp.41–42]; BLEND crossfades their outputs [WM p.32].
- **Envelopes:** EG1 and EG2 are decay-only, no attack, ~10 ms to >5 s [WM p.34].
- **Triggers:** EG TRIG MIX balances SEQ1/SEQ2 trigger velocities [WM p.34]. The TRIGGER line feeds both EGs; patching EG2 TRIG takes EG2 off it [WM p.45].

### Sequencers (SPEC §2)
- **Bits and heads:**
  - A bit flipped on gets a uniform-random voltage in ±5 V [WM p.11].
  - The play head reads; the write head flips and corrupts [WM p.11, p.36].
  - The write logic is new bit = last bit XOR (BIT FLIP button OR jack OR CORRUPT) [WM p.58].
- **CORRUPT:**
  - Below noon it changes on-bit voltages with probability up to ~25 %.
  - Above noon, voltage changes rise to ~50 % and bit flips from 0 to ~50 % [WM p.16].
- **Editing:**
  - LENGTH 8→1→8 [WM p.15]; BIT SHIFT rotates within LENGTH, and with RESET rotates back [WM p.15].
  - CHAIN to 16 steps, with a SEQ2 play-head offset [WM p.18, p.35, p.37].
  - BUFFER: one memory, save / recall / clear [WM p.17, p.35, p.37].
- **Quantizer:** 16 modes, nearest scale note; CV RANGE attenuates before it [WM p.16, p.38].
- **Clocks:** CLOCK 1 ← internal or MIDI clock; CLOCK 2 ← CLOCK 1 [WM pp.43–44].
- **MIDI:**
  - Clock: 24 PPQN with division 1–16; it auto-switches the master clock and falls back after 5 s [WM p.47].
  - Transport: Start, Stop, Continue and Song Position 0 [WM p.47].
  - Note On transposes the quantized root, and triggers while stopped [WM p.47].
- **Global settings:** RESET IN also recalls the buffer (option); unipolar CV outs (option); MIDI channel, OMNI by default [WM p.37, p.46].

### Browser translations (our design, feature tasks)
- **Button combos become explicit controls** (the original needs held-button combos [WM p.37]):
  - a QTZ mode selector with the 16 names;
  - write-head offset +1 and reset per sequencer;
  - chained SEQ2 offset and snap;
  - length reset and rotate reset;
  - Save, Recall and Clear buffer.
  - A "Sequencer" strip on the page holds them; they are not panel knobs.
  - The original's combos also work as keyboard shortcuts (held key + key) on desktop.
- **Boot-time global settings live in the settings sheet:** MIDI channel (OMNI, 1–16), MIDI clock division, CV out polarity, RESET IN mode and the random seed.
- **Bit LEDs.** Two rows of 8 lights, driven by indicators (bitmasks: on bits, play head, write head, length). Clicking a light is BIT FLIP at that bit, so phones can draw rhythms. The original can only flip at the write head [WM p.35], so this is an extension. It is marked `extended` and hidden unless Extended features is on.
- **Sequencer state in programs.** The original has no presets [WM p.48]. A Whisk program stores the panel, the cables and the sequencer state:
  - bits, voltages, lengths, offsets and rotation;
  - chain, QTZ mode and buffer.
  - This is the kit's patch format v3 `state` block (W0.3). Loading a program does not reseed the random streams.
- **Seeded randomness.**
  - Each random purpose has its own stream from `dsp::rng::Rng::stream(seed, k)`, e.g. SEQ1 flip voltages, SEQ1 CORRUPT, SEQ2 flip voltages, SEQ2 CORRUPT.
  - CORRUPT draws a fixed number of values at every write-head pass, whatever the knob says. So turning CORRUPT does not shift later draws, and a render with the same seed and events is bit-identical.
  - The page stores the seed in settings. "New seed" picks one from `crypto.getRandomValues` and saves it. That is the only unseeded value, and it is recorded.
- **MIDI jack.** Drawn in the bay in the original's position. It takes no cable (a kit `data` jack kind, W0.6). Web MIDI in and render `midi` events feed it.
- **Rack.** The rack's Whisk slot gets the live engine instead of the preview panel (W5.1).

## 3. Architecture (reuse first)

| Need | Kit part | New work |
|---|---|---|
| WASM host, worklet, settings, storage, programs, lander, rack | `web/src/kit/*`, `crates/kit` `export_wasm!` | none |
| Panel knobs/levers/buttons, scale look | `kit/ui/panel.ts` (L2 look, levers: ORDER is a 3-position lever already) | none |
| Parameter table, patch format | `tools/gen_patch.py --instrument whisk` | controls.json from preview to engine form (W1.3) |
| Value laws (panel → physical) | Kettle's `map::Law` (crates/kettle/src/map.rs) | **move** to `kit::law` (W0.2) |
| Gate inputs with hysteresis | Kettle's `jacks::Gate` | **move** to `kit::gate` (W0.1) |
| MIDI clock ticks → steps, Start/Stop/Continue | Kettle's `SCALE_TICKS` / `midi_ticks` logic in `crates/kettle/src/lib.rs` | **move** to `kit::midiclock`: a division table given by the instrument, START on the first tick, an optional auto-switch with a timeout (Whisk 5 s), Song Position 0 (W0.1, W0.3) |
| Internal clock with sub-sample timing | `kit::stepseq::StepSeq` | used as the TEMPO clock generator (`StepSeq<1>`) |
| Quantizer | — | **new** `kit::quantize`: scales as semitone sets, nearest note, root transpose, deterministic ties. Shared with Colander's quantizer (W0.4) |
| Sequencer state in programs | patch format v2 (cables) | **new** kit: optional `Instrument::STATE_LEN`, `state()` / `set_state()`, ABI 8, patch format v3 `state` array in the Python, Rust and web models. Shared with Skillet's step memory (W0.3) |
| MIDI Song Position | `input/midi.ts` routes real-time bytes only | **new**: `midi_song_position(beats)` in the trait and ABI 8; midi.ts routes 0xF2 (W0.3) |
| Step/bit lights | Kettle's step lights in `instruments/kettle/main.ts` | **move** to `kit/ui/leds.ts`: rows of lights from bitmask indicators, with colours per state and optional click-to-toggle (W0.5) |
| Data-only jack (MIDI) | `kit/ui/patchbay.ts` | jack `kind: "data"`: drawn, no cables (W0.6) |
| Seed setting | `ui/settings.ts` | kit helper for a seed field and a "New seed" button (W0.6) |
| Sine VCO with thru-zero FM, triangle MOD VCO with sync | `dsp::blosc` (BLAMP triangle), `dsp::osc` (CEM3340 TZFM break points), `dsp::expconv` | **new** `dsp::tzfm`: sine core with thru-zero linear FM (phase runs backwards through 0 Hz), oversampled (W2.1) |
| Ring modulator, noise tone | `dsp::rng::WhiteNoise`, `dsp::pink` | **new** `dsp::ringmod` (product + soft clip); **new** `dsp::tilt` (variable-tone noise filter) (W2.2) |
| Saturating mixer | `dsp::softsat` | per-channel gain law plus tanh per channel and at the sum (W2.2) |
| Wavefolder | — | **new** `dsp::wavefold`: smooth folder (no hard breakpoints), bias, first-order ADAA plus 2x/4x `dsp::oversample` (W2.3) |
| 2-pole state-variable filter | `dsp::filter` (OTA ladder) is a different topology | **new** `dsp::svf2`: TPT/ZDF SVF, LP and BP outputs, morph, optional tanh integrators, no self-oscillation (W2.4) |
| Decay-only envelopes | `dsp::decay_env` (attack, velocity-decay scaling 0.8..1 fixed) | add options: zero attack and no velocity-decay scaling (Kettle unchanged) (W2.5) |
| VCAs | `dsp::vca` (OTA) | linear VCA variant if D-entry says linear (W2.5) |
| Bit sequencer | — | **new** `crates/whisk/src/seq.rs`: two 8-bit rows plus voltages, heads, LENGTH, rotate, flip, CORRUPT, chain, buffer. Engine-local until a second instrument needs it (W3) |
| Patch bay 20 × 12 | `kit::patchbay::PatchBay<I, O>`, `ui/patchbay.ts` with `pos` grid | `crates/whisk/src/jacks.rs`: normals, including the ORDER-dependent ones (W4.1) |
| Render CLI, fuzz, parity | per instrument since K0.2 | add `whisk` entries |

New kit parts are instrument-neutral. Each gets a line in `docs/kit/README.md` and its own
tests. Kettle's behaviour and renders stay bit-identical after the moves.

## 4. Phases

The process follows CLAUDE.md:
- model tasks are proven against SPEC facts or a W1 DECISIONS entry;
- feature tasks are proven by tests;
- one full check per commit;
- the verifier runs once per phase, in hardware mode for model phases and feature mode for feature phases.

The task lines below go into TASKS.md as written.

### W0 — Kit prerequisites (feature)
```
## Whisk — Phase W0: kit prerequisites (feature; docs/instruments/whisk/PLAN.md §4)
- [x] W0.0 Review and approve the Whisk plan (docs/instruments/whisk/PLAN.md): name, scope, browser translations [HUMAN] (deps: V1) — user asked to plan all three and start, 2026-12-12
- [ ] W0.1 kit::gate and kit::midiclock from Kettle: Schmitt gate edges; MIDI clock divider with an instrument-given ticks-per-step table, START on the first tick, CONTINUE, STOP, optional auto-switch to MIDI with a timeout (feature) (deps: W0.0) — Kettle renders bit-identical (K3.2 tick test and parity green); midiclock unit tests: every table entry steps on the expected ticks; auto-switch on the first tick and back after the timeout in samples
- [ ] W0.2 kit::law: Kettle's value laws (map.rs) and its JSON cross-check test made generic over an instrument's controls.json (feature) (deps: W0.0) — Kettle's controls_map test passes through the kit helper; kit grep names no instrument
- [ ] W0.3 Engine state and Song Position in the kit: optional Instrument STATE_LEN/state/set_state and midi_song_position, ABI 8 (Rust and processor.ts), patch format v3 `state` array (Python, Rust, web models), render CLI applies it, midi.ts routes 0xF2 (feature) (deps: W0.0) — v1/v2 patches of Fivefold and Kettle load unchanged; v3 round trip in all three models; bad state lengths refused; native = WASM for a state-carrying test instrument; allocation guard green
- [ ] W0.4 kit::quantize: scales as semitone sets (≤ 12 per octave), nearest-note quantization of volts with root transpose, ties to the lower note, unquantized pass-through (feature) (deps: W0.0) — property tests: output always on the scale ±1e-4 V; idempotent; monotone in the input; transpose by n semitones = shifted output
- [ ] W0.5 kit/ui/leds.ts: rows of lights from bitmask indicators (on, head, second head, length) with CSS-variable colours and optional click-to-toggle; Kettle's step lights move onto it (feature) (deps: W0.0) — Kettle Playwright step-light test unchanged and green; a11y (each light announces its state); click-to-toggle sends the action
- [ ] W0.6 Patch bay data jacks and the seed setting: jack `kind: "data"` drawn but refusing cables (UI, web patch model, Rust bay); kit settings helper for a seed field with a "New seed" button (feature) (deps: W0.0) — Playwright: a cable to a data jack is refused by drag and by keyboard; seed persists and Reset restores the default
- [ ] W0.7 Phase W0 verifier sign-off, feature mode (deps: W0.1, W0.2, W0.3, W0.4, W0.5, W0.6) — verifier PASS logged
```

### W1 — Spec (model)
spec/whisk/SPEC.md and sources.md were drafted with this plan. W1 settles their UNVERIFIED
list and turns the preview controls.json into the engine's source of truth.
```
## Whisk — Phase W1: spec (model)
- [ ] W1.1 DECISIONS entry for the voice unknowns of SPEC §5 rows 1–21 (ranges, depths, laws, wavefolder and filter models, envelope curve, trigger-mix law, output level), each with options, the manual facts it must meet and the choice (model) (deps: W0.0) — every row 1–21 points at the entry; SPEC §5 updated with the entry number
- [ ] W1.2 DECISIONS entry for the sequencer, clock and MIDI unknowns of SPEC §5 rows 22–36 (thresholds, tempo, pulse widths, random distribution, CORRUPT law, read/write order, BIT FLIP sampling, held CV, CV RANGE law, scale note sets, unipolar map, chained length, buffer contents, MIDI division table, transpose reference) (model) (deps: W0.0) — every row 22–36 points at the entry
- [ ] W1.3 spec/whisk/controls.json from preview to engine form: value laws and units from W1.1/W1.2, resolution, scope, jacks with ranges, normals and the data kind; `preview` removed; gen_patch for whisk; register whisk in tools/instruments.py (model) (deps: W1.1, W1.2, W0.2, W0.6) — controls lint passes for whisk; gen_patch outputs current; the panel positions added after V1 are kept unchanged
- [ ] W1.4 Phase W1 verifier sign-off, hardware mode (deps: W1.3) — verifier PASS logged
```

### W2 — Voice (model)
```
## Whisk — Phase W2: voice (model)
- [ ] W2.1 dsp::tzfm sine VCO with thru-zero linear FM, and the triangle MOD VCO on dsp::blosc with reset-while-high sync (model) (deps: W1.1) — VCO 1 V/oct tracking < 5 cents over 6 oct at slop 0; knob ends within ±5 % of 20 Hz/5 kHz and the D-entry MOD VCO ends; with TZFM at every depth the carrier's fundamental stays within 1 cent of the unmodulated pitch (FM ratio 1:1 and 2:1); FM depth 0 exact; alias < −60 dBFS for a 5 kHz carrier at the maximum index at 48 kHz
- [ ] W2.2 dsp::ringmod, dsp::tilt noise and the saturating mixer (model) (deps: W1.1) — ring of two sines: carriers suppressed > 40 dB, sum and difference present; noise tone slopes at the knob ends and noon within ±0.5 dB/oct of the D-entry (Welch PSD, 50 Hz–10 kHz); a 5 V sine at noon passes at unity ±0.1 dB with THD < 1 %; THD rises monotonically above noon; mixer output bounded by the D-entry limit
- [ ] W2.3 dsp::wavefold: smooth folder with BIAS, ADAA plus oversampling (model) (deps: W1.1) — FOLD 0 and BIAS 0: THD < 1 %; harmonic count rises monotonically with FOLD; BIAS 0: even harmonics < −60 dB; BIAS ≠ 0: even harmonics > −40 dB; transfer curve C1-continuous (no breakpoints: second difference bounded); alias < −60 dBFS for a 1 kHz sine at full fold at 48 kHz; fuzz-stable
- [ ] W2.4 dsp::svf2: 2-pole state-variable LP/BP with morph (model) (deps: W1.1) — LP slope 12 ± 1 dB/oct, BP skirts 6 ± 1 dB/oct; LP DC gain independent of RESONANCE within 0.5 dB; at maximum resonance the impulse response decays (no self-oscillation) and the peak height matches the D-entry Q ±10 %; cutoff ends 20 Hz/20 kHz ±10 %; FILTER MODE at noon = the mean of LP and BP; stable under audio-rate cutoff modulation (fuzz)
- [ ] W2.5 Envelopes, trigger mix, VCAs and BLEND: dsp::decay_env options (zero attack, no velocity-decay scaling; Kettle unchanged), linear VCA variant, BLEND crossfade (model) (deps: W1.1) — decay times at the knob ends within ±10 % of the D-entry (10 ms, > 5 s); attack < 1 sample; EG TRIG MIX velocities at CCW/noon/CW and for coincident triggers per D-entry; VCA at 8 V = unity ±0.1 dB, 0 V silent (< −90 dB); Kettle decay_env tests unchanged
- [ ] W2.6 crates/whisk engine, kit::Instrument, WASM crate, ORDER routing, U MIX, output stage, render and parity entries (model) (deps: W2.1, W2.2, W2.3, W2.4, W2.5, W1.3) — render CLI: the initialized panel (p.12) plus TRIGGER gives a decaying sine; ORDER engine tests (each routing reproduces the SPEC §1 signal order); allocation guard green; WASM real-time factor ≥ 10; native = WASM
- [ ] W2.7 Render-level measurements and headroom: tools/measure_env.py on EG1/EG2 renders at the knob ends; VCO and cutoff ends on renders; worst-case patch peak (model) (deps: W2.6) — times within ±10 %; peak ≤ 1.0 full scale over 500 random patches with sequencer hits (engine test)
- [ ] W2.8 Phase W2 verifier sign-off, hardware mode (deps: W2.7) — verifier PASS logged
```

### W3 — Generative sequencers, clock and MIDI (model + feature)
```
## Whisk — Phase W3: generative sequencers, clock and MIDI
- [ ] W3.1 Bit sequencer core (crates/whisk/src/seq.rs): two rows of 8 bits with voltages, play and write heads, LENGTH, BIT SHIFT with rotate-back, BIT FLIP (press, held, jack per D-entry), RESET, ADVANCE disabled while running, seeded voltage streams (model) (deps: W2.6, W1.2) — unit tests for every SPEC §2 statement with its page; same seed and events give identical voltages; another seed differs; allocation-free
- [ ] W3.2 CORRUPT: law per D-entry on the write head, a fixed number of draws per pass (model) (deps: W3.1) — Monte-Carlo over 100k passes: value-change p 0.25 ± 0.01 at noon and 0.50 ± 0.01 at full; flip p 0 below noon and 0.50 ± 0.01 at full; CCW leaves the pattern unchanged over 10k steps; moving the knob does not change later draws of the stream
- [ ] W3.3 Chain mode and offsets: 16-step chain, BIT SHIFT 1 rotates all 16 bits, BIT SHIFT 2 moves the SEQ2 play head, snap; write-head offset +1 and reset; chained length per D-entry (model) (deps: W3.1) — unit tests per SPEC §2 Chain and Write head statements
- [ ] W3.4 Quantizer and CV path on kit::quantize: CV RANGE law, the 16 modes, SEQ AMT at QTZ = 1 V/oct, unipolar setting, held CV on off bits (model) (deps: W3.1, W0.4) — every quantized output on its scale ±1 cent; VCO at QTZ follows SEQ1 CV within 5 cents (render); CV RANGE at 9 o'clock spans the D-entry range ±10 %; unipolar map per D-entry
- [ ] W3.5 Clocks and triggers: TEMPO clock on kit::stepseq, CLOCK 1/2 normals, CLOCK and SEQ TRIG outputs, EG TRIG MIX into TRIGGER, EG2 TRIG take-over (model) (deps: W3.1, W2.5, W0.1) — steps on the grid ±1 sample at the tempo ends; CLOCK 2 follows a cable at CLOCK 1; patched EG2 TRIG: TRIGGER fires EG1 only; pulse widths per D-entry
- [ ] W3.6 BUFFER save/recall/clear and the RESET IN mode (model) (deps: W3.3) — save then CORRUPT then recall restores bits, voltages, lengths, offsets, chain and QTZ mode exactly; clear per D-entry; RESET IN recall mode recalls on a rising edge
- [ ] W3.7 MIDI: clock with division 1–16 and the 5 s fallback on kit::midiclock, CLOCK jacks override MIDI, Start/Stop/Continue/Song Position 0, Note On transpose and stopped-trigger, channel OMNI/1–16 (model) (deps: W3.5, W0.1, W0.3) — scripted streams: steps on the expected ticks for every division; internal clock resumes 5 s (in samples) after the last MIDI message; a CLOCK 1 cable wins over MIDI; note 67 in Major shifts the root 7 semitones; a note while running does not trigger; wrong-channel notes ignored
- [ ] W3.8 Sequencer state in programs: STATE through W0.3 (bits, voltages, lengths, offsets, rotation, chain, QTZ mode, buffer); indicators for the bit lights (bitmasks) (feature) (deps: W3.6, W0.3) — v3 round trip; with CORRUPT 0 a program renders identically under any seed; with CORRUPT > 0 renders are identical per seed; allocation guard covers state, indicators and every action
- [ ] W3.9 Phase W3 verifier sign-off, hardware mode for W3.1–W3.7 and feature mode for W3.8 (deps: W3.2, W3.3, W3.4, W3.6, W3.7, W3.8) — verifier PASS logged
```

### W4 — Patch bay (feature)
```
## Whisk — Phase W4: patch bay (feature)
- [ ] W4.1 crates/whisk/src/jacks.rs: 20 in × 12 out on kit::patchbay with every normal of SPEC §3 (VCW IN / VCF IN following ORDER, EG1 → FOLD/CUTOFF through EG1/CV AMT, EG2 → both VCA CVs, ring → U MIX 1, internal clock → CLOCK 1 → CLOCK 2, TRIGGER line → EG2 TRIG), jack scaling and thresholds per W1.2 (deps: W3.5, W1.3) — engine tests: every normal reproduced unpatched and broken when patched, for all three ORDER positions; outputs stay in their SPEC ranges over fuzz
- [ ] W4.2 Patches from the manual's tips: MOD VCO → BIT FLIP 1, EG2 → BIT FLIP 1, SEQ1 TRIG → VCO 1V/OCT, an external CV into a VCA CV, U MIX as a submix into VCW IN [WM pp.24, 50–51] (deps: W4.1, W3.8) — each renders without NaN, DC or runaway, reproducibly per seed; native = WASM with cables
- [ ] W4.3 Phase W4 verifier sign-off, feature mode (deps: W4.1, W4.2) — verifier PASS logged
```

### W5 — Page, presets, ship (feature)
```
## Whisk — Phase W5: page, presets, ship
- [ ] W5.1 /whisk/ page and rack slot on the live engine: panel from controls.json, bay with the data MIDI jack, bit lights on kit/ui/leds.ts, transport buttons, lander entry, the rack's Whisk slot plays (deps: W3.8, W4.1, W0.5, W0.6) — generic UI specs green for Whisk; Playwright: Run moves the play-head light; TRIGGER sounds (meter above −40 dBFS); the rack slot plays on the shared audio context
- [ ] W5.2 Sequencer strip and settings: QTZ mode selector, write-head offset/reset, chain offset/snap, length and rotate reset, Save/Recall/Clear buffer, keyboard combos; settings for MIDI channel, MIDI clock division, CV polarity (as built, D-140: the strip replaces keyboard chords, and the MIDI clock division is a strip selector beside QTZ), RESET IN mode and seed (deps: W5.1) — Playwright for each control and setting; fake MIDI clock moves the lights; fake MIDI notes on the set channel transpose and (stopped) trigger
- [ ] W5.3 12 factory programs with sequencer states: the manual's ten patch ideas (pp.48–53) under our own names (one contains the product name), plus a kick/percussion kit and a slow evolving drone (deps: W5.2, W4.2) — listening page renders them; no clipping; loudness within ±3 LU of the median; no protected names
- [ ] W5.4 Listening session: Whisk programs, the wavefolder (FOLD and BIAS sweeps), the filter (LP→BP, resonance) and CORRUPT drift [HUMAN] (deps: W5.3) — user notes in PROGRESS. How: open /whisk/listen/ (locally `npm --prefix web run dev`, then http://localhost:5173/whisk/listen/), play each render and press Play live; on /whisk/ load a program, Run, and turn FOLD, BIAS, CUTOFF, FILTER MODE and CORRUPT. Tell Claude what sounds wrong or right.
- [ ] W5.5 Whisk verifier sign-off (deps: W5.1, W5.2, W5.3, W4.3, W3.9) — verifier PASS logged
```

Task count: W0 8 (W0.0 done), W1 4, W2 8, W3 9, W4 3, W5 5. That is 37 in all, 6 of them verifier sign-offs and 1 HUMAN.

## 5. Risks and decisions to expect

- **The wavefolder model.** "Diode-transistor hybrid" with smoothed breakpoints [WM p.28] is all we know. No schematic, no measurements.
  - Options: (a) a sine folder, very smooth and few parameters; (b) a cascade of tanh-shaped fold cells (closer to a diode folder, with the smoothing as a softness parameter); (c) a triangle folder with rounded corners.
  - Pick by the SPEC facts: clean at FOLD 0, continuous folding with no audible onset, BIAS giving even harmonics.
  - Aliasing is the second risk. Folding a 5 kHz sine at full depth makes partials far above Nyquist. Budget ADAA and 4x oversampling, and measure the WASM real-time factor early (W2.3, then W2.6).
- **Thru-zero FM of a sine at audio rate** needs oversampling too, and both oscillators can be audio-rate at once. The CPU budget may force 2x with a quality fallback through the kit's `QualityGovernor`.
- **Sequencer semantics are underspecified.** These are W1.2 decisions, and tests can check only what the manual says:
  - read/write order within a clock;
  - BIT FLIP sampling;
  - held CV on off bits;
  - chained length;
  - buffer contents.
  - Recordings of the original's sequencer would settle them. None are planned (no hardware). Listening (W5.4) is the check.
- **Reproducibility under live interaction.**
  - Streams per purpose, a fixed number of draws per write-head pass, and no draws in UI code keep renders bit-identical per seed.
  - The live page is reproducible only given the same event timing, and that is acceptable.
  - The seed is part of the settings, not of the program; a program carries its sequencer state instead.
- **The tempo range is not in the manual**, nor in the reviews read. The provisional 0.5–40 steps/s is ours. A wrong guess only changes the knob law, not the engine.
- **Filter resonance** "near self-oscillation" but "restrained" [WM p.31][WS]: choose a maximum Q that rings audibly without oscillating, and test that it never sustains.
- **Button combos on phones.** The explicit sequencer strip (W5.2) replaces them. It must fit the phone's swipe pages; fall back to a menu if Playwright size tests fail.
- **Names.** One of the manual's patch-idea names contains the product name. The factory programs use our own names, and the generic UI spec's protected-name check covers them.
- **controls.json is changing under us.** Another task is adding panel positions to it now. W1.3 starts after that lands and keeps those fields.
