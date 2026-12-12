# Skillet — plan

Skillet is a monophonic semi-modular analog synthesizer with a 32-step sequencer, 64 pattern locations and a 32-point patch bay. It runs in the browser and is built from the instrument kit (`docs/kit/README.md`).

Skillet is our own name. It follows a 2015 desktop semi-modular mono synth, called **the original** here. Its owner's manual is `refs/m32/manual.pdf` (73 pages, not committed). Product names, maker names and logos never appear in the UI, artwork or product name.

User requests (2026-12-12):
- the user picked Skillet as the next engine;
- plan all three new instruments, then start.

The panel already exists in preview form (V1): `spec/skillet/controls.json`, shown in the rack. The facts are in `spec/skillet/SPEC.md`, the citations in `spec/skillet/sources.md`.

## 1. Goal and what "done" means

- Playable at `/skillet/` on desktop and phone, listed on the lander, and playable in a rack slot.
- **Voice**:
  - one VCO (saw/pulse, PWM, linear FM);
  - white noise and EXT. AUDIO through a voltage-controlled mixer;
  - a 4-pole transistor ladder with LP (resonant) and HP (the original's "non-resonant" HP);
  - an LFO up to audio rate (triangle/square);
  - one EG (attack, decay, sustain on/off);
  - a VCA with ON/EG;
  - glide;
  - the sequencer's accent.
- **Sequencer**: 32 steps, 8 banks × 8 patterns. Each step has note, gate length/tie, accent, rest, glide and ratchet 1–4. The sequencer also has:
  - swing amount and swing interval;
  - 24 clock divisions;
  - four playback orders;
  - KB mode with step-write recording, STEP mode, and live accent/mute/ratchet/transpose;
  - internal, MIDI and jack clocks with the original's priority rules.
- **Patch bay**: 18 inputs and 14 outputs with the original's four normals, a VC mixer, a mult and the 16-source ASSIGN output.
- **MIDI in**: notes, pitch bend with RPN depth, CC 5/64/65, program change (patterns, ASSIGN mode), channel pressure, clock/start/stop/continue.
- Same engineering bar as Fivefold and Kettle:
  - no allocation in `process()`;
  - seeded randomness;
  - reproducible renders;
  - measured acceptance criteria;
  - a verifier PASS per phase.
- Kit work comes first, so that Skillet and the two other new instruments share it (§3).

## 2. What is known (research, 2026-12-12)

Sources (full list in `spec/skillet/sources.md`):
- **[SM p.N]** — the original's owner's manual, PDF page N. This is the primary source. It describes every control, jack, sequencer function and MIDI message.
- **[SS]** — Sound On Sound review, January 2016. It adds the nominal EG times the maker quoted, a measured cutoff range, and the HP character.

### Voice
- **Signal path**: VCO + noise → MIX → VCF → VCA → VOLUME [SM p.11].
- **VCO**:
  - saw or pulse to the mixer; both on jacks at ±5 V [SM p.12][SM p.50];
  - FREQUENCY a little over ±1 octave [SM p.12];
  - 1 V/oct jack 8 Hz–8 kHz over ±5 V [SM p.49]; maximum about 16 kHz [SS];
  - KB CV 0 V = C4 [SM p.63];
  - pulse width 2–98 %, and modulation can reach 0/100 % [SM p.12];
  - linear FM jack ±5 V [SM p.50].
- **VCO and VCF modulation**:
  - source switches: EG (or the VCO MOD jack) / LFO [SM p.13][SM p.16];
  - VCO destination PW or frequency;
  - VCF polarity +/− [SM p.16].
- **LFO**:
  - triangle/square [SM p.14];
  - 0.1–350 Hz on the knob, about 600 Hz with CV [SM p.14];
  - CV ±5 V at centre gives 0.18–190 Hz [SM p.50].
- **Mixer**:
  - VCO ↔ noise/EXT. AUDIO;
  - voltage controlled and AC coupled [SM p.14][SM p.48].
- **Filter** — a 4-pole transistor ladder, 24 dB/oct, 20 Hz–20 kHz [SM p.15]:
  - LP is resonant and self-oscillates above 3 o'clock [SM p.15];
  - HP is "non-resonant"; resonance "reintroduces bottom end" [SM p.15] and gives a peaking response [SS];
  - at minimum cutoff the HP passes the mixer straight through [SM p.15];
  - CUTOFF and RES are voltage controlled, ±5 V at centre covering the full range [SM p.49].
- **EG** — attack, decay, and a SUSTAIN switch [SM p.16][SM p.17]:
  - ON is ASR with legato; OFF is AD with retrigger;
  - 0..+7.5 V [SM p.54];
  - attack 1.25–3000 ms and decay/release 1.25–7000 ms nominal, quoted by the maker [SS].
- **VCA**:
  - ON or EG [SM p.17];
  - VCA CV 0..+8 V (EG) / ±5 V (ON) [SM p.48].
- **Glide**: one knob, for keys, MIDI and sequencer [SM p.18]. Sequencer steps glide only where flagged [SM p.27].
- **Accent**: internal to VCF and VCA "at a fixed level" [SM p.19]; a "brief volume and brightness emphasis" [SM p.26].

### Sequencer
- **Memory**: 32 steps, 64 patterns in 8 banks [SM p.19].
- **Per step**: note, gate 1/8–8/8 (8/8 = tie), accent, rest, glide flag and ratchet 1–4 [SM p.25–28].
- **Per pattern**: end step, clock division, swing amount, swing interval [SM p.22][SM p.38].
- **Clock**:
  - internal 20–300 BPM with 24 divisions [SM p.55];
  - swing from −100 % to +100 %, with a swing interval independent of the step [SM p.20–22][SM p.29];
  - priority internal < MIDI < analog [SM p.56].
- **TEMPO jack**: four modes — CV, single clock advance (default), analog clock at a set PPQN, step address [SM p.56].
- **Transport**:
  - RUN/STOP pauses and resumes; RESET; HOLD [SM p.29];
  - jacks for all three [SM p.57];
  - live accent, mute, ratchet and transpose [SM p.30].
- **Playback order**: forward, reverse, pendulum, random [SM p.41]. Pre-arm for an external clock [SM p.41].
- **Modes**:
  - KB mode: live play, transpose, step-write record [SM p.24–28][SM p.43];
  - STEP mode: toggle steps, step edit, rotate, set end [SM p.37][SM p.45–46].
- **Pattern memory**: initialize, restore and save; save modes manual/auto/write-protect [SM p.32–33][SM p.39]; delay pattern change, load saved timing [SM p.38].
- **Setup**: eight global setup pages with documented defaults [SM p.59–62].

### Patch bay
- 18 inputs and 14 outputs in an 8 × 4 grid [SM p.23][SM p.10].
- Four normals: EXT. AUDIO ← noise, VCO MOD ← EG, MIX 1 ← 0 V, MIX 2 ← +5 V [SM p.11][SM p.50][SM p.51].
- **Utilities**:
  - VC MIX, a DC crossfader that is a 0..+5 V source when unpatched [SM p.52];
  - MULT, 1 → 2 buffered [SM p.52];
  - ASSIGN, with 16 sources [SM p.53].
- Ranges for every jack: SPEC §3.
- **Patch recipes in the manual**, used as acceptance tests in S4:
  - HP resonance via VCF → EXT. AUDIO [SM p.15];
  - the filter as a sine source [SM p.15];
  - saw + pulse via PULSE → EXT. AUDIO [SM p.12].

### MIDI
- **Port**: DIN in only. There is no out or thru [SM p.71][SS].
- **Channel**: 1–16 [SM p.57].
- **Notes**: note 0 = −5 V, note 120 = +5 V; notes transpose while running and enter notes while editing (velocity ≥ 96 = accent) [SM p.57][SM p.58].
- **Pitch bend**: ±1 octave by default, RPN 0..12 semitones [SM p.58].
- **CC**: 5, 64, 65, and 1/2/4/7 to ASSIGN [SM p.58].
- **Program change**: 1–64 for patterns, 71–86 for the ASSIGN mode [SM p.58].
- **Real time**: start, stop, continue and clock [SM p.58].

### Browser translations (our design, feature tasks)
- **SHIFT and button combinations**:
  - Panel buttons become momentary controls with press and release (kit work S0.1). Combinations work with the mouse plus keyboard, with two touches, and with a latching SHIFT on touch screens.
  - Every documented combination does what the manual says.
  - A long press is timed in the engine (SHIFT + RUN/STOP for one second, to save).
- **Shifted knob functions**:
  - The original's TEMPO and GLIDE "chase" back after SHIFT [SM p.20].
  - In the browser the knob widget shows the second function (swing, ratchet, swing interval, division, gate length) while the modifier is held, then shows its own value again. There is no chase, because a drawn knob has no physical position to catch up with.
  - One DECISIONS entry (S3.8).
- **Setup mode**:
  - A settings sheet with the setup pages and their defaults (S3.10). The button combination (SHIFT + RESET + SET END + STEP 8) is not needed.
  - Settings are global, as on the original.
- **Pattern memory**:
  - The 64 locations live in the engine and are kept in localStorage, with import and export of the whole memory as a file.
  - A program (panel + cables) also carries the active pattern and its timing, so factory programs are self-contained demos.
  - One DECISIONS entry (S5.2).
- **Step view**: an optional extended view of all 32 steps (note, gate, accent, rest, glide, ratchet), editable. The original shows these only on LEDs (S5.3).
- **Dead patch cable**: a plug with no source, which reads 0 V. The manual's sine-source recipe needs it (kit work S4.3).
- **MIDI out** of the KB/GATE as notes: not on the original. Optional extended feature (S5.6), using the kit's `NoteOut`.

## 3. Architecture (reuse first)

| Need | Kit part today | New work |
|---|---|---|
| WASM host, worklet, settings, storage, programs, lander, rack | `web/src/kit/*`, `crates/kit` `export_wasm!`, `/rack/` | none; add Skillet as a playable rack module (S5.1) |
| Parameter table, patch format, render CLI, fuzz, parity | `tools/gen_patch.py`, `crates/render`, `tools/fuzz.py`, `tools/parity_report.py` | Skillet entries; render events for momentary buttons and 3-byte MIDI |
| Panel knobs, levers, grid bay | `kit/ui/panel.ts` (scale knobs, levers), `kit/ui/patchbay.ts` (grid in the original's order) | **momentary buttons** with press/release and multi-touch (S0.1, kit) |
| VCO saw/pulse with PWM, linear FM | `dsp::blosc` (BLEP saw/pulse, PW), `dsp::expconv` | Skillet VCO wrapper: volts in, 1 V/oct, linear FM, PW modulation to 0/100 % |
| Ladder filter | `dsp::ladder_bjt` (LP/HP, tanh stages, ZDF; Kettle's HP resonance window) | **HP variant** as a new `Mode`/option (input-tap HP, resonance returns bass); Kettle's HP and goldens unchanged (S2.1) |
| EG | `dsp::env` (CEM3310 ADSR, RC), `dsp::decay_env` | A/D + sustain switch on `dsp::env` with sustain 1/0 and release = decay; legato rules in the engine |
| LFO up to 600 Hz | `dsp::lfo` (Fivefold's, sub-audio) | band-limited square at audio rate: reuse `dsp::blosc` pulse 50 % + triangle |
| Noise, mixer, VCA, output, soft limit | `dsp::rng`/`noise`, `dsp::softsat`, Kettle's output stage (D-063, D-068) | none |
| Glide | `dsp::smooth` (glide) | RC lag with knob time |
| Mono note handling (keys and MIDI), play-mode gating | in `crates/kettle` (K3.3) | **`kit::mono`**: last-note stack with legato flag, no allocation (S0.5, moves from Kettle) |
| Gate and clock inputs | `GateIn` edge detector in `crates/kettle/src/jacks.rs` (D-065) | **`kit::gatein`**: thresholds, hysteresis, sub-sample edges, minimum-slope option (S0.5, moves from Kettle) |
| MIDI clock divisions | `SCALE_TICKS` in `crates/kettle` (D-066) | **`kit::midiclock`**: any note value incl. dotted/triplet and non-integer tick counts (1/64 = 1.5 ticks), analog clock at N PPQN (S0.4, Kettle moves onto it) |
| Sequencer clock | `kit::stepseq` (internal rate, run/stop, advance, trigger, sub-sample hits) | **timing extensions**: variable step length (swing), ratchet sub-hits, gate-off times, ties (S3.2, kit) |
| Pattern data and memory | — | Skillet `seq` module: 64 × 32-step fixed arrays, edit and record state machine (S3.x, instrument crate) |
| MIDI beyond notes and real time | `kit::Instrument` (`note_on/off`, `midi_realtime`), `web/src/kit/input/midi.ts` | **`midi_message(status, d1, d2)`** in the trait and ABI 8; pitch bend, CC, pressure and program change reach the engine (S0.2, kit) |
| Non-control data in patches and state (a sequence) | patch format v2 (`cables`) | **data blocks**: patch format v3 `data` map, `Instrument::DATA`, ABI 8 exports (S0.3, kit) |
| LEDs (tri-colour location LEDs, step LEDs, tempo, MIDI) | indicators (`INDICATORS`, `onIndicators`); Kettle's step lights in page code | **`kit/ui/leds.ts`**: LED rows from indicators; Kettle's step lights move onto it (S0.6, kit) |
| Patch bay | `kit::patchbay` (one cable per input, normals, one-sample delay) | **dummy plug** (input broken to 0 V without a source) in Rust, patch format and UI (S4.3, kit) |
| Settings | `kit::Instrument::SETTINGS`, `MAX_SETTINGS` 16 | Skillet's setup has 13 values plus slop; fits, but see §5 |

**Shared with the other new instruments.** Colander and Whisk also have sequencers, clock inputs and MIDI. They are expected to use these kit parts:
- `kit::midiclock`;
- `kit::gatein`;
- `kit::mono`;
- momentary buttons;
- `midi_message`;
- `kit/ui/leds.ts`;
- the stepseq timing extensions;
- the dummy plug.

Data blocks serve any instrument whose sequence is not knobs.

Every new kit part is instrument-neutral: no instrument id in kit code, and the variants are options. Each one is added to `docs/kit/README.md` in the task that writes it.

**Where the sequencer runs.** All sequencer logic runs in the Rust engine, including the button state machine, pattern memory and setup values, so that renders reproduce performances from events. The page only sends control changes and button press/release, and shows indicators.

## 4. Phases

The process follows CLAUDE.md:
- **Model** tasks reproduce documented hardware behaviour. They are proven against SPEC or a DECISIONS entry.
- **Feature** tasks are proven by tests.
- The full check runs once per commit, and the verifier once per phase.

Each task is tagged (model) or (feature). Task lines are ready to copy into TASKS.md.

### S0 — Kit prerequisites (feature)
```
## Skillet — Phase S0: kit prerequisites (feature; docs/instruments/skillet/PLAN.md §4)
- [x] S0.0 Review and approve the Skillet plan (docs/instruments/skillet/PLAN.md) [HUMAN] (deps: S0) — user asked to plan and start, 2026-12-12
- [ ] S0.1 (feature, kit) Momentary buttons: controls.json `button` with `"momentary": true` is a parameter (1 while held, 0 on release), not an action; panel.ts pointer down/up with several pointers at once, Space/Enter keydown/keyup, release on blur; an optional latching modifier for touch screens; render events `set` 1/0 (deps: S0.0) — Playwright: two pointers hold two buttons at once, keyboard press/release, blur releases; Fivefold and Kettle action buttons unchanged
- [ ] S0.2 (feature, kit) MIDI channel messages to the engine: kit::Instrument `midi_message(status, d1, d2)` (default ignores), export in ABI 8 (Rust and processor.ts); midi.ts forwards pitch bend, CC, channel pressure and program change on the set channel; render `midi` event takes 1–3 bytes (deps: S0.0) — ABI tests; vitest routing; a test engine sees a pitch-bend event from a render file; Fivefold and Kettle renders bit-identical
- [ ] S0.3 (feature, kit) Data blocks: patch format v3 `data` map of named f32 arrays declared by the instrument (`Instrument::DATA`, `data_len`, `data`, `set_data`), in the Python, Rust and web patch models and the ABI 8 exports; render CLI and parity renderer apply them; v2 patches still load (deps: S0.2) — round trips; wrong lengths and non-finite values refused; a data block in a patch file changes a test render; native = WASM
- [ ] S0.4 (feature, kit) kit::midiclock: 24-ppqn tick follower that gives step edges at any note value (8 lengths × straight/dotted/triplet, including non-integer tick counts such as 1/64 = 1.5 and dotted 1/64 = 2.25 ticks) from a tempo estimate between ticks, and the same for an analog clock at N PPQN; Kettle's SCALE moves onto it (deps: S0.0) — scripted clocks at 60/120/240 BPM: every division within ±1 sample of the ideal grid after 2 ticks of lock; Kettle K3.2 tests unchanged
- [ ] S0.5 (feature, kit) kit::gatein (Kettle's GateIn: thresholds, hysteresis, sub-sample edge time, optional minimum slope in V/ms) and kit::mono (last-note stack of up to 16 held notes, legato flag, return to the latest held note on release); Kettle uses both (deps: S0.0) — unit tests; Kettle engine tests and renders unchanged
- [ ] S0.6 (feature, kit) kit/ui/leds.ts: LED rows (off, red, green, yellow; steady or blinking at a rate) from indicator values; Kettle's step lights move onto it (deps: S0.0) — Kettle Playwright step-light tests unchanged; axe clean; a vitest table maps indicator codes to colours
- [ ] S0.7 Phase S0 verifier sign-off, feature mode (deps: S0.1, S0.2, S0.3, S0.4, S0.5, S0.6) — verifier PASS logged
```

### S1 — Spec (model)
```
## Skillet — Phase S1: spec (model)
- [x] S1.1 (model) spec/skillet/SPEC.md from the manual and one review, sources.md rows, §5 UNVERIFIED list with provisional values (deps: S0.0) — written with the plan, 2026-12-12; 34 UNVERIFIED rows
- [ ] S1.2 (model) DECISIONS entry for the voice UNVERIFIED rows 1–20 of SPEC §5 (VCO, LFO, noise, mixer, cutoff and resonance laws, HP derivation, drive, mod depths, EG tapers and curves, VCA, volume and output, glide, accent): measured or derived numbers where any exist (e.g. the LFO law against [SM p.50]), options considered, choice (deps: S1.1) — entry present; every row 1–20 names it
- [ ] S1.3 (model) DECISIONS entry for the sequencer, jack and MIDI UNVERIFIED rows 21–34 (VC MIX, thresholds, tempo law, initial division and end step, swing scale, ratchet gates, playback order, ASSIGN pulses, random, transpose reference, note priority, CC 64/5) (deps: S1.1) — entry present; every row 21–34 names it
- [ ] S1.4 (model) controls.json engine form (after V1's panel-position work lands): drop `preview`; value curves, units and scopes for every control from SPEC/§5; momentary buttons (S0.1); hidden live parameters for the shifted functions (swing amount, swing interval, clock division, live ratchet, octave); jack ranges, units and normals from SPEC §3; setup values as settings; run gen_patch for skillet (deps: S1.2, S1.3, S0.1, S0.3) — controls lint and the generated-files test pass for skillet; preview schema test still passes for colander and whisk
- [ ] S1.5 (model) tests/python/test_s1_controls.py: every jack range and normal matches SPEC §3, every UNVERIFIED value in controls.json cites its DECISIONS entry, sources resolve to sources.md (deps: S1.4) — tests pass
- [ ] S1.6 Phase S1 verifier sign-off, hardware mode (deps: S1.2, S1.3, S1.4, S1.5) — verifier PASS logged
```

### S2 — Voice (model)
```
## Skillet — Phase S2: voice (model)
- [ ] S2.1 (model) dsp::ladder_bjt HP variant for this original (SPEC §1.5, §5 row 12), an option beside Kettle's HP (deps: S1.2) — at resonance 0: HP slope 24±1.5 dB/oct and no peak > 1 dB; response at fc/4 rises with resonance by ≥ 6 dB at full; peak at the cutoff with resonance; at minimum cutoff flat ±1 dB from 50 Hz to 10 kHz; LP self-oscillates from 0.8 of the travel with THD < 3 %; Kettle's ladder tests and renders unchanged; fuzz-stable
- [ ] S2.2 (model) VCO: saw/pulse on dsp::blosc, PWM 2–98 % knob and modulation to 0/100 % (silent), 1 V/oct with KB 0 V = C4, FREQUENCY span, linear FM (deps: S1.2) — tracking < 5 cents over 6 octaves at slop 0; ±5 V at the jack gives 8 Hz and 8 kHz ±3 %; FM depth 0 exact; PW 0 % and 100 % silent; aliasing below −60 dBFS at 4 kHz saw at 48 kHz (2x as the engine runs it)
- [ ] S2.3 (model) LFO (triangle/square, rate law of §5 row 6, 600 Hz ceiling, band-limited square), white noise, MIX crossfade with MIX CV and AC coupling, VC mixer (MIX 1 0 V / MIX 2 +5 V normals) and mult (deps: S1.2) — knob ends 0.1 and 350 Hz ±10 %; CV ±5 V at centre gives 0.18 and 190 Hz ±10 %; square alias < −60 dBFS at 300 Hz; noise flat ±1 dB 50 Hz–10 kHz; VC MIX unpatched 0..+5 V linear ±1 %
- [ ] S2.4 (model) EG and VCA: attack 1.25 ms–3 s and decay 1.25 ms–7 s on the §5 taper; SUSTAIN ON (ASR, legato, no retrigger on overlapping notes) and OFF (AD, decay at attack end or release, retrigger); EG 0..+7.5 V; VCA ON/EG with VCA CV ranges; VOLUME (deps: S1.2) — tools/measure_env on EG traces: range ends within ±10 %; legato/retrigger cases as engine tests; VCA CV 0..+8 V in EG mode and ±5 V in ON mode per §5 row 17
- [ ] S2.5 (model) Modulation routing and performance: VCO MOD source/amount/dest with the VCO MOD jack normal to the EG; VCF MOD source/amount/polarity; glide (RC lag, knob time, per-step flag input); accent (VCF + VCA, §5 row 20) (deps: S2.2, S2.3, S2.4) — polarity − lowers the cutoff by the EG; glide time within ±10 % of §5; glide off gives an exact step; accent raises the peak by the decided amount; mod amount 0 gives exactly no modulation
- [ ] S2.6 (model) crates/skillet engine + kit::Instrument + crates/skillet-wasm: voice wiring at 2x/4x as Kettle, live play from notes through kit::mono, KB/GATE/EG signals, MIDI note map (0 = −5 V, 120 = +5 V, 121–127 fold), pitch bend ±1 oct with RPN 0..12, tools/instruments.py entry, fuzz settings, parity cases (deps: S2.1, S2.5, S0.2, S0.5) — render CLI plays a note; allocation guard green; WASM real-time factor ≥ 10; fuzz clean; native = WASM
- [ ] S2.7 (model) Render-level measurements and headroom: EG and glide ends on renders; LP self-oscillation pitch follows the cutoff; worst-case patch (pulse 2 %, MIX at noise, full resonance, EG +7.5 oct to cutoff, accent) set so no patch clips (deps: S2.6) — ends within ±10 %; peak ≤ 1.0 over 500 random patches with notes
- [ ] S2.8 Phase S2 verifier sign-off, hardware mode (deps: S2.6, S2.7) — verifier PASS logged
```

### S3 — Sequencer, keyboard, MIDI (model, with feature tasks marked)
Acceptance for the panel logic replays the manual's own tutorials as event scripts:
- KB mode [SM p.25–28];
- STEP mode [SM p.33–36].

The resulting pattern and step states must be the ones the manual describes.

```
## Skillet — Phase S3: sequencer, keyboard, MIDI
- [ ] S3.1 (model) Pattern model and memory in crates/skillet: 32 steps (note V, gate 1–8/8 with 8 = tie, accent, rest, glide, ratchet 1–4), end step, clock division, swing amount and interval; 8 × 8 locations; initialize (−1 V, 50 %, end per §5 row 27), restore, set-end fill rule (edited steps restored), rotate left/right; playback order forward/reverse/pendulum/random (seeded); exposed as a data block (S0.3) (deps: S2.6, S0.3, S1.3) — unit tests citing [SM p.41][SM p.44][SM p.45]; no allocation
- [ ] S3.2 (feature, kit) kit::stepseq timing extensions: per-step length from swing (amount and an interval independent of the step; a step crossing a swing boundary finishes at the other rate), ratchet sub-hits 1–4, gate-off times from gate length, ties without gate-off; sub-sample times (deps: S0.0, S1.3) — the manual's example (step 1/8, swing interval 1/8T, 66 %) reproduced within ±1 sample; −100 % plays only off-beats and +100 % only on-beats; ratchet 2 hits at half the step; Kettle's stepseq tests unchanged
- [ ] S3.3 (model) Internal clock and MIDI clock: TEMPO 20–300 BPM (§5 row 24), 24 divisions, swing applied; MIDI clock through kit::midiclock with TEMPO as divider; START from step 1, STOP on the last step, CONTINUE on the next step; follow-clock and follow-start/stop settings; RUN/STOP restarts the internal clock after MIDI stops (deps: S3.1, S3.2, S0.4) — scripted 24-ppqn clocks: steps on the expected ticks for all 24 divisions; internal steps on the grid ±1 sample at 20, 120 and 300 BPM
- [ ] S3.4 (model) TEMPO jack: CV, Single Clock Advance (1 V/ms slope rule, ratchets follow the clock), Analog Clock at the setup PPQN, Step Address CV; ±5 V or 0..5 V range; priority analog > MIDI > internal; pre-arm (KB + STEP + RUN/STOP) (deps: S3.3, S0.5) — engine tests per mode; a slow ramp does not clock; priority cases; step address hits each step's voltage band
- [ ] S3.5 (model) Transport and performance: RUN/STOP pause and resume from the next step, RESET, HOLD; RUN/STOP, RESET and HOLD jacks (3.2 V, level semantics, last action wins, a clock on RUN/STOP steps); live accent, mute and ratchet; live transpose from keys and MIDI (reference §5 row 32, effective on key press); delay pattern change and load saved timing (deps: S3.3) — engine tests citing [SM p.29][SM p.30][SM p.38][SM p.57]
- [ ] S3.6 (model) KB mode: octave buttons (8 octaves, octave n low C = n − 5 V), live play with the sequencer stopped, SHIFT + REC step-write (notes and rests advance, tie by legato, gate length carried from the previous step, accent/rest/glide/ratchet on the blinking step), SHIFT + step select (stopped: the note sounds), pages, SET END, RUN/STOP exits (deps: S3.1, S3.5, S0.1) — the KB-mode tutorial [SM p.25–28] replayed as button/knob events gives the 8-step pattern it describes (notes, gates, tie 2→3, glide on 3, rest 5, ratchet 2 on 6, tie 7→8, gate 4/8 on 8)
- [ ] S3.7 (model) STEP mode: step buttons toggle rests, page buttons with LED chasing, SET END + step, KB/STEP rotate, SHIFT + step edit while running or stopped (note from keys, gate, accent, rest, glide, ratchet) (deps: S3.6) — the STEP-mode tutorial [SM p.33–36] replayed gives its pattern (end 8, rests 5 and 8, G on step 2 tied, glide on 3, accents 1/4/7, ratchet 2 on 6) and three KB presses rotate the rests
- [ ] S3.8 (model + feature) Pattern and bank select (PATTERN, SHIFT + PATTERN, step buttons, arrows), save (SHIFT + RUN/STOP held 1 s, destination, confirm/cancel), restore, initialize, save modes manual/auto/write-protect; shifted knob functions (TEMPO: gate length while editing, swing with SHIFT, division with KB/STEP; GLIDE: glide flag while editing, ratchet with SHIFT, swing interval with KB/STEP) without chase, DECISIONS entry (browser translation) (deps: S3.6, S3.7) — engine tests per combination citing the manual page; Playwright: SHIFT held turns the TEMPO knob widget into swing and back
- [ ] S3.9 (model) MIDI in: notes play, transpose or enter steps by state; velocity ≥ 96 sets accent while editing; program change 1–64 selects patterns and 71–86 the ASSIGN mode; CC 5, 64, 65 (§5 row 34); channel pressure and CC 1/2/4/7 kept for ASSIGN; MIDI LED indicator (deps: S3.6, S3.7) — engine tests per message; Playwright through the fake MIDI input: program change 3 selects pattern 3
- [ ] S3.10 (feature) Setup as settings: ASSIGN source, MIDI channel, TEMPO jack mode, clock in/out PPQN, save mode and the seven on/off options with the manual's defaults [SM p.62]; settings sheet form; within MAX_SETTINGS (deps: S3.4, S3.9) — settings round trip; defaults match SPEC §2.5; render `--setting` accepts each with strict ranges
- [ ] S3.11 Phase S3 verifier sign-off (hardware mode for S3.1, S3.3–S3.9; feature mode for S3.2, S3.10) (deps: S3.1–S3.10) — verifier PASS logged
```

### S4 — Patch bay (model jacks, feature kit work)
```
## Skillet — Phase S4: patch bay
- [ ] S4.1 (model) 18 × 14 jacks through kit::patchbay in controls.json order: ranges and scaling from SPEC §3, the four normals, GATE input combined per §5 row 22, KB/GATE/EG/VCA/VCF/VCO/LFO/NOISE/VC MIX/MULT outputs (deps: S2.6, S3.5) — every normal reproduced unpatched and broken when patched; each input's ±5 V (or stated range) spans what SPEC §3 says (engine tests)
- [ ] S4.2 (model) ASSIGN output, 16 sources: accent pulse, clocks at the clock-out PPQN, /2, /4, step ramp/saw/triangle over the pattern length, step random (seeded), step-1 trigger, MIDI velocity/pressure/bend/CC 1/2/4/7 as ±5 V; Accent Out CV Only (deps: S4.1, S3.9) — engine tests per source citing [SM p.53]
- [ ] S4.3 (feature, kit) Dummy plug: kit::patchbay input plugged with no source reads 0 V; patch format `cables` value "none" for it (Python, Rust, web models); patchbay.ts lets a plug be dropped without a source (deps: S0.3) — round trip; Kettle patches unchanged; Playwright drop and remove of a dummy plug
- [ ] S4.4 (model) The manual's patch recipes as engine tests: VCF → EXT. AUDIO in HP with RESONANCE 0 resonates and self-oscillates as MIX rises [SM p.15]; LP, RESONANCE and MIX full, dummy plug in EXT. AUDIO, KB → CUTOFF plays a sine that follows the keys (§5 row 10) [SM p.15]; PULSE → EXT. AUDIO with SAW selected blends both [SM p.12]; VC MIX as a 0..+5 V source [SM p.52] (deps: S4.1, S4.3) — each recipe's stated behaviour measured; one-sample cable delay effect on the feedback recipes recorded
- [ ] S4.5 (feature) Skillet's bay on the page and in the rack: the 8 × 4 grid in the original's order, inverted output legends, circled gate inputs, cables and dummy plugs saved in programs (deps: S4.1, S4.3, S5.1) — Playwright desktop and phone; patch round trip
- [ ] S4.6 Phase S4 verifier sign-off (hardware mode for S4.1, S4.2, S4.4; feature mode for S4.3, S4.5) (deps: S4.1–S4.5) — verifier PASS logged
```

### S5 — Page, presets, ship (feature)
```
## Skillet — Phase S5: page, presets, ship
- [ ] S5.1 (feature) /skillet/ page: panel with momentary buttons, LEDs through kit/ui/leds.ts (8 tri-colour OCTAVE / LOCATION, 8 step, tempo, MIDI) from indicators, computer keys on the 13-key layout, lander entry, playable rack module, settings (S3.10, slop) (deps: S0.6, S3.8, S3.10, K0.3) — generic UI specs green for Skillet; Playwright: SHIFT + REC then keys record steps and the step LEDs follow; MIDI clock through the fake input moves the LEDs; the rack plays Skillet beside Kettle
- [ ] S5.2 (feature) Pattern memory persistence: the 64 locations kept in localStorage and restored at load, export/import of the whole memory as a file; a program carries the active pattern and its timing (data block); DECISIONS entry (deps: S5.1, S3.8) — Playwright: save to bank 2 pattern 5, reload, select it, same steps; bad files refused
- [ ] S5.3 (feature, extended) Step view: optional 32-step grid (note, gate, accent, rest, glide, ratchet), editable, mirroring the engine's pattern; behind the Extended setting (deps: S5.2) — Playwright: an edit in the grid changes the render-relevant data block; axe clean; 44 px targets on phones
- [ ] S5.4 (feature) Factory bank: 12 programs including the nine patch sheets of [SM p.65–67] (re-created from the drawings under our own names) and pattern demos for bass, percussion and the HP resonance patch (deps: S5.2, S4.5) — listening page renders them; no clipping; loudness within ±3 LU of the median
- [ ] S5.5 Listening session: Skillet programs, filter LP/HP sweeps, accent and glide, the sequencer [HUMAN] (deps: S5.4) — user notes in PROGRESS. How: open /skillet/listen/ (or locally `npm --prefix web run dev`, then http://localhost:5173/skillet/listen/); play each render and press Play live; then on /skillet/ load the sequencer bass program, press Start audio and RUN/STOP, turn CUTOFF and RESONANCE, flip VCF MODE. Tell Claude what sounds wrong or right
- [ ] S5.6 (feature, extended, optional) Web MIDI out of KB/GATE as notes through the kit's NoteOut (the original has no MIDI out [SS]) (deps: S5.1) — Playwright with a mock MIDI output
- [ ] S5.7 Skillet verifier sign-off (deps: S5.1, S5.2, S5.4, S4.6, S3.11) — verifier PASS logged
```

### Task count
| Phase | Tasks | Model | Feature | Sign-off / human |
|---|---|---|---|---|
| S0 | 8 | 0 | 6 | S0.0 (done), S0.7 |
| S1 | 6 | 5 | 0 | S1.6 |
| S2 | 8 | 7 | 0 | S2.8 |
| S3 | 11 | 7 (+S3.8 mixed) | 2 | S3.11 |
| S4 | 6 | 3 | 2 | S4.6 |
| S5 | 7 | 0 | 5 | S5.5 [HUMAN], S5.7 |
| **Total** | **46** | | | |

## 5. Risks and decisions to expect

- **The panel logic is the largest part.** SHIFT combinations, KB/STEP modes, record, save, setup and pages are firmware behaviour. The manual describes them in prose, sometimes inconsistently:
  - two swing scales (p.20 and p.29);
  - "one pulse per step" against a clock-output PPQN setting (p.53 and p.61);
  - an initial end step that is never stated.

  Mitigations:
  - keep the state machine in Rust, driven by events;
  - turn the manual's two tutorials into acceptance scripts (S3.6, S3.7);
  - record each ambiguity in S1.3.
- **HP mode differs from Kettle's.** The same ladder family, but the documented HP is non-resonant, gets its bass back with resonance [SM p.15] and peaks [SS].
  - The provisional input-tap HP (§5 row 12) fits those facts on paper. S2.1 proves it against them.
  - Kettle's HP mode, tests and goldens must not move: the variant is a new option, not a change.
- **Non-integer MIDI clock divisions.** 1/64 (1.5 ticks) and dotted 1/64 (2.25 ticks) cannot be counted in ticks. `kit::midiclock` needs a tempo estimate between ticks (S0.4), with jitter tests. The same part serves the analog clock at 1–48 PPQN.
- **Feedback patches through the bay.** VCF → EXT. AUDIO resonance and self-oscillation [SM p.15] run through the bay's one-sample cable delay (D-064). That shifts the oscillation pitch and may change the onset.
  - S4.4 measures it.
  - If it misbehaves, the options are: run the voice's internal cables at the oversampled rate, or special-case nothing and document the difference (DECISIONS).
- **Audio-rate modulation.** The LFO to 600 Hz on PW, pitch and cutoff, and linear FM at audio rate, raise aliasing and CPU. The real-time factor must stay ≥ 10 in WASM (S2.6). The fallback is the kit's quality governor.
- **Touch and keyboard combinations.** Two-button combos (SHIFT + step, KB + STEP + TEMPO, SHIFT + RESET + PATTERN) need multi-touch. A latching SHIFT/KB/STEP option on touch screens is part of S0.1. If Playwright touch tests fail, fall back to a "second function" toggle.
- **Settings budget.** Setup has 13 values. With slop that is 14 of `MAX_SETTINGS` 16. If Colander or Whisk need more, raise the limit in the kit, which is an ABI change.
- **Pattern memory vs programs.** The original keeps 64 patterns apart from the (unstored) panel. Our programs store the panel and cables. Storing the active pattern in the program while memory lives in localStorage (S5.2) is a design choice; record it.
- **Decisions to expect:**
  - S1.2 (voice provisional values);
  - S1.3 (sequencer, jack and MIDI provisional values);
  - S2.1 (HP derivation, confirmed or replaced);
  - S3.8 (shifted knobs without chase);
  - S5.2 (pattern persistence);
  - kit entries for S0.1–S0.6 and S4.3 (one short feature entry each where there is a real choice).
