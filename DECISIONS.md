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
- D-005 Absolute pitch reference: 0 V oscillator CV = C0 = 16.352 Hz (P1.3)
- D-006 Envelope time law and segment shapes (P1.5)
- D-007 Knob codes and code-to-value mappings (P1.6)
- D-008 Provisional modulation depths, levels and ranges (P1.2–P1.5)
- D-009 Voice assignment details (P1.6)
- D-010 Glide rate law (P1.6)
- D-011 Hard sync model (P1.3)
- D-012 Wheel-mod and master-summer circuit: follow rev 3.2 (sheet SD354) (P1.10)
- D-013 Oscillator tracking-error model and provisional magnitudes (P4.1)
- D-014 Oscillator core shapes: reset time, triangle phase, pulse polarity (P4.2)
- D-015 Oscillator band-limiting method: minimum-phase BLEP/BLAMP tables (P4.6)
- D-016 Audio-rate FM: frequency model and how its alias is measured (P4.8)
- D-017 OSC B LO FREQ knob mapping and keyboard-off CV (P4.9)
- D-018 Oscillator drift model and start phase (P4.10)
- D-019 Linear filter discretisation, warp correction and the rate it needs (P5.1)
- D-020 Filter nonlinearity: structure, provisional scales, Newton-Raphson solver (P5.2)
- D-021 Filter solver choice: Newton-Raphson; how solver error is measured (P5.4)
- D-022 Resonance law, self-oscillation level and trim, internal noise; stage saturation scale (P5.5)
- D-023 Filter section asymmetry for second-harmonic pass-band distortion (P5.5a)
- D-024 Filter cutoff control law; scope of the audio-rate cutoff FM bound (P5.6)
- D-025 Soft cutoff knee at 0.3 fs for the nonlinear ladder (P5.6a)
- D-026 Per-voice filter tolerances; nominal self-oscillation threshold at 8 (P5.7)
- D-027 Large-signal cross-check against the continuous-time model instead of ngspice (P5.8)
- D-028 Filter oversampling: 4× by default; 2× only as the overload fallback (P5.9)
- D-029 Filter CPU: Padé tanh, linearised predictor, NR tolerance 1e-5, lane version; target not met (P5.9a)
- D-030 Audio-rate cutoff FM test: resonance cases relative to the self-oscillation threshold (P5.12a)
- D-031 Final VCA model: control dead zone, diode-linearised limit, provisional headroom and bleed (P6.3)
- D-032 Click criteria for the envelope and final VCA (P6.4)
- D-033 Output stage: AC coupling, digital level calibration, hiss placeholder (P7.3)
- D-034 Mixer: OTA without linearising diodes, triangle shifter gain 2, voice-unit scale (P7.1)
- D-035 LFO shapes and levels from SD354; triangle (not saw) is level-shifted (P8.1)
- D-036 Glide integration and the pitch-wheel dead-zone knee (P8.4)
- D-037 Wheel-mod source mix from SD354; noise input level placeholder (P8.2)
- D-038 Poly-mod sources from SD431; cutoff smoother against audio-rate FM alias (P8.3)
- D-039 Engine wiring: MIDI key mapping, unison CV, filter coupling, warm-up, A-440 level (P9.1)
- D-040 Fuzz DC check: sub-audio signals are not DC (P9.1)
- D-041 Global settings and knob smoothing in the engine (P9.3)
- D-042 Engine CPU: voice ladders in SIMD lanes, per-sample cost cuts; 40x not met (P9.5)
- D-043 CPU thresholds re-based: native ≥ 5×, WASM desktop ≥ 3× (P9.5)
- D-044 Filter listening notes answered; listening guide added (P5.13)
- D-045 WASM interface, delivery and worklet event transport; audio tests in Chromium locally, WebKit in CI (P10.1–P10.3)
- D-046 WASM built for speed (opt-level 3); CPU meter and browser benchmark (P10.1, P10.5)
- D-047 Long-run stability criteria (P13.2)
- D-048 Native/WASM parity measured in Node's V8; Chromium cross-check (P10.6, P10.7)
- D-049 Mobile layout: swipe pages per section, not zoom/pan (P11.5)
- D-050 Profiling; filter resamplers in SIMD lanes across voices (P13.3)
- D-051 Quality governor: a late quantum counts only at mean load ≥ 0.5 (P13.4a)
- D-052 FM bell programs: Osc A synced to Osc B so every key sounds at its pitch (P14.7)
- D-053 Extended (post-original) features behind a setting; the arpeggiator (P15.1)
- D-054 Fuzz DC check: a draining DC step is not a stuck offset (P15.3)
- D-055 The WASM real-time factor test runs alone after the parallel suite (P15.5f, P15.5g)
- D-056 Lighter process: check once per commit, faster checks, scoped verifier (meta, 2026-12-12)
- D-057 Instrument kit: shared Rust/web parts, WASM ABI 4, lander (meta, 2026-12-12)
- D-058 Kettle: provisional values for UNVERIFIED facts (K1.2)
- D-059 Kettle: the clone's features are base features; clock scale divisions (K1.2)
- D-060 Kettle envelopes: RC attack-decay, time definitions, velocity, retrigger (K2.3)
- D-061 Kettle VCO, FM, pink noise and mixer saturation (K2.2)
- D-062 Kettle ladder: transistor-ladder model, resonance law, HP mode (K2.1)
- D-063 Kettle engine: oversampling, levels, output coupling, hits before the sequencer (K2.4)
- D-064 Patch bay: one cable per input, fan-out from outputs, one-sample delay (K4.1)
- D-065 Kettle jack scaling: gate thresholds, CV depths, trigger pulse (K4.1)
- D-066 Kettle MIDI clock: clock source setting, START on the first tick, SCALE counts ticks (K3.2)
- D-067 Kettle play mode: notes play only while the sequencer is stopped (K3.3)
- D-068 Kettle output stage: soft limit above 0.9 full scale (K2.8)
- D-069 Kettle page: indicators for the step lights, no slop setting yet, named stepped readouts (K5.1)
- D-070 Cables in the patch: format version 2, a `cables` map, set apart from load_patch (K4.1a)
- D-071 Patch bay UI: jack buttons, drag or select-then-target, a cable list (K4.2)
- D-072 Kettle factory bank: sequencer patterns as demos, per-instrument banks (K5.2)
- D-073 MIDI out from hit indicators (K5.4)
- D-074 Compact module layout on desktop; programs as a dropdown; no key strip on Kettle (L1, user request)
- D-075 Desktop look (scale knobs, levers, grid bays), the rack, panel-only instruments (L2, R1, V1, 2026-12-12)
- D-076 Kettle checked against the original's manual (K1.1a, 2026-12-12)
- D-077 Panels drawn at the original's places; push buttons; cable list as a dropdown (L3–L6, 2026-12-12)
- D-078 Kettle's two clone extras placed in free panel space (L7, 2026-12-12)
- D-079 Several of one instrument in the rack; computer keys follow the last slot touched (R3a, 2026-12-12)
- D-080 MIDI channel messages and patch data blocks in ABI 8 (J4, J5, 2026-12-13)
- D-081 Panel buttons as parameters: momentary, cycling, tri-state, long press (J6, 2026-12-13)
- D-082 Light rows from indicator codes; a jack that takes no cable (J7, J8, 2026-12-13)
- D-083 Skillet voice: values for the UNVERIFIED rows 1–20 of SPEC §5 (S1.2, 2026-12-13)
- D-084 Skillet sequencer, jacks and MIDI: values for the UNVERIFIED rows 21–34 of SPEC §5 (S1.3, 2026-12-13)
- D-085 Cables between instruments: one worklet, CV at the block rate (R2a, R2b, 2026-12-13)
- D-086 Rack MIDI per slot and rack themes (R3, R4, 2026-12-13)
- D-087 Skillet keyboard octave numbering and power-up octave (S1.4, 2026-12-13)
- D-088 Skillet HP: the input-tapped ladder, and the minimum-cutoff flatness band (S2.1, 2026-12-13)
- D-089 Skillet VCO jack span: 1 V/oct from C4 against the manual's rounded 8 Hz–8 kHz (S2.2, 2026-12-13)
- D-090 Skillet jack ranges the manual does not state: VCO MOD in and MULT (S1.6, 2026-12-13)
- D-091 Skillet output scale: 0.06 full scale per volt, so the self-oscillating HP stays linear (S2.7, 2026-12-13)
- D-092 Skillet pattern data: blocks relative to an initialized pattern, memory in eight bank blocks (S3.1, 2026-12-13)
- D-093 kit::stepseq timing: swing as a time warp, events to a host, zero-length steps not sounded (S3.2, 2026-12-13)
- D-094 Skillet clock: TEMPO as a divider, and following MIDI clock between ticks (S3.3, 2026-12-13)
- D-095 Skillet TEMPO jack: thresholds, range, stopped clocks and step address (S3.4, 2026-12-13)
- D-096 Skillet transport details: transpose timing, RESET while stopped, live mute, pattern change point (S3.5, 2026-12-13)
- D-097 Skillet KB-mode editing: new steps, black keys, arrows, editing knobs as controls (S3.6, 2026-12-13)
- D-098 Skillet STEP mode: rotate direction, buttons while a step is edited (S3.7, 2026-12-13)
- D-099 Skillet pattern memory from the panel; knob second functions in the browser (S3.8, 2026-12-13)
- D-100 Skillet MIDI in: CC 65, host notes, ignored programs, ASSIGN values, LED (S3.9, 2026-12-13)
- D-101 Skillet setup settings: encoding, channel default, PPQN lists (S3.10, 2026-12-13)
- D-102 Skillet VCO and LFO square edge ringing above ±5 V at the jacks (S4.1, 2026-12-13)
- D-103 Skillet VCF output stage at about ±5 V; output scale 0.08 full scale per volt (S2.9, 2026-12-13; revises D-091)
- D-104 Skillet ASSIGN step sources, clock-out swing and who owns the ASSIGN mode (S4.2, 2026-12-13)
- D-105 Dummy plug as a virtual output one past the last (S4.3, 2026-12-13)
- D-106 Skillet HP feedback recipe not met; the other manual recipes measured (S4.4, 2026-12-13)
- D-107 Skillet page: the engine computes the lights; computer keys press the panel's keys (S5.1, 2026-12-13)
- D-108 Skillet's circled gate inputs (S4.5, 2026-12-13)
- D-109 Envelope options in a sibling dsp::ad_env (C0.4, 2026-12-13)
- D-110 kit::clockdiv counting and divisor changes (C0.5, 2026-12-13)
- D-111 Colander pitch, subs, PWM, quantizer and tolerances: provisional values (C1.1, C1.2, 2026-12-13)
- D-112 Colander mixer, filter, envelopes, VCA, output, clock, rhythm, triggers and MIDI: provisional values (C1.1, C1.3, 2026-12-13)
- D-113 Pattern memory outside programs: kit `memory` blocks, localStorage, a memory file (S5.2, 2026-12-13)
- D-114 Skillet factory bank: the manual's patch sheets re-created, levelled by VOLUME (S5.4, 2026-12-13)
- D-115 Colander EGs: a gate rising in a trigger's attack holds the peak (C2.6, 2026-12-13)
- D-116 Whisk voice: oscillators, ring, noise, mixer, wavefolder, filter, VCAs, BLEND, envelopes, trigger mix and output: provisional values (W1.1, 2026-12-13; row 9 amended in W1.3)
- D-117 Whisk sequencers, clock and MIDI: provisional values (W1.2, 2026-12-13)
- D-118 Colander transport: PLAY's first pulse, MIDI clock presence, RESET held with NEXT, clock widths outside (C3.1–C3.4, 2026-12-13)
- D-119 Colander MIDI: CC 91 bands, a latched running transpose, CCs that move the knobs, the settings (C3.5, 2026-12-13)
- D-120 Colander above a 100 kHz host rate: an 8th-order Butterworth low-pass at 24 kHz on the 1x output (C2.10, 2026-12-13)
- D-121 Instrument definitions per kit component, for a rack of different instruments (S5.1a, 2026-12-13)
- D-122 Colander oscillator jacks soft-limited to ±5.2 V (C4.1a, 2026-12-13)
- D-123 The seed setting: hex in the page's settings, applied when the engine is created (W0.6, 2026-12-13)
- D-124 Skillet's step view edits the active pattern block directly (S5.3, 2026-12-13)
- D-125 Colander's MIDI IN light follows the page's MIDI input, any channel (C4.2a, 2026-12-13)
- D-126 Whisk engine before the sequencers: notes trigger while stopped, a 20 kHz pitch ceiling, OMNI by default (W2.6, 2026-12-13)
- D-127 Whisk's VCW output bent into the VCA jack's ±5 V (W2.7a, 2026-12-13)
- D-128 Whisk bit sequencer details the manual leaves open: the first clock after RESET, rotate-back, LENGTH, CORRUPT's draws (W3.1, W3.2, 2026-12-13)
- D-129 Whisk CHAIN SEQ: one sequence of SEQ1's then SEQ2's bits, each head on its own clock, rows resume when unchained (W3.3, 2026-12-13)
- D-130 Whisk clock and trigger line: the TEMPO clock runs with RUN and clocks at once, the unipolar setting maps the CV jacks only, a TRIGGER cable replaces the button (W3.4, W3.5, 2026-12-13)
- D-131 Whisk panel combos: held buttons act on release unless a combo used them; QTZ mode and MIDI division stop at their ends (W3.5a, 2026-12-13)
- D-132 Whisk BUFFER: empty until the first save, recall keeps the play heads, a clear empties the sequence and keeps the buffer (W3.6, 2026-12-13)
- D-133 Whisk MIDI: START also makes MIDI the master clock, any message keeps it 5 s, TEMPO waits meanwhile; notes transpose always and trigger while stopped (W3.7, 2026-12-13)
- D-134 Whisk programs: sequencer and buffer data blocks relative to the power-on state; loading puts the heads on bit 1; bit lights in the kit's bits code (W3.8, 2026-12-13)
- D-135 Whisk patch bay: audio jacks at the voice's oversampled rate, U MIX bent at 5 V, the output ranges the fuzz measures (W4.1, 2026-12-13)
- D-136 Skillet MIDI out: a note per new note (gate rise or new pitch under a held gate), ended by the gate's fall, velocity 127/95 by accent (S5.6, 2026-12-13)
- D-137 Whisk NOISE bent from 9 V towards 10 V inside the rails; M VCO's sync-edge overshoot kept (W4.3b, 2026-12-13)
- D-138 Whisk VCF output bent from 4.8 V towards 5 V, as the VCW stage (W4.1a, 2026-12-13)
- D-139 Whisk page: a button press seen between two frames lasts one frame; programs read the sequencer state back (W5.1, 2026-12-13)
- D-140 Whisk sequencer strip: the combos as controls under the panel; MIDI division beside QTZ; no keyboard chords (W5.2, 2026-12-13)
- D-141 Whisk factory bank: the manual's twelve patch sheets read off their drawings, under our own names (W5.3, 2026-12-13)
- D-142 Rack cables in each module's bay: listed there and removed by tapping their input (R6, 2026-12-13)
- D-143 Whisk TRIGGER jack: a cable replaces the trigger mix and button (W5.3a, 2026-12-13)
- D-144 Factory banks voiced for playing after the first listening: Whisk's pitch ranges and decays, Skillet's Tom Run (W5.4a, S5.5a, 2026-12-13)
- D-145 Mouse latches for button combinations: Alt-click holds for the next press, right-click until released (J15, 2026-12-13)
- D-146 The rack becomes a desk, with pedals from FXboard; audio between engines in one worklet in patch order (desk plan, 2026-12-13)
- D-147 Audio in and stereo out for engines (ABI 10); one WASM module per pedal kind, no `inst_select` (DK0.1)
- D-148 The desk host: one worklet, one stereo mix, engines in audio-cable order; hosted engines have no output of their own (DK0.2)
- D-149 Desk transport: one clock in the host, the same rules in Rust and TypeScript; MIDI clock at block resolution (DK0.3)
- D-150 The desk's surface: one CSS-transformed layer of DOM items, scroll folded into pan, cables between item and drag layers (DK1.1–DK1.3)
- D-151 Fivefold on the desk: panel and programs, engine defaults, no settings sheet; every engine maps cables by its own instrument (DK1.4)
- D-152 Audio cables on the desk: jacks in item headers, pick-pick or drag, refused on the page in item names, an Output item at a reserved slot (DK2.1)
- D-153 Send tags: linear 0–200 %, 1 % a pixel (Shift 0.2 %), a tap asks before unplugging (DK2.2)
- D-154 The desk's output stage: LEVEL in dB, a peak limiter at −1 dBFS in the worklet with a soft clip behind it, always on (DK2.3)
- D-155 Desk scenes: one versioned JSON per scene in IndexedDB, each item's sound as a patch file, checked whole before the desk changes, loaded in place (DK2.4)
- D-156 The desk keeps each item's sound over a reload: saved when the page is hidden or left, checked as a scene's at start (DK2.4a)
- D-157 Pedals: one crate with a generic engine that owns bypass, one WASM per pedal by cargo feature, their own tool table, the kit panel's pedal look (DK3.1)
- D-158 SIEVE and BITCRUSH: FXboard's DSP as is, RAW a switch on BITCRUSH, log knobs as 0–1 panel travel, a CUTOFF set before audio applies at once (DK3.2)
- D-159 CHORUS and REVERB: delay lines allocated in `new` (pedals-wasm on std), REVERB reads by Hermite and has no loop filter at DAMPING 0, RT60 measured mid-band (DK3.3)
- D-160 DELAY: FXboard's DSP as is, its tempo from the desk transport each block (120 BPM when none), SYNC and PING-PONG as switches keeping FXboard's keys (DK3.4)
- D-161 The desk's browser INPUT: the host node's own input, chosen each load (DK6.1)
- D-162 Desk CPU budget re-based: a full desk ≥ 2.2× real time in WASM (DK3.5)
- D-163 FRAY: its seed a hidden patch control, DICE and UNDO on the face; its ticks from the desk's beat (DK4.1)
- D-164 The sample library: IndexedDB in the kit; samples reach engines through sample slots, not data blocks (DK4.2)
- D-165 The desk transport: PLAY / STOP in the top bar, tempo and source kept with the desk and in scenes (DK4.3a)
- D-166 TAPE: no bypass; takes read out of a ring by the page into the sample library (DK4.3)
- D-167 The desk's tempo reaches 10 000 BPM, the instruments' own clock ranges (DK4.3c)
- D-168 TANGLE: the pattern history on its face, kept with the item's sound; seeds from a fixed hash; captures through sample slots (DK5.1)
- D-169 SPOOL: pedals that play notes; FXboard's MIDI CH is the desk item's MIDI channel; ROOT as note choices (DK5.2)
- D-170 Multitrack recording: one REEL pedal with channels as audio ports (DK7.1–DK7.3)
- D-171 Desk and panel notes: one panel scale on the desk, legends kept in their room (DK8.1–DK8.7, 2026-12-14)
- D-172 The temporary check list reads TASKS.md at build time (U1.1, 2026-12-14)
- D-173 CRUMB: the user's granular looper as our own pedal (DK9 plan, 2026-12-14)
- D-174 CRUMB's phrase looper keeps 16-bit layers, a minute at up to 48 kHz (DK9.6, 2026-12-14)
- D-175 CRUMB's face: one selector for 60 presets, SHIFT latched, user presets with their loop, MIDI through the face (DK9.7, DK9.8, 2026-12-14)
- D-176 CRUMB soft-limits what it adds at 2.0 (DK9.12, 2026-12-14)
- D-177 A selection in one bay finishes in another (DK8.11, 2026-12-15)
- D-178 The desk's Settings; the value bubble off the zoomed surface (DK8.12, DK8.13, 2026-12-15)
- D-179 The desk clock reaches instruments as MIDI clock (DK8.14, 2026-12-15)
- D-180 One repo map in docs/MAP.md; the open tasks from a script that shares the stop hook's parser (M5, 2026-12-15)
- D-181 The rack removed: its live parts become the desk's, the rack migration goes (M6, 2026-12-15)
- D-182 RECIPE: the desk's step sequencer runs in the worklet; events land on their frame by sub-block rendering; locks and LFOs through one table of destinations (DK10 plan, 2026-12-15)
- D-183 FERMENT: an algorithmic sequencer on RECIPE's engine path, seven modes (DK11 plan, 2026-12-15)
- D-185 FERMENT's face: mode buttons over shared knob sections, a note strip, DICE/UNDO of seeds; notes into a sequencer routed in the host (DK11.1–DK11.2, 2026-12-15)
- D-188 The host runs a sequencer before those it plays (DK11.6, 2026-12-16)
- D-187 The manuals on the site: one /manual/ page, the Markdown bundled and rendered by a small renderer of our own (MAN.2, 2026-12-15)
- D-186 Knob moves under a sequencer's writes: the host takes the page's events before the table reads, and reads back its own writes after (DK10.10, 2026-12-15)
- D-184 RECIPE's face: one grid of eight tracks, a tabbed editor, its state kept as the item's sound (DK10.3–DK10.6, 2026-12-15)
- D-189 Outside gear: MIDI out and clock out from the desk host, timestamped by the browser; lining up by delaying the desk's own instruments (DK12 plan, 2026-12-16)
- D-190 Outside devices are aimed at per (device, channel); their CCs are parameters; the host posts each block's MIDI (DK12.1, 2026-12-16)
- D-191 The MIDI DEVICE item: knobs as CCs with a value per channel, loaded without sending, learnt from the gear; a RECIPE track picks its channel (DK12.2, 2026-12-16)
- D-192 Clock out: each tick on its frame; CONTINUE from the next sixteenth; none while the desk follows MIDI clock (DK12.3, 2026-12-16)
- D-193 LINE UP delays the instruments (an audio out, no audio in); it comes on by itself once a port in use has a HEARD AFTER (DK12.4, 2026-12-16)
- D-194 Program changes per track and pattern, on the track's channel, when the pattern starts (DK12.6, 2026-12-16)
- D-195 MEASURE: the onset found in the host to the frame, five takes after a quiet input, the median (DK12.5, 2026-12-16)
- D-196 DK12 follow-ups: MIDI packets sized to their records, no CC lost to a full list, a new LINE UP delay crossfaded, no CC 123 on STOP (DK12.10–DK12.12, 2026-12-16)
- D-197 TIMER drives a step sequencer by its ADVANCE and TRIGGER actions on frames, reading the target's step (DK13.1, 2026-12-17)
- D-198 DK12.5's MEASURE test allows WebKit one render quantum more (DK12.13, 2026-12-18)
- D-199 Ladder LP bass compensation: resonance no longer buries the note (J16, 2026-12-19)
- D-200 The desk plays only what is wired to the Output; older desks and scenes are wired once (DK2.6, 2026-12-19)
- D-201 Colander starts with EG and RHYTHM 1 → SEQ 1 lit (C5.6, 2026-12-20)
- D-202 SUPPER, the desk's song arranger, and the common item hook it reaches items through (DK14, 2026-12-20)
- D-203 On one frame, sets and cables reach an engine before notes and actions (DK14.11, 2026-12-20)
- D-204 Curdle: a swarm synthesizer of coupled phase oscillators (CU1.1, 2026-12-20)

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

## D-005 Absolute pitch reference: 0 V oscillator CV = C0 = 16.352 Hz (P1.3, 2026-12-11)
Options considered: (a) take the reference from the manuals as stated; (b) infer it from the
tune system and keyboard CV; (c) free choice.
Evidence: no manual states Hz per volt. TUNE sets a bias for every VCO at the ten C's C0–C9 (C3–C9 measured, C0–C2
extrapolated) across "the VCOs' full range" [S2 2-19; S2 2-20], i.e. at the ten integer-volt points of the 0–9 V range
[S2 2-8]. The keyboard CV is C0 = 0 V (plus a trimmed offset), C5 = +5.000 V [S2 4-11]. The
A-440 reference is 2.5 MHz/5682 = 439.99 Hz [S2 2-20] and the instrument is tuned to it
[S3 1-3]. Cross-checks: OSC B LO FREQ (−7.5 V offset, knob 0–9 V) gives 0.09–46 Hz, matching
0.1–40 Hz [S2 4-4]; filter calibration 440 Hz at 5.75 V total filter CV [S2 4-14] is A3 key +
2.0 V, also consistent with C at integer volts.
Choice and reason: (b). f = 16.352 Hz · 2^V (A4 = 440 Hz, 12-TET), V = total oscillator CV.
OSC FREQ knob at 0 and key C0 sound C0. Master tune at centre adds 0 V. (Superseded for the knob's centre: MASTER TUNE's range is asymmetric, so its centre adds
+0.071 semitone, about +7 cents; see D-012 and D-039.)

## D-006 Envelope time law and segment shapes (P1.5, 2026-12-11)
Options considered: (a) exponential through the owner's manual endpoints 1 ms – 30 s;
(b) exponential through the two mid-range anchors (5 → 0.5 s, 6 → 1 s); (c) least-squares
exponential in log time through all anchors; (d) derive from CEM3310 data (datasheet not
found, spec/sources.md S7).
Evidence: anchors: 0 → ≈1 ms, 10 → ≈30 s, 5 → ≈0.5 s [S3 2-8]; ATK/DEC/REL 6 → ≈1 s,
REL 10 > 20 s [S2 4-6]. (a) gives 5 → 0.17 s, 6 → 0.47 s (×2–3 short of both mid anchors).
(b) gives 0 → 16 ms, 10 → 16 s (fails REL 10 > 20 s). (c) log10 t = −2.82 + 0.450·k:
0 → 1.5 ms, 5 → 0.27 s, 6 → 0.76 s, 10 → 47 s; max anchor error ×1.9 (5 → 0.27 s vs 0.5 s). The timing-CV network
(24.3 kΩ / 13 kΩ / 806 Ω, [SD430]) compresses 0–10 V into ≈0.30 V at the chip, ≈5 decades at
the usual ≈60 mV/decade exponential scale, which supports a 4.5–5 decade span.
Choice and reason: (c), the only law that satisfies all four statements within ×2.
Definitions for measurement: attack time = 0 → peak; decay time = time for the level to
cover 90 % of the drop to sustain; release time = time to fall to 10 % of the level at
key-up. Shapes: decay and release are RC exponentials; attack is an RC rise toward a target
of 1.5 × peak, cut off at the peak (provisional, typical of analog ADSR chips); on retrigger
the attack starts from the current level (gate edge into T through 0.01 µF [SD431], no reset
path on the schematic). Revisit if a CEM3310 datasheet is found.

## D-007 Knob codes and code-to-value mappings (P1.6, 2026-12-11)
Options considered: (a) 128 levels 0–127 per knob; (b) 121 levels 0–120 (10 V limit).
Evidence: pots are 0–5 V and are matched against Vdac/2 in 83.3 mV DAC steps [S2 2-16;
S2 2-17]; most CVs are limited to 10 V by the software [S2 2-16]; CUTOFF at 10 reads 10.000 V
"as close as the 83-mV steps allow" [S2 4-11], i.e. code 120. The program byte has room for
0–127 [S2 9-4].
Choice and reason: (b). Knob k (0–10) → code round(12·k), value = code/12 on the 0–10 scale
(0.0833 per step). OSC A/B FREQ: semitone = round(code·48/120), 0–48 semitones (4 octaves)
[S3 2-4]. OSC B FINE: 0–1 semitone linear in code (121 steps, 0.83 cent each) [S3 2-5].
The exact firmware tables are not documented; these are the simplest mappings consistent
with the stated ranges.

## D-008 Provisional modulation depths, levels and ranges (P1.2–P1.5, P1.10, P1.11, 2026-12-11)
Options considered: (a) derive from component values; (b) take from the manuals where
stated; (c) choose values typical of the instrument's published behaviour and mark them
provisional.
Evidence: summing-resistor ratios are known [SD354; SD431] but source amplitudes depend on
OTA bias currents and gains that the schematics do not pin down. Stated values: pitch wheel
"about a 5th" [S3 1-3], "at least a fifth" [S2 4-5]; LFO 0.04–20 Hz [S3 2-9]. Rough source
estimate for poly-mod: OSC B saw 10 V via 150 kΩ into 330 Ω = ±11 mV at the OTA (Id off);
the P-MOD bus load R4108 30 kΩ is legible [SD431], only the OTA bias current (via R4107
3.32 kΩ and R448 4.75 kΩ) is uncertain; 6 V is a round guess in the range those parts allow.
Choice and reason. Destination depths are not chosen one by one: one provisional maximum
source voltage per modulation bus is chosen, and every destination follows from its summing
resistor. The values and resistors live in spec/routing.json, and
tests/python/test_p1_routing.py recomputes them (DSP must read them from there). All values
are provisional, to be refined by measurement against recordings or listening tests in the
relevant DSP phase; each change is logged here.
- Poly-mod bus (P-MOD buffer) at amount 10, source at full level: 6 V for OSC B and for the
  filter envelope. Gives FREQ A 2.0 octaves (301 kΩ), FILTER 10.9 octaves (54.9 kΩ, i.e.
  5.48 × the FREQ A depth), PW A 208 % of the duty range (R4172 30.1 kΩ into the inverting
  PW summer U432 with feedback R4162 52.3 kΩ [SD431; S2 2-8]; clipped at 0/100 %, the pulse vanishes as on the hardware [S3 2-4]).
  OSC B is bipolar (±), the filter envelope unipolar (+ only).
- Wheel-mod bus (W-MOD buffer) at full wheel, LFO at full level: 0.55 V. Gives FREQ A/B
  ±0.30 octave (182 kΩ) and FILTER ±4.1 octaves (13.3 kΩ, 13.7 × the pitch depth). PW A/B:
  ±38.4 % duty (R397/R398 15 kΩ into 100 kΩ PW master summers [SD354], then the 100 kΩ /
  52.3 kΩ PW stage [SD431; SD354]: 3.487 V/V at the 3340, 0–5 V = 0–100 % [S5 p2]).
- Filter envelope amount 10: +8 octaves at envelope peak.
- Pitch wheel: ±7 semitones at the ends [S3 1-3]. Rev 3.2 summer gain 0.249 (R378 24.9 kΩ /
  R3102 100 kΩ, D-012) means a fifth needs ≈ ±2.9 V at the wiper. That swing is inferred from
  the manuals' "about a fifth", not read from the circuit (wheel travel unknown); with it the
  0.6 V diode pair
  (PW DEADBAND) is a soft dead zone of ≈ ±20 % of half travel. Model: output
  = sign(x)·max(0, |x| − 0.2)/0.8 · 7 semitones with a smooth knee, x = wheel −1…1.
- Master tune: −0.68 … +0.82 semitone around the tuned pitch (rev 3.2: 0–5 V wiper through
  1 MΩ into 24.9 kΩ = 0.1245 V = 1.49 semitone span; TUNE substitutes +5 V via R376 2.21 MΩ =
  a 2.26 V wiper [SD354], D-012).
- LFO shapes: each at equal peak-to-peak amplitude; several on = sum.
- Noise ICs: modelled as seeded white noise (audio) and white noise through a 159 Hz
  one-pole (wheel-mod), from the component values [SD354; SD430].
- Output: one voice, saw, filter open, sustain 10 → −12 dBFS; five voices sum linearly.
- VOLUME knob and MOD wheel: linear in amplitude (pot tapers not documented; in rev 3.2 the
  wheel drives a VCA control current linearly, D-012).
- Poly-mod amount knobs and filter envelope amount: linear in depth (OTA gain linear in CV,
  [S2 2-9]); the maximum depths above are the knob-10 values.

## D-009 Voice assignment details (P1.6, 2026-12-11)
Options considered: rules stated in the manuals only; plus least-recently-used allocation.
Evidence: voices are assigned 1, 2, 3, ... in order; after five, the earliest-used voice
is reassigned; repeated notes key the same voice; a sixth held key steals the oldest
[S2 2-4; S3 1-4]; after TUNE the first voice is voice 1 [S2 4-1].
Choice and reason: keep a per-voice "last assigned" counter. New note: if a voice already
holds (or last held) that key number, reuse it; otherwise take the free voice (gate off)
assigned longest ago; if none is free, steal the voice assigned longest ago. Released
voices keep their release segment until reassigned. After Retune, assignment restarts at
voice 1. This is the simplest rule that matches every stated example.

## D-010 Glide rate law (P1.6, 2026-12-11)
Options considered: constant time per glide; constant rate (octaves/s) with exponential
knob law.
Evidence: OTA slew limiter with diode-clamped input → constant slew for large steps,
exponential approach within the clamp [SD334]; GLIDE CV via 100 kΩ/2.7 kΩ into an
exponential current source → ≈4.4 decades of rate over 0–10 V [SD334]; GLIDE 0 steps
instantly [S3 2-9]; GLIDE 10 slowest, ≈5 s (interval illegible) [S2 4-5].
Choice and reason: constant rate r(k) = 1 oct/s · 10^(0.44·(10 − k)) for large steps
(k = knob). Within the last 0.05 octave of the target the approach becomes exponential with
time constant τ = 0.05 oct / r (the OTA leaving its clamped region). Knob 10 = 1 oct/s
(5 octaves in 5 s, the most plausible reading of the service test).

## D-011 Hard sync model (P1.3, 2026-12-11)
Options considered: ideal hard sync (reset OSC A on OSC B cycle start); soft/partial reset
via the 3340 soft-sync input.
Evidence: the manuals describe hard sync: OSC A "tunes only to harmonic frequencies of OSC B"
[S3 2-4; S2 2-8]. The circuit uses OSC B's saw through a 200 pF differentiator and PNP Q401
at OSC A's sync pins; the 3340 hard-sync pin is unconnected [SD431].
Choice and reason: ideal hard sync, OSC A phase reset at each OSC B saw reset (B's
falling edge), band-limited in the DSP phase. Revisit if recordings show partial resets.

## D-012 Wheel-mod and master-summer circuit: follow rev 3.2 (sheet SD354) (P1.10, 2026-12-11)
Options considered: (a) rev 3.0/3.1 sheet SD334; (b) rev 3.2 sheet SD354; (c) both,
switchable.
Evidence: the manual covers rev 3.0–3.2 [S2 i]; section 10 lists "PCB 3 WMOD, MASTER
SUMMERS" for rev 3.2 as SD354 [S2 10-1], and section 12 lists R378 among parts changed from
rev 3.0 [S2 12-1]. Differences between SD334 and SD354:
- U367 summer feedback R378: 100 kΩ (SD334) → 24.9 kΩ (SD354). MASTER TUNE (1 MΩ) span drops
  from 0.5 V to 0.1245 V (6 → 1.49 semitone; −0.68 … +0.82 around the tuned pitch, because
  TUNE feeds +5 V via R376 2.21 MΩ, a 2.26 V equivalent wiper); the PITCH wheel path (100 kΩ) gain drops from
  1.0 to 0.249.
- MOD wheel: on SD334 a passive pot fed with the mixed LFO/noise signal; on SD354 the wheel
  pot (from +15 V) and a REMOTE V MOD input are summed by U374 and drive Q310 → Iabc of a
  3280 VCA (U381, WHEEL BAL trim R3168) that scales the mixed signal. Both are linear in
  wheel position.
- Remote pitch/mod inputs are added (out of scope, no UI).
The operation manual we have is for rev 3.3 [S3 title page: CM1000D, revision 3.3, S/N 4064 up], which carries
the rev 3.2 analog board; rev 3.3 changed only program memory [S2 13-1].
Choice and reason: (b). It is the latest analog revision, matches the owner's manual we
cite for ranges. (The pitch-wheel voltage swing is not on the sheets; D-008 infers it from
"about a fifth" [S3 1-3] and the rev 3.2 gain.) Audible differences from (a) are limited to master-tune range and wheel
feel, so (c) is not worth a setting.

## D-013 Oscillator tracking-error model and provisional magnitudes (P4.1, 2026-12-11)
Options considered: (a) ideal 1 V/oct converter; (b) a curve fitted to measurements of a
real instrument (none available); (c) a physical model with the error terms the datasheet
names, magnitudes chosen to match its qualitative statements, all scaled by slop.
Evidence: the CEM3340 datasheet gives trimmed scale error 0.05 % typ / 0.3 % max over
50 nA–100 µA [S5 p2], names bulk emitter resistance (above 100 µA) and comparator delay
(above 5 kHz) as making the top octaves flat [S5 p4]; with C_F = 1000 pF the current is
10 nA/Hz [S5 p3; SD431]; pin 7 HI FREQ compensation is grounded [SD431]. TUNE measures
C3–C9, extrapolates C0–C2 and interpolates per semitone, at 1/128-semitone resolution
[S2 2-8; S2 2-19; S2 2-20]. Report reports/osc-tuning.json (5 voices × 2 oscillators,
C0–C8): slop 0 max 0.0003 cent; slop 1 untuned 72 cents, tuned 3.2 cents (worst in the
extrapolated low octaves), ≤ 0.39 cent at the measured points; slop 2 tuned 5.2 cents.
With the core reset time of D-014 included (P4.2): slop 1 tuned 3.7, slop 2 tuned 3.8 cents.
Choice and reason: (c), in dsp::expconv. Per oscillator, at slop 1: offset σ 30 mV and
scale σ 0.2 % (both removed by TUNE, so they only matter untuned); bulk resistance 0.75 Ω
± 20 % (chosen so that 100 µA = 10 kHz is −5 cents, "significant"); leakage 0.2 nA ± 50 %
(≈ +2 cents at C0, left partly uncorrected by the C0–C2 extrapolation, as on the hardware).
Comparator delay is left to the saw core's reset time (P4.2). Slop 0 is exactly 1 V/oct.
Provisional: refine against recordings if any become available.

## D-014 Oscillator core shapes: reset time, triangle phase, pulse polarity (P4.2, 2026-12-11)
Options considered: reset time (a) instant, (b) a fixed time per cycle scaled by slop;
triangle (a) folded saw with peaks at the saw reset, (b) separate triangle core; pulse
(a) high while the saw is below the threshold, (b) high while above.
Evidence: the datasheet gives levels (saw 0–10 V, triangle 0–5 V with 45–55 % symmetry,
PWM 0 V = 0 %, 5 V = 100 %) [S5 p2] and names comparator delay as a cause of flat top
octaves above 5 kHz [S5 p4], but no reset time, phase diagram values or comparator
polarity that we can read; the waveform figure [S5 p4] is too small to read phase from.
Choice and reason: reset (b), 0.6 µs ± 20 % at slop 1, 0 at slop 0. It is chosen so that
5 kHz is −5 cents untuned (the same "significant" level as D-013's bulk resistance);
TUNE removes it at C3–C9. During the reset the saw falls linearly. Triangle (a): one
core and the triangle is |2·saw − 1| × 5 V, peaking at the saw reset, which needs no
extra state and keeps 50 % symmetry. Pulse (a): rising edge at the saw reset. The phase
choices only matter when waveforms are mixed or used for sync and poly-mod; revisit if a
recording or scope capture of a rev 3 voice becomes available.

## D-015 Oscillator band-limiting method: minimum-phase BLEP/BLAMP tables (P4.6, 2026-12-11)
Options considered (PLAN §5 P4): (A) 4-point polyBLEP/BLAMP (cubic B-spline kernel) [L6];
(B) minimum-phase BLEP/BLAMP tables (tools/design_minblep.py: Kaiser sinc, transition
20–32 kHz, 106 dB stopband, 64 points per sample, 32 samples, cubic Hermite);
(C) 2-point polyBLEP at 2× with the halfband decimator of P3.2.
Evidence (reports/osc-alias-{polyblep4,minblep,os2}.json; timing from
reports/osc-speed-*.json on the dev PC, all three outputs computed, ns per sample):

| | worst saw/pulse alias ≤1k / ≤4k / ≤8k (dB) | saw 440 Hz level at 10 / 16 kHz | latency | ns at 110 / 440 / 7040 Hz |
|---|---|---|---|---|
| thresholds | −90 / −70 / −50 | | | |
| A | −53.7 / −58.4 / −41.8 (fail) | −2.6 / −6.5 dB | 2 | 4.1 / 4.2 / 10.4 |
| B | −104.9 / −120.0 / −111.9 (pass) | 0.0 / 0.0 dB | 0 | 6.1 / 12.3 / 123 |
| C | −57.2 / −47.0 / −49.2 (fail) | −0.3 / −0.8 dB | 14 | 48 / 46 / 49 |
| naive | −12.3 / −3.9 / +1.6 | 0.0 / 0.0 dB | 0 | 1.7 |

Choice and reason: B, the only candidate that meets the alias thresholds; it also has a
flat passband and no latency. Its cost grows with the event rate (32 taps per edge):
cheap in the normal pitch range, about 120 ns per sample at 7 kHz with all three waves.
Hot-path cost is to be reduced in the engine (compute only switched-on waveforms, mix
them into one corrector per destination, SIMD over the 32 taps) and checked against the
CPU thresholds in Phase 13; if those fail, revisit with a shorter table (fewer taps)
before changing method. `dsp::blosc::VoiceOsc` names the choice.
Note (P4.7): the minimum-phase kernel overshoots a step by about 18 % (a free-running saw
reaches −1.8 V at 440 Hz against 9 % for a linear-phase kernel) and rings near Nyquist,
because the kernel passes up to about 26 kHz (folding to 22–24 kHz). Inaudible and outside
the alias band, but it raises peak levels into the mixer; revisit with a lower cutoff if a
later stage (filter drive, P5) shows it.

P4.9 note (2026-12-11): compensated (TwoSum) phase accumulation in `BlOsc` removed a
rounding-jitter floor; minBLEP worst saw/pulse alias is now −113.5 / −120.3 / −113.1 dB in
the three bands (reports/osc-alias-minblep.json, reports/phase4.md). The choice stands.

## D-016 Audio-rate FM: frequency model and how its alias is measured (P4.8, 2026-12-11)
Options considered (frequency model, in order tried; retry budget of CLAUDE.md):
1. Frequency held per sample, modulator = band-limited OSC B output. Alias (saw/pulse
   carrier, depth ≤ 50 %): −16 to −63 dB; the triangle carrier down to −0.8 dB. Each
   held step puts a slope corner into every waveform at every sample, uncorrected.
2. Frequency linear between samples (phase quadratic, events by quadratic root).
   Triangle-modulated FM −74 to −104 dB, but saw-modulated −46 to −59 dB: the OSC B saw
   reset makes the frequency jump, a slope corner the samples cannot place.
3. As 2, with OSC B's naive (analog) value as the modulator and its discontinuities and
   corners passed to the carrier as exact-time breakpoints (frequency before and after):
   a jump gets a BLAMP corner correction at its time (`BlOsc::step_full`, `FmBreak`).
   Worst saw/pulse alias −73.1 dB at ≤ 50 %, −67.8 at 100 % (reports/osc-polymod.json).
Measurement: an FM'd carrier tuned to average exactly 2 f0 repeats at the modulator
frequency f0, but its line at f0 can be weak or absent (at depth 0 it is absent, and the
meter read +46 dB). Alias is therefore taken relative to the total power of the harmonic
lines k·f0 in 20 Hz–16 kHz instead of the f0 line (tools/osc_mod_report.py,
`alias_rel_harmonics_db`); the threshold osc.sync_polymod.alias_db (−60 dB) is unchanged.
The carrier's base frequency is calibrated by measuring its phase advance over whole
modulator periods (48000 samples = whole periods of 110, 440 and 1760 Hz).
Choice and reason: option 3. The analog modulator has no band limit, so the naive value
with exact breakpoints is the faithful model; the band limit applies to the carrier's
waveform, where BLEP/BLAMP put it. The engine must pass OSC B's breakpoints (saw reset,
pulse edges, triangle corners, scaled by the poly-mod depth) to OSC A (P8/P9); the
wheel-mod LFO's edges can use the same path.
Threshold scope (stated for P4.11, 2026-12-11): osc.sync_polymod.alias_db is taken as the
worst saw/pulse carrier at depth ≤ 50 % for OSC B at 110, 440 and 1760 Hz (carriers up to
3520 Hz, stricter than "f0 ≤ 2 kHz"): −72.69 dB after the P4.9 phase fix. Every carrier,
the triangle included, with carrier ≤ 2 kHz and depth ≤ 50 %: worst −84.9 dB. The triangle
carrier at 3520 Hz (OSC B 1760 Hz, triangle modulator, 50 %) reads −58.3 dB, above −60
but outside both scopes. The hardware reason the scope is saw/pulse: P-MOD FREQ A
modulates only OSC A, and OSC A has saw and pulse outputs only [S3 2-4; SD431; SPEC §2.2],
so a frequency-modulated triangle never reaches the audio path; the triangle-carrier
rows are a diagnostic of the corrector. Not measured: the likely cause is the curvature jump at the
triangle's corners under FM (its slope reverses while the frequency is changing), a
third-order discontinuity that BLAMP does not correct.

## D-017 OSC B LO FREQ knob mapping and keyboard-off CV (P4.9, 2026-12-11)
Options considered: with LO FREQ on, the OSC B FREQ knob (a) keeps its 48 semitone steps
stretched over 9 V (0.1875 V a step); (b) maps the stored code linearly, code·9/120 V
(75 mV a step, 0.9 semitone); (c) keeps semitone steps and only extends the count.
Keyboard off: (a) OSC B's keyboard CV replaced by 0 V (the knob alone sets the pitch from
C0); (b) replaced by a fixed reference key.
Evidence: LO FREQ adds −7.5 V through B SUM CV and the INIT FREQ control "doubles its range
(to 9V)" [S2 2-8]; no step size is stated. Semitone steps are a tuning aid with no
musical meaning at 0.1–40 Hz. Ranges stated: about 0.4–30 Hz [S3 2-5]; 0.1–40 Hz fixed,
2–40 Hz under the highest keys [S2 4-4]. With D-005, option (b) gives 0.090 Hz (knob 0)
to 46.2 Hz (knob 10) with keyboard off, 0.75–370 Hz with keyboard on at C0–C5 and knob
0–10. Keyboard off: the owner's manual says to set the drone pitch with the FREQ knob
after switching keyboard off [S3 2-5], which implies the pitch jumps, i.e. the keyboard
CV is removed rather than held. The unison keyboard CV in B SUM follows the same switch
[SD354; SPEC §2.4].
Choice and reason: (b) and (a), the simplest readings that meet the stated ranges. FINE
adds 0–1 semitone in both modes. Implemented in crates/dsp/src/pitch.rs; the ranges are
checked by tests/python/test_p4_osc_b_modes.py against spec/controls.json.

## D-018 Oscillator drift model and start phase (P4.10, 2026-12-11)
Options considered: drift as (a) an independent mean-reverting random walk per
oscillator; (b) a shared "temperature" walk times a per-oscillator tempco; (c) (a)+(b).
Magnitude: (i) from the chip's drift spec alone; (ii) the PLAN §7 target "a few cents at
slop 1". Start phase: (a) seeded random always; (b) seeded random at slop > 0, 0 at slop 0.
Evidence: CEM3340 "Oscillator Drift" ±50 typ, ±200 max, units column "ppm", with the
multiplier output grounded (note 4) [S5 p2]; the column header does not say per °C, so the
temperature basis is UNVERIFIED. Read as ppm/°C that is 0.09 (typ) to 0.35 (max) cent/°C
(1 cent = 578 ppm). The manuals say the VCOs need about 20 minutes' warm-up and drift with
temperature, and TUNE corrects them [S3 1-4; S2 2-19]; no drift magnitude for the
instrument is stated. Other drift sources (summer op-amps, S/H droop, scale resistors) are
not specified. Measured (crates/dsp/examples/osc_drift.rs, 10 oscillators × 1 h at the
128-sample control rate): RMS 1.449 cents at slop 1, max |drift| 6.1 cents; 2.90 / 12.3
at slop 2; exactly 0 at slop 0. A 10-minute 440 Hz render follows the applied drift within
0.001 cent per 1 s window.
Choice and reason: (a)+(ii) and start phase (b). An independent walk per oscillator, RMS
1.5 cents × slop, correlation time 60 s: slow enough to sound like warm-up drift, short
enough to be heard within a take. 1.5 cents RMS corresponds to a few °C at the chip's
maximum drift spec, which is plausible inside a warm instrument with the other sources
added. Option (b) needs a temperature model with no data behind it. Slop 0 is the ideal
instrument, so its oscillators start at phase 0. Retune zeroes the walk. New thresholds
drift.rms_cents_slop1 (0.5–3 cents), drift.rms_cents_slop0 (0) and
drift.tracking_error_cents (0.05) encode the PLAN target; they are additions, not
loosened values. All provisional: refine against recordings (Phase 13).

## D-019 Linear filter discretisation, warp correction and the rate it needs (P5.1, 2026-12-11)
Options considered (worst |deviation| from H(s) = 1/((1 + s/wc)^4 + k), 20 Hz–16 kHz,
cutoffs 100 Hz–10 kHz, k 0–3; points more than 60 dB below the DC gain not compared,
since they lie below a −60 dBFS excitation's range):
1. TPT (trapezoidal, zero-delay feedback solved in closed form), cutoff prewarped:
   measured 3.18 dB at 2× (96 kHz), 0.75 dB at 4× (192 kHz).
2. TPT with the prewarp point optimised per cutoff and k (analysis,
   scratch): 2.1 dB at 2×, 0.46–0.52 dB at 4×.
3. Per-stage discretisations matched in magnitude (impulse-invariant pole with a zero
   matching the analog gain at Nyquist; or bilinear pole with that zero): 2.3–12 dB at 2×,
   1.2–8 dB at 4× (analysis); their extra phase lag moves the resonance.
4. TPT plus a fixed 3-tap linear-phase EQ after the loop that undoes the trapezoidal
   warp's extra stopband slope (gain r(f)^2, r = tan(πf/fs)/(πf/fs)): measured 1.84 dB
   at 2× (worst at 3 kHz cutoff, at 16 kHz, 58 dB down), 0.373 dB at 4×
   (reports/filter-linear.json). Even the best correction per cutoff fails at 2× (0.54 dB at
   10 kHz, analysis).
Evidence: all of the error comes from the top of the band, where the trapezoidal map
compresses frequency; TPT keeps the phase exact at cutoff, which the matched variants lose.
Choice and reason: option 4, with the filter core at 4× (192 kHz): it meets
filter.linear.max_dev_db (0.5 dB), which is recorded at 4×. At 2× the linear threshold is not
met (1.84 dB, 16 kHz region, cutoffs 3–5 kHz). P5.9 (2× vs 4×) must weigh this: either the
filter runs at 4× inside a 2× voice, or 2× is accepted with a DECISIONS entry that changes
how this threshold is measured. No threshold was changed here.

## D-020 Filter nonlinearity: structure, provisional scales, Newton-Raphson solver (P5.2, 2026-12-11)
Options considered: (a) a tanh on each section's input difference plus a tanh in the
resonance feedback (OTA-C ladder form, PLAN §5 P5 stage 2); (b) linear sections with
output-buffer clipping only; (c) (a) plus an asymmetric buffer term.
Evidence: the CEM3320 datasheet is not available; its equivalent V3320 [S10]: pass-band
THD 0.1 % typ / 0.3 % max with the output 3 dB below clipping, "predominantly second
harmonic"; band-reject THD 0.3 % / 1 % at 6 dB below clipping; self-oscillation sine THD
0.5 % / 1.5 % [S10 p4]. The resonance amplifier is an OTA whose current output feeds
stage one [S10 p6]. Each section buffer sources up to 10 mA but sinks about 500 µA [S10 p6],
an asymmetry that would explain the second harmonic. Signal levels inside the chip for
the rev3 voice are not documented.
Choice and reason: (a) for P5.2, so the solver is built and tested on the full nonlinear
structure: dy_i/dt = ωc·S·tanh((in_i − y_i)/S), in_1 = x − k·F·tanh(y_4/F). Scales
S = 1.2 and F = 0.8 in voice units (nominal oscillator peak 1.0) are provisional and
UNVERIFIED: chosen so a nominal signal is mildly saturating and the feedback limits
self-oscillation near unit level. The tanh is symmetric (odd harmonics), which the
datasheet contradicts (second harmonic dominates); P5.5 sets the scales from the
self-oscillation amplitude and passband loss, and adds the asymmetric term (option c) if
needed to meet the THD character. Small signals reduce exactly to the linear core
(P5.1). Solver: trapezoidal rule, cutoff prewarped, Newton-Raphson warm-started from the
previous sample; the Jacobian is lower-bidiagonal plus the feedback corner, so one
iteration is a scalar solve and a substitution. Tolerance 1e-6 relative to 1 + the largest
signal magnitude (an absolute 1e-6 is below f32 resolution at large levels: the first
fuzz run hit the cap at 16 iterations for that reason alone). Fuzz (400 seeded cases,
1.6 M samples: fs 44.1–192 kHz, k 0–5, inputs silence to 20× nominal, cutoffs
20 Hz–22 kHz fixed or modulated at audio rate): every sample finite and bounded, every
solve converged; iterations 0: 33 %, 1: 58 %, 2: 8.5 %, 3: 0.19 %, 4: 0.003 %, worst 4
of the cap 16.

## D-021 Filter solver choice: Newton-Raphson; how solver error is measured (P5.4, 2026-12-11)
Options considered: (a) Newton-Raphson (P5.2); (b) linearised secant-gain solver (P5.3).
Measurement: reference = the same model solved by Newton-Raphson with tolerance 1e-7 and
cap 64. Sweeps: saw 110 / 440 Hz, drive 0.1–4× nominal, cutoff 300 / 1500 / 6000 Hz,
k 0 / 2 / 3.5 / 3.9 (120 cases). Error energy = Σ|Y − Y_ref|² / Σ|Y_ref|² over 20 Hz–16 kHz,
0.5 s window after 0.1 s settling, compared bin by bin at each rate (no resampler)
(tools/filter_solver_report.py, reports/filter-solver.json). The PLAN wording ("reference
NR at 8×") can be read two ways, so both are reported:
- solver error, candidate vs the reference at the same rate (2×, 4×, 8×). The threshold
  filter.solver.error_energy_db (−60 dB) is applied to the worst of the three for the
  chosen solver. NR: worst -65.33 / -65.4 / -68.62 dB
  (2× / 4× / 8×), medians −105 to −111 dB. Linearised: worst -2.15 / -3.46 / -7.28 dB, medians
  -38.61 / -45.46 / -51.48 dB; worst at 440_1_6000_3.9 (f0_drive_fc_k); the likely cause
  (not isolated) is the one-sample lag of the operating point at high resonance.
- total error, candidate at 2× / 4× vs the reference at 8×: NR worst -23.26 / -37.69 dB
  (median -58.45 / -73.53). This is dominated by rate, not solver: the worst cases are at
  6 kHz cutoff and k 3.9 even at drive 0.1 (nearly linear), where a small shift of the
  resonant peak between rates is a large relative error. It is input to P5.9, together
  with D-019.
CPU (native, release, 96 kHz, driven and modulated): NR 170.9 ns/sample, linearised
45.2 ns/sample (reports/filter-solver-speed.json, not committed: machine-dependent).
Choice and reason: (a) Newton-Raphson. It meets the solver threshold at every rate with
5 dB to spare; the linearised solver is 3.8× cheaper but fails it by up to 58 dB at high
resonance. Revisit only if the CPU budget (PLAN §6) cannot be met.
Update (P5.5, 2026-12-11): after D-022 set STAGE_SAT 7 (was 1.2) and the solver tolerance
became purely relative (scaled by input, outputs and states with no constant floor, so a
noise floor near 1e-4 is solved rather than frozen), the comparison was re-run: NR solver
error worst −86.3 / −84.9 / −81.1 dB (2× / 4× / 8×); linearised −15.7 / −20.9 / −26.5 dB;
total error vs the 8× reference NR −32.6 / −46.6 dB (2× / 4×). Choice unchanged.

## D-022 Resonance law, self-oscillation level and trim, internal noise; stage saturation scale (P5.5, 2026-12-11)
Options considered: for the knob law, (a) linear k = 4·knob/7 or (b) a curve fitted to
"modified linear" [S10 p6] (no curve published). For the stage scale S, keep 1.2 (D-020)
or fit it to the one quantitative datum, the V3320 self-oscillation THD (0.5 % typ,
1.5 % max [S10 p4]). For the trim, none, or a fixed offset like the service INIT FREQ
trim.
Evidence: self-oscillation "at about 7" [S3 2-7]; the service test allows 7–9.5 [S2 4-6].
The service filter test patch (Figure 4-5) has RESONANCE at 10; the trim holds A3 at a
filter CV of 5.75 V and sets INIT FREQ and SCALE for 440 and 880 Hz [S2 4-14, 4-15]. V3320
output noise −86 dB re the maximum output (V pp) in a 20 kHz band [S10 p4]. Sweep at
k = 40/7 (RESONANCE 10), 4×, F = 0.8, from S = 3 to 8: self-oscillation THD
0.79 / 0.63 / 0.56 / 0.52 / 0.48 % and pitch below the cutoff parameter by
224 / 137 / 91 / 64 / 37 cents. With S = 1.2 it was 1.4 % and about 500 cents.
Choice and reason:
- k = K_SELF_OSC · knob / 7 (option a, UNVERIFIED): it puts the threshold where the owner's
  manual puts it, and there is no basis for a particular curve.
- S = 7: the self-oscillation THD at 440 Hz is 0.497 % (typ 0.5 %). UNVERIFIED: it is a fit
  to a typical value, and the datasheet's second-harmonic character is not modelled (the
  tanh is symmetric). F = 0.8 is kept. The self-oscillation level is then 0.805 RMS
  (peak 1.14, about the nominal oscillator peak); the hardware level in voice units is
  not documented.
- Trim: SELF_OSC_TRIM_CENTS = +47.80, the measured self-oscillation offset at 440 Hz at 4×.
  The cutoff law is f = 440 Hz · 2^(V − 5.75 + trim/1200). The scale trim is 1: the A3–A4
  interval error measured below 0.01 cent. After the trim, the worst pitch error from
  50 Hz to 10 kHz is 1.12 cents at 4× and 4.07 cents at 2× (threshold 5; worst at 10 kHz)
  (reports/filter-selfosc.json). As on the hardware, lower RESONANCE settings sit
  slightly sharp of the law, by up to the trim.
- Internal noise: uniform white noise at the filter input, seeded per voice, at
  SELF_NOISE_RMS = 1e-4. This is −86 dB re a maximum output of ±1 voice unit; the
  mapping is UNVERIFIED. Onset from silence is 0.42 s at 50 Hz and 2 ms at 10 kHz. It is
  off unless enabled, so the solver and linear comparisons stay noise-free.
- Passband loss is the ladder's 1/(1+k): −13.5 dB at RESONANCE 6.5 and −16.6 dB at 10.
  This agrees with "frequencies lower than cutoff become decreasingly audible" [S3 2-7].
  The coupling capacitor in the feedback (2.2 µF [SD431]) would restore gain below a
  sub-audio corner that cannot be computed without its bias resistor; it is not modelled.

## D-023 Filter section asymmetry for second-harmonic pass-band distortion (P5.5a, 2026-12-11)
Options considered: (a) a biased tanh in each section, S·t/(1 + a·t) with t = tanh(in/S).
It has unit slope at 0, so the linear core is unchanged, and uneven limits +S/(1+a) and
−S/(1−a). (b) A separate asymmetric clipper on each section output (the buffers). (c) No
asymmetry (D-020 as built).
Evidence: V3320 pass-band THD "predominantly second harmonic" [S10 p4]; section buffers
source up to 10 mA but sink about 500 µA [S10 p6]. Sweep with a 220 Hz sine, cutoff 1 and
2 kHz, drive 0.5–8× nominal, at 4× (tools/filter_thd_report.py, reports/filter-thd.json):
- With a = 0, H2 is absent and H3 reaches −51 dB at drive 8.
- Smallest margin of H2 over H3 at RESONANCE 0 for |a| = 0.05 / 0.06 / 0.07 / 0.10:
  4.2 / 5.8 / 7.1 / 10.2 dB.
- Self-oscillation THD at RESONANCE 10, 440 Hz, for the same values: 0.78 / 0.88 / 0.98 /
  1.30 % (V3320 typ 0.5 %, max 1.5 %).
- With resonance up (RESONANCE 5), H3 dominates at every a: the symmetric resonance-OTA
  saturator, F = 0.8, gives H3 −24 dB at drive 2 with a 1 kHz cutoff.
Choice and reason: (a) with a = −0.07. Option (a) is one constant in the existing solver;
(b) would add a fifth nonlinearity per section with no level data behind it. a = −0.07
keeps H2 at least 7 dB above H3 in the pass band at every drive and cutoff tested, and
self-oscillation THD within the datasheet maximum. A smaller |a| leaves under 6 dB of H2
dominance; a larger one moves self-oscillation THD toward the maximum. The negative sign
makes the negative excursion the weaker one, as the weak sink current would.
UNVERIFIED:
- The datasheet's pass-band condition is taken as RESONANCE 0. The H3 found with
  resonance up is left to the listening task (P5.11) and the SPICE cross-check (P5.8).
- The asymmetry sits in the cell nonlinearity, standing in for the buffer.
Effects measured after the change:
- Self-oscillation pitch error 1.10 cents at 4×; the trim is unchanged, +0.01 cent at 440 Hz.
- NR solver error worst −86.9 / −84.5 / −80.7 dB (2× / 4× / 8×); linearised −15.7 / −21.0 /
  −26.6 dB; total error vs the 8× reference NR −32.6 / −46.6 dB (2× / 4×). D-021 stands.

## D-024 Filter cutoff control law; scope of the audio-rate cutoff FM bound (P5.6, 2026-12-11)
Options considered: for the FM bound, (a) apply −60 dB at every poly-mod depth, or (b)
apply it over the scope osc.sync_polymod uses (poly-mod up to 50 %, modulator ≤ 2 kHz)
and report full depth.
Control law (crates/dsp/src/filter_cv.rs), with nothing new chosen:
- CUTOFF code/12 V [S2 4-11; D-007];
- keyboard CV when FILT KBD is on, at 100 % [S3 2-7];
- ENV AMOUNT × envelope × 8 octaves, positive only [D-008];
- poly-mod 6 V × 100k/54.9k = 10.93 octaves and wheel-mod 0.55 V × 100k/13.3k =
  4.14 octaves (spec/routing.json, D-008; tests/python/test_p5_cutoff.py checks the
  constants against that file).
The total goes through filter::cutoff_hz (D-022). Coefficients are recomputed every
sample.
Evidence (tools/filter_fm_report.py, reports/filter-fm.json):
- Saw input, centre cutoff 1 kHz, sine poly-mod at about 190 / 770 / 1920 Hz, RESONANCE
  0 / 3.5 / 6.5.
- Alias is the power folded once around fs/2 (off the exact input grid), relative to the
  correct components, 20 Hz–20 kHz.
- 4×: worst −124.8 dB at depth 1 octave, −117.0 at 3, −78.4 at 5.46 (50 %), −24.0 at 10.93
  (100 %).
- 2×: −116.3 / −117.3 / −44.5 / −18.6 dB.
- Every case finite and bounded. In scope, at most 3 Newton iterations.
- At full depth, the cutoff spends part of each cycle at its clamp (0.45 fs; 86 kHz at 4×).
  There the resonant peak rings near Nyquist and its FM sidebands fold. The Newton solve
  hits the 16-iteration cap on 0.1 % of samples, with residual ≤ 1.6e-6 against a
  tolerance of 1e-6. Rounding is not the cause: adding the g·f terms to the tolerance
  scale changed nothing, so it was reverted.
- At RESONANCE ≥ 7 the filter self-oscillates at its own pitch, which is off the input
  grid, so those cases are not alias measurements and are excluded.
Choice and reason: (b). It is the same bound and scope as the oscillator FM. Inside it, 4×
has 18 dB to spare and 2× fails, which is further evidence for P5.9 (with D-019).
Full-depth audio-rate cutoff FM is a known limitation at 4×; task P5.6a looks at
mitigations (lower clamp with level compensation, or band-limiting the cutoff CV).

## D-025 Soft cutoff knee at 0.3 fs for the nonlinear ladder (P5.6a, 2026-12-11)
Options considered: (a) a lower hard clamp on the cutoff; (b) a smooth knee,
r → r / (1 + (r/knee)^4)^(1/4), where r is the cutoff as a fraction of the internal rate;
(c) band-limiting the cutoff CV. (c) was not built: the folded energy comes from the
resonant peak riding near Nyquist while the cutoff sits at the clamp. Smoothing a 2 kHz
modulator does not move that peak away from Nyquist, and smoothing hard enough to matter
would dull the audio-rate poly-mod.
Evidence: full-depth (10.93 octave) poly-mod, the D-024 cases at 4×. Worst alias at full
depth / at depth ≤ 50 %:
- hard clamp 0.45 (before): −24.0 / −78.4 dB
- hard 0.3: −36.3 / −78.4 dB
- hard 0.2: −41.0 / −53.0 dB
- hard 0.15: −55.2 / −65.0 dB
- soft 0.3: −62.6 / −78.5 dB
- soft 0.2: −82.2 / −94.2 dB
- soft 0.15: −105.5 / −116.0 dB
A hard clamp's corner adds its own products, which is why a lower hard clamp makes the
≤ 50 % cases worse.
Choice and reason: (b) with the knee at 0.3 fs (57.6 kHz at 4×; constant
CUTOFF_KNEE_RATIO), the default in NlLadder4.
- It is the mildest setting that meets −60 dB at full depth: −62.6 dB, worst Newton
  iterations 3, no cap hits.
- Cost in the audio band at 4×: the cutoff is lowered by 0.39 cent at 10 kHz and 6.25
  cents at 20 kHz. Lower knees would cost more.
- The knee is written as knee / (1 + q^-4)^(1/4) above it, so very large requests cannot
  overflow to a zero cutoff.
Measured effects:
- filter.fm.alias_db now covers every depth (threshold note updated; the bound is
  unchanged): −62.57 dB at 4×; 2× −58.1 dB.
- Self-oscillation pitch error 0.66 cent at 4× (was 1.10), 2.97 at 2× (was 4.07). The
  trim is unchanged.
- NR solver error worst −86.9 / −84.6 / −80.7 dB (2× / 4× / 8×), unchanged; D-021 stands.
- The NR-vs-linear small-signal unit test now sets the plain clamp, so it compares
  solvers only. A separate test checks the knee formula.

## D-026 Per-voice filter tolerances; nominal self-oscillation threshold at 8 (P5.7, 2026-12-11)
Options considered: tolerance terms (a) cutoff offset and resonance scale only (PLAN §5
P5 stage 5); (b) (a) plus a cutoff CV-scale error. For the nominal threshold, (c) keep 7
(D-022), or (d) move it inside the service window so a spread of voices passes the
service test.
Evidence:
- Filters are trimmed for offset and scale at 440 and 880 Hz with no computer correction
  and no temperature compensation; tuning "can degrade as soon as five minutes after
  tuning" [S2 4-14].
- Service filter test: all filters oscillate between 7 and 9.5 on the dial and within
  1.5 marks of each other [S2 4-6]; owner's manual: "about 7" [S3 2-7].
- No published per-unit spreads.
- With the nominal threshold at 7, half the voices of any spread fall below 7 and fail
  the service window.
Choice and reason: (b) and (d).
- Per-voice values come from tolerance-profile slots 10–12, scaled by slop
  (filter::FilterTolerance), all UNVERIFIED:
  - cutoff offset σ 10 cents (trim accuracy against a scope plus short-term drift);
  - CV scale σ 0.3 % (residual after the two-point trim; 3.6 cents per octave from A3);
  - resonance loop-gain scale σ 0.39/8 = 4.9 %, chosen so five voices are within
    1.5 marks of each other in 95 % of sets.
- Nominal threshold RESONANCE 8: inside the window and close to "about 7". k(10) is now 5
  (was 5.71). The trim was re-measured as +25.19 cents (was +47.80).
Measured:
- At slop 1 over 4000 voices, each spread's RMS is within 5 % of its σ; slop 0 is exact
  and slop 2 is exactly twice slop 1.
- Service test at slop 1 (2000 five-voice sets): 99.8 % of voices oscillate between 7
  and 9.5; 94.6 % of sets are within 1.5 marks.
- Through the real filter, four voices' self-oscillation pitch moves by the predicted
  offset plus scale error within 0.5 cent, at the trim point ±2 octaves.
- With the threshold at 8: self-oscillation pitch error
  0.179 cents at 4× (4.566 at 2×); THD 0.629–0.687 %
  (V3320 typ 0.5, max 1.5); passband loss −13.5 dB at RESONANCE 6.5 becomes −12.6 dB.

## D-027 Large-signal cross-check against the continuous-time model instead of ngspice (P5.8, 2026-12-11)
Options considered: (a) install ngspice and build a behavioural OTA-cascade netlist
(PLAN §5 P5 stage 6); (b) integrate the same continuous-time equations directly with a
tight-tolerance ODE solver; (c) log a blocker and skip.
Evidence:
- ngspice is not installed on the dev machine (no ngspice binary, no PySpice), and
  installing it means downloading software, which needs the user's go-ahead.
- More important: a behavioural netlist "from the datasheet" would encode the same
  equations we chose (D-020, D-023). The 3320 transistor-level circuit is not
  published, and the V3320 datasheet describes each section as a current-in,
  current-out cell, I_OUT = (I_REF − I_IN)·A·e^(−Vc/V_T) [S10 p5], not an OTA. So SPICE
  could not check the model against hardware. It would check the discretisation,
  which (b) does exactly.
- (b), tools/filter_ct_report.py: DOP853 at rtol 1e-10 on the continuous model, with S, a
  and F read from filter.rs. Analytic band-limited saw input (880 Hz), drive 0.5 and 4×,
  RESONANCE 0 and 7. Error energy of the Newton filter vs the continuous output,
  20 Hz–16 kHz (reports/filter-ct.json).
  - 4×: worst −48.5 dB (6 kHz cutoff, RESONANCE 7), −75 dB at 500 Hz.
  - 2×: worst −36.5 dB.
  - A fuller 18-case run (cutoff 500 / 2000 / 6000 Hz, RESONANCE 0 / 4 / 7) gave the same
    picture: 4× worst −48.5 dB, median −67 dB.
- Drive adds no error: drive 4 is never more than 0.05 dB worse than drive 0.5 in any
  case, and up to 5.4 dB better. Every case improves 11–13 dB from 2× to 4×, the
  second-order rate of the trapezoidal rule.
- So the residual is the linear discretisation (frequency warping, D-019, measured here
  without the warp EQ), not the nonlinear solve. The NR solver itself is at −80 dB or
  better (D-021).
Choice and reason: (b), recorded as the P5.8 comparison report. It answers the question
the SPICE run could answer (does the discretised large-signal filter follow its model?)
without a download. tests/python/test_p5_ct.py checks two things: large drive adds at
most 3 dB, and 4× beats 2× by at least 9 dB in every case. A hardware-level check is
still not possible from published sources. If ngspice is installed later, a netlist
of these equations would be expected to agree with (b) to its timestep accuracy.
The numbers are input to P5.9.
Addendum (P5.8a, 2026-12-11): after the user approved the install, ngspice 47 ran the
same equations as a behavioural netlist (tools/filter_spice_report.py,
reports/filter-spice.json): trapezoidal rule, reltol 1e-7, step ≤ 1.3 µs.
- SPICE vs DOP853: −68.8 dB worst (6 kHz, RESONANCE 7, drive 0.5), −94 dB median.
- Newton 4× vs SPICE: −48.46 dB worst, −64.0 dB median. Against DOP853: −48.47 /
  −63.7 dB.
So the SPICE run confirms the reference and the 4× error figures above. It still checks
the discretisation, not the hardware.

## D-028 Filter oversampling: 4× by default; 2× only as the overload fallback (P5.9, 2026-12-11)
Options considered: (a) 2× by default with 4× as "high quality" (the PLAN §5 P5 stage 7
wording); (b) 4× by default, with 2× only as the automatic CPU-overload fallback (P13.4).
Evidence (tools/filter_os_report.py, reports/filter-oversampling.md), 2× vs 4× against
each filter threshold:

| Measure | Limit | 2× | 4× |
|---|---|---|---|
| linear response deviation | 0.5 dB | 1.842 dB (fails) | 0.373 dB |
| self-oscillation pitch error | 5 cents | 4.566 cents | 0.179 cents |
| audio-rate cutoff FM alias, any depth | −60 dB | −57.29 dB (fails) | −79.44 dB |
| solver error | −60 dB | −86.89 dB | −84.55 dB |

The error against the continuous-time model has no threshold: −36.5 dB at 2×, −48.5 dB at
4× (D-027).
CPU (native, one core of the dev PC, driven and modulated): NR 162 ns per internal sample.
That is 648 ns per 48 kHz output sample per voice at 4× (324 at 2×), so five voices of
filter alone run at 6.4× real time at 4× (12.9× at 2×).
Choice and reason: (b). The thresholds are fixed (CLAUDE.md), and 2× fails two of them, so
2× cannot be the default. 4× meets all four. 2× stays as the degraded mode the PLAN
already allows on overload (P13.4).
The CPU figure is far outside the budget: cpu.native_realtime_factor ≥ 40× for the whole
synth, five voices, 4× filter. So the D-021 condition "revisit if the CPU budget cannot be
met" is triggered. The linearised solver (45 ns) would not fix it either: it fails the
solver threshold, and five voices at 4× would still only reach about 23×.
New task P5.9a (filter CPU) comes before the native benchmark (P9.5): per-sample
coefficient cost (tanf), cheaper saturators, and SIMD across voices (moved forward from
P13.3 for the filter).

## D-029 Filter CPU: Padé tanh, linearised predictor, NR tolerance 1e-5, lane version; target not met (P5.9a, 2026-12-11)
Target (P5.9a): ≤ 42 ns per voice per 48 kHz output sample at 4×, i.e. 10.5 ns per
internal sample. That is 40 % of the cpu.native_realtime_factor budget, which is itself
an assumed share.
Benchmark: crates/dsp/examples/filter_bench.rs, native release, one core of the dev PC,
192 kHz, sawtooth input. Numbers are ns per voice per internal sample and are
machine-dependent.
Approaches, measured in order (fixed cutoff, nominal level, k 3.5 / modulated cutoff,
driven ×4):
- Before: 114 / 132 ns.
1. Cheaper math: a clamped Padé [9/8] tanh (fastmath::tanh_pade: no exp, no branch;
   absolute error < 6.8e-6, < 1e-6 below |x| = 5, exact small-signal slope); the
   Padé tan in set(); the state update reuses the last evaluation's f (5 fewer tanh per
   sample). Result: 88 / 100 ns.
2. A predictor: every saturator linearised at the previous solution and the system
   solved in closed form before the first evaluation. Then 0 Newton iterations for 50 %
   of samples at k 3.5, and for 97 % with no resonance: 68 / 83 ns.
   The remaining iterations were the f32 floor of a 1e-6 relative tolerance. NR_TOL
   became 1e-5: 85–99 % of samples need no Newton step, giving 44 / 62 ns. Solver
   error vs the tight reference, same rate (P5.4 method): worst −68.5 / −66.2 / −66.8 dB
   at 2× / 4× / 8× (was about −85; threshold −60).
3. Lanes: NlLadder4xN<N> (NlLadder4x4 = one 128-bit vector) runs the same model,
   predictor and Newton solve branch-free across voices, iterating until every lane
   has converged.
   - 4 lanes: 13.4 / 25.3 ns per voice.
   - 8 lanes, baseline x86-64: 11.0 / 22.0 ns.
   - 8 lanes, AVX2 (x86-64-v3): 9.5 / 82.8 ns. The per-lane knee (two square roots)
     and tan in set() do not vectorise well there.
   - It agrees with four scalar ladders within 2e-4 of peak (modulated, k up to 4.9,
     drive up to 6), and a seeded fuzz test keeps it finite, bounded and converged.
Result: per voice per output sample at 4×, 4 lanes give 54 ns with fixed cutoff and
101 ns with the cutoff changed every sample. Five voices in two 4-lane vectors cost
1.6× that per voice (86 / 162 ns). The target of 42 ns is not met: 2–4× short.
Choice and reason:
- Keep all three changes. The scalar filter is 2× faster and the lane version 4–5×
  more per voice, all filter thresholds are still met, and allocations stay at 0.
- Stop here; the retry budget of three approaches is spent. The task's alternative
  outcome (this entry) applies.
- Remaining levers, for the voice/engine phases where the budget is measured as a
  whole (P9.5, P13.3, P13.4):
  - update the cutoff coefficient at the 48 kHz control rate with interpolation, not
    every internal sample. Most of the gap between fixed and modulated (≈ 12 ns per
    voice-sample) is in set();
  - an 8-lane layout with a vector-friendly knee for native builds;
  - approximate reciprocals where the target has them;
  - the 2× fallback (D-028).
- The 40× native budget looks at risk with this filter at 4×. P9.5 will measure it on
  the whole voice, with these levers available.

## D-030 Audio-rate cutoff FM test: resonance cases relative to the self-oscillation threshold (P5.12a, 2026-12-11)
Finding (Phase 5 verifier): the FM test (crates/dsp/examples/filter_fm.rs) ran at
RESONANCE 0 / 3.5 / 6.5. D-024 chose 6.5 because the filter then self-oscillated at 7
(6.5 = k 3.71, 93 % of the self-oscillation loop gain). D-026 moved the nominal threshold
to 8, which made 6.5 into k 3.25. The committed metric then moved from −62.57 to
−79.44 dB (commit e75cf37) with no DSP change behind it, and no entry said so. Knobs 6.5–8
were untested.
Options considered: (a) fixed knobs re-chosen for threshold 8; (b) knobs as fractions of
RES_KNOB_SELF_OSC, so a later threshold change keeps the coverage.
Evidence: 4×, all depths up to 10.93 octaves, modulator 190 / 770 / 1920 Hz:
- verifier scratch runs: RESONANCE 7.0 −69.13, 7.5 −61.12, 7.8 −60.35, 7.9 −61.10 dB;
- (b) with 0 / 45 / 80 / 95 % of the threshold (knobs 0, 3.6, 6.4, 7.6; k 0, 1.8, 3.2,
  3.8): worst −60.46 dB (depth ≤ 50 %: −73.52 dB), worst Newton iterations 2, no cap hits;
- 2×: −57.08 dB (still fails, as D-028 says).
Choice and reason:
- (b). filter.fm.alias_db is −60.46 dB; the bound (−60) holds and is unchanged. The real
  margin at 4× is about 0.4 dB, not 19 dB. D-028's statement that 4× meets all filter
  thresholds stands.
- The cutoff knee stays at 0.3 fs. A soft knee at 0.2 fs measured −82.2 dB at full depth
  (D-025), at a higher audio-band cutoff cost than 0.3. The 0.2 fs cost was not measured.
- The margin is thin, so P8.3 (poly-mod at audio rate in the full voice) must re-measure at
  95 % of the threshold. If it breaches −60 dB there, lower the knee towards 0.2 fs and
  measure the cost to the cutoff law.

## D-031 Final VCA model: control dead zone, diode-linearised limit, provisional headroom and bleed (P6.3, 2026-12-11)
Sources: SD431 (final VCA circuit, read for this entry; values in SPEC §5.2), S2 2-5 (the
3280's Id sets its transfer characteristic; diodes active at the final VCA). The CA3280
data sheet that S2 refers to is in its Section 7 appendix, which neither scan (S1, S2)
contains; S8 is still not found.
Options considered:
- control law: (a) gain linear in the envelope from 0; (b) gain linear in
  (V_env − V_EB) with a dead zone below V_EB, as Q410's grounded base implies;
- signal path: (c) linear; (d) a limit at the diode bias current Id, as for any OTA with
  linearising diodes (I_out = Iabc·I_in/Id for |I_in| < Id);
- bleed: (e) none; (f) a small fixed feedthrough, as PLAN asks.
Evidence (circuit values, schematic arithmetic):
- Id = (15 V − about 1.2 V) / 68 kΩ ≈ 0.20 mA.
- The input current reaches Id at 20 kΩ × 0.20 mA ≈ 4.1 V at the TL082 output, i.e.
  1.19 V at the filter output (TL082 gain 3.4).
Choice and reason: (b), (d), (f).
Provisional values (UNVERIFIED, SPEC §7):
- ENV_PEAK_V = 5 V: the envelope's full level is taken equal to the full-scale SUSTAIN CV
  at the chip (0–10 V halved to 0–5 V [S2 2-9; SD430]). The CEM3310 data sheet (S7) is
  not found. With V_EB 0.6 V the VCA is closed below 12 % of the envelope (−18 dB). The
  gain is continuous there, so a release ends without a step.
- V_EB = 0.6 V, toe width V_T (26 mV): textbook silicon values, not measured.
- VOLTS_PER_VU = 6 V / STAGE_SAT (0.857 V per voice unit). The V3320 clips at 12 V pp
  [S10 p4], and this takes that clip level at the filter model's section saturation
  scale. That gives HEADROOM_VU = 1.39: a nominal oscillator peak (1 voice unit)
  compresses by 0.5 dB at the VCA, and resonant peaks are limited. This matches PLAN's
  "mild saturation at high levels", but the level mapping is the weakest link. P5.11 and
  P6 listening may move it.
- Knee: u/(1+u⁴)^(1/4), symmetric. The real knee of the diode limit is not known
  without the data sheet.
- BLEED_DB = −80 dB re full gain: a placeholder for the data sheet's off-attenuation.
  BALANCE nulls the DC offset, not the feedthrough.
Tests: crates/dsp/src/vca.rs (gain linear in envelope voltage within 1e-3; closed below
turn-on apart from the bleed, no step at turn-on; small signals within 0.01 dB of
linear; output bounded; odd symmetry). Revisit if S8 or S7 is found.

## D-032 Click criteria for the envelope and final VCA (P6.4, 2026-12-11)
Sources: S3 2-9 (read for this entry, PDF page 20): with the RELEASE switch off "the
filter and amplifier release times are programmed to a minimal setting so there will be
no release but also no audible 'whack' which would be caused by the instantaneous
closing of the VCA". PLAN Phase 6: the hardware clicks with very fast attack and release
on some signals; no clicks where it would not. There are no hardware recordings
(refs/recordings is empty), so the criteria compare the model with itself.
Method: crates/dsp/examples/env_clicks.rs, tools/env_click_report.py. A 0.5-peak sine
(the detector's valid source, D-002) at 110 / 440 / 880 Hz goes through the ADSR and the
final VCA at 48 kHz, and tools/measure_clicks.py runs on each case. Levels are given in
dB re the programme peak (reports/env-clicks.json).
Measured at phase 0 only (superseded by the amendment below; every event fell on a zero
crossing, the most favourable case), worst per case, 110 / 440 / 880 Hz:
- instantaneous VCA open and close: −36.8 / −24.8 / −18.8 dB, detected at both edges;
- minimal release (RELEASE off): −60.1 / −48.0 / −42.2 dB, i.e. 23.2 / 23.2 / 23.4 dB
  below the instantaneous close;
- fastest attack (knob 0, 1.5 ms): −49.8 / −50.0 / −44.8 dB;
- knob 2 or slower, including retriggers in attack and in release: at most −58.3 dB.
  These detections sit at the envelope's slope corners: the attack cut off at the peak,
  the start of a release, and the VCA's turn-on point (D-031). The CEM3310 and Q410
  circuits have the same corners.
Options considered for the minimal release:
1. An absolute bound, −45 dB re programme. Tried first: it fails at 880 Hz (−42.2 dB).
   The level follows from the 1.5 ms minimum release of D-006 (S3 gives "about 1 ms"),
   which the hardware shares. Not used.
2. Relative to the whack S3 describes: at least 20 dB below the instantaneous close.
Choice and reason:
- Option 2, because it is the comparison the source makes.
- Smooth settings: at most −55 dB re programme, about 3 dB above the worst measured
  corner and well below both kinds of click.
- The fastest attack is reported but not bounded.
- These are judgements of audibility, not hardware facts. Revisit with listening notes or
  a recording.
Amendment (P6.4a/b, 2026-12-11), after the Phase 6 verifier FAIL:
- Finding: all gate events fell on whole or half periods of the test sines, so every
  edge hit a zero crossing. The phase-0 numbers above are the most favourable case.
- Method change (P6.4a): every case is rendered with its events shifted by 0, 1/8, 1/4
  and 3/8 cycle; criteria hold at every phase. tools/measure_clicks.py now also reports
  peak_time_s (the loudest sample of a merged detection group; detection itself is
  unchanged), and each detection's distance to the nearest envelope stage change is
  recorded.
- Measured, worst over the four phases (110 / 440 / 880 Hz), dB re programme:
  - instantaneous VCA open and close: −0.0 / −0.0 / −0.0 (−36.8 / −24.8 / −18.8 at
    phase 0);
  - minimal release (RELEASE off): −29.0 / −29.1 / −29.1, at least 23.2 dB below the
    instantaneous close at the same phase and pitch (worst margin over phases and
    pitches 23.2 dB; needed 20);
  - fastest attack: −39.9 / −40.2 / −40.2 (reported, not bounded);
  - moderate: −60.7 / −60.4 / −60.9;
  - retrigger in release (attack knob 2 from a knob-6 release): −51.5 / −51.5 / −51.6, at
    1/4 cycle;
  - retrigger in attack: −54.9 / −57.7 / −58.1.
  Every smooth-case detection lies within 0.1 ms of an envelope stage change.
- Options considered (P6.4b):
  1. Change the model at the retrigger corner, e.g. smooth the switch from a falling
     release to a rising attack. Rejected: the CEM3310 switches its RC target at the gate
     edge, so the slope reverses at once whatever the starting level. Retriggering from
     the current level is itself UNVERIFIED (SPEC §5.1, D-006), so this rests on D-006.
     Smoothing the corner would add a further unverified behaviour.
  2. Keep the −55 dB bound. It fails by 3.5 dB at the worst phase, so it was a timing
     artefact, not a property of the model.
  3. Set the smooth-settings criteria from the phase-worst measurement.
- Choice: option 3. With every segment at knob 2 or slower, including retriggers, every
  detection must:
  - lie within 1 ms of an envelope stage change (no clicks anywhere else);
  - be at least 20 dB below the instantaneous close at the same phase;
  - be at most −50 dB re programme (worst measured −51.5).
  Like the original bound, these are audibility judgements, revisited with listening notes
  or a recording.

## D-033 Output stage: AC coupling from the schematic; digital level calibration; hiss placeholder (P7.3, 2026-12-11)
Sources: SD430 output section (read for this entry; values in SPEC §5.5).
Options considered for the level calibration:
(a) a single nominal voice at a fixed dBFS;
(b) the largest output the model can produce at −1 dBFS;
(c) leave unscaled (voice units) and clip at the end.
Evidence:
- Each voice is bounded by its final VCA at ±HEADROOM_VU = ±1.39 voice units (D-031).
- The summer weights the voices equally (39 kΩ each).
- So the largest possible output is five voices at that bound, in phase, at VOLUME 10.
- With (b), one nominal voice (peak 1) lands at −17.8 dBFS (test level_calibration).
- The coupling high-pass is 1/(2π · (20 kΩ + 100 kΩ) · 2.2 µF) = 0.603 Hz. Measured in
  dc_is_blocked: −3.01 dB at that frequency.
- DC (amended, P7.3a/b, after the Phase 7 verifier FAIL): the first version kept the
  one-pole state in f32. At 0.6 Hz its update falls below half an ulp, so the state
  stalled and left a standing offset. Verifier measurements, identical at 3 s and 60 s:
  - 1 vu: 1.36e-3 (44.1 kHz), 1.48e-3 (48 kHz) and 2.95e-3 (96 kHz) of the step;
  - 4.7 vu at 96 kHz: −56.4 dBFS.
  The original test passed only at 48 kHz with a 3 vu input. The state is now f64. A DC
  step of 0.1–7 vu at 44.1/48/96 kHz is below 1e-6 of the step at 10 s and still
  falling.
- Hiss: HISS_DBFS is the RMS at 48 kHz, scaled by sqrt(fs/48 kHz) so its PSD (in-band
  level) is the same at every rate.
Choice and reason: (b).
- The digital output never clips for five voices whatever the patch, without a limiter.
- Ten voices (the voice-count setting) can exceed full scale by up to 6 dB. The engine
  phase (P9) decides whether to scale by voice count.
Supersedes D-008's output line (one voice, saw, filter open, sustain 10 → −12 dBFS): with
(b) that voice is about −17.8 dBFS, and five voices in phase cannot clip.
Provisional values (UNVERIFIED):
- VOLUME: the pot is taken as linear, 0–5 V. The VOLUME VCA's own limit is not modelled.
- Hiss: off by default; when enabled, seeded white at −90 dBFS RMS. This is a placeholder:
  the hardware noise floor re full scale is not known.
D-001 asked to revisit the fuzz peak (2.0) and DC limits at P7.3 with measured preset
peaks. There is no engine or preset render until P9, so that revisit is task P9.1a.

## D-034 Mixer: OTA without linearising diodes, triangle shifter gain 2, voice-unit scale (P7.1, 2026-12-11)
Sources: SD431 mixer and OSC B sections (S1 PDF p.50), read for this entry.
Findings:
- Each oscillator section is a CA3280 with Id tied to −15 V (diodes off). Saw goes through
  150 kΩ into 330 Ω on the + input. Pulse goes through 200 kΩ into 330 Ω on the − input.
- OSC B triangle: U451 (TL082) has + = the switched triangle (1 MΩ / 1 MΩ bias from TRI
  REF), − = R4254 100 kΩ from the "5-V TRI REF" and R4255 100 kΩ feedback. So
  out = 2·tri − V_ref, i.e. the 0–5 V triangle becomes ±5 V. It goes through R4285
  150 kΩ to the − node of the OSC B mixer OTA (R4371 330 Ω).
- The test-point annotations next to U451 (2.27 V, 2.17 V) suggest V_ref is a little
  under 5 V. The model uses the label's 5 V, which centres the triangle exactly.
- SPEC §5.3 said the triangle reaches the OTA at 11 mV p-p, 6 dB below the saw. That
  omitted the shifter's gain of 2. Corrected: 22 mV p-p, equal to the saw.
Options considered for the output scale:
(a) volts or currents throughout;
(b) voice units with 1 vu = 11 mV small-signal at full knob, so a full saw spans
    0 … 1.884 vu, matching the ±1 vu nominal oscillator the filter audition used (P5.10a).
Choice and reason:
- (b), consistent with D-022 and the filter's voice-unit input. The DC-coupled saw
  brings a mean of about 0.94 vu into the filter (the hardware is DC-coupled too).
- The engine (P9) wires this; the filter tests keep their bipolar drive.
Provisional values (UNVERIFIED):
- The voice-unit scale itself.
- The noise level: 0.5 vu RMS at NOISE 10, at 48 kHz; the PSD is held constant across
  sample rates (noise.rs), so this is the 48 kHz-equivalent level (P7.2a). This is a placeholder. The noise enters the
  filter input as a current through R4367 100 kΩ, while the oscillator OTAs deliver
  Iabc-limited currents; the full-scale Iabc is not in the scans, so the ratio cannot
  be derived. Revisit at P5.11/P5.13 listening.
Measured in tests (crates/dsp/src/mixer.rs):
- Compression at ±11 mV: 1.5 %. Full saw peak: 1.884 vu (corrected from 1.889 after the
  Phase 7 verifier, P7.1a).
- The triangle comes out 0.37 dB louder than the saw at equal input, because the
  unipolar saw compresses more.
- Level is linear in the knob.

## D-035 LFO shapes and levels from SD354; triangle (not saw) is level-shifted (P8.1, 2026-12-11)
Sources: SD354 LFO section (S2 PDF p.108), read for this entry; CEM3340 pin functions as
on OSC B in SD431 (pin 8 ramp, pin 10 triangle, pin 4 pulse).
Findings:
- Saw from pin 8: 4016 switch, R3133 160 kΩ.
- Square from pin 4 (R3127 10 kΩ pull-down): 4016, R3132 200 kΩ. PW MOD is held at
  2.5 V (R3110 10 kΩ from +15 V, R3111 2 kΩ), i.e. 50 %.
- Triangle from pin 10: 4016 into U380, a non-inverting stage with R3148 100 kΩ from a
  reference (R3146 10 kΩ / R3145 5.1 kΩ from +15 V, annotated 4.97 V) and R3147
  100 kΩ feedback, so out = 2·tri − V_ref. Then R3131 160 kΩ.
- All three meet at R3140 330 Ω, the + input of the source-mix OTA U378.
- SPEC §3.5 had the triangle at 160 kΩ and the saw "via level shifter". The pin
  numbers and the OSC B section of SD431 (same chip, same shifter) show the reverse.
  Corrected.
- The 4016 on-resistance (hundreds of ohms against 160–200 kΩ) is neglected.
Choice:
- Output in triangle-peak units at the node: triangle ±1 (offset +0.006 from the
  4.97 V reference), saw 0…2, square 0…2.16. Shapes add.
- Rate: 0.04–20 Hz exponential over the knob, as in spec/controls.json (S3 2-9 range,
  0.91 oct/V input). The 3340's own rate tolerance is not modelled (one LFO, tuned by
  ear on the hardware).
- Start phase is the caller's (seeded); the LFO free-runs.
Supersedes D-008's "LFO shapes: each at equal peak-to-peak amplitude": peak-to-peak is
saw 2, triangle 2, square 2.16 units, nearly equal, but saw and square are unipolar.
Consequences:
- Saw and square wheel modulation moves pitch and cutoff one way only. The triangle
  is centred.
- With saw and square both on, the node reaches 4.16 units (about 43 mV), well into
  the source-mix OTA's tanh. That is P8.2's stage.

## D-036 Glide integration and the pitch-wheel dead-zone knee (P8.4, 2026-12-11)
Options considered:
- Glide: (a) D-010 as two regimes switched at 0.05 oct; (b) the OTA's own law,
  dv/dt = r·tanh(e/E) with E = 0.05 oct. Large errors then slew at r and small errors
  decay with τ = E/r, which is D-010 without a switch.
- Discretisation: explicit Euler is unstable at GLIDE 0 (r/E·dt ≈ 10). Instead, each
  sample takes the smaller of the clamped slew r·dt·|tanh(e/E)| and the exact
  linear-region step |e|·(1 − e^(−r·dt/E)). This is stable at any rate and never
  overshoots.
- Dead-zone knee: D-008 gives a 20 % dead zone with "a smooth knee", width unstated.
Evidence (crates/dsp/src/perf.rs tests):
- GLIDE 10: 5 octaves reach the clamp in 4.95 s; doubling the interval adds 1.00 s.
- Knob law: 2.75× per knob unit.
- Small steps reach 1 − 1/e at τ within 0.01.
- GLIDE 0: a 3-octave step lands in 0.12 ms.
- Pitch wheel: ±7.000 semitones at the ends; < 0.05 semitone at 10 % travel; 3.5 ± 0.1
  at 60 %; monotonic and odd.
Choice and reason:
- Glide (b) with the stable step: one law, physically the OTA, matching D-010's numbers.
- Knee: hyperbolic soft-ReLU with half-width 0.05 of half travel. This is a placeholder
  for the 1N914 curvature: with the inferred ±2.9 V wiper swing (D-008), a diode's
  0.5–0.7 V knee spans about ±0.05 of half travel. UNVERIFIED.

## D-037 Wheel-mod source mix from SD354; noise input level placeholder (P8.2, 2026-12-11)
Sources: SD354 (S2 PDF p.108), W-MOD section, read for this entry.
Findings: see SPEC §2.5.
- The source-mix CV drives two PNP current sources in opposite directions: Q307 for
  noise and Q308 for the LFO. The resulting crossfade is complementary and close to
  linear.
- spec/controls.json gives the source mix as a linear 0–1 noise fraction, which
  agrees.
- There are dead zones of 0.6 V at the noise end (CV < 0.6) and the LFO end (CV > 9.4).
- At mix 5 both sources are at 0.468 of their maximum.
- The maximum currents differ: LFO 1.41 mA, noise 1.15 mA.
Options considered:
(a) ideal linear crossfade;
(b) the circuit's currents, with V_EB 0.6 V smoothed over V_T as in D-031.
Each source OTA (Id off) and the wheel VCA apply tanh.
Choice and reason:
- (b): the circuit is legible. The bus is normalised so that the LFO triangle peak at
  mix 0 and full wheel is 1.0 (= 0.55 V, D-008).
- Measured in tests (crates/dsp/src/wmod.rs): a saw or square at 2 LFO units reaches
  1.838, because both OTAs compress (source 0.963 of linear, wheel VCA 0.955).
- Wheel VCA linear in the wheel (D-012).
- Depths from routing.json: freq 0.302 oct, filter 4.135 oct, PW 38.35 % at bus 1.
Provisional (UNVERIFIED): the noise level at its OTA input. The 5837's output amplitude
is not in the scans. Placeholder: noise RMS at its OTA input equals the LFO triangle's
RMS at its OTA input (5.94 mV). At full SOURCE MIX the wheel-mod noise therefore has
RMS 0.577 × 1.146/1.41 = 0.469 bus units. Revisit with recordings or listening.

## D-038 Poly-mod sources from SD431; cutoff smoother against audio-rate FM alias (P8.3, 2026-12-11)
Sources: SD431 (S1 PDF p.50), P-MOD section, read for this entry.
Findings (SPEC §2.5):
- OSC B source: the switched OSC B waveforms all enter the + input of OTA U428 (Id
  off): saw through R4243 150 kΩ, pulse through R4251 200 kΩ, and the shifted triangle
  through R4280 150 kΩ, into R4105 330 Ω.
  - So, unlike the mixer, the pulse is not inverted. Saw and pulse are unipolar and
    push FREQ A, PW A and the cutoff one way only.
  - routing.json's note ("OSC B is bipolar") was corrected.
- Filter-envelope source: R445 22 kΩ into OTA U422 with Id active (R446 120 kΩ from
  +15 V, Id = 0.115 mA).
  - With D-031's provisional 5 V envelope peak, the input current at peak is 1.98·Id,
    so the path limits: half the envelope already gives 85 % of the full bus.
  - The main ENV AMOUNT OTA uses R452 47.5 kΩ with Id from R451 121 kΩ, reaching
    0.92·Id at 5 V. These ratios suggest the envelope peak may be lower than 5 V. It
    stays UNVERIFIED (D-031).
- Bus: R4108 30 kΩ load, LM348 follower U431. Swing limit modelled at ±13 V
  (UNVERIFIED).
Alias (P8.3 re-measure, tools/pmod_fm_report.py, 4x):
- Through the real P-MOD path, with no smoothing:
  - OSC B saw reached −35.3 dB (amount 10) and −43.6 dB (amount 5, 95 % resonance).
  - Triangle at 1920 Hz, amount 10, 95 % resonance: −57.0 dB.
  - Bound: −60 dB (filter.fm.alias_db).
- Alias fell with the filter rate (saw 190 Hz, amount 10: −28.8 / −35.5 / −65.5 / −89.8 dB
  at 2x / 4x / 8x / 16x), so it is folding. The saw reset, through the exponential law,
  moves the cutoff by tens of kHz within a sample.
- Tried:
  1. one-pole low-pass on the CV in octaves: −41.7 dB at 20 kHz, −50.5 dB at 10 kHz;
  2. two-pole low-pass on the cutoff in Hz: −56.2 dB at 20 kHz, −61.17 dB at 10 kHz.
- Higher oversampling was not tried, because the 4x ladder already misses its CPU
  target (D-029).
- D-030's prescribed fallback, a lower cutoff knee, was measured afterwards (Phase 8
  verifier, amendment): a soft knee at 0.2 fs with no smoother gives worst −42.82 dB
  (saw 190 Hz, amount 10, 95 % resonance, 4x, P-MOD path). It does not meet −60 dB, and it
  would also cap static cutoffs. That is why the smoother was chosen over the knee.
Choice and reason:
- Two one-pole low-passes in series on the cutoff in Hz, at 10 kHz, at the filter rate
  (filter_cv::CutoffSmoother).
- DC gain 1, so static cutoffs and the linear-response tests are unchanged. A 1.92 kHz
  modulation loses 0.31 dB and a 10 kHz one 6 dB.
- Re-measured with the smoother:
  - P-MOD path worst −61.17 dB (tri 1920 Hz, amount 10, 95 % resonance); every saw case
    ≤ −62 dB.
  - Sine FM (filter.fm) worst −61.88 dB at 4x (was −60.46, D-030), all depths.
  - 2x is a shipped mode: the automatic CPU-overload fallback (D-028, P13.4) and the rate
    of the phone check (H3). At 2x the smoother changes both measurements:
    - sine FM (filter.fm) gets worse, −57.08 → −50.84 dB (reports/filter-oversampling.md);
    - the P-MOD path gets much better, −27.31 → −51.76 dB (Phase 8 verifier, 96 kHz).
    - Neither meets −60 dB at 2x with or without the smoother; the bound applies at 4x
      (D-029).
    - The smoother is kept at 2x, at the same 10 kHz corner: the P-MOD path (real patches,
      26 dB better) matters more than sine FM at extreme depth (6 dB worse).
- The CEM3320's control-input bandwidth is not in the scans, so this is a model choice
  for alias control, not a hardware fact. Revisit if recordings show sharper cutoff
  modulation.
- The voice (P9) must use the smoother between filter_cv and the ladder, as both
  measurements do.

## D-039 Engine wiring: MIDI key mapping, unison CV, filter coupling, warm-up, A-440 level (P9.1, 2026-12-11)
Options considered:
- Key mapping: (a) MIDI 12 = keyboard CV 0 V (the instrument's key names, C0 = 0 V, D-005);
  (b) MIDI 36 = 0 V; (c) fold notes outside the 61 keys into range.
- Unison keyboard CV: (a) in the master summers without tuning bias (SPEC §2.6);
  (b) through the S/Hs with bias, as in poly mode.
- Start-up: (a) render from cold, coupling capacitors empty; (b) a warm-up before t = 0.
Evidence:
- The keyboard spans 0–5 V, 61 keys C to C [S2 2-8]. With (a), MIDI 60 at the default
  FREQ knob (5 → +24 semitones) sounds C6, two octaves above its name. With (b), the 61 keys
  are MIDI 36–96, the usual 61-key controller range, and MIDI 60 sounds C4 (261.6 Hz,
  +7 cents from MASTER TUNE's centre, D-012).
- In UNISON the keyboard CV leaves the OSC S/Hs and enters the master summers through the
  glide circuit [S2 2-6; S2 2-7; SD354], so it is not part of the computer's biased CV.
- SD431 (S1 PDF p.50, read for this entry): OUT D → C4164 2.2 µF → TL082 + input, R4460
  68 kΩ to ground. This 1.06 Hz high-pass removes the mixer's DC-coupled saw mean (D-034)
  before the final VCA.
  - Rendered from cold, that capacitor charges over the first notes (τ = 0.15 s). Before
    the warm-up was added, a note off left a decaying DC step of −34 dBFS, and the measured
    pitch read a constant −0.4 Hz low (zero crossings moved by the decaying DC).
  - With 1 s of warm-up, a 0.2 s note leaves only the output coupling (0.6 Hz, D-033)
    discharging the burst's mean: −66 dBFS of slow DC, no tone.
- A-440: 439.99 Hz square into the output stage [S2 2-20; SD430]. Its level is not
  stated in the scans.
Choice and reason:
- Keys: (b). MIDI note n gives keyboard CV (n − 36)/12 V. Notes outside 36–96 extend the
  same line (the DAC range of the real keyboard is not modelled); oscillator and filter
  converters extrapolate as for knob offsets.
- Velocity is ignored: rev3 has none. It becomes a global setting in P9.3.
- Unison: (a). The S/H CVs carry the knobs with key 0 V and get their bias for that CV; the
  glided unison CV adds in A SUM, in B SUM when OSC B KBD is on and in the filter summer
  when FILT KBD is on.
  - Tests at slop 0 show unison pitch within 1 cent; at slop > 0 the converters'
    tracking errors are not corrected for the key, as on the instrument.
- Start-up: (b). `Engine::settle(seconds)` runs the engine with the output discarded. The
  render CLI calls it for `SETTLE_S` = 1 s after loading the patch (`--settle-s`). A patch
  change while playing recharges the capacitor as on the instrument (inaudible while the
  VCA is closed).
- A-440 level 0.5 voice units peak into the voice sum (before VOLUME): UNVERIFIED,
  provisional.
- Control-rate work (envelope knobs, drift steps) runs every BLOCK_FRAMES = 128 samples;
  everything else per sample, the filter at 4x with the D-038 cutoff smoother.
- User review (2026-12-11): the user accepted the key mapping (MIDI 60 = C4 at the
  default knobs, 61 keys = MIDI 36–96), the provisional A-440 level, smooth knobs as the
  default with rev3 stepped mode as an option (D-041), and velocity scaling loudness
  only (D-041). These are product choices; the A-440 level stays UNVERIFIED as a
  hardware value.

## D-040 Fuzz DC check: sub-audio signals are not DC (P9.1, 2026-12-11)
Changes a test criterion of D-001, so it needs this entry. The threshold
(stability.fuzz_failures max 0), DC_MAX 0.1 and the 0.1 s window are unchanged.
Evidence: the first 1,000-case fuzz of the full engine (seed 1, 1 s renders, release build)
gave 2 failures, both on the DC check, with no NaN/Inf and no peak failures.
- Case 647: OSC B LO FREQ at about 2.3 Hz (knob 5.2) at full mix. The output's 50 ms means
  swing from −0.43 to +0.46, and the trailing 0.1 s mean is +0.233.
- Case 264: OSC B LO FREQ at about 0.09 Hz frequency-modulating OSC A, plus A-440. The
  50 ms means wander from −0.16 to +0.10, and the trailing mean is −0.138.
- Both are signals the instrument makes (sub-audio content passes the 0.6 Hz output
  coupling, D-033), not runaway. A 0.1 s window cannot tell half a cycle of a slow square
  from a stuck offset.
Options considered:
1. Exclude LO FREQ and slow-FM patches from the fuzz. Rejected: it hides coverage.
2. A stuck offset keeps the smoothed tail still: flag only if |mean| > 3 × std of the
   10 ms-smoothed tail. Tried: case 647 passed, case 264 still failed (smoothed std 0.026).
   A 2.3 Hz square ending in one half-cycle also fails, so this fails for the same
   reason as the original check.
3. A stuck offset or runaway ramp stays on one side of zero; a sub-audio wave swings to the
   other side. Flag only if |trailing mean| > 0.1 and the 10 ms-smoothed render never
   reaches −0.5 × that mean.
Choice and reason: option 3.
- Both cases pass. The ramp and stuck-offset tests still fail as DC, and new tests pass
  1–5 Hz squares at any phase (tools/tests/test_fuzz.py).
- Remaining blind spot: a runaway that also swings through zero. The peak and NaN checks
  cover a growing oscillation.

## D-041 Global settings and knob smoothing in the engine (P9.3, 2026-12-11)
PLAN §5 Phase 9 lists the settings: slop, stepped-knob mode, oversampling quality, voice
count, tuning reference, MIDI channel, velocity. None are rev3 hardware facts; these are
product choices. `engine::settings`, tests `setting_*` in crates/engine/src/tests.rs.
Options considered and choices:
- Knob smoothing: (a) none, knob values jump per block; (b) the P3.1 smoother (D-003) on
  every programmable knob and on MASTER TUNE, VOLUME and the wheels.
  - Choice (b): 5 ms one-pole after a one-block (128-sample) input ramp.
  - A knob change starts at the next control block, so the latency is at most 128 samples
    (2.7 ms at 48 kHz). Switches act at once.
  - Program changes (`set_patch`) jump without smoothing.
- Stepped mode: snaps each programmable knob to its stored codes (121 levels, D-007)
  before the smoother. Default smooth (PLAN §7).
  - Analog controls are never stepped: master tune, volume and wheels [S2 2-16].
  - OSC A/B FREQ are semitone-stepped in both modes [S3 2-4].
  - With knob = code/12 both modes give the same CVs (pitch::osc_b_cv_knobs test). For this,
    `FilterCvIn` now takes panel values instead of codes; code c gives the identical
    float c/12.
- Quality: Standard = 2x, High = 4x filter oversampling. Default High: 4x is the rate that
  meets the filter thresholds (D-029); 2x is the low-CPU mode and overload fallback
  (D-028). A switch resets the resampling filters only.
- Voice count 1–10, default 5 [S2 2-4]. A change releases all voices and restarts
  assignment at voice 1.
- Slop 0–2 (PLAN §7: 0 ideal, 1 typical, 2 worn), default 1. A change rebuilds the voices
  from the same seed (new tolerance scale, then TUNE). It gives the same output as building
  the engine with that slop (test).
- Tuning reference: A4 415–466 Hz (about ±1 semitone), default 440. Added as a CV offset
  log2(A4/440) to every oscillator, as if TUNE had calibrated to that reference. The
  A-440 reference tone stays 439.99 Hz (it is the crystal divider).
- MIDI channel: 0 = omni (default), or 1–16. `Settings::accepts_channel` is for the MIDI
  input layer (P10.4); the engine itself takes notes without channels.
- Velocity: off by default (rev3 has none [S2 2-15]). When on, the voice output after the
  final VCA is scaled by v/127, i.e. level only, not brightness.
  - Scaling the envelope instead was rejected: the VCA's dead zone below V_EB (D-031)
    would silence soft notes.
  - In unison, a retriggering key sets all voices; legato keys keep the level.
Evidence: full-engine fuzz with random settings per case (tools/fuzz.py `make_settings`):
1,000 cases, see PROGRESS (P9.3).

## D-042 Engine CPU: voice ladders in SIMD lanes, per-sample cost cuts; 40x not met (P9.5, 2026-12-11)
Benchmark: crates/engine/examples/engine_bench.rs. It measures the whole engine at
48 kHz, 5 voices, filter at 4x, full modulation, five held notes, on one core of the
dev PC (best of 3 × 10 s, release). Diagnostic: crates/engine/examples/part_bench.rs
gives ns per call of each part. The numbers depend on the machine.
Threshold: cpu.native_realtime_factor ≥ 40, i.e. ≤ 521 ns per output sample for five
voices.
Before: 5.00× real time (4,167 ns per output sample; 2x quality 7.40×). One voice
costs 632 ns per output sample at 4x. Of that, the ladder takes 4 × 56 ns and the
4x resamplers 51 ns; the front half (oscillators, poly-mod, mixer, CV) the rest.
Approaches, in order:
1. Ladders in SIMD lanes. The voice is split into `filter_in` (oscillators, poly-mod,
   mixer, upsampling, cutoff CV through the D-038 smoother, the ladder's input
   noise) and `filter_out` (downsampling, coupling HP, VCA). The engine runs the
   ladders four voices per NlLadder4x4 (P5.9a, D-029). Against the same engine with
   scalar ladders (test `lane_ladders_match_scalar_ladders`): −97.4 dB re peak at 4x,
   −95.9 dB at 2x. Result: 6.54× (3,187 ns).
2. Per-sample math:
   - poly-mod's two constant tanh/sat denominators as literals, its powf limit as
     three square roots (test `denominators_match`, within 1e-6): 60 → 19 ns;
   - the cutoff in Hz interpolated geometrically across the sub-samples (the CV is
     linear there, so this equals one exp per sub-sample up to rounding): one exp per
     output sample;
   - tried and rejected: ladder coefficients once per output sample, linear in
     between. Against a coefficient per sub-sample under cutoff FM through the
     smoother, 2 octaves: 1 kHz FM −49 to −51 dB, 5 kHz FM −37.3 / −39.9 dB re peak.
     That is worse than the −60 dB solver-error threshold, so it was reverted. With it
     the engine reached 7.69× (2,707 ns); without it, the kept changes give 7.36×.
3. Skipping work that does not change: knob smoothers that have settled are not
   stepped or copied into the patch per sample (`Smoother::settled`). Result: 7.36×
   (2,829 ns; 2x quality 10.26×, 2,030 ns), no measurable change from 2. In this
   benchmark the oscillators, poly-mod and cutoff all move every sample. The skip helps
   static patches, not this one. Run-to-run spread is under 1 %
   (reports/cpu-bench.json).
Choice and reason: keep 1–3. All tests and the alloc guard pass, and the output stays
within −95 dB of the scalar engine. The target is not met: the eight 4-lane ladder
calls per output sample (two vectors × 4 sub-samples, 76 ns each, driven and
modulated) cost more than the whole 521 ns budget on their own. Meeting 40× needs a
cheaper filter model or solver, a lower default rate, or a different threshold. Those
are product decisions, so they go to the user (BLOCKERS P9.5).

## D-043 CPU thresholds re-based: native ≥ 5×, WASM desktop ≥ 3× (P9.5, 2026-12-11)
Loosens two thresholds in tests/thresholds.toml, so it needs this entry. The user chose
this (option A of BLOCKERS P9.5) on 2026-12-11.
Options considered:
(a) re-base the CPU thresholds on what playing needs, and keep the phone test as the
    real gate;
(b) make 2x the default quality (10.26× native, measured), giving up the filter accuracy
    chosen in D-028;
(c) a new task for a cheaper ladder solver: uncertain gain, perhaps 1.5–2×, with every
    filter threshold to re-measure.
Evidence (D-042; reports/cpu-bench.json; engine_bench, 5 voices, 4x, full modulation,
one core of the dev PC):
- before P9.5: 5.00×; after three approaches: 7.36× at 4x, 10.26× at 2x;
- the ladder calls alone (about 600 ns per output sample) exceed the old 40× budget
  (521 ns);
- tried first: SIMD lane ladders, per-sample cuts (one rejected for accuracy, −37 dB
  under 5 kHz FM), settled-smoother skip.
Choice and reason: (a), chosen by the user.
- cpu.native_realtime_factor: min 40 → 5.0. Measured 7.36, a 47 % margin for other
  machines and later features.
- cpu.wasm_desktop_realtime_factor: min 15 → 3.0. Not yet measured (P10).
  - The 3× assumes WASM SIMD costs up to about 2.4× native time. Five voices then still
    leave two thirds of a core free for the browser and UI.
  - If P10 measures below 3×, the 2x fallback (D-028) and voice count are the levers.
- cpu.mobile_quantum_load_pct (≤ 50 % at 2x, HUMAN H3) is unchanged. It is the real
  gate for playability.
- PLAN §6 table updated to match.
- User note (2026-12-11): one core is not a requirement for the user. Their PC has 8
  cores, the phone 12, the Mac 16, and using several (say 4) is acceptable in principle.
  - The measurement stays per core. In the browser, all audio is rendered on one
    real-time thread (the AudioWorklet), so one core is the budget that matters there.
  - Splitting voices across worker threads would need SharedArrayBuffer, which GitHub
    Pages cannot enable (no COOP/COEP headers, P10.8). It would also add a quantum of
    latency.
  - The native build may use more cores if that ever pays off. Revisit if P10 or H3
    measures too little headroom.

## D-044 Filter listening notes answered; listening guide added (P5.13, 2026-12-11)
Input: refs/listening-notes.md (P5.11). The user listened to all 13 clips on the
Pages audition page and transcribed the notes from chat.
Notes and answers:
1. General: "sounds good", with nothing to compare against. Playing it will make it
   clearer. No change. Listening continues once the instrument is playable (P11, H-tasks).
2. sweep_res7_5_2x: "wobbly at lower cutoff, but this might be the idea".
   - Evidence: compared sample by sample with the 4x clip (same input, same gain), in
     0.5 s windows (cutoff from about 20 Hz rising 1.5 octaves per second):
     - The 20 ms RMS ripple is identical at 2x and 4x in every window (0.23, 0.13, 0.16,
       0.60, 0.44, … — largest, 0.60, at 1.5–2.0 s, where the cutoff passes the 110 Hz
       fundamental).
     - The RMS levels are equal to 3 digits.
     - The difference stays −24 to −42 dB below the signal while the cutoff is low. Higher
       up it grows to 0 dB from a phase drift (frequency warping, D-019), not a level
       change.
   - So the wobble is not a 2x artifact. The resonance (RESONANCE 7.5, just below
     self-oscillation) rings at the cutoff frequency after every saw reset and beats
     against the 110 Hz note when the cutoff is near or below it. A resonant low-pass
     with that input does this; it is a property of the model, not of the
     discretisation.
   - No change.
3. The user asked for examples of the defects next to a good sound. Added task P5.13a: a
   listening guide (web/audition/guide.html, tools/guide_audition.py). It has 8 pairs of
   simple digital tones: aliasing, zipper steps, clicks, DC thumps, hard clipping, a
   stepped glide, and two natural wobbles (oscillator beating, resonance ringing), the
   last being the effect in note 2.
   - Tests (tests/python/test_guide_audition.py) check that each defect is measurable in
     its clip and absent from the clean one, so the page teaches the right thing.
   - First attempt at zipper: a stepped filter cutoff behind a resonant SVF. The filter
     smoothed the steps (HF energy no higher than the clean clip), so the pair uses
     stepped gain instead, the classic case.
Thresholds: no DSP change, so the Phase 5 metrics are unchanged; check.py re-run green.

## D-045 WASM interface, delivery and worklet event transport; audio tests in Chromium locally, WebKit in CI (P10.1–P10.3, 2026-12-11)
Options considered:
- Interface: (a) wasm-bindgen; (b) raw `extern "C"` exports over static buffers.
- Delivery: (a) commit the built .wasm under web/public; (b) build it in check.py and
  in the Pages workflow, and gitignore the copy.
- Events to the audio thread: (a) MessagePort only; (b) a SharedArrayBuffer ring
  with a MessagePort fallback (PLAN §5 P10).
- WebKit audio tests: Playwright's WebKit on Windows has no Web Audio.
  `OfflineAudioContext` is undefined there (all four engine tests fail with
  ReferenceError), and the filter audition test already decodes WAVs without it.
Choice and reason:
- Interface (b), ABI 2 (crates/wasm/src/lib.rs): one engine per module instance, static
  output and patch buffers, controls by index with their ids readable from memory.
  - No allocator and no imports: tools/wasm_report.py `--no-imports` fails the build
    if the module imports anything from the host, so the audio path cannot allocate,
    log or do I/O. Module 187,299 bytes with simd128 at opt-level "s"; now built at opt-level 3
    (D-046), current size in reports/wasm-size.json.
  - Native unit tests drive the exports and match direct engine calls sample for
    sample.
- Delivery (b): tools/build_wasm.py builds the module and copies it to
  web/public/wasm/fivefold.wasm. check.py's wasm-build step and the Pages workflow
  (now with Rust and the wasm32 target) both run it, so the served module always
  matches the source.
- Transport (b), web/src/audio/ring.ts: an SPSC ring of 4-word records (kind, a, b).
  - In SAB mode the UI writes it in shared memory.
  - In message mode the worklet's port handler pushes posted records into a private
    ring.
  - So `process()` is identical in both modes and allocates nothing.
  - Program change and settings go over the port (not real-time).
  - Test: both modes render bit-identical audio (web/tests/engine.spec.ts).
- Audio tests (engine, lifecycle, input specs) run locally in Chromium, plus the Pages
  build (pages-chromium, the message-port path without COOP/COEP). WSL is not
  installed on the dev PC, so WebKit with Web Audio (Linux builds) runs in CI: project
  `webkit-audio` (Linux only) in .github/workflows/web-audio.yml on every push. No test
  is skipped; the local WebKit project runs every non-audio test. Real Safari on the
  user's Mac and phone remains H3.

## D-046 WASM built for speed (opt-level 3); CPU meter and browser benchmark (P10.1, P10.5, 2026-12-11)
Options considered:
- P10.1's line says "size-optimised" (`opt-level = "s"` in profile wasm-release).
- Alternative: optimise the WASM build for speed (`opt-level = 3`), as the native
  build is.
Evidence (same work as engine_bench: 5 voices, 4x filter, full modulation, 48 kHz,
best of 3; dev PC):
- opt-level "s": 187,299 bytes. 1.75x real time in Chromium through the worklet
  (OfflineAudioContext) and 1.77x in Node (V8, no worklet), so the worklet adds
  nothing measurable. Below cpu.wasm_desktop_realtime_factor min 3.0 (D-043).
- opt-level 3: 201,368 bytes (+14 KB, +7.5 %). 3.94x in Node, 3.90x in Chromium
  through the worklet (runs within 2 %). reports/metrics/cpu_wasm.json.
- Native is 7.38x (D-043), so WASM is about 1.9x slower than native, a usual WASM
  SIMD ratio.
Choice and reason: opt-level 3. No threshold limits the module size; a 14 KB
difference is negligible next to the page, while "s" fails the CPU threshold.
- CPU meter (web/src/worklet/processor.ts): time in `process()` as a fraction of
  the audio time it produced, mean and worst quantum. Posted every 0.5 s from
  preallocated state, so nothing is allocated per quantum.
- The worklet timer is `performance.now()` where the scope has it, else `Date.now()`
  (1 ms, averaged over a window).
- Browser benchmark: web/src/dev/synth-harness.ts `bench()`, test
  web/tests/cpu.spec.ts. Its patch (web/src/dev/bench-patch.ts) is checked equal to
  engine_bench's by tests/python/test_p10_bench_patch.py.
- Node diagnostic: tools/node/wasm_bench.mjs.

## D-047 Long-run stability criteria (P13.2, 2026-12-11)
Options considered:
- PLAN §5 P13 asks for "no drift beyond the slop setting, and no growth in DC or
  level" over 60 minutes, without numbers. New thresholds are needed; this is not a
  loosening of an existing one.
- Drift could be judged against (a) the drift model's own RMS band, or (b) a fixed
  cent limit.
Choice and reason:
- Drift: both.
  - The pooled RMS of the held voices' oscillators must stay within the existing
    drift.rms_cents_slop1 (0.5–3.0 cents; D-018 stationary RMS 1.5 cents at slop 1).
  - No oscillator may exceed 7.5 cents (5x the stationary RMS) at any second.
  - A Gaussian walk with τ = 60 s gives about 60 independent values per oscillator
    per hour, so values beyond 4σ (6 cents) are already rare. 5σ is a runaway
    guard, not a tuning spec.
- Level: every minute's RMS within 0.5 dB of the median minute, and the last 10
  minutes within 0.5 dB of the first 10.
  - Minute 1 is excluded while envelopes and the 1.06 Hz coupling settle.
  - The patch's modulation (LFO near 0.1 Hz) averages out over a minute.
- DC: every minute's |mean| below 1e-3 (−60 dBFS). That is 100x tighter than the fuzz
  runaway bound (0.1), because a steady held chord after the output coupling should
  carry essentially no DC.
- The 9-minute run is not repeated in check.py. The committed
  reports/stability-longrun.json must pass the current thresholds, and a 2-minute run
  checks that the tool still works (tests/python/test_p13_stability.py).
Evidence: reports/stability-longrun.json.

## D-048 Native/WASM parity measured in Node's V8; Chromium cross-check (P10.6, P10.7, 2026-12-11)
Options considered:
- PLAN §5 P10 describes parity "in headless Chromium (OfflineAudioContext)".
- (a) Run the parity cases through the worklet in Chromium.
- (b) Run the same module in Node (V8, the engine Chromium uses), calling the exports
  directly (tools/node/wasm_render.mjs).
Evidence:
- (b): max abs diff 0.0 in all three cases (reports/parity.json). Events fall on odd
  frames there: the script splits quanta at events exactly as the render CLI does.
- The Phase 10 verifier also cross-checked (a): the real AudioWorklet in headless
  Chromium (OfflineAudioContext, sab and message modes) against the native CLI, at
  44.1/48/96 kHz, gave max abs diff 0.0.
Choice and reason: (b) in check.py.
- It covers events at any frame, whereas the worklet applies events at 128-frame
  boundaries.
- It needs no browser, and it runs the same module bytes on the same JS engine.
- The worklet path itself is covered by the bit-identical sab/message test
  (engine.spec.ts) and by the verifier's cross-check above.

## D-049 Mobile layout: swipe pages per section, not zoom/pan (P11.5, 2026-12-11)
Options considered (PLAN §5 Phase 11):
- (a) Swipe pages: below 900 px wide or 500 px high, each panel section is one page of a
  horizontal scroll-snap container, with a strip of section buttons to jump.
- (b) Zoom/pan: the desktop panel, scaled to fit and zoomed and panned by the user.
Evidence: both measured in Playwright (web/tests/mobile.spec.ts, reports/mobile-layout.json).
- (b) scaled to fit the width:
  - 844x390 (phone landscape): scale 0.59, knobs 28 px, toggles 33x26 px.
  - 390x844 (portrait): scale 0.27, knobs 13 px, toggles 15x12 px.
  - Both are far below the 44 px touch target.
  - Reaching 44 px needs scale 1.0, i.e. the desktop panel. You then pan across
    1.69 x 1.12 screens in landscape and 3.65 x 0.52 in portrait.
- (a): knobs 48 px and toggles 56x44 px at both sizes, with no zoom.
  - Every visible control, button, list row, field and key is at least 44 px (test).
  - In landscape, one panel page plus the keyboard strip fits on one 390 px screen (test).
Choice and reason: (a).
- Zoom/pan also has a gesture conflict:
  - one-finger drag already adjusts knobs, so panning would need two fingers;
  - two fingers are the fine-adjust gesture (P11.2).
- With pages, controls get `touch-action: pan-x`:
  - a horizontal swipe changes page, even when it starts on a knob;
  - a vertical drag turns the knob;
  - a cancelled (scrolling) touch does not count as a tap.
- Layout details:
  - Programs move below the keyboard.
  - The keyboard strip shows 7–15 white keys, from 52 px per white key.
  - Black keys are at least 44 px wide.
  - Octave − / + buttons stay within C0–C8.
- Section order is the same as on the desktop panel.

## D-050 Profiling; filter resamplers in SIMD lanes across voices (P13.3, 2026-12-11)
Profile (crates/engine/examples/part_bench.rs, ns per call, release, dev PC; absolute
figures move about 20 % with machine load, so before/after uses back-to-back runs):
- Per voice at 4x: front half (`filter_in`) 242–279 ns. Within it:
  - the oscillator pair with sync, about 50 ns;
  - oscillator frequency (bias, expo, reset), 24 ns per oscillator;
  - poly-mod 30 ns; mixer 21 ns;
  - 4x up and downsampling 51–61 ns, plus cutoff CV, smoother and noise.
- Back half (`filter_out`): 43–52 ns, mostly downsampling.
- Ladders: already four voices per vector (D-042), 77–88 ns per 4-lane sub-sample.
- Shared per sample: LFO 51 ns, wheel-mod 22 ns, glide 48 ns (unison only), 28 knob
  smoothers 29 ns.
Options considered for SIMD across voices:
- (a) The halfband resamplers in the ladder lanes. Each `dot` is a serial chain of 28
  (stage 1) or 10 (stage 2) multiply-adds per voice. As written, the compiler cannot
  vectorise it within one voice without reordering the sum.
- (b) Oscillators in lanes. Rejected: per-voice minBLEP events, sync and reset branches
  differ per lane, so lanes would need masked event handling and a restructured BLEP
  buffer. That is a large change for the ~50 ns per voice part.
- (c) Reassociating the scalar dot products (several accumulators). Rejected: it
  changes the output bit pattern (rounding). (a) keeps it bit for bit.
Choice (a): `dsp::oversample::OversamplerN<4>`.
- Each lane adds in the scalar order from the same start value, so it equals a scalar
  `Oversampler` bit for bit (test `lanes_match_scalar_bit_for_bit`, 1x/2x/4x).
- The engine upsamples each lane group's base-rate mixer output, adds each voice's
  ladder noise, runs the lane ladders, and downsamples in lanes.
- The voice keeps the coupling high-pass and the VCA (`Voice::post`).
- The voice's scalar path (`filter_in`/`filter_out`) is unchanged, for the reference
  tests.
- Lane resamplers reset on the voice resamplers' events: a slop rebuild or a quality
  change. They also reset on a voice-count change, which releases every voice.
- Test `lane_resamplers_match_voice_resamplers_bit_for_bit`: identical output, bit for
  bit. Runs at 5 and 7 voices (a partly filled second group), with full modulation, a
  4x → 2x switch and a slop change.
Before/after (back-to-back runs of the same benchmark, two runs each, dev PC):
- Native engine_bench, 5 voices, full modulation:
  - High (4x): 7.20× → 7.79× real time (2,890 → 2,677 ns per output sample, −7.4 %);
  - Standard (2x): 10.00× → 10.46× (2,083 → 1,990 ns, −4.5 %).
- WASM in Node (tools/node/wasm_bench.mjs, V8 as Chromium):
  - High: 3.94× → 4.18× (+6 %);
  - Standard: 5.56× → 5.78× (+4 %).
- Lane oversampler, 4x up+down: 78 ns for four voices, against 51 ns per voice.
- WASM module: 205,162 → 227,622 bytes (the lane code is generic and inlined). No
  size threshold; D-046 already favours speed.
Remaining cost is per-voice oscillator and modulation code (front half) and the
ladders. A further step would be (b) or a cheaper ladder solver. Neither is needed for
the thresholds (native ≥ 5×, WASM ≥ 3×, D-043).

## D-051 Quality governor: a late quantum counts only at mean load ≥ 0.5 (P13.4a, 2026-12-11)
Problem: the P13.4 test "no fallback without overload" failed in WebKit CI (Linux, shared
runner) on 4 of 8 commits: quality fell from 4x to 2x with no simulated load.
Evidence:
- Meter reports logged from audio start (P13.4a; load = mean share of audio time, peak =
  slowest quantum over its own duration), WebKit CI run 48839865463:
  0.19/0.34 0.19/0.34 0.18/0.34 0.19/0.34 0.17/0.34 0.19/1.03.
- Same test in local Chromium: 0.20/0.38 in all six reports.
- Timer resolution (found by the P14.2 verifier; confirmed by the "ready" message, now
  logged by the fallback test as `meter timer: date`): the worklet scope has no
  `performance`, so quanta are timed with Date.now() at 1 ms. Mean load is unaffected
  (rounding averages out over ~180 quanta), but each peak is a whole number of ms over
  the quantum: 0.38 = 1 ms / 2.67 ms (48 kHz), 0.34, 0.69, 1.03 … 3.10 = 1 … 9 ms /
  2.90 ms (44.1 kHz). A reading of r ms means a true time between r − 1 and r + 1 ms, so
  peak > 1 (a reading of 3 ms or more) only proves a quantum took over 2 ms (69–75 % of
  its duration); readings of 4–9 ms (peak 1.38–3.10) are quanta that really ran late.
- The P13.4 rule counted any report with peak > 1, so two such reports in a row lowered
  quality. At mean 0.19 the engine averages about 0.55 ms per quantum; a 4–9 ms quantum
  is 7–16x that, which the engine's fixed per-quantum work (fixed voice count, no
  allocation, Newton solver bounded in iterations) does not produce: the host paused the
  audio thread (preemption, GC in the page), and a 28 % cheaper engine (D-043) would not
  have prevented it. A 3 ms reading can also be plain rounding.
Options considered:
- (a) Drop the peak criterion; use mean load only. Misses a device whose engine cost is
  bursty enough to drop out at a moderate mean.
- (b) Count a late quantum only when the mean load is at least 0.5 at the same time. At
  0.5 (about 1.4 ms per quantum) a late reading is within reach of the engine's own cost
  plus 1 ms of timer error, so lowering the cost can help; below it, a single high peak
  is rounding or a host pause.
- (c) Add a late-quantum count to the meter report and require several per report.
  Changes the worklet message for the same effect; jitter can also come in clusters.
- (d) More reports in a row. Slower to react to real overload, and does not separate
  host pauses from engine cost.
Choice and reason: (b), `lateFloor` 0.5 in web/src/audio/fallback.ts. Mean load above the
0.7 budget still lowers quality on its own. web/tests/governor.spec.ts checks the rule
against the logged CI reports and against overload cases; the fallback test applies the
same rule to the reports it logs. The test thresholds did not change.
Result (commit fa90619, WebKit CI, one push and two manual runs, all 22 tests passed):
- 48843864072: 0.22/0.34 0.23/0.34 0.22/0.34 0.22/0.34 0.30/2.07 0.29/1.72
- 48843915899: 0.29/0.69 0.29/0.69 0.28/0.69 0.35/3.10 0.43/2.41 0.41/2.07
- 48843938567: 0.27/0.69 0.27/0.69 0.28/0.34 0.27/1.03 0.35/1.72 0.31/1.38
Each run has two late reports in a row at mean load 0.27-0.43, which the P13.4 rule would
have answered with the fallback. The highest mean seen on the runner is 0.43, below the
0.5 floor; the margin is small, so the fallback test logs every report for diagnosis.

## D-052 FM bell programs: Osc A synced to Osc B so every key sounds at its pitch (P14.7, 2026-12-12)
Problem (user, listening): Tine Clang played C3 D3 E3 at clearly different pitches.
Evidence (render CLI, seed 1, notes in sequence so each takes the next voice; pitch
from the harmonic series, semitones from the key, C3 D3 E3 F3 G3 C4):
- Oscillators alone track exactly: A = key x 1.0041 (+7 cents, D-005/D-012), B = key x
  3.3774 at C3, D3, E3 and C4. The engine is not at fault.
- Old Tine Clang, slop 1: +1.2 +1.1 +4.6 +0.8 +2.0 -0.2. Glass Bell 0.5 to 2.8 (one
  render read -10.4), Chime Cluster and Hollow Gong worse still.
- Cause: deep exponential FM (PMOD OSC B 5-7, about +-1.4 octaves) moves Osc A's mean
  frequency to about 4.55x the key while B sits at 3.38x. The loudest low partials are
  the differences (about 1.17x and a 0.13x beat), which multiply small per-voice
  tolerances (slop) and the frequency-dependent converter terms by 4x to 30x. At slop 0
  the drift is smaller (about 0.4 semitone over C3-E3) but present.
Options considered: (a) keep the patches (the effect is physical; an instrument with the
same tolerances would do the same); (b) lower the FM depth so the carrier dominates; (c)
hard-sync Osc A to Osc B with B at the key (or an octave below for the gong), so each
note's period is B's and FM only shapes the timbre. The user chose (c).
Choice: (c). For each program, B at 5.0 (2.5 for Hollow Gong); A's interval above B,
PMOD OSC B and cutoff chosen by a grid search: spectral centroid at C4 (slop 0) within
20 % of the old patch, demo loudness within 1.5 LU of the old patch, widest A interval
(most metallic sync formant) first.
- Glass Bell: A = B+13 semitones, PMOD 3, cutoff 5.5. Tine Clang: B+15, PMOD 2, cutoff 7.
  Chime Cluster: B+17, PMOD 2, cutoff 6.5. Hollow Gong: B+13, PMOD 3, cutoff 4.5.
- After: every one reads +0.1 semitone at all six keys (Hollow Gong -11.9, an octave
  down by design). Levels from the set median +0.52, -0.34, -1.73, +0.69 LU.
- Test: test_p12_presets.py::test_audio_rate_fm_presets_play_in_tune (spread <= 0.5
  semitone; the old Glass Bell fails it with a 12-semitone spread).
The trade: the old patches' inharmonic spectra are gone (sync makes every spectrum
harmonic); the bell character now comes from the sync formant, the FM and the envelopes.
To be judged by ear in the final listening session (P14.5).

## D-053 Extended (post-original) features behind a setting; the arpeggiator (P15.1, 2026-12-12)
Request (user): an arpeggiator pane with many pattern forms, and post-original features
"unlocked" by a setting. The rev3 has no arpeggiator [S2: no such control in the panel or
the programmer description]; nothing here is a hardware fact.
Options considered:
- Where the arp runs: (a) main thread with timers (jitter of several ms, stops in
  background tabs); (b) TypeScript in the worklet (sample-accurate, but untested by the
  native render and the Rust tests); (c) in the engine (Rust), between key events and the
  voice allocator: sample-accurate, the same in the render CLI and the WASM build, unit
  testable, seeded randomness.
- Where its controls live: (a) a separate settings path with new WASM exports; (b)
  spec/controls.json with a new scope "extended": the panel, the patch model's `Live`
  struct, set/get by id, the wiring and a11y tests and the render CLI's `set` events all
  come from the one table (CLAUDE.md: single source of truth), no ABI change.
- Stored with programs or global: global for now (like the wheels and volume): the patch
  format stays version 1 and factory programs are unchanged.
Choice: engine arp (c), controls in controls.json scope "extended" (b), global. Section
"arp" carries `extended: true`; the UI hides extended sections unless Settings →
Extended features is on (stored in the browser; off by default, so the default instrument
is the rev3). Turning the setting off also turns the arp off.
Arp behaviour (our design):
- Patterns over the held notes spread across 1-4 octaves: Up, Down, Up-Down (ends once),
  Up-Down inclusive (ends twice), Down-Up, As played, Random (no immediate repeat when 2+
  notes), Random walk (one step up or down), Converge (outside in), Diverge (inside out),
  Thumb (lowest note between the others), Pinky (highest note between the others), Chord
  (all held notes each step, octave cycling).
- Clock: tempo 40-240 BPM, divisions 1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32; step lengths are
  accumulated in f64 samples, so the grid does not drift. Swing 50-75 %: the first step of
  each pair takes 2 x swing of the pair. Gate 5-100 % of the step; 100 % is legato (the
  note ends as the next starts). The first step starts on the sample the first key arrives.
- Latch: notes stay after release; the next key pressed with no keys down starts a new set.
- Switching the arp on hands the held keys to it (their voices are released); switching
  it off ends the arp's notes and sounds the keys still held.
- Randomness: the engine seed, so renders stay reproducible (CLAUDE.md).
- Note order (amended after the P15.5 verifier, 2026-12-12): the patterns run over the
  held notes spread across the octaves as one list in ascending pitch, each note once.
  Options were octave by octave (60 80 72 92 for C4 and G#4 over 2 octaves) or by pitch
  (60 72 80 92); by pitch was chosen because Up, Down, Converge, Thumb and Pinky are
  defined by pitch and an octave-by-octave Up does not rise. A note present in two
  octaves ({C4, C5} over 2 octaves) is played once, so Random never repeats a note and
  Walk always moves. Notes above 127 are dropped. As played keeps press order octave by
  octave; Chord steps through the octaves that have at least one note left.
- Switching the arp on releases every voice the allocator holds, including keys past
  the 16 the arp tracks (further keys are ignored by the arp).

## D-054 Fuzz DC check: a draining DC step is not a stuck offset (P15.3, 2026-12-12)
Changes the D-040 test criterion, so it needs this entry. DC_MAX 0.1, the 0.1 s window,
DC_SWING and stability.fuzz_failures (max 0) are unchanged.
Evidence: adding the arp controls to the fuzzer's live events (P15.3) changed its random
draws; the quick test (tools/tests/test_fuzz.py, 100 cases, 0.25 s renders, seed 1) then
failed case 35: "dc 0.107 over last 0.1s exceeds 0.1 (opposite swing 0.035)".
- Not the arp: the same patch and settings with the arp off and one note (on at 0, off at
  0.101 s) give the same 0.107 for notes 43, 59, 71 and 83; with the note held, 0.107.
- Source: OSC A pulse at PW 90 % (a large DC component) in 5-voice unison. OSC A's mix at
  0 gives -0.002; unison off 0.021; noise off 0.106; slop 0 0.105.
- The step passes the 0.6 Hz output coupling (D-033, tau about 0.265 s) at note-on and
  drains: the last 0.1 s halves have means 0.129 and 0.084 (ratio 0.65). The coupling alone
  gives exp(-0.05 / 0.265) = 0.83. A 0.25 s render is shorter than one time constant, so
  the step is still above 0.1 when it ends. The instrument does this too.
Options considered:
1. Leave the arp out of the fuzzer. Rejected: it hides coverage, and the case is not
   about the arp.
2. Pick another seed. Rejected: it hides the case instead of judging it.
3. Run the DC check only on renders longer than a few coupling time constants. Rejected:
   the quick test would lose the check entirely.
4. Keep D-040's test and also pass when the offset is draining: same sign in both halves
   of the window and |second| < 0.95 x |first|. A stuck offset (ratio 1) and a runaway
   (ratio > 1) still fail.
Choice and reason: option 4. New tests: a 0.4 DC step decaying with tau 0.265 s under a
220 Hz tone passes; the same with tau 10 s (ratio 0.995) still fails; the D-040 ramp and
stuck-offset tests still fail. Remaining blind spot: an offset that decays faster than 5 %
per 50 ms but never goes away cannot exist after the output coupling; one injected after
it would show in the longer (1 s) fuzz runs.

## D-055 The WASM real-time factor test runs alone after the parallel suite (P15.5f, P15.5g, 2026-12-12)
Changes when a threshold test runs, not the threshold: cpu.wasm_desktop_realtime_factor
stays min 3.0 (D-043).
Evidence (web/tests/cpu.spec.ts, 5 voices, 3 x 5 s, dev PC):
- In the full check.py web-test step (fullyParallel, 8 workers): 2.77, 2.83, 2.91, 2.97, 2.99
  in runs since P14.7. The same happened on unchanged HEAD with the Phase 15 work stashed.
- Alone (`npx playwright test tests/cpu.spec.ts --project=chromium -g "real-time factor"`):
  3.31, 3.32, 3.36 today; 3.13 (verifier) and 4.25 earlier, with less other load on the PC.
- Native render timing is the same before and after Phase 15: the P15.5 verifier timed a
  30 s, 5-note render at HEAD~1 (3026, 2654, 2782 ms) and HEAD (3064, 2616, 3108 ms).
- So the shortfall is the other Playwright workers sharing the cores during a throughput
  measurement. D-043 defines the factor on one core of the dev PC, not on a loaded PC.
Options considered:
1. Lower the threshold. Rejected: the engine did not get slower.
2. Run the whole web suite with one worker. Rejected: about 8x longer for one test.
3. Put the factor test in its own Playwright project (chromium-cpu) that depends on every
   other local project, so it starts once they have finished and runs alone; the chromium
   project skips it (grepInvert). The CPU-meter test stays in the parallel suite.
4. Run the factor test in its own Playwright invocation after the suite, one worker.
First choice: option 3. The P15.5 verifier (second pass) measured the chromium-cpu project
inside the full run at 2.99 (fail), 3.01 and 3.05, but 3.79, 3.78 and 3.83 as its own
invocation (`--no-deps`), and 3.77 and 3.80 straight after a full suite in a separate
invocation. So the PC is not heat-limited after the suite; something shared within one
`playwright test` run (servers, browser or worker reuse) costs about 20 %. Option 3 does
not measure alone.
Choice and reason (P15.5g): option 4. The test moved to web/bench/cpu-bench.spec.ts with
its own config (web/playwright.cpu.config.ts: one worker, the dev server only), run as
`npm --prefix web run test:cpu` in check.py step web-cpu after web-test. The main run no
longer contains it; tests/cpu.spec.ts keeps the CPU-meter test. Measured values for five
consecutive suite + web-cpu rounds are in PROGRESS (P15.5g).

## D-056 Lighter process: check once per commit, faster checks, scoped verifier (meta, 2026-12-12)
Options considered: keep the rules and only speed up check.py; speed up check.py and
change the rules that made a small feature cost two hours.
Evidence: the arpeggiator (Phase 15) took about 2 h of wall time, from 15:35 to 17:37.
- About 45 min went on implementation. That includes about 20 min on a fuzz detour: adding controls
  reshuffled every random fuzz case and surfaced an old DC case.
- About 75 min went on verification:
  - the full check.py ran 4 times by hand and 3 more times inside 3 verifier passes, at about 11 min each;
  - the verifier failed the phase on non-blocking nits;
  - the Stop hook forced an empty turn while background runs were going.
- Measured before → after (this machine):
  - `cargo test` 125 s → 6 s (`[profile.test] opt-level = 2`; the engine tests are DSP-heavy);
  - pytest about 420 s serial → 153 s (one process per file, 8 at a time; the 4 CPU-timing
    files run serially afterwards so their timings stay alone).
Choice and reason: both.
- check.py:
  - parallel pytest;
  - optimised test profile;
  - the summary records the commit and whether the tree was clean.
- fuzz.py: each control draws from its own stream (`Random(f"{seed}:{name}")`), so a new
  control does not change the other values of existing cases. A test pins this.
- Verifier:
  - diff-scoped, 10-minute budget;
  - reuses the check summary when it matches HEAD;
  - only blocking findings fail;
  - a re-run checks only the failed items.
- Stop hook: lets a stop through when the same next task was named less than 15 min ago.
- CLAUDE.md:
  - model vs feature tasks;
  - targeted tests while iterating, the full check once per commit;
  - task sizing;
  - test-infrastructure changes need no DECISIONS entry. Acceptance thresholds, tests and goldens still do.

## D-057 Instrument kit: shared Rust/web parts, WASM ABI 4, lander (meta, 2026-12-12)
Options considered:
1. Copy Fivefold per new instrument.
2. A kit with an instrument interface, where Fivefold is the first user.
Evidence: Fivefold's tests unchanged and green after the move:
- cargo test: 199;
- web Chromium suite: 91;
- WASM parity: pytest test_p10_parity.
Choice and reason: 2.
- `crates/kit`:
  - the `Instrument` trait;
  - `export_wasm!`, which generates the `inst_*` exports. This is ABI 4: settings go in as an f32 array, and actions such as retune are set to 1;
  - the voice allocator and the arpeggiator, moved from the engine.
- `web/src/kit` holds the host, worklet, input, programs and UI. They read an `InstrumentDef` that
  the page registers; instrument facts live in `web/src/instruments/<id>/`.
- The site root is a lander. Fivefold moved to `/fivefold/`.
- Storage keys stay `fivefold.*`, so saved programs, settings and key maps survive.
- Catalogue and recipe: docs/kit/README.md.

## D-058 Kettle: provisional values for UNVERIFIED facts (K1.2, 2026-12-12)
Options considered: wait for the original's manual (K1.1, not obtained); use the public
spec sheets and reviews with provisional values for what they leave open.
Evidence: spec/kettle/sources.md (KV, KS, KT). Stated there:
- cutoff 20 Hz–20 kHz;
- VCF decay about 10 ms–10 s;
- VCA attack 1 ms / 100 ms;
- tempo about 0.7–700 Hz per step;
- step pitch about ±5 V;
- velocity 0–5 V;
- VCO range "about 10 octaves";
- VCO decay from audio rate to several seconds;
- LP self-oscillation past about 3 o'clock;
- HP oscillation near 1 kHz at maximum resonance.

Not stated: the VCO end frequencies, EG amount depths, FM depth, the resonance law,
noise-to-cutoff depth and the VCA decay range.
Choice and reason (provisional, revisit when the manual or recordings arrive). Each value is the nearest round value consistent with the stated facts:
- VCO frequency: C-1 to C9 (8.18 Hz–8.37 kHz, 10 octaves), exponential, C4 at noon.
- VCO decay: 1 ms to 6 s, exponential.
- VCO EG amounts ±5 octaves, VCF EG amount ±8 octaves, bipolar, linear in octaves.
- 1→2 FM: the depth at 10 is set in K2.2 (D-061). The index there (4 at C4) follows from the chosen constant, not from a measurement.
- Resonance: normalised 0..1. K2.1 sets the feedback law so that LP self-oscillation starts at 0.8 of the travel (3 o'clock on a 300° pot).
- Noise / VCF mod depth: up to ±2 octaves of cutoff at 10, set in K2.1.
- VCA decay: the VCF decay's 10 ms–10 s.
- Pot tapers are not stated by any source. Project convention: exponential for frequency, time and tempo knobs, linear for levels and amounts.

## D-059 Kettle: the clone's features are base features; clock scale divisions (K1.2, 2026-12-12)
Options considered:
1. Put the clone's additions behind Settings → Extended features, as Fivefold's post-original arpeggiator (D-053).
2. Make them part of Kettle's panel.
Evidence: the user asked for "the DFAM's filter but the features from Behringer" (2026-12-12): the clone's feature set is the target.
Choice and reason: 2. The pink/white noise switch and the clock SCALE control are panel controls. MIDI clock, MIDI channel and play mode are settings and behaviour (PLAN K3).
- SCALE sets the step length when Kettle follows MIDI clock. Its choices are the arpeggiator's divisions: 1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32, the kit's "note division" readout.
- [KB] describes doubling, halving, quartering and triplets of the incoming clock; [KG] describes quarter notes to 32nd triplets.
- 1/32T is left out so the list stays the kit's; adding it later is one entry.

## D-060 Kettle envelopes: RC attack-decay, time definitions, velocity, retrigger (K2.3, 2026-12-12)
Options considered: linear or RC segments; reset to zero or continue on retrigger; how much velocity lengthens the decay.
Evidence: the sources state the decay ranges, the VCA attack times (1 ms / 100 ms) and that velocity sets the envelope amplitude and "slightly" the decay [KV]; they do not state curve shapes, the VCO/VCF attack, the retrigger behaviour or the size of the velocity effect. dsp::decay_env tests: decay 1 ms–10 s and attack 1 ms / 100 ms within 2 % (+1.5 samples).
Choice and reason (all UNVERIFIED, provisional until the manual or recordings, K1.1):
- Curves: RC exponentials as Fivefold's ADSR (D-006), the analog default. Attack aims at 1.5 x peak and stops at the peak; decay falls toward 0.
- Times: attack = 0 to peak; decay = peak to 10 % (D-006's definition).
- VCO and VCF envelopes use the 1 ms fast attack.
- Velocity sets the peak linearly and multiplies the decay time by 0.8 + 0.2 v (−20 % at velocity 0).
- A retrigger starts from the current level (no click). A softer retrigger during a decay keeps the level but takes its own decay scale: a velocity-0 retrigger shortens the remaining decay by 20 %.

## D-061 Kettle VCO, FM, pink noise and mixer saturation (K2.2, 2026-12-12)
Options considered:
- VCO: a new oscillator, or the kit's band-limited `blosc` core with a triangle/square wrapper.
- FM: exponential, linear through-zero, or linear that stalls at 0 Hz.
- Pink noise: Voss-McCartney or Kellet's filter.
- Saturation: a hard clip, or tanh.
Evidence: dsp tests (`vco`, `pink`, `softsat`):
- tracking error 0 cents at slop 0 over C1–C7 (limit 5);
- FM depth 0 bit-identical to the unmodulated output;
- synced output periodic at the master within 0.01 V;
- pink slope −3 ±0.5 dB/oct, 50 Hz–10 kHz, at 44.1, 48, 96 and 192 kHz, ripple < 1 dB;
- one full-level source keeps 0.90 of its peak through the saturation.
Choice and reason:
- VCO: `dsp::vco` on `blosc` (reuse); ±5 V outputs as the original's jacks [KV].
- FM: linear, as the sources say [KV]. Depth 1 gives 209 Hz/V, index 4 at C4. Not through-zero: the carrier stalls at 0 Hz. Both are UNVERIFIED.
- Pink noise: Kellet's refined filter with its corners held in hertz, so the slope does not depend on the rate. It is scaled to white's power over 20 Hz–20 kHz.
- Saturation: 9 V × tanh(x / 9 V), so that "mild" [KS] at full level means about 10 %. UNVERIFIED.

## D-062 Kettle ladder: transistor-ladder model, resonance law, HP mode (K2.1, 2026-12-12)
Options considered:
- Model: reuse Fivefold's OTA ladder (`filter::NlLadder4`: tanh of each stage's difference), or the bipolar ladder (tanh(in) − tanh(out) per stage).
- Solver: Newton iteration or the secant linearisation (one closed-form solve per sample).
- HP: (a) the binomial tap mix of the LP ladder, or (b) a separate 4-pole HP cascade.
- HP resonance: the same as LP, or limited around 1 kHz.
Evidence: sources [KV][KS] (verbatim, K1.3 follow-up):
- "24dB/oct" for both modes;
- LP self-oscillates past about 3 o'clock to a sine, with the "typical bass-lightening";
- in HP "the resonance scales differently", and self-oscillation begins with the cutoff around 1 kHz at maximum resonance;
- the HP resonance is "rather underwhelming";
- HP is "more like a basic EQ" than a smooth sweep.
dsp::ladder_bjt tests at 192 kHz:
- slope LP 23.97, HP 23.49 dB/oct;
- LP oscillation from r = 0.8 (rings down at 0.77): 1996 Hz at r 0.82 (THD 0.03 %) and 1968 Hz at r 1 (THD 0.26 %) for a 2 kHz cutoff;
- HP oscillates at 990 Hz with the cutoff at 1 kHz and r = 1, and not at 250 Hz, at 4 kHz, or at r = 0.9;
- aliasing −103 dB for a 5 kHz oscillation at 4x;
- 400 random settings with inputs up to ±30 V stay bounded.
Choice and reason:
- Model: the bipolar ladder, since the original is a transistor ladder [KV][KT].
- Drive: `SCALE_V` = 10 V (UNVERIFIED).
- Solver: the secant linearisation. It is cheap and fixed-cost, and passes the acceptance.
- No gain compensation: the bass loss is stated. (Superseded by D-199: half compensated.)
- LP resonance law: k = 4 r / 0.8 up to the onset at 0.8 of the travel (D-058), then linear to 4.4 at full. With 5 at full, the oscillation sat 3 % flat (1938 Hz for 2 kHz).
- HP: (a), with the same feedback from the fourth stage.
- HP resonance: the feedback is 4.2 r / (1 + (log2(fc / 1 kHz))²), so it reaches the onset only with the cutoff within about ±0.2 octave of 1 kHz at full resonance, and is weak elsewhere.
- All of the HP and law details are UNVERIFIED. Revisit with the manual or recordings (K1.1).
- The law constants live in `dsp::ladder_bjt` while Kettle is the only user. They become a configuration struct when a second instrument uses the ladder.

## D-063 Kettle engine: oversampling, levels, output coupling, hits before the sequencer (K2.4, 2026-12-12)
Options considered:
- Rate: the voice at the host rate or oversampled.
- Levels: volts throughout, or normalised.
- Output: DC-coupled or AC-coupled.
- Note-on before the sequencer: ignored, or a hit.
Evidence:
- Fuzz with a DC-coupled output: 1 failure in 30 cases (seed 7, case 21). VCO 2 was pushed below 1 Hz and hard-synced to VCO 1, so its square sat at one level: DC 0.17 for the last 0.1 s.
- With the 5 Hz coupling: 0 failures in 230 cases (seeds 1, 7, 11).
- WASM real-time factor in Node: 23.5 (Fivefold 4.6 on the same machine).
- Module size: 85 kB.
Choice and reason:
- Rate: the voice runs at 4x up to 50 kHz, 2x up to 100 kHz and 1x above, as the ladder's alias acceptance assumes 4x at 48 kHz.
- Levels: volts, as the sources state them (±5 V VCOs).
- Noise: 2.5 V RMS in band at full level, close to a full-level triangle's 2.9 V (UNVERIFIED).
- NOISE / VCF MOD: 2 octaves per unit of noise at 10, where the noise is scaled to unit RMS per sample at the oversampled rate. The depth is then the same at every host rate (K2.6; it was rate-dependent before).
- Output scale: 0.1 full scale per volt at the VCA, so a ±5 V hit peaks near −6 dBFS.
- Output coupling: AC at 5 Hz, as an audio output usually is. UNVERIFIED for the original.
- Note-on: a hit until K3. The note sets the step pitch (C4 = 0 V, routed by SEQ PITCH MOD), and the velocity sets the envelope peaks.

## D-064 Patch bay: one cable per input, fan-out from outputs, one-sample delay (K4.1, 2026-12-12)
Options considered: strict one cable per jack on both sides (the hardware), or one per input with fan-out; evaluating cables in signal order, or with a one-sample delay.
Evidence: kit::patchbay tests (normal kept unpatched, broken when patched, restored when unpatched; replacing cables; fan-out; bad jacks refused).
Choice and reason:
- One cable per input, since a jack takes one plug.
- An output may feed several inputs. Stackable cables do this on the hardware, and it saves a multiple in the UI.
- Inputs read the previous sample's outputs, at the engine's internal rate (oversampled for Kettle). That handles any patch, feedback loops included, with no ordering, at a delay of under 6 µs at 4x 48 kHz.

## D-065 Kettle jack scaling: gate thresholds, CV depths, trigger pulse (K4.1, 2026-12-12)
Options considered: scalings for the inputs whose range [KV] gives but whose depth it does not. The choice was between modelling a separate attenuator per input and adding each input to its knob.
Evidence: crates/kettle/tests/patchbay.rs (8 tests):
- every normal works unpatched and a 0 V cable breaks it;
- 1 V/oct at the VCO 1 CV input measures 2.00x;
- a 10 Hz clock at ADV/CLOCK gives 19–21 steps in 2 s;
- a RUN/STOP gate starts without a hit and stops at 0 V.
Choice and reason (all UNVERIFIED, revisit with the manual, K1.1):
- Gate inputs (TRIGGER, RUN/STOP, ADV/CLOCK): an edge above 2.5 V, re-armed below 1 V.
- Unipolar CV (VCA CV, NOISE LEVEL, 1→2 FM AMT, 0–8 V): 8 V adds the whole knob travel. VCA CV adds to the VCA envelope.
- Decay inputs (±5 V): 1 dial unit per volt. VCF MOD: 1 octave per volt at NOISE / VCF MOD 10.
- TEMPO input: 1 V/oct on the clock rate.
- Outputs:
  - envelopes 0–8 V;
  - TRIGGER a 5 V pulse of 1 ms on every sequencer step;
  - VELOCITY the step's velocity at 5 V full;
  - PITCH the step pitch (1 V/oct, 0 V = C4).
- TRIGGER in: when patched, the cable alone fires the envelopes, at the VELOCITY input's level. The sequencer's own steps still drive TRIGGER out.

## D-066 Kettle MIDI clock: clock source setting, START on the first tick, SCALE counts ticks (K3.2, 2026-12-12)
Options considered:
- Follow MIDI clock automatically whenever ticks arrive, or by a setting.
- On START, play step 1 at once, or on the first tick.
Evidence: crates/kettle/tests/midi_clock.rs:
- a 24-ppqn clock gives steps on exactly the expected ticks for all 6 SCALE positions (20 steps each);
- STOP holds the step; CONTINUE resumes with the tick count carried over;
- an internal clock source ignores MIDI.
Choice and reason:
- A `clock_source` setting (0 internal, 1 MIDI), which K5.1 shows in Settings. Automatic following would make a stray clock from a DAW take over the TEMPO knob.
- START goes to step 1 and plays it on the first tick: in MIDI, the first clock after START is the downbeat. CONTINUE resumes from the current step.
- Steps are every 24/12/8/6/4/3 ticks for SCALE 1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32, counted from the last step, so a SCALE change applies at the next step.
- Real-time bytes reach the engine through a new export, `inst_midi_realtime` (WASM ABI 5), and the render event `{"type": "midi", "status": 248}`. A step lands on the first oversampled sample after the message. In the browser that is up to one 128-frame block late (2.7 ms at 48 kHz).

## D-067 Kettle play mode: notes play only while the sequencer is stopped (K3.3, 2026-12-12)
Options considered: notes always play, perhaps transposing the sequence while it runs; or notes play only while stopped.
Evidence: crates/kettle/tests/play_mode.rs (C5 sounds 2.00x C4; peak = velocity/127; PITCH/VELOCITY/TRIGGER outputs follow a note; notes ignored while running).
Choice and reason:
- Only while stopped, as PLAN K3.3 states. A running sequence owns the step pitch, and a note could only be overwritten by the next step.
- A note is a full hit:
  - its pitch and velocity go to the PITCH and VELOCITY outputs;
  - TRIGGER out pulses, so a keyboard can drive patched gear.
- Note-off does nothing (percussion envelopes have no sustain).
- The MIDI channel filter is the kit's (web input/midi.ts, from the `midi_channel` setting), as on Fivefold.

## D-068 Kettle output stage: soft limit above 0.9 full scale (K2.8, 2026-12-12)
Options considered: lower `OUT_PER_V` until the loudest patch fits; or keep the level (one ±5 V source = −6 dBFS, D-063) and bend the loudest peaks.
Evidence: crates/kettle/tests/headroom.rs:
- before the limit, a random patch peaked at 1.17 full scale (case 49), and the verifier measured 1.30;
- with it, the worst of 500 random patches at 44.1/48/96 kHz is 1.000;
- the worst-case patch peaks at 0.66–0.85.
dsp::softsat::soft_limit is exact below the knee, has slope 1 at the knee, and is monotonic and bounded.
Choice and reason:
- The limit. Lowering the level would cost every patch about 2.3 dB for a few extreme ones, and a new extreme could exceed it again.
- The bend acts only above 0.9 full scale (+5.1 dB over one full source), like an output stage running into its rails.

## D-069 Kettle page: indicators for the step lights, no slop setting yet, named stepped readouts (K5.1, 2026-12-12)
Options considered:
- Step lights: drive them from a page-side clock copy, or read the engine's step.
- Settings: PLAN K5.1 lists slop.
- Readouts of stepped switches: per-unit code in format.ts, or names in controls.json.
Evidence: web/tests/kettle.spec.ts and kettle-audio.spec.ts:
- the lights step through all 8 steps and hold on stop;
- MIDI start and clock move them and the RUN button;
- ADVANCE moves a light; TRIGGER sounds without moving it;
- play mode works with the channel filter.
The generic instrument-ui specs pass for Kettle at all sizes.
Choice and reason:
- The engine's step, read through a new kit channel: `Instrument::INDICATORS`, `inst_indicator_count`/`inst_indicator` (WASM ABI 6), posted by the worklet on change. A page-side copy would drift from MIDI clock, the ADV/CLOCK jack and RUN/STOP gates.
- No slop setting. Kettle's engine has no component tolerances or drift yet, and a setting that did nothing would mislead. Adding it is a model task for later.
- A `choices` list in the value block names the positions of a stepped control (Seq Pitch: VCO 1 & 2 / Off / VCO 2), so no kit code knows an instrument's switch.

## D-070 Cables in the patch: format version 2, a `cables` map, set apart from load_patch (K4.1a, 2026-12-12)
Options considered:
- Cables as extra patch parameters (one per input, holding an output index).
- A separate `cables` map in the file, with its own engine call.
Evidence:
- tests/python/test_k4_cables.py: round trip in jack order, version 1 files, bad jacks refused, Fivefold unchanged.
- crates/render patch.rs kettle_cables_round_trip_and_bad_ones_are_refused.
- render CLI kettle_cables_in_the_patch_file_take_effect: a 0 V cable at EXT AUDIO silences the noise hit; `--dump-patch` keeps the cables.
- Parity, native against WASM, with cables and MIDI clock: max difference 0.0.
Choice and reason:
- A map, `"cables": {"in_vco1_cv": "out_vco2"}`, in format version 2 for instruments with jacks. It reads like a patch sheet and is checked against the jack ids. Parameters would have put fake knobs in the control table, the panel and the readouts.
- Version 1 files still load, with no cables. Fivefold stays at version 1 and refuses a `cables` key.
- The engine API is kit-level and default-empty: `Instrument::JACKS_IN`/`JACKS_OUT`, `set_cable`, `cable`. The WASM exports `inst_jack_in_count`, `inst_jack_out_count`, `inst_set_cable` and `inst_cable` make this ABI 7, and the event ring gains a `Cable` record.
- `load_patch` keeps its float array, so hosts set cables after loading a program.

## D-071 Patch bay UI: jack buttons, drag or select-then-target, a cable list (K4.2, 2026-12-12)
Options considered: drag only; a matrix of input × output checkboxes; jack buttons with drag plus select-then-target, and a cable list.
Evidence: web/tests/kettle-patchbay.spec.ts covers mouse drag, tap, keyboard and a 390 px touch phone in Chromium and WebKit, plus the save, reload, export and import round trip; kettle-audio.spec.ts reads the engine's cables back through the debug hook; screenshots look right at 1440 and 390 px.
Choice and reason: jack buttons work the same for a pointer, a tap and a key, with no hidden mode. Dragging is the familiar patching gesture. The cable list ("VCO 2 → VCF Mod", Remove) is the phone fallback named in the PLAN, and it is always shown. A tap on a patched input removes its cable, as the PLAN asks. The bay sits below the keyboard strip, so the phone-landscape panel and keyboard still fit one screen.

## D-072 Kettle factory bank: sequencer patterns as demos, per-instrument banks (K5.2, 2026-12-12)
Options considered:
- Demo each program with played notes, as Fivefold's bank does.
- Demo each program with its own sequencer pattern (RUN for 4 s, or 6 s for slow ones).
Evidence: reports/presets-kettle.json.
- 12 programs; peaks 0.10–0.27 (no limiting: the soft knee starts at 0.9).
- Loudness from −31.7 to −26.8 LUFS, median −29.4; all within ±3 LU.
- The Filter Melody render plays its step pitches within 0.11 semitones.
- tests/python/test_k5_presets.py; web/tests/kettle-listening.spec.ts.
Choice and reason:
- A Kettle program is a pattern: its step pitches and velocities are part of the patch. The demo is therefore just RUN, the same for every program, and the render and the live play match.
- The filter melody uses a factory cable, PITCH to VCF MOD with VCF Mod full up (1 oct/V), so the bank shows the patch bay too.
- Banks are per instrument (tools/instruments.py: `presets`, `preset_report`, `preset_renders`, `audition`). The listening page moved to the kit (web/src/kit/audition/listening.ts).

## D-073 MIDI out from hit indicators (K5.4, 2026-12-12)
Options considered: an event queue from the engine to the page (a new ABI part with sample times); the page reading step changes; indicators for each hit (a count, the pitch, the velocity).
Evidence: crates/kettle/tests/midi_clock.rs indicators_report_each_hit_with_its_pitch_and_velocity; kettle-audio.spec.ts "MIDI out" with a mock output: notes at the step pitches and velocities on the chosen channel, a velocity-0 step sends none, each note ended before the next, nothing sent when off.
Choice and reason: indicators. They reuse ABI 6, and they carry each hit's own velocity (a patched TRIGGER included). Notes follow the indicator reports, so timing jitter is up to one report period (1/60 s), and hits faster than 60 per second are thinned. That is acceptable for an optional feature; an engine event queue can replace it if needed. Pitch: 0 V = note 60, 1 V/oct, as play mode reads notes. MIDI out is a page setting, off by default.
K5.4a (after the K5 verifier):
- Only hits while the sequencer runs are sent. A play-mode note from MIDI in would otherwise be echoed back to the device, which with soft-thru could loop, so stopped hits (play mode, TRIGGER) send nothing.
- With MIDI out off, nothing is tracked or sent (stops included).
- A note ends on the channel it was sent on.
- Audio leaving the running state, or the page hiding, ends the sounding note.
K5.6: the settings choose the output by name, or every output (the default). A port saved but not connected stays in the list, marked "not connected".

## D-074 Compact module layout on desktop; programs as a dropdown; no key strip on Kettle (L1, 2026-12-12)
Options considered: keep the full-width page; a fixed-size module per instrument (panel sections in two rows as on hardware, the patch bay beside it), with programs as a dropdown.
Evidence: the user's 3440×1440 screen; screenshots before and after. Kettle's module is now 1553×385 px, so four of that size fit the screen 2×2. Playwright: 143 passed (chromium, webkit, pages).
Choice and reason: a fixed module, ready to sit beside other instruments. Programs become a kit option (`ProgramsOptions.dropdown`) that opens over the page. Kettle drops its on-screen keyboard at the user's request; computer keys and MIDI still play it. Phones keep the swipe pages and 44 px targets. Fivefold is unchanged for now.

## D-075 Desktop look (scale knobs, levers, grid bays), the rack, panel-only instruments (L2, R1, V1, 2026-12-12)
Options considered: keep the coloured value arc and LED switches; a desktop-semi-modular look of our own (dark skirted knobs, a white pointer line, fixed white scale marks; toggle levers; bays in the original's grid with inverted output legends). For several instruments: separate pages, or one rack page with slots. For the next instruments: engines first, or panels first so the user can comment on them.
Evidence: the user's requests of 2026-12-12; the original drum unit's manual (refs/kettle/manual.pdf p.8) for Kettle's lever directions (seq pitch VCO 1&2 / off / VCO 2 top to bottom, FAST above SLOW, HP above LP, sync ON up) and its 3 × 8 bay. Rack with all four slots filled: 3424 × 995 px on a 3440 × 1392 screen; tests: rack.spec.ts 6, kettle.spec.ts levers, values and bay grid.
Choice and reason: the desktop look as kit options (`look: "scale"`, `lever`, jack `pos`), every colour a CSS variable so themes come later. Values under the knobs are a setting (off by default on Kettle), the tempo reads in BPM at four steps a beat (a setting). The rack is a page of four slots, 2 × 2; the bays face the middle (left slots' bays on their right, right slots' on their left); one audio context for every playable module. Skillet, Colander and Whisk are panel-only for now: their controls.json in a preview form (spec/preview.schema.json), written from the owners' manuals (refs/m32, refs/subh, refs/laby, gitignored); gen_patch writes only their web tables. Limits for now: one Kettle in the rack (its programs view uses page-unique ids), no MIDI in the rack, no cables between modules (R2). The Noise Pink/White lever direction is ours (the clone's manual is not in refs/).

## D-076 Kettle checked against the original's manual (K1.1a, 2026-12-12)
Options considered: keep the third-party spec sheet [KV] as the main source; check every value and UNVERIFIED row against the original's manual [KM], now in refs/kettle/.
Evidence: the manual matches every number Kettle uses: cutoff 20 Hz–20 kHz (p.18), VCF decay 10 ms–10 s (p.19), tempo 0.7–700 Hz and 10–10,000 BPM (pp.23, 40), PITCH ±5 V and VELOCITY 0–5 V (p.22), every jack range (pp.24–29), the 1 ms trigger out (p.29), VCA attack 1 or 100 ms (p.20). It settles two rows: the VCO and VCF EGs attack in 1 ms (p.20), and only TRIGGER, VELOCITY, EXT AUDIO and VCF MOD are normalled (the manual names these four among all 24 jacks). It does not state the VCO frequency end points (only "ten octaves", centred with the PITCH knobs), the VCO and VCA decay ranges, EG and FM depths, the resonance law, the noise depth, curves or the velocity effect's size.
Choice and reason: cite KM on every control and jack from the original; remove the two settled rows from SPEC §5; keep the rest UNVERIFIED with their D-058/D-060 values. No engine change, no render or golden changes.

## D-077 Panels drawn at the original's places; push buttons; cable list as a dropdown (L3–L6, 2026-12-12)
Options considered: (a) keep flowing sections in rows and tune gaps by hand per instrument; (b) a hand-made grid per instrument; (c) each control's centre measured from the owner's manual's vector panel drawing (controls.json `layout` with the panel size and where the bay starts, `at` per control in mm, `frame` for printed frames) and the kit drawing every control at its place, to scale.
Evidence: the user found Skillet, Whisk and Colander dense in places and empty in others (rows of unequal sections). Measured from the drawings (PyMuPDF paths): Kettle p.8 304.8 × 129.1 mm, 42/44 placed (the two clone extras have no place); Skillet p.10 128.8 mm, 43/43; Colander p.6 120.6 mm (the drawing is about 6 % short of 3U; kept as drawn), 56/56, 8 printed frames; Whisk p.12 128.8 mm, 45/45. tests: web/tests/panel-layout.spec.ts — every face within 0.5 mm of its place, no faces or labels overlapping, all four in the rack within 3440 × 1392.
Choice and reason: (c). The originals' spacing is the cure for uneven density, and the numbers are measured, not chosen. Faces scale with the panel (CSS `--mm` from a container width): knob = min(15 mm, 0.72 × closest knob spacing), small knobs 0.72 of that, caps min(7.5 mm, 0.6 × closest button spacing), levers min(7 mm, 0.5 × closest lever spacing). The drawn legend is the printed one when shorter than our label (`legend`, from label_hw), in capitals; the accessible name is unchanged. Controls the original lacks (clone extras) are drawn in a strip under the face and stay in their sections. Drawing applies above the kit's phone breakpoint (`place` option, default "(min-width: 901px) and (min-height: 501px)"); phones keep swipe pages. Push buttons (L3): one style for momentary and latching buttons in the desktop look, a round cap with the label below, latching ones with a light (above the cap in rows, at the cap's corner when drawn to scale). The cable list (L4) is a dropdown ("Cables: n") and the status line is for screen readers only (patch bay option `menu`).

## D-078 Kettle's two clone extras placed in free panel space (L7, 2026-12-12)
Options considered: a strip under the face (D-077; costs a whole row of height); places in free space on the face.
Evidence: the user asked to move Pink/White and Clock Scale up so the bottom strip goes. Free spots on the measured face: right of NOISE/EXT LEVEL (148.0, 40.5 mm; nearest neighbours 16.5 mm and more) and under TRIGGER (18.6, 108.8 mm; 18.1 mm to RUN).
Choice and reason: Pink/White beside the noise level it colours, Clock Scale (a small knob) beside the clock controls. These `at` values are ours, not measured; the strip stays in the kit for future extras.

## D-079 Several of one instrument in the rack; computer keys follow the last slot touched (R3a, 2026-12-12)
Options considered: keys to a chosen slot via a menu; keys to every playable slot at once; keys to the playable slot last touched (pointer or focus), marked "Keys".
Evidence: the user asked for several of one instrument. The only obstacle was the programs view's page-unique ids; it now takes an id suffix (rack: "-slot<n>") and its CSS keys on classes. rack.spec: three Kettles, no duplicate ids, independent panels and program lists.
Choice and reason: last touched, because it needs no extra control and follows where the user is working; the "Keys" badge shows the target. A floating keyboard aimed at a slot stays in R3.

## D-080 MIDI channel messages and patch data blocks in ABI 8 (J4, J5, 2026-12-13)
Options considered: (J4) one export per message type; one `midi_message(status, d1, d2)` for everything but notes and real-time. (J5) data blocks as hidden controls in `params`; a separate `data` map of named fixed-length blocks.
Evidence: kit/tests/data_blocks.rs (a toy engine sees bend and a 14-bit CC; blocks set, refused out of range, read back); render cli.rs (messages checked, Kettle renders bit-identical with them); patch models in Python, Rust and web refuse wrong lengths, non-finite and out-of-range values; Fivefold and Kettle patches unchanged (v1, v2).
Choice and reason: one message entry point, so engines decode only what they use (kit::midicc helps). Data blocks are a separate map because sequencer memory is hundreds of values that no panel control shows; version 3 adds `data`, older files load with defaults. One ABI bump (8) for both, as they landed together.

## D-081 Panel buttons as parameters: momentary, cycling, tri-state, long press (J6, 2026-12-13)
Options considered: actions with press and release events; buttons as parameters (`button.mode`), with a second function on a long press.
Evidence: buttons.spec (desktop and phone, Chromium and WebKit): two touch pointers hold two buttons, the last finger lets go, keys press and release, blur releases, a touch latch holds SHIFT, Shift+Enter and a 0.6 s press give the second function; axe clean.
Choice and reason: parameters, so combinations (SHIFT + step) are just two values the engine reads and long presses timed in the engine (save) work from render files with `set` 1/0. Long press is 600 ms; every second function also has Shift+Enter, and pages should offer it in Settings too (phones scroll on long touches).

## D-082 Light rows from indicator codes; a jack that takes no cable (J7, J8, 2026-12-13)
Options considered: (J7) one indicator per light; one indicator per row with a code (index, head + length, 3 bits a light). (J8) hide MIDI IN; draw it as a disabled button; draw it as a socket with a light that is not a control.
Evidence: leds.spec (the code table, announcements, toggle rows, CSS-variable colours, axe); Kettle's step lights run on it with kettle.spec, kettle-audio.spec and panel-layout.spec unchanged; nocable.spec (refused by drag, tap, keyboard and program load; announced with its light); test_j8_nocable.
Choice and reason: one indicator per row keeps the engine's indicator list short (an f32 holds 24 exact bits: 8 lights of colour and blink). MIDI IN is printed on the originals' bays, so it is drawn there, as a socket with a light, not focusable and outside patches (`"cable": false`).

## D-083 Skillet voice: values for the UNVERIFIED rows 1–20 of SPEC §5 (S1.2, 2026-12-13)
Options considered: per row, the reading of the manual [SM] and the review [SS] that the row cites, against the conventions Kettle already settled (D-062 ladder, D-064 EG shape, D-066 output scaling), and plain laws (linear, exponential, RC) where neither source gives a curve. No unit was measured: we have no hardware. Every value below is ours until a measurement replaces it.
Evidence (derived numbers):
- Row 6 (LFO law), checked against [SM p.50]: an exponential knob from 0.1 to 350 Hz has its centre at √(0.1 × 350) = 5.92 Hz; with 1 oct/V at the jack, −5 V and +5 V at the centre give 5.92 / 32 = 0.185 Hz and 5.92 × 32 = 189 Hz. The manual's 0.18–190 Hz for ±5 V at the centre agrees to 3 %, so the law is the exponential one, not linear (a linear knob would centre at 175 Hz).
- Row 10 (cutoff jack): [SM p.49] spans 10 octaves over 10 V, so 1.0 oct/V; [SS] says it does not track exactly, which is the slop's job, not the law's.
- Row 12 (HP): the binomial tap mix u − 4y1 + 6y2 − 4y3 + y4 of a 4-pole ladder is (s/(s+ωc))⁴ at k = 0, a 24 dB/oct high-pass; with feedback k the pass-band gain at DC becomes k/(1 + k), the "bass comes back" behaviour [SS] describes. dsp::ladder_bjt's Flat HP (J10) measured −49.2 dB at 250 Hz with resonance 0 and −6.2 dB at 100 Hz with resonance 1 (dsp test flat_hp_has_no_peak_and_resonance_brings_back_the_bass), the shape this row asks for; S2.1 confirms it on the engine.
- Row 18 (output): 0.1 full scale per volt, as Kettle's D-063: a ±5 V oscillator at VCA gain 1 (the EG's +7.5 V) is 0.5 full scale, 0.7 with the accent's ×1.4, so a full-level note has headroom before the output's soft limit. Superseded for the level by D-091 (0.06 full scale per volt). (Wording corrected at the S1.6 sign-off: it said 0.75, which is the EG voltage × 0.1, not the audio level.)
Choice and reason, row by row (the provisional values in SPEC §5 are adopted as written):
1. FREQUENCY ±1.1 oct, linear in volts: "slightly more than ±1 octave" [SM], linear like a pot into the expo converter.
2. Floor 1 Hz, ceiling 16 kHz, rising ramp: the ceiling is [SS]'s maximum; 1 Hz keeps LFO-rate VCO use; the saw direction is not audible alone and rising is the common core.
3. LIN FM Δf = f0 × v / 5 V, clamped at 0 Hz, not through-zero: [SM] calls it linear FM and names no through-zero mode.
4. VCO MOD to frequency: full = 1 oct/V of the source, squared knob taper: a source's own volts set the range (LFO ±5 oct, EG +7.5 oct); the squared taper gives vibrato room low on the knob, as on Kettle's mod amounts.
5. Pulse width: knob linear 2–98 %; mod full = ±50 % duty per 5 V, reaching 0 % and 100 % (silence), as [SM] says modulation can.
6. LFO: exponential 0.1–350 Hz, 1 oct/V, 600 Hz ceiling (above the knob's top for audio-rate use with CV). Derived above.
7. LFO phases: square high while the triangle rises; free running. One comparator on the triangle core gives exactly this.
8. Noise 1.7 V RMS: ±5 V peaks at about 3σ, the bay's ±5 V convention.
9. MIX: linear crossfade; 5 Hz one-pole AC coupling on the noise path (no DC from the noise source).
10. CUTOFF exponential 20 Hz–20 kHz on the knob, 1.0 oct/V at the jack. Derived above.
11. Resonance: Kettle's D-062 law (self-oscillation from 0.8 of the travel, k 4.4 at full); the RES jack moves 0.1 of the travel per volt. Same filter family.
12. HP output as derived above, same feedback law as LP; S2.1 measures it.
13. Ladder drive: tanh scale 10 V (Kettle's ladder), mixer ±5 V full scale.
14. VCF MOD AMOUNT: full = 1 oct/V of the source, linear knob (cutoff sweeps need the whole travel, unlike vibrato).
15. EG tapers: exponential between [SS]'s nominal ends, attack 1.25 ms–3 s, decay 1.25 ms–7 s.
16. EG curves: RC attack toward 1.3 × peak cut at 7.5 V, decay toward 0 timed to −40 dB, retrigger from the current level. Kettle's D-064 shape.
17. VCA linear in volts, gain 1 at +7.5 V (ON mode = internal +7.5 V), VCA CV +1/7.5 per volt, clamp 0..1.1.
18. VOLUME audio taper (−40 dB at 10 % travel); 0.1 full scale per volt; soft limit above 0.9. Derived above.
19. Glide: RC lag on the KB CV with a constant time, knob exponential 1 ms–3 s, fully left = off.
20. Accent: +1 V on the cutoff (one octave) and VCA × 1.4 (+3 dB), a 0..1 pulse over the step's gate smoothed by a 2 ms one-pole. [SM] describes accent on both VCF and VCA without amounts; these are moderate, audible values to revisit in listening (S5).
Revisit: any row a measurement or a listening task (S5) contradicts gets a new entry; the engine reads every value from one table (S1.4) so changes stay local.

## D-084 Skillet sequencer, jacks and MIDI: values for the UNVERIFIED rows 21–34 of SPEC §5 (S1.3, 2026-12-13)
Options considered: per row, the manual's text [SM] (pages in SPEC §2–§4), the review [SS], and the kit's existing behaviour (kit::gate thresholds, kit::mono priority, Kettle's clock and pulses, D-063, D-069).
Evidence (derived numbers):
- Row 26 (swing): p.20 describes 50 % at centre as no swing with longer on-beats above it; p.29 describes −100..+100 % with only off-beats at −100 % and only on-beats at +100 %. Both are one law if the on-beat's share of the two-interval pair is 0.5 + 0.5 a with a ∈ [−1, 1]: a = 0 is 50 % (p.20's centre), a = ±1 leaves only one of the two (p.29's ends). p.21's drawn "66 %" is then a = (0.66 − 0.5) / 0.5 = +0.32.
- Row 24 (tempo): 20–300 BPM [SM p.55] over the knob is 3.9 octaves; exponential spreads it evenly per octave (about 0.26 of the travel per doubling).
Choice and reason, row by row (the provisional values in SPEC §5 are adopted as written):
21. VC MIX linear DC crossfade, jack 0.1 of the travel per volt, MIX 2 normal exactly +5.0 V: unpatched it passes MIX 1 fully at the knob's right end, as the bay legend implies.
22. GATE in: rising 2.5 V, falling 1.5 V (kit::gate hysteresis), OR-ed with the internal gate: a patched gate adds notes, it does not mute the sequencer.
23. TEMPO jack threshold 3.2 V, the threshold [SM p.57] gives for RUN/STOP, RESET and HOLD, plus the 1 V/ms slope rule of SPEC §3.1.
24. TEMPO exponential 20–300 BPM; a BPM counts quarter notes; a step lasts the clock division. Derived above.
25. Initialized clock division 1/16 straight: the common sequencer default; [SM] does not state it.
26. Swing on-beat share 0.5 + 0.5 a, shown as −100..+100 %. Derived above; it reconciles both pages.
27. Initialized end step 1 (the reading of p.33–34); step-writing past the end moves the end to the written step, so recording a pattern from an initialized one works as the KB-mode tutorial describes.
28. Ratchet sub-notes: each gets the step's gate fraction of its sub-step; a tie applies to the last sub-note only.
29. Playback order global, not stored; pendulum does not repeat its end steps; random uniform over steps 1..end, seeded (CLAUDE.md: all randomness seeded).
30. ASSIGN pulses: CLOCK at the clock output's PPQN (default 4 per quarter), /2 and /4 dividing it; 5 ms at +5 V (Kettle's trigger pulse, kit::gate::Pulse); accent as row 20's pulse scaled to 5 V.
31. Step random: uniform −5..+5 V, seeded.
32. MIDI transpose reference note 48 (−1 V, octave 4's low C [SM p.30]) is no transposition.
33. Live play: last-note priority, return to the latest still-held note on release (kit::mono Last), legato by SUSTAIN.
34. CC 64 ≥ 64 holds the gate (sustain pedal); CC 5 sets the glide time on the knob's law until GLIDE moves (the same catch-up as SHIFT functions).
Revisit: as D-083.

## D-085 Cables between instruments: one worklet, CV at the block rate (R2a, R2b, 2026-12-13)
Options considered: separate worklets exchanging values over a SharedArrayBuffer (no common clock, order undefined); one worklet hosting every engine with per-sample exchange (128 calls per engine per quantum, and engines that run oversampled internally would still see held values); one worklet with exchange once per block.
Evidence: host-audio.spec (two Kettles in one host: no cable silent, rms > 0.01 with engine 0's TRIGGER out into engine 1's TRIGGER in, silent again after removal; events and read-back per engine). kettle tests/patchbay.rs: an external value acts as a cable (0 V stops hits; 5 pulses give 5 hits).
Choice and reason: one "kit-rack" worklet with one output per engine; each cable carries its output's value at the end of a block to the input for the next block (zero-order hold, 128 samples: 2.7 ms at 48 kHz). That is enough for CV, clocks and gates (a 5 ms trigger always spans a block end); audio-rate signals between instruments are stepped, which is stated in the rack help. Inside one instrument cables stay per sample. Engines keep their own MessagePort, so a page drives a hosted engine exactly like a stand-alone one.

## D-086 Rack MIDI per slot and rack themes (R3, R4, 2026-12-13)
Options considered: MIDI to the Keys slot only, or a channel per slot; themes as stylesheet classes per theme, or as variable sets applied inline.
Evidence: rack-midi.spec (channels 1 and 2 reach their own Kettle, "all" takes both, kept), rack-theme.spec (axe WCAG clean for all five themes).
Choice and reason: every playable slot gets a channel select (off by default, so a new slot never doubles notes), and all inputs merge; the computer keys and the floating keyboard play the Keys slot. Themes are data (rack/themes.ts) setting the kit's own variables inline, so a slot overrides the rack without new CSS and a new theme is one object.

## D-087 Skillet keyboard octave numbering and power-up octave (S1.4, 2026-12-13)
Options considered: octaves numbered 0–7 or 1–8; power-up at the octave that puts the keyboard's low C at 0 V (octave 5) or at the live-transpose default (octave 4).
Evidence: [SM p.18] gives 8 octaves on the KB/STEP arrows; [SM p.63] puts octave 5's low C at 0 V (C4) and octave 7's at +2 V, so the low C of octave n is (n − 5) V; [SM p.30] makes octave 4 the default for live transpose. Neither page states the numbering's ends or the power-up octave.
Choice and reason: octaves 1–8 (low C from −4 V to +3 V, top key +4 V, inside the KB jack's ±5 V), power-up octave 4, the one default the manual names. UNVERIFIED (SPEC §5 row 35) until a unit or a fuller reading settles it.

## D-088 Skillet HP: the input-tapped ladder, and the minimum-cutoff flatness band (S2.1, 2026-12-13)
Options considered: row 12's tap mix against the input before the feedback (new `HpResonance::InputTaps`) or after it (Kettle's `Window`, needs a resonance window Skillet's sources do not describe); for S2.1's "flat ±1 dB from 50 Hz to 10 kHz at minimum cutoff", the band as written or from 100 Hz.
Evidence: dsp test input_taps_hp_is_24_db_without_resonance_and_brings_back_the_bass_with_it: at resonance 0 the slope is 23.5 dB/oct and the largest gain above the pass band −0.17 dB; at fc/4 the gain is −49.2 / −2.3 / −0.0 dB at resonance 0 / 0.5 / 1 (+49 dB); resonance 0.6 gives +12.0 dB at the cutoff against −1.0 dB at 4 fc. At the 20 Hz minimum cutoff the measured 50 Hz gain was −2.58 dB, which is the 4-pole law itself: |s/(s+ωc)|⁴ at 2.5 fc = (2.5/√7.25)⁴ = −2.58 dB. No 24 dB/oct HP at 20 Hz is within 1 dB at 50 Hz (it needs fc ≤ 12 Hz).
Choice and reason: `InputTaps`, with the LP feedback law, as row 12 states. The flatness check runs from 100 Hz (law: −0.68 dB), which still shows the manual's "passes the mixer straight through" for any VCO note; the 50 Hz bound in the task line was an error in the plan, not a property of the original.

## D-089 Skillet VCO jack span: 1 V/oct from C4 against the manual's rounded 8 Hz–8 kHz (S2.2, 2026-12-13)
Options considered: S2.2's "±5 V gives 8 Hz and 8 kHz ±3 %" as written, or 1 V/oct from C4 = 0 V [SM p.63] checked exactly with the manual's figures as a 5 % sanity bound.
Evidence: [SM p.63] fixes C4 = 0 V and 1 V/oct, so ±5 V is 261.63 / 32 = 8.18 Hz and 261.63 × 32 = 8372 Hz; against 8 Hz and 8 kHz that is +2.2 % and +4.6 %. Measured tracking (crates/skillet/tests/vco.rs) is within 0.01 cent from −3 V to +3 V.
Choice and reason: the calibration points of p.63 win over the rounded span of p.49 ("8 Hz–8 kHz" is ten octaves named in round numbers). The test checks 8.18 Hz and 8.37 kHz exactly and the manual's figures within 5 %.

## D-090 Skillet jack ranges the manual does not state: VCO MOD in and MULT (S1.6, 2026-12-13)
Options considered: leave the ranges as notes ("ours", "Eurorack levels"), or mark them UNVERIFIED with a §5 row. The S1.6 verifier found the first was an unmarked value, and that SPEC §3 cited p.52 for "Eurorack level", which p.52 does not say (p.48 says it of EXT. AUDIO only).
Evidence: [SM p.50] gives VCO MOD in no range; its normal is the EG, 0..+7.5 V [SM p.54]. [SM p.52] says only "Buffered signal input" for MULT.
Choice and reason: VCO MOD in −5..+8 V, so the documented range holds the EG it replaces; the engine does not clip it (the mod amount scales it). MULT passes its input unchanged; ±10 V is the documented span for the UI only. Both are UNVERIFIED, SPEC §5 row 36. The ranges are documentation: gen_patch does not emit them.

## D-091 Skillet output scale: 0.06 full scale per volt, so the self-oscillating HP stays linear (S2.7, 2026-12-13)
Options considered: Kettle's 0.1 full scale per volt with the soft limit above 0.9 (D-063, D-068); a lower scale that keeps the HP's self-oscillation below the knee; a lower still scale (0.046) that keeps even the accent's ×1.4 on it there.
Evidence (crates/skillet/examples/filter_levels.rs, crates/skillet/tests/headroom.rs):
- At full resonance the LP's self-oscillation is 0.3–2.7 V at the VCF output, the input-tapped HP's 8–14 V. The HP output carries k × the LP state (the taps are against the input, D-088), about 4.4 × at full resonance.
- At 0.1 per volt the HP's self-oscillation pushed the output into the limit (0.99–1.00 from resonance 6 up), and random patches reached 1.000.
- At 0.06, the settled HP self-oscillation peaks at 0.82 or less at every cutoff (test `hp_self_oscillation_stays_below_the_knee`). A ±5 V saw through the open LP is 0.30, or 0.42 with accent. The note's onset, accent on a self-oscillating HP, and random extreme patches still reach the soft limit (the worst of 500 random patches is 1.000).
Choice and reason: 0.06. The resonant HP is a main sound of this instrument (the manual's patch sheets use it), so it should not run into the limiter on every note. Keeping the accent below the knee as well would cost every patch another 2.3 dB; the soft limit (D-068) handles those peaks.

## D-092 Skillet pattern data: blocks relative to an initialized pattern, memory in eight bank blocks (S3.1, 2026-12-13)
Options considered: one `memory` block of 64 patterns (14 592 values, over the schema's 4096 per block) or eight `bank_N` blocks of 8 patterns; values stored as they are, or relative to an initialized pattern.
Evidence: a block's default is one number, and a patch without the block loads that default everywhere (J5). Stored as they are, zeros would give gate 1/8 and 0 V notes, not the initialized −1 V at 50 % [SM p.44]. Relative values make zeros the initialized pattern.
Choice and reason: `pattern` (the active pattern, 228 values) plus `bank_1` … `bank_8` (1824 each, the original's banks [SM p.19]), every value relative to the initialized pattern's. Init patches and old patches then load an initialized memory, and the per-block cap stays as it is. Data arrays are written on one line in patch files (tools/patch_model.py).

## D-093 kit::stepseq timing: swing as a time warp, events to a host, zero-length steps not sounded (S3.2, 2026-12-13)
Options considered: swing as a per-step length table, or as a warp of time over pairs of swing intervals; events returned one per sample, or reported to a host in time order; at ±100 % swing, collapsed steps played at once or not sounded.
Evidence: crates/kit/tests/stepseq_timing.rs; the manual's 1/8 step with a 1/8T interval at 66 % lands within 1 sample of an independent formula, and gate-offs follow the warp. ±100 % plays only off-beats or on-beats, each 2 steps long.
Choice and reason: a warp, because the swing interval is independent of the step and a step must finish at the other rate [SM p.21–22]. A host trait (`begin` for the shape, then events), because a gate-off, a sub-hit and the next step can fall in one sample at audio rates. A step whose start and end coincide is begun (the pattern moves on) but not sounded. `tick` stays as it was for Kettle.

## D-094 Skillet clock: TEMPO as a divider, and following MIDI clock between ticks (S3.3, 2026-12-13)
Options considered: the divider over all 24 values or over the 8 straight ones; MIDI clock as step edges at ticks (Kettle, D-066) or as a position the step clock follows.
Evidence: [SM p.55] "rotate the TEMPO knob to select one of the eight straight note values" on an external clock (dotted and triplet stay on KB/STEP + TEMPO); the direction is not stated. crates/skillet/tests/seq_clock.rs: a scripted 24-ppqn clock puts every step within 1 sample of its tick, or its fraction of a tick, for all 24 divisions.
Choice and reason: knob 0–10 over the 8 straight values, 2/1 to 1/64, clockwise faster as on the internal clock. MIDI clock moves a position, 1/ticks-per-step per tick, that the step clock follows at the measured tick period and that waits at the next tick's place. Swing, ratchets and gate lengths then work the same on both clocks, and 1/64 (1.5 ticks) lands between ticks. SPEC §5 row 37.

## D-095 Skillet TEMPO jack: thresholds, range, stopped clocks and step address (S3.4, 2026-12-13)
Options considered: no hysteresis or 1 V of it; for 0..+5 V, the same 1 knob unit per volt (so 0 V slows the tempo) or the ±5 V span stretched over 0..5 V; an analog clock stopped after a fixed time or after a few periods; a step address played on any level or only on a change.
Evidence: [SM p.56] gives the 3.2 V level [SM p.57], the 1 V/ms rule, the modes and their overrides, but no falling level, no 0..5 V mapping and no timeout. crates/skillet/tests/tempo_jack.rs: CV 20/300 BPM at both ends of both ranges; a step on every SCA edge and none from a 0.25 V/ms ramp; ratchet 2 at half the period; ppqn 4 and 24; analog over MIDI and MIDI after it stops; addresses in 2.5 V bands; pre-arm.
Choice and reason: falling at 2.2 V. 0..+5 V spans what ±5 V spans, so the range option changes only the scale. A clock has stopped after 0.5 s or two periods, whichever is longer, so a 1 PPQN clock at 20 BPM is not dropped. A first level only sets the reference, because patching a constant must not override playback ("a changing voltage" [SM p.56]). SPEC §5 row 38.

## D-096 Skillet transport details: transpose timing, RESET while stopped, live mute, pattern change point (S3.5, 2026-12-13)
Options considered: transpose at once (the sounding step jumps) or from the next step; delayed pattern change at the end step or after one pass of the order.
Evidence: [SM p.43] "the transposition will not take effect until a note is pressed"; [SM p.38] "the current pattern will finish playing". crates/skillet/tests/transport.rs: pause and resume from the next step, RESET repeats step 1 while held, HOLD repeats, jacks from 3.2 V with the last action winning, live functions, transpose +1 V from note 60, delay/now and timing on/off.
Choice and reason: from the next step, so a key never bends a note mid-step, and kept after release (the manual describes no return). A pass of the playback order, because in reverse, pendulum and random the end step is not where the pattern finishes. SPEC §5 row 39.

## D-097 Skillet KB-mode editing: new steps, black keys, arrows, editing knobs as controls (S3.6, 2026-12-13)
Options considered: step-write keeping a step's old flags or writing a new step; octave on press or on release; the editing functions of TEMPO and GLIDE as modes of those knobs or as controls of their own.
Evidence: [SM p.24–28] tutorial: each note writes a step and takes the previous gate length; flags are added afterwards. crates/skillet/tests/kb_mode.rs replays it into end 8, gates 1/8, tie, 1/8, 1/8, 1/8, 1/8, tie, 4/8, accent on 1, glide on 3, rest on 5, ratchet 2 on 6, and 6 gate rises when played.
Choice and reason: a new step, so re-recording over an old pattern does not leave stray flags. The octave moves on release, so the KB + STEP combinations (order, pre-arm) leave it alone. `step_gate` and `step_glide` are performance controls in the shifted section like swing and live ratchet: the page routes TEMPO and GLIDE turns to them while a step is edited (S3.8), and the patch's tempo and glide time stay as they were. SPEC §5 row 40.

## D-098 Skillet STEP mode: rotate direction, buttons while a step is edited (S3.7, 2026-12-13)
Options considered: KB rotating left or right; while a step is edited, step buttons as keys or still as on/off toggles.
Evidence: [SM p.35] "Press the (KB) button three times ... the Rests have moved", the direction unstated; [SM p.34] the edited step's note comes from "the G key (located above Step LED 5)", so the buttons are keys while editing. crates/skillet/tests/step_mode.rs replays p.33–36: end 8, rests 5 and 8, G (note 55) tied on 2, glide on 3, accents 1/4/7, ratchet 2 on 6; KB ×3 moves the rests to 2 and 5, STEP ×3 back.
Choice and reason: KB is the left arrow, so it rotates left. Keys while editing, as the tutorial does. SPEC §5 row 41.

## D-099 Skillet pattern memory from the panel; knob second functions in the browser (S3.8, 2026-12-13)
Options considered: (1) SHIFT + RUN/STOP records on press (D-097) or on a release under one second; (2) the shifted knob functions as one widget whose function follows the held buttons (`alt`), or as separate widgets only; chasing the hardware knob's position after SHIFT is released, or not.
Evidence: [SM p.24] SHIFT + REC records; [SM p.38] the same buttons held "for about a second" save; [SM p.20–21] SHIFT, KB and STEP give TEMPO and GLIDE their second functions, and the hardware knob chases after the release. crates/skillet/tests/memory_panel.rs: held 0.5 s records, 1.05 s opens the save function; destinations by arrows, SHIFT + step and BANK + step; cancel saves nothing; the sequencer keeps running through a save; manual, auto and write-protect modes; restore and initialize. web/tests/knob-alt.spec.ts: SHIFT held shows Swing on the TEMPO knob and sets it, release gives Tempo back unchanged; KB held shows 1/16; the `editing` flag gives the step glide.
Choice and reason: (1) on release, so a save never stops the sequencer or starts a recording; this revises D-097's "on press". (2) one widget with `alt`, as on the panel; the widget always shows the value of the function it sets, so there is nothing to chase (a browser knob has no physical position to disagree with). The separate widgets stay in the Shift functions section for direct access. KB or STEP held gives the clock division over its whole list of 24, not the eight of one family: the readout names the value. SPEC §5 row 42.

## D-100 Skillet MIDI in: CC 65, host notes, ignored programs, ASSIGN values, LED (S3.9, 2026-12-13)
Options considered: CC 65 as a glide on/off or ignored; panel keys setting accents like MIDI velocity or not.
Evidence: [SM p.57] lists CC 65 "Portamento On/Off" without its effect, velocity ≥ 96 sets the edited step's accent, programs 1–64 and 71–86. crates/skillet/tests/midi_in.rs: notes 0/60/120/121 give −5/0/+5/note 109's volts; transpose while running; record and step edit take note and accent (96 on, 95 off); programs 3, 64, 71, 86 and the ones between ignored; a delayed change while running; CC 64 holds and releases; CC 5 glides until GLIDE moves; CC 65 off/on; the ASSIGN values; the LED.
Choice and reason: CC 65 switches the glide off for everything the glide circuit does, as a portamento switch would. Panel keys carry no velocity, so they leave accents to the ACCENT button; host notes cannot be told from MIDI, so they count as MIDI. SPEC §5 row 43.

## D-101 Skillet setup settings: encoding, channel default, PPQN lists (S3.10, 2026-12-13)
Options considered: PPQN as an index 0..15 or as the pulse count with a list check; MIDI channel default omni (as Kettle) or 1.
Evidence: crates/skillet/tests/settings.rs (names, SPEC §2.5 defaults, round trip of every value, the 16 PPQN values), crates/render/tests/cli.rs skillet_setup_settings_are_strict, web/tests/skillet-settings.spec.ts.
Choice and reason: 13 settings in the setup pages' order after the earlier eight; PPQN as the pulse count (readable in patches and on the command line) with a kit `setting_ok` hook so render refuses 20 or 15; channel 1 as the manual says, with 0 kept for omni; ASSIGN 0..15 in the page-1 order, so 1 (sequencer clock) is the default.

## D-102 Skillet VCO and LFO square edge ringing above ±5 V at the jacks (S4.1, 2026-12-13)
Options considered: a linear-phase or no band-limiter on the jack outputs; clipping the jacks at ±5 V; keeping the shared core's minimum-phase BLEP.
Evidence: crates/skillet/tests/patchbay.rs outputs_carry_their_stated_ranges. The 1–99 % levels are ±5 V within 0.25 V. The peaks are a 7.0–7.2 V saw/pulse undershoot after each reset at notes 36–96, and 6.1 V on the LFO square.
Choice and reason: keep it. The ringing is the band-limiting of D-015: brief, and its energy sits at the top of the band. A clip would put the aliasing back, and a jack fed into another module's CV input sees the same level a filtered analog edge would give. SPEC §3's "±5 V" is the nominal level.

## D-103 Skillet VCF output stage at about ±5 V; output scale 0.08 full scale per volt (S2.9, 2026-12-13; revises D-091)
Options considered: keep the ladder's raw level (the input-tapped HP reached 10.7 V at resonance 0 and 13.9 V at 10) and record the deviation from [SM p.49]; or an output stage that holds the VCF output near the stated maximum. With the stage: an output scale of 0.06 (D-091), 0.08 or 0.1 (Kettle's).
Evidence: the manual states "Maximum output is approximately +/-5V" for the VCF output [SM p.49]; how the circuit gets there is not stated (SPEC §5 row 44, UNVERIFIED). crates/skillet/tests/headroom.rs vcf_output_stays_near_the_manuals_5_v: the HP sits at 5.50 V at the VCF jack at resonance 0 and 10, every cutoff; the LP peaks are unchanged (0.8–4.9 V). Before the output limiter, the 500 random patches peak at 0.662 at 0.06, 0.882 at 0.08, and would reach 1.10 at 0.1. The excess is the DC blocker's transient at note onsets with large DC (a narrow pulse), on top of a 5.5 V signal. The HP self-oscillation peaks at 0.46–0.59 at 0.08 (crates/skillet/examples/filter_levels.rs).
Choice and reason: a soft limit after the ladder: linear to 4.5 V, then a tanh bend toward 5.5 V. It feeds both the VCF jack and the VCA, so the manual's level holds at the jack and the LP's ordinary levels pass unchanged. Output scale 0.08: the highest that keeps every tested patch below the 0.9 knee, so the output limiter is only a guard (the headroom tests now assert the level before it). 0.1 would put the onset transients into the limiter. The worst-case patch's "is it loud" bound for HP drops from 0.3 to 0.2 (measured 0.254): the cap makes the HP quieter, and the random patches remain the worst cases.

## D-104 Skillet ASSIGN step sources, clock-out swing and who owns the ASSIGN mode (S4.2, 2026-12-13)
Options considered: step ramp scaled by step number or by time through the pattern; triangle as one up-down sweep a run or ramp and saw on alternate runs; for the ASSIGN mode, the setup sheet always winning, the last writer winning, or a program change holding until the sheet's value changes.
Evidence: [SM p.52–53] lists the 16 sources and says the step sources follow the pattern length but not their exact steps; [SM p.61] clock output swing and Accent Out CV Only. crates/skillet/tests/assign.rs (5 tests): clock pulses at 6000/12000/24000 samples at 120 BPM 1/16, 240-sample (5 ms) pulses, 24 PPQN gives 6 a step; swing +50 % gives 9000/3000 gaps with clock swing on and 6000/6000 off; ramp −5, −1.67, 1.67, 5 V mid-step over 4 steps; random seeded, new each step; step-1 trigger every 4 steps; accent 4.5–5 V on accented steps only; Accent Out CV Only leaves the voice level unchanged (ratio 1 ± 1e-3); PC 81 survives the same sheet re-sent.
Choice and reason: by step number (rests included) so each step has a fixed voltage, as a step sequencer's CV would; triangle as alternating runs, which keeps one value per step. The web page sends the whole settings sheet whenever one value changes, so "sheet always wins" would undo a program change on any unrelated edit: a program change holds until the sheet's ASSIGN value itself changes (last writer per change). SPEC §5 row 45 (UNVERIFIED).

## D-105 Dummy plug as a virtual output one past the last (S4.3, 2026-12-13)
Options considered: a separate per-input "plugged" flag with its own API and ABI exports; or the dummy as output index O (one past the outputs) that reads 0 V.
Evidence: kit patchbay a_dummy_plug_breaks_the_normal_and_reads_0_v; skillet a_dummy_plug_in_ext_audio_silences_the_noise_normal (VCA rms < 1e-3 plugged, > 0.05 unplugged); render, Python and web round trips of "none"; Playwright kettle-patchbay and kettle-audio (the engine reads it back as "none").
Choice and reason: the index O. It needs no new ABI export (inst_set_cable/inst_cable carry it), every engine gets it through PatchBay::read, and patches name it "none". A drag of the dummy into another bay does nothing: a rack cable needs a real output.

## D-106 Skillet HP feedback recipe not met; the other manual recipes measured (S4.4, 2026-12-13)
Options considered: change the filter so that VCF → EXT. AUDIO in HP self-oscillates [SM p.13] (an inverting VCF output with about 4× loop gain, or a HP that is not a clean 4-pole); or keep the S2-signed-off filter and record the gap until listening says it matters.
Evidence: crates/skillet/tests/recipes.rs. LP sine source [SM p.15]: 77.83 / 155.68 / 311.48 Hz for notes 48 / 60 / 72 (octave ratio 2.000 ± 0.02), rms 1.05 V, H2 below −56 dB, H3 below −47 dB, and CUTOFF 3 → 4 moves it 155.7 → 310.7 Hz. PULSE → EXT. AUDIO with SAW [SM p.12]: MIX 5 = 0.533 × the saw path + 0.552 × the pulse path, R² 0.9993. VC MIX from its normals: 0.000 / 1.250 / 2.500 / 3.750 / 5.000 V. HP feedback, cutoff 4, note 48: VCF rms 0.796 / 0.583 / 0.252 / 0.0002 V at MIX 0 / 5 / 9 / 10 at 44.1 kHz and 0.796 / 0.582 / 0.252 / 0.0002 V at 96 kHz. The one-sample cable delay (at the 4× voice rate) changes it by less than 0.3 %. Analysis: the binomial HP has |HP| ≤ 1 and phase 0 only far above the cutoff. At the cutoff its phase is 180° and |HP| = 0.25, so even an inverting unity path peaks by only 2.5 dB.
Choice and reason: keep the filter. The 24 dB/oct HP [SM p.71], the ±5 V VCF output [SM p.49] and the unity EXT. AUDIO input [SM p.48] are all sourced. The missing gain is not, and inventing it would change the signed-off S2 filter. SPEC §5 row 46 is UNVERIFIED. Task S4.4a revisits it after the listening session.

## D-107 Skillet page: the engine computes the lights; computer keys press the panel's keys (S5.1, 2026-12-13)
Options considered: lights computed in the page from raw indicators (step, mode, cursor, flags) or in the engine (crate::leds) as the kit's LED bits; computer keys as notes (the kit's ComputerKeyboard) or as the panel's 13 keys and arrows.
Evidence: crates/skillet/tests/leds.rs (4 tests: octave in red, record/edit page green and flags, gate/ratchet bars for 1 s, chase and tempo light red/green/yellow, STEP mode's lit steps); web/tests/skillet-page.spec.ts (4 tests: lights placed, SHIFT + REC then keys record with the step lights following, MIDI clock moves them and the tempo light turns green, program change 3 loads pattern 3). Building the page found an engine bug: a host restoring CLOCK DIVISION or SWING INTERVAL marked the arrows as a combination, so the first lone arrow after Start audio did nothing (kb_mode restoring_the_division_knobs_does_not_eat_the_next_arrow).
Choice and reason: the engine owns the lights, since they follow editor and sequencer state the page cannot see, as three LED-bits indicators plus step and running. Computer keys press the panel's keys, because on the original the 13 keys are also the step and page buttons; playing notes and recording then work the same from the panel, the computer and MIDI. Details the manual leaves open are SPEC §5 row 47 (UNVERIFIED). The playable rack module needs per-instance instrument definitions in the kit (one global today): task S5.1a.

## D-108 Skillet's circled gate inputs (S4.5, 2026-12-13)
Options considered: circle every input that takes a clock or gate (GATE, TEMPO, RUN/STOP, RESET, HOLD), or only those SPEC §2 describes as gate inputs. [SM p.47] says only "patch points with circles around them are Gate inputs".
Evidence: SPEC §2's jack table: GATE 0..+5 V, RUN/STOP, RESET and HOLD "gate, min about +3.2 V"; TEMPO −5..+5 V CV in its first mode. web/tests/skillet-bay.spec.ts (8 tests in Chromium and WebKit).
Choice and reason: GATE, RUN/STOP, RESET and HOLD get the controls.json jack flag `gate` (kit schema, gen_patch, JackDef), drawn as a ring with box-shadow so the grid does not move. TEMPO stays uncircled: it is a CV input in one of its four modes.

## D-109 Envelope options in a sibling dsp::ad_env (C0.4, 2026-12-13)
Options considered: flags inside dsp::decay_env (one type, a branch per sample on Kettle's path) or a sibling dsp::ad_env sharing its constants and RC segments.
Evidence: ad_env unit tests (6): no options = decay_env at velocity 1 within 1e-6; attack 10 ms and decay 100 ms to their definitions; lockout ignores edges during the attack only; gate hold holds the peak and decays from the release; a gate that ends during the attack finishes it, then decays with no hold; held rises from mid-decay, ignores triggers and gates, and hands over to a gate still high. decay_env is untouched, so Kettle is bit-identical by construction.
Choice and reason: a sibling. Kettle's code and goldens stay as they are, and the hold, lockout and held corner cases live in one small type. Which instrument uses which option, and Colander's firmware 1.1.0 corners (SPEC §5 row 16), are settled in C1/C2.6.

## D-110 kit::clockdiv counting and divisor changes (C0.5, 2026-12-13)
Options considered: dividers firing at the end of their count (pulse n−1) or on the downbeat (pulse 0); a new divisor at once (count kept) or at the next fire.
Evidence: clockdiv unit tests (6): /2 and /3 under OR on pulses 0, 2, 3, 4, 6, under XOR on 2, 3, 4; /1../16 fire on multiples of n; reset returns to the downbeat; /2 /3 /5 /7 repeat after 210 pulses; no assigned divider never advances.
Choice and reason: the downbeat, since the task's acceptance and Colander's SPEC §5 row 21 ("every generator fires on the first pulse") both read that way. A divisor change keeps the count, so turning a RHYTHM knob does not reset the pattern. Whether the hardware does the same is Colander's SPEC row 21/22 matter, settled in C1.

## D-111 Colander pitch, subs, PWM, quantizer and tolerances: provisional values (C1.1, C1.2, 2026-12-13)
Options considered: per row of spec/colander/SPEC.md §5 (1–10, 30, 31), the value below against leaving the row open until a recording exists. No recording or schematic of the original is available (sources.md: CM, CS, CB, CD, CF only), so every row adopts a provisional value that follows the manual's stated ranges and the kit's existing models; each stays UNVERIFIED and is revisited if a measurement appears.
Evidence: nothing measured; each row cites the manual's range or the review it rests on, and the kit model it reuses.
Choice and reason, row by row:
- 1 VCO FREQ: linear in octaves, 0.4 oct per panel unit, C4 262 Hz to C8 4186 Hz continuous [CM p.17–18]. A 1 V/oct-style pot is what a four-octave span over one knob implies; the stepped tuning [CB] heard is not modelled (no measure of its step).
- 2 waveforms: saw and pulse ±5 V, square 50 % at 0 V PWM; the outputs are 10 V p-p [CM p.31].
- 3 internal PWM: as if SUB 1's ±5 V saw were patched into the PWM jack (1..99 %), since the normal is that saw [CM p.18] and the jack's range is −5..+5 V for 1..99 % [CM p.31].
- 4 VCO 2 PWM normal: VCO 2's SUB 1 saw, from the detailed text [CM p.19] over the table's "sawtooth 2" [CM p.32], by symmetry with VCO 1.
- 5 pitch ceiling: knob + sequencer + MIDI + fine tune clamped at 10 kHz before the CV input sums [CM p.27].
- 6 new sub divisor: at the end of the current sub cycle (the divider's reload), as a divide-by-N counter [CD] loads N there.
- 7 SUB input: 1.6 integer steps per volt, positive = smaller divisor (higher, like CW), nearest integer, clamped 1..16. 16 steps over the 10 V range match the CCs' 16 equal bands [CM p.42].
- 8 sequencer step on a SUB: the step voltage (±SEQ OCT volts) added at the SUB input's scaling, the same path a patched step CV would take.
- 9 scales: 12-ET semitones; 8-ET major 0 2 4 5 7 9 11 12; 8-JI the [CM p.16] ratios; 12-JI 1, 16/15, 9/8, 6/5, 5/4, 4/3, 45/32, 3/2, 8/5, 5/3, 9/5, 15/8 (a common 5-limit chromatic set extending [CM p.16]); root C.
- 10 quantized: knob + step + MIDI transpose to the nearest degree; not the CV inputs or fine tune; SEQ outputs quantize the step alone (0 V = C). The manual names the knob and STEP knobs [CM p.17][CM p.25] and the SEQ jacks [CM p.20], never the CV inputs.
- 30 tolerances: none at slop 0; drift and offsets only behind the kit's slop setting, later [CM p.44].
- 31 STEP knob taper: linear in volts across the SEQ OCT span, centre 0 [CM p.25][CM p.27].
QUANTIZE, SEQ OCT, EG, ASSIGN and the rhythm SEQ buttons are stored with a program (ours; the original has no memory [CB]): a program then sounds as saved. QUANTIZE and SEQ OCT keep their long-press functions as live states (`hold`). Test: tests/python/test_c1_controls.py.

## D-112 Colander mixer, filter, envelopes, VCA, output, clock, rhythm, triggers and MIDI: provisional values (C1.1, C1.3, 2026-12-13)
Options considered: as D-111, for SPEC §5 rows 11–29; the kit's Kettle models where the circuits are alike, the manual's ranges otherwise.
Evidence: nothing measured; each row cites the manual's range or the review it rests on, and the kit model it reuses.
Choice and reason, row by row:
- 11 mixer: linear gain 0..1 per source, tanh limit 9 V on the sum (the Kettle mixer); [CM p.20][CS] describe warm distortion near maximum, clean at moderate levels.
- 12 CUTOFF: exponential 20 Hz..20 kHz [CM p.22]; exponential because the CUTOFF input is 1 V/oct [CM p.33], so equal knob travel is equal octaves.
- 13 resonance: self-oscillation from 0.7 of the travel (about 2 o'clock [CS]); drive scale 10 V; no bass compensation, since bass drops with resonance [CB].
- 14 VCF EG AMT: ±8 octaves at the ends (the 8 V EG at 1 V/oct [CM p.34]).
- 15 envelope curves: RC segments; attack 0 to peak, decay to 10 % (the kit's definition, D-109); exponential tapers over 1 ms..10 s and 5 ms..10 s [CM p.23–24].
- 16 attack lockout: an edge during the attack is ignored; a gate that ends during the attack decays when the attack ends (dsp::ad_env, D-109) [CM p.23][CS].
- 17 VCA: linear; gain = VCA EG (0..8 V) + VCA input, clamped 0..8 V = 0..1; VOLUME a linear gain after it [CM p.23][CM p.55].
- 18 output: VCA jack ±5 V at full [CM p.31]; line out 0.1 full scale per volt, soft limit above 0.9 (the Kettle output stage).
- 19 TEMPO: exponential 0.333..50 Hz [CM p.24]; a 150:1 range on one knob is only usable with equal ratios per turn.
- 20 RHYTHM inputs: as row 7, 1.6 steps per volt, positive = smaller divisor.
- 21 phase after RESET or PLAY: every generator fires on the first pulse, which plays step 1 without advancing (kit::clockdiv's downbeat, D-110) [CM p.10].
- 22 coincident pulses: one advance per base pulse under OR; XOR = exactly one assigned generator fires [CM p.43] (kit::clockdiv Merge).
- 23 CLOCK and SEQ CLK widths: high for half a base-clock period, at most 10 ms: a square clock at slow tempos (as a divider output gives), capped so fast clocks at 50 Hz still have a low half and short enough for any trigger input.
- 24 TRIGGER out: every EG trigger (steps with EG on, TRIGGER button and jack), per the text [CM p.28][CM p.36] over the drawing [CM p.55].
- 25 input thresholds: rising above 2.5 V, re-armed below 1 V (kit::gate).
- 26 MIDI START/STOP/CONTINUE: START = RESET + PLAY with the first tick as the downbeat; STOP stops; CONTINUE plays on; ignored with transport off [CM p.43].
- 27 MIDI notes while stopped: both VCOs, offset from C4, gate the EGs for the note's length; last-note priority; velocity ignored [CM p.41][CM p.23].
- 28 MIDI transpose while running: the note's offset from C4 added to both VCOs before the quantizer [CF].
- 29 VCO frequency CC: 8192 adds 0; 0 and 16383 add −2.5 and +2.5 octaves [CM p.41].

## D-113 Pattern memory outside programs: kit `memory` blocks, localStorage, a memory file (S5.2, 2026-12-13)
Options considered: the 64 locations inside every program (as the format did since S3.8: 8 × 1824 values per program, and loading a program overwrote the whole memory), or the memory as the instrument's own state beside the programs, as on the original, where the memory is in the unit and a patch is the panel.
Evidence: crates/render patch.rs memory_blocks_are_not_part_of_patches, tests/python test_j5 test_memory_blocks_are_not_part_of_patches, skillet memory_panel the_memory_indicator_counts_saves_only; web/tests/skillet-memory.spec.ts (3 tests): a save to bank 2 pattern 5 survives a reload and selects back with the same steps; export/import of the whole memory; four kinds of bad file refused with nothing changed; a program carries only `pattern` (with its timing: division, swing) and loading one sends it to the engine.
Choice and reason: beside the programs. A data block flagged `memory` (kit schema, Rust DataBlock, TS, Python) is set and read through the same engine interface but is not part of patches; a file with one is refused as an unknown block. The page keeps memory blocks in localStorage, writes them when the engine's `memory` indicator (saves so far) changes, sends them at Start audio, and exports/imports them as `<id>-memory` version 1 from Settings. The active pattern stays a program block, read from the engine twice a second so programs see edits. Skillet's page had not registered its data blocks at all; it does now.

## D-114 Skillet factory bank: the manual's patch sheets re-created, levelled by VOLUME (S5.4, 2026-12-13)
Options considered: the sheets' knob positions exactly (four programs then sit 8–17 LU under the bank's median: their short decays click under the provisional EG law of D-083), or the sheets with the smallest changes that make them sound, each change stated in the program's notes.
Evidence: reports/presets-skillet.json: median −29.5 LUFS, every program within ±2.4 LU, peaks 0.09–0.35; tests/python/test_s54_presets.py.
Choice and reason: the sheets, re-read from the drawings to about a quarter of a dial unit, with decays lengthened in four, cutoff or filter envelope raised in two and one tempo taken off the minimum ("ours" in the notes), and VOLUME set per program to level the bank (`level_note`). Every program carries an 8-step pattern of our own, since the sheets show no sequence; the HP feedback sheet is kept although it cannot ring until S4.4a.

## D-115 Colander EGs: a gate rising in a trigger's attack holds the peak (C2.6, 2026-12-13)
Options considered: with the attack lockout and the gate hold both on, a gate that rises during an attack started by a trigger either (a) is ignored entirely, so the envelope decays from the peak as the trigger alone would, or (b) is ignored as an edge (no restart) while its level still counts, so the envelope holds the peak from the attack's end while the gate stays high.
Evidence: the manual says only that an EG in its attack does not restart on a new trigger or gate and that a gate holds at maximum while it lasts [CM p.23][CS]; nothing covers the overlap. dsp::ad_env does (b) (the gate's level is stored even when its edge is locked out); tests: ad_env a_gate_rising_in_a_triggers_attack_is_no_edge_but_holds_the_peak, colander tests/env.rs.
Choice and reason: (b), provisional (SPEC §5 row 16, UNVERIFIED). A gate that is high when the attack ends is a gate in progress, and "holds at maximum while the gate lasts" then applies; (a) would make the result depend on which of two near-simultaneous edges came first. Raised by the C0 verifier.

## D-116 Whisk voice: oscillators, ring, noise, mixer, wavefolder, filter, VCAs, BLEND, envelopes, trigger mix and output: provisional values (W1.1, 2026-12-13)
Options considered: for each of SPEC §5 rows 1–21, the value drafted in the SPEC, the kit's existing model where the circuit is alike (Kettle's decay envelope, linear VCA, output stage), and an alternative where a manual fact rules the draft out (rows 9, 10) or a review points elsewhere (rows 6, 14).
Evidence: no measurement of the original. Each row meets the manual facts listed with it. Rows 9 and 10 were computed on a 5 V, 100 Hz sine (THD to the 19th harmonic, Hann window): the draft's tanh with a 5 V limit gives 6.7 % THD and −1.8 dB at noon, against the manual's "clean and undistorted" sine at noon [WM p.20]; soft_limit per channel (knee 5 V, limit 6 V) then at the sum (knee 4.8 V, limit 5 V) gives 0.31 % and −0.014 dB, and 7 % / 23 % / 35 % at gains 1.2 / 2 / 4. A sine folder y = A·sin(g·x/A) at FOLD 0 gives 1.06 % at A = 10 V and 0.73 % at A = 12 V.
Choice and reason, row by row:
- 1 VCO FREQUENCY: exponential 20 Hz..5 kHz (7.97 octaves), 316 Hz at noon [WM p.12, p.25]; exponential because the pitch sum is 1 V/oct [WM p.39].
- 2 MOD VCO FREQUENCY: exponential 0.05 Hz..1.3 kHz (14.7 octaves) [WM p.12, p.26]; 0.05 Hz (20 s) is an LFO rate [WR] and a range "much lower and wider" than the VCO's [WM p.17].
- 3 M VCO SYNC: while the gate is high the triangle is held at 0 V, rising, so it restarts from 0 V upward on the falling gate; high at ≥ 2.5 V, low at ≤ 1 V (Kettle's thresholds on a 0..5 V input) [WM p.39].
- 4 EG1 AMT at both VCOs: linear attenuverter, 0 at noon, ±1 V/V at the ends, so the 8 V EG1 moves the pitch ±8 octaves [WM p.25, p.26].
- 5 SEQ AMT below QTZ: linear 0..1 V/V; exactly 1 at full travel, where the VCO follows the quantized sequence [WM p.25].
- 6 thru-zero FM: linear knob, peak deviation 0..5 × the carrier frequency, the MOD VCO at ±5 V giving the full deviation. Above 1 the instantaneous frequency passes through zero and the phase runs backward (thru-zero), and the mean frequency stays at the carrier [WM p.19, p.26]. 5 rather than the drafted 8: deep enough to go far through zero, and the sidebands stay inside what 4x oversampling band-limits at a 5 kHz carrier (W2.1: aliases below −119 dBFS).
- 7 ring modulator: the ideal product a·b/5 V (two ±5 V inputs give ±5 V), soft_limit knee 4.8 V, limit 5 V; the carriers cancel [WM p.19, p.27].
- 8 NOISE TONE: a spectral tilt from −6 dB/oct (CCW) through white (noon) to +3 dB/oct (CW), linear in dB/oct over each half of the knob, the output normalized to 2.5 V RMS (10 Vpp-ish peaks at ±5 V, clamped) [WM p.19, p.28, p.40].
- 9 mixer: per-channel gain 0 / 1 / 4 at CCW / noon / CW on a square law, gain = 4·(k/10)² over the whole knob (W1.3: the draft's 4^((k−5)/5) above noon differs by at most +1.0 dB, at k = 10/ln 4 ≈ 7.2 (+0.9 dB at 3 o'clock), and the square law is one kit curve; (k/5)² below noon is the same); each channel soft_limit(knee 5 V, limit 6 V), the sum soft_limit(knee 4.8 V, limit 5 V). A 5 V sine is clean at noon (0.31 % THD) and saturates above it [WM p.19, p.20, pp.27–28][WS]; the output stays within ±5 V [WM p.41]; it clips, never folds [WM p.29].
- 10 wavefolder: y = A·sin(g·(x + bias)/A) with A = 12 V and g = 32^(fold/10), fold = FOLD knob + fold CV clamped to 0..10. Smooth at every point, no breakpoints [WM p.28]; at FOLD 0 a 5 V sine is clean (0.73 % THD) [WM p.29]; at full a 5 V input reaches g·x/A = 32·5/12 = 13.3 rad, four turning points of the sine per quarter cycle of the input. The folder's output is then bent into ±5 V (W2.7a, D-127). ADAA and oversampling in the implementation.
- 11 BIAS: ±2.5 V added to the folder input at the knob ends, linear, 0 at noon; the manual's ±1 V figure lies inside it [WM p.21, p.29].
- 12 fold CV: 1 V = 1 FOLD knob unit; EG1/CV AMT and SEQ1 AMT (fold) are linear attenuverters ±1 V/V [WM p.29, p.30, p.41].
- 13 VCF CUTOFF: exponential 20 Hz..20 kHz [WM p.31]; CV 1 V/oct, positive raises [WM p.42]; EG1/CV AMT ±1 V/V (±8 octaves of EG1).
- 14 VCF: linear TPT state-variable filter (2-pole, 12 dB/oct [WS]) with tanh on the integrator inputs at 5 V; Q 0.5..12 on an exponential knob, a +21.6 dB LP peak at the top, which rings long but always decays: "near self-oscillation" [WM p.31] and "possibly too restrained" [WS] rule out self-oscillation and a much higher Q. LP DC gain does not depend on Q [WM p.22, p.31][WS].
- 15 FILTER MODE: BP normalized to unity gain at its peak (k·band); a linear crossfade LP → BP [WM p.23, p.31].
- 16 VCAs: linear; 8 V = unity, 0 V = off, clamped to 0..8 V [WM p.24, p.41, p.42] (the kit's linear VCA).
- 17 BLEND: a linear crossfade; the jack adds 0.1 of the travel per volt, so ±5 V moves the knob's noon to either end; the sum is clamped to the travel [WM p.12, p.32, p.40].
- 18 U MIX 1 LVL: linear gain 0..1; U MIX 2 at unity [WM p.32, p.43].
- 19 envelopes: RC decay (the kit's decay envelope) with zero attack; decay time (peak to 10 %) 10 ms..6 s on an exponential knob [WM p.34][WS]; a trigger jumps to the peak from any level.
- 20 EG TRIG MIX: linear crossfade, SEQ1 velocity 1−m and SEQ2 velocity m (m = knob/10); coincident triggers add, limited to 1 [WM p.18][WS]; velocity scales the peak only; the TRIGGER button, the TRIGGER and EG2 TRIG jacks and MIDI notes have velocity 1 [WM p.45, p.47].
- 21 output: 0.1 full scale per volt (the VCA jack's ±5 V reaches ±0.5 before VOLUME's headroom), DC-blocked at 5 Hz, soft limit above 0.9 (the Kettle output stage) [WM p.32, p.40].
- Implementation (W2.1): the MOD VCO's triangle keeps row 3's 0 V reset with its own polyBLAMP corners and polyBLEP hold edges, not the kit's band-limited core, which resets at a peak. Band-limiting it matters beyond its audio use: the FM index multiplies its aliases. With a direct triangle at 4x a 5 kHz carrier at index 5 shows −54.6 dBFS aliases (−59.0 at 8x), against −119.2 dBFS (1:1) and −128.2 dBFS (2:1) with the corrections. Both oscillators run at 4x.

## D-117 Whisk sequencers, clock and MIDI: provisional values (W1.2, 2026-12-13)
Options considered: for each of SPEC §5 rows 22–36, the value drafted in the SPEC, the kit's existing behaviour where it applies (kit::gate thresholds, clock pulses, seeded streams), and the readings of the manual's text that differ.
Evidence: no measurement of the original. Row 30 computed: on a 300° knob, 9 o'clock is 0.2 of the travel; gain t^1.5 gives 0.089 there (±0.45 V of the ±5 V store, 0.9 octave) and t^1.43 exactly 0.1.
Choice and reason, row by row:
- 22 gate inputs (0..+10 V): high at ≥ 2.5 V, re-armed at ≤ 1.0 V (kit::gate, as Kettle and Colander) [WM pp.43–45].
- 23 TEMPO: exponential 0.5..40 steps/s (30..2400 steps/min): slow enough for drones, fast enough for audio-rate-like stutters; equal ratios per turn on one knob.
- 24 CLOCK and TRIG outputs: 5 ms pulses at +5 V [WM p.45], shortened to half a period when the clock is faster than 100 Hz, so a pulse always has a low half.
- 25 random voltages: uniform on −5..+5 V, continuous (f32), from the instrument's seeded stream [WM p.11, p.15, p.36].
- 26 CORRUPT: piecewise linear through the manual's points, k = 0..10: value change p = 0.05·k below noon, 0.25 + 0.05·(k−5) above; bit flip p = 0 below noon, 0.1·(k−5) above [WM p.11, p.16, p.36].
- 27 order within a clock: the play head advances and reads (CV, TRIG), then the write head flips or corrupts; with the heads together the change is heard on the next pass [WM p.11, p.58].
- 28 BIT FLIP: a press flips the write-head bit at once, running or stopped [WM p.13, p.35]; while the button is held or the jack is high, one flip per clock at the write head, sampled on the clock edge [WM p.15, pp.43–44].
- 29 SEQ CV on an off bit: holds the last on bit's value (a sample-and-hold read of on bits only), so an off bit is a rest, not a jump [WM p.11].
- 30 CV RANGE: gain t^1.5 (t = knob/10): 0 at CCW, ~0.09 at 9 o'clock (an octave or so), 1 at CW (the full ±5 V, 10 octaves) [WM p.14, p.15].
- 31 scale note sets: Diminished 6th 0 2 4 5 7 8 9 11; Hirajoshi 0 2 3 7 8; Hang Drum 0 2 3 5 7 8 10 over a root a 5th below (the common D-minor-pan layout, a 5th-below ding); Quads 0 3 6 9; a value halfway between two notes goes to the lower [WM p.16, p.38].
- 32 unipolar CV out: v_out = (v + 5 V)/2, so the bipolar ±5 V span maps onto 0..+5 V with the order kept [WM p.46].
- 33 chained length: SEQ1's LENGTH + SEQ2's LENGTH; the chained sequence plays SEQ1's bits then SEQ2's [WM p.18, p.35].
- 34 BUFFER: saves the voltages with the bits (a reload "instantly" restores the pattern [WM p.17]); BUFFER + RESET clears to mode 1 (Unquantized), all bits off and both write-head offsets 0 [WM p.13, p.37].
- 35 MIDI clock division: 16 entries of MIDI ticks per step, 96, 72, 48, 36, 32, 24, 18, 16, 12, 9, 8, 6, 4, 3, 2, 1 (whole notes to 24 steps per beat, straight and dotted/triplet values); default 6 (16ths) [WM p.37, p.47].
- 36 MIDI Note On: note 60 = no transpose; the semitone offset is added to the scale's root before quantizing, so SEQ CV outs carry it; ignored in mode 1 (Unquantized) [WM p.47][WS].

## D-118 Colander transport: PLAY's first pulse, MIDI clock presence, RESET held with NEXT, clock widths outside (C3.1–C3.4, 2026-12-13)
Options considered: for SPEC §5 rows 32–35, which the manual leaves open: (32) PLAY waits for the free-running clock's next pulse, or restarts it with a pulse at once; (33) MIDI clock present until STOP, or until ticks stop for a time; (34) while RESET is held, pulses do nothing, or replay the current step; NEXT plays its step or not; (35) a fixed width, or half the measured interval.
Evidence: crates/colander/tests/transport.rs (14 tests): TEMPO pulses on the grid within 1 sample at 20 and 3000 BPM, the first at PLAY; the CLOCK input's edges and then a 6-tick MIDI pulse take over and the input returns 0.5 s after the ticks stop; RESET held replays step 1 with an EG trigger per pulse and NEXT moves on with a trigger; /2 /3 /5 /7 repeat after exactly 210 pulses.
Choice and reason, row by row (provisional, UNVERIFIED in SPEC §5):
- 32 PLAY restarts TEMPO with a pulse at once: at 20 BPM the free-running clock could keep a pressed PLAY silent for up to 3 s. An outside clock or MIDI keeps its own grid, so PLAY waits for its next edge.
- 33 MIDI clock counts as present while a tick came within 0.5 s, or two tick periods of a slower clock (Skillet's timeout): a lost clock falls back to the CLOCK input or TEMPO without a STOP.
- 34 RESET held keeps the sequencers where they are and replays the current step on every pulse, so "the rhythm generators keep triggering the EGs" [CM p.28]; NEXT moves both on and plays the new step (it "retriggers the EGs while RESET is held" [CM p.28][CS]); the release changes nothing, the next pulse moves on.
- 35 the CLOCK and SEQ CLK pulses with an outside clock use the last interval between base pulses in row 23's rule (half a period, at most 10 ms).

## D-119 Colander MIDI: CC 91 bands, a latched running transpose, CCs that move the knobs, the settings (C3.5, 2026-12-13)
Options considered: CC 91's values (two-value switch, three bands, values 0/1/2); a running transpose that ends with the key or stays; a CC that replaces the knob as a separate override or by setting the knob's control.
Evidence: crates/colander/tests/midi.rs (7 tests): CC 103..106 give /16 at 0..7 and /1 at 120..127; CC 4/36 and 12/44 add ±2.5 octaves at 0 and 16383; the EG time CCs set the knobs and a knob move overrides them; START plays on the first tick and every 6th tick steps; STOP/CONTINUE/START; the transport setting off ignores them.
Choice and reason:
- 36 CC 91: three equal bands in the order the firmware notes name them (low, high, last) [CF]; UNVERIFIED.
- 37 while running, a note sets the transpose and the release keeps it, so a sequence stays in the last key played; UNVERIFIED.
- A sub, EG-time CC sets that knob's control (the panel shows it; moving the knob overrides it, as stated [CM pp.41–43]); the VCO frequency CCs are an offset added to the knob, kept outside the patch.
- Settings: rhythm logic (CC 113 too), note priority (CC 91 too), MIDI transport on/off (SysEx on the original [CM p.43]), with MIDI channel and fine tune.
- Gates across PLAY (C3.6 verifier): a key held when PLAY starts keeps its gate until released; a key pressed while running only transposes, and still gates nothing after STOP until the next key. Provisional; UNVERIFIED.

Rack slots (C5.5): a Colander in the rack runs at these defaults; its settings live on the Colander page only.
## D-120 Colander above a 100 kHz host rate: an 8th-order Butterworth low-pass at 24 kHz on the 1x output (C2.10, 2026-12-13)
Options considered: run the voice at 2x above 100 kHz (twice the voice cost at rates where only the halfband's cut matters); a low-pass on the 1x output (kit `dsp::butter`, 4 biquads per host sample).
Evidence: a resonant VCF-EG chirp (the loudest case of 150 random resonant patches) peaked +11.3 dB higher at 100,001 Hz than at 50,001 Hz; with the low-pass, +0.00 / +0.69 / +0.46 dB on three such chirps (crates/colander/tests/high_rate.rs), and at 192 kHz 0.051 against 0.25 at 96 kHz, whose halfband passes up to about 43 kHz.
Choice and reason: the low-pass. Both voices then run at about 100 kHz with ultrasonics removed; −0.23 dB at 20 kHz.
Skillet (S5.1b) had the same gap (+10.5 dB, a self-oscillating open filter) and takes the same low-pass: +0.01..+0.98 dB on five chirps.

## D-121 Instrument definitions per kit component, for a rack of different instruments (S5.1a, 2026-12-13)
Options considered: swap the page-global instrument around each call (breaks for event handlers that run later); one rack page per instrument kind; an explicit definition per component, defaulting to the page-global one.
Evidence: web/tests/rack.spec.ts and rack-audio.spec.ts: Skillet beside Kettle lists its own factory programs, keeps its own cables and sounds from MIDI; the Kettle, Fivefold and Skillet page specs pass unchanged.
Choice and reason: the explicit definition (ProgramStore, MemoryStore, Panel, the patch functions, the engine's wasm URL), with the global as the default, so single-instrument pages need no change.

## D-122 Colander oscillator jacks soft-limited to ±5.2 V (C4.1a, 2026-12-13)
Options considered: leave the band-limited waves' overshoot at the jacks; a hard clamp (a corner on every edge); a soft limit at the jacks only.
Evidence: unlimited, the six oscillator jacks reached 11.0 V over a 60-patch fuzz (sub pulses with the duty near 1 % / 99 %, high pitch); with soft_limit(knee 4.8 V, limit 5.2 V) the worst is 5.200 V and a ±5 V wave passes (crates/colander/tests/jacks.rs). The PWM duty at the jack still reads 1.0 / 50.1 / 99.0 % at −5 / 0 / +5 V.
Choice and reason: the soft limit at the jacks, so a patched destination sees the SPEC's 10 Vpp; the voice mix keeps the unlimited waves (its sound is unchanged).

## D-123 The seed setting: hex in the page's settings, applied when the engine is created (W0.6, 2026-12-13)
Options considered: reseed a running engine through a setting (every instrument's set_settings would need a reseed path, and a reseed mid-note jumps phases); a seed in each program (loading a program would change unrelated random streams, against the Whisk plan); the seed in the page's settings, passed when the engine is created.
Evidence: colander-page.spec: two offline renders with seed 5eedf1e5 are sample-identical, seed 123456789abcdef0 differs; colander-seed.spec: New seed, reload, Reset.
Choice and reason: the page's settings, as 1–16 hex digits (default 5eedf1e5, the host's, so a page that adopts it sounds as before), sent at creation; a changed seed applies when audio next starts. kit/ui/seed.ts gives the field, New seed (crypto.getRandomValues, stored) and the cleaning; SettingsForm gains `wire` for its button. Colander adopts it first; Whisk will.
Amended W0.8 (2026-12-13): the page creates its engine once, when it first starts audio (AudioRuntime.start later only resumes), so the hint says a new seed applies when audio starts and, with audio on, after a reload; re-creating a running engine was rejected (the panel, cables and data would have to be re-sent mid-performance for a rarely changed setting). A typed seed that is not hex keeps the last valid one; kit/audio/synth.ts takes its default from SEED_DEFAULT; New seed sits beside the field's label, outside it; the worklet's debug hook reports the seed it created the engine with (colander-page.spec: none stored → 5eedf1e5, 123456789abcdef0, 0000beef → beef).

## D-124 Skillet's step view edits the active pattern block directly (S5.3, 2026-12-13)
Options considered: drive the panel's step-edit functions from the grid (SHIFT combinations per field: slow, and ratchet/glide need several presses); new engine actions per field; edit the `pattern` data block on the page and send it whole with setData.
Evidence: skillet-page.spec: selecting G4, accent and ratchet 3 on step 2 gives values 11..17 = [1.583, 0, 1, 0, 0, 2, 1]; an engine-side end and rest show in the grid after the 500 ms poll.
Choice and reason: the data block, through the page's existing pattern poll: no engine change, one write per edit, and the grid shows exactly what a program saves. An edit marks its step edited (the set-end fill rule). Behind Extended features (the original has no step view); the kit's ExtendedToggle gains a hint text option.

## D-125 Colander's MIDI IN light follows the page's MIDI input, any channel (C4.2a, 2026-12-13)
Options considered: the engine's flash on every note, CC and real-time byte (computer keys reach the same note path, so typing lit it; only the selected channel arrives); a flag on notes from MIDI; a light driven by the page from the raw MIDI input.
Choice and reason: the page lights the socket for 60 ms on every incoming message, any channel, through the kit MidiInput's new `onActivity` (the SPEC: "an LED shows MIDI data" [CM p.36]); the engine's `midi` indicator, used by the rack slot, flashes only on CCs and real-time bytes. colander-page.spec: a computer key leaves it dark, a note on channel 5 lights it.
C5.5: the rack slot lights its socket the same way, on any MIDI data the rack passes to the slot (a slot set to off receives none).

## D-126 Whisk engine before the sequencers: notes trigger while stopped, a 20 kHz pitch ceiling, OMNI by default (W2.6, 2026-12-13)
Options considered: notes ignored until the sequencers exist (W3), or triggering at once; the oscillators unbounded, bounded at a fraction of the oversampled rate, or at a fixed frequency; MIDI channel 1 or OMNI by default.
Evidence: tests in crates/whisk/tests/engine.rs (the initialized panel plus TRIGGER: 316 Hz within 0.5 %, fundamental > 98 %, down by 98 % after 150 ms; each ORDER routing told apart at both BLEND ends with margins of 50 dB and 1000:1); parity 0.0 at 48 and 96 kHz; fuzz 1,000 cases, 0 failures; WASM 89 kB, RTF 36 in Node.
Choice and reason: a MIDI Note On triggers both envelopes at velocity 1 while RUN is off, as SPEC §4 says for stopped sequencers [WM p.47]; with RUN on it does nothing until W3 adds the transpose. Both oscillators stop at 20 kHz, a model bound rather than a hardware fact: EG1 at full amount can push the VCO 8 octaves over its 5 kHz knob end, and above 20 kHz nothing audible is lost while aliasing would grow; it is the same at every sample rate, so renders match across rates. The MIDI channel setting defaults to OMNI, as the original [WM p.47]. Until W3 and W4 the SEQ CVs read 0 V, M VCO SYNC is low and cables are stored only.
Amended W2.8a (2026-12-13): the ceiling is min(20 kHz, 0.45 × the oversampled rate), so below an 11 kHz host rate it stays under the voice's Nyquist (8 kHz host: 4x at 32 kHz, ceiling 14.4 kHz); from 44.1 kHz up it is 20 kHz as before, so renders at the supported rates are unchanged.

## D-127 Whisk's VCW output bent into the VCA jack's ±5 V (W2.7a, 2026-12-13)
Options considered: (A) D-116 row 10 as it was, the folder's output up to A = 12 V; (B) a soft limit after the folder, knee 4.8 V towards 5 V (the mixer's sum stage); (B2) the same at 5 V towards 6 V; (C) a gain of 5/12 after the folder; (D) A = 5 V.
Evidence: a 5 V, 100 Hz sine through the folder at FOLD 0 / 2.5 / 5 / 7.5 / 10 (THD to the 19th harmonic at FOLD 0; RMS and peak): (A) 0.73 %, 3.46 / 7.43 / 9.55 / 9.02 / 7.99 V RMS, peaks 4.9 to 12 V, a +8.8 dB swing; (B) 0.73 %, 3.46 / 4.51 / 4.80 / 4.72 / 4.49 V RMS, peaks ≤ 5 V, +2.8 dB; (B2) 0.73 %, peaks 6 V; (C) 0.73 % but 1.44 V RMS at FOLD 0, the clean VCW path 7.6 dB below the VCF path; (D) 4.45 % THD at FOLD 0, against the clean sine there [WM p.29]. Engine: the VCW path at the VCA jack reads 4.73 V at FOLD 0 and 4.5..5.11 V at FOLD 2.5..10 (the stage stops at 5 V; the decimator's band-limiting overshoots a flattened top by 2 %); W2.7's worst case now peaks 0.61 full scale (was 1.000). Random patches still reach the output limit through the VCF path at high RESONANCE (Q 12, D-116 row 14), which W2.4 measured above 5 V; that is the filter's resonant peak, not this stage.
Choice and reason: (B). FOLD 0 is unchanged, the folded path stays inside the VCA jack's ±5 V (10 Vpp) [WM p.40] at every FOLD, and folding changes the tone with little change in level. It is the kit's soft limit, as at the mixer's sum. UNVERIFIED, as row 10.
Amended W2.8a (2026-12-13): the "0.61" was the worst case's first row (44.1 kHz, VCW→VCF); over 44.1/48/96 kHz and the three ORDERs it peaks 0.61..0.87 full scale at BLEND 0. The stage holds 5 V in the oversampled voice (a clean sine at FOLD 0..10: 4.83..5.09 V at the VCA jack); the jack reads more on broadband folded signals because the decimator band-limits a signal whose bent tops and fast folds have energy above the host's Nyquist: its peaks between the oversampled samples rise to 6.3..7.3 V in the worst case (6.0 V even at FOLD 0 with noise and FM), the true-peak-above-sample-peak effect any recording of a clipped analogue stage at the host rate shows. BIAS off centre adds the rest: a −1.8 V mean that the 5 Hz output coupling shifts into up to about 1.5 V more swing. Kept: a limit after the decimator would alias, the level the listener hears is that of the analogue stage band-limited, and every worst-case row stays below full scale before the output's bend (crates/whisk/tests/headroom.rs asserts it, the jack ≤ 7.5 V at BLEND 0 and the clean sine ≤ 5.15 V).

## D-128 Whisk bit sequencer details the manual leaves open: the first clock after RESET, rotate-back, LENGTH, CORRUPT's draws (W3.1, W3.2, 2026-12-13)
Options considered: after RESET or ADVANCE, the next clock moves the head first (bit 2 plays) or plays the bit shown; rotate-back counting every rotation ever made or those since the last LENGTH change; a shortened LENGTH leaving the play head outside it until it wraps, sending it to bit 1, or wrapping it (modulo); CORRUPT drawing only what an outcome needs, or a fixed set per write.
Evidence: crates/whisk/tests/seq.rs, 18 tests on the SPEC §2 statements with their pages; CORRUPT over 100,000 writes: value change 0.25 ± 0.01 at noon and 0.50 ± 0.01 at full, flips 0 below noon and 0.50 ± 0.01 at full, 0.125 ± 0.01 at 9 o'clock; fully CCW 10,000 clocks leave bits and voltages unchanged.
Choice and reason: the next clock plays the bit shown, so RESET's "bit 1" [WM p.36] is the first bit heard and an ADVANCE while stopped lines up the bit the LEDs show. Rotate-back undoes the rotations since the last LENGTH change: the manual's "original positions" [WM p.15, p.37] have no meaning across a change of the rotating span. A shortened LENGTH wraps the play head into it (modulo), so it never plays outside the sequence. CORRUPT takes three draws per write (change, flip, new voltage) from a stream of its own, whatever the knob, so a render's later randomness does not depend on knob moves; a press of BIT FLIP draws its voltage from the row's own stream. One flip happens if BIT FLIP (held or jack) or CORRUPT asks, the OR before the XOR of the signal-flow drawing [WM p.58].

## D-129 Whisk CHAIN SEQ: one sequence of SEQ1's then SEQ2's bits, each head on its own clock, rows resume when unchained (W3.3, 2026-12-13)
Options considered: a chained head that writes with the CORRUPT and BIT FLIP of the row the step belongs to, or with its own sequencer's; on unchaining, both rows reset to bit 1, take the chained heads' positions, or resume the heads they had; a chained rotate-back over any history, or over the rotations at the current chained length.
Evidence: crates/whisk/tests/chain.rs, 9 tests: 16 steps of SEQ1's then SEQ2's bits; 5 + 3 lengths give 8 with SEQ2's bit 6 never played; the heads start together and keep their own clocks; BIT SHIFT 1 rotates across the rows with the voltages and back; BIT SHIFT 2 moves SEQ2's head and + RESET snaps it; the write offset crosses from SEQ1's bits into SEQ2's; a held flip over 16 clocks sets both rows; unchaining resumes the rows' heads; RESET and ADVANCE over the chain.
Choice and reason: each sequencer keeps its own clock and CV RANGE in a chain [WM p.18], so each head also keeps its own BIT FLIP and CORRUPT: the controls of the head that passes act, wherever the step lies. Unchaining resumes the heads the rows had, so switching CHAIN SEQ on and off is a performance move that leaves the separate loops in place; RESET still sends every head to bit 1. Rotate-back counts the rotations since the chained length last changed, as a row's does since its LENGTH changed (D-128).

## D-130 Whisk clock and trigger line: the TEMPO clock runs with RUN and clocks at once, the unipolar setting maps the CV jacks only, a TRIGGER cable replaces the button (W3.4, W3.5, 2026-12-13)
Options considered: the internal clock free-running while stopped (CLOCK out pulsing, steps waiting for RUN) or running only with RUN; RUN's first step at once or one period later; the unipolar setting on the SEQ CV jacks only or on the internal SEQ AMT sums as well; the TRIGGER button active with a TRIGGER cable, or part of the jack's normal.
Evidence: crates/whisk/tests/clock.rs, 10 tests: clocks within ±1 sample of the grid at 0.5 and 40 steps/s, the first with RUN; CLOCK pulses 240 samples (5 ms at 48 kHz) at 5 V, SEQ TRIG 60 samples on a 400 Hz external clock (half its period); SEQ2 follows a CLOCK 1 cable until CLOCK 2 is patched; EG TRIG MIX peaks 8 / 0 / 4 / 4 V and coincident triggers limited to 8 V; a patched EG2 TRIG leaves EG2 at 0 on the button and fires on its edge; a TRIGGER cable at 0 V silences the button; stopped, a 480 Hz CLOCK 1 cable moves nothing; VCO at QTZ within 0.014 cents of SEQ1's 1 V, −0.5 V and 0.25 V steps. crates/whisk/tests/qtz.rs, 9 tests. Parity case seq-corrupt-48k: max diff 0.0.
Choice and reason: RUN/STOP stops the sequencers [WM p.34] and the manual ties the CLOCK output to the clock that drives them [WM p.45], so the internal clock runs only with RUN; a stopped instrument leaves its clock jacks quiet and a follower patched from CLOCK stops with it. RUN fires the first clock at once, so a sequence starts on its first bit when RUN goes on (as RESET then RUN plays bit 1 at once). The unipolar setting is a CV-out setting [WM p.46]: it changes what other modules receive, while the internal SEQ AMT sums stay bipolar so a patch sounds the same either way. The manual's diagram sums the TRIGGER button with the trigger mix before the TRIGGER jack's normal [WM p.58], so a TRIGGER cable replaces both, as every other normal in the bay works. The clock pulses are timed per output frame on kit::stepseq; the voice runs oversampled from there.

## D-131 Whisk panel combos: held buttons act on release unless a combo used them; QTZ mode and MIDI division stop at their ends (W3.5a, 2026-12-13)
Options considered: BIT SHIFT and LENGTH acting on their press (a combo then also rotates or shortens before its second button comes), or on their release when no combo used them; the quantizer mode and MIDI division wrapping (16 → 1) or stopping at the ends.
Evidence: crates/whisk/tests/panel.rs, 9 engine tests: LENGTH ×2 → 6 and LENGTH + RESET → 8 with the heads kept; BIT SHIFT ×2 then BIT SHIFT + RESET back with one bit set; BIT SHIFT + ADVANCE → write offset 1 with no advance or rotation, + ADVANCE + RESET → 0; QTZ mode up/down from Major, stopping at modes 1 and 16; MIDI division 6 → 4 → 8 ticks; BIT FLIP press flips at once, held flips the next seven bits; RESET and ADVANCE alone (ADVANCE ignored while running); CHAIN SEQ with BIT SHIFT 2 offset and snap; BIT FLIP jack high for four clocks flips four bits; a RESET edge resets.
Choice and reason: a combo is a held button plus a press [WM p.37], so the held button cannot know it starts a combo until the second press comes; acting on release keeps each combo free of the single button's action, at the cost of LENGTH and BIT SHIFT answering on release. Stepping past the ends is refused rather than wrapped so a performer counting presses from either end lands where expected. "Up" moves to the next entry of D-117 row 35's table, fewer ticks per step (faster steps).

## D-132 Whisk BUFFER: empty until the first save, recall keeps the play heads, a clear empties the sequence and keeps the buffer (W3.6, 2026-12-13)
Options considered: a buffer that starts with the power-on pattern, or empty (a recall does nothing until a save); a recall that also resets the play heads, or one that leaves them; BUFFER + RESET clearing the buffer's memory too, or only the playing sequence.
Evidence: crates/whisk/tests/buffer.rs, 6 tests: save, then CORRUPT at full for 2 s and the chain, mode and a length changed by hand, then a tap restores bits, voltages, lengths, write offsets, chain and QTZ mode exactly (Snapshot equality); a tap with nothing saved changes nothing; a hold saves at 1 s and its release recalls nothing; BUFFER + RESET held 1 s clears to all bits off, offsets 0, mode 1 with the heads kept, and a tap then recalls the saved pattern; released after 0.5 s it does nothing; RESET IN recalls only in its recall setting. Allocation guard over save, recall, clear and RESET IN.
Choice and reason: the manual's BUFFER is a place to return to [WM p.17], so it holds only what was put there; an empty buffer recalled is no change rather than a jump to a pattern the player never saw. A recall swaps the pattern under running heads, which keeps the groove ("instantly" restores the pattern [WM p.17]); RESET is there to restart. The clear is the panel's way to start from nothing [WM p.13, p.37]; keeping the memory lets a player clear, build, and still return. The CHAIN SEQ switch follows a recalled chain status, since chain is part of what BUFFER keeps (SPEC §2).

## D-133 Whisk MIDI: START also makes MIDI the master clock, any message keeps it 5 s, TEMPO waits meanwhile; notes transpose always and trigger while stopped (W3.7, 2026-12-13)
Options considered: MIDI becoming the master on the first clock tick only, or on START too; the 5 s timeout counted from the last clock tick or from the last MIDI message of any kind; the TEMPO clock still pulsing CLOCK out under MIDI, or waiting; a note's transpose only while running, or always.
Evidence: crates/whisk/tests/midi.rs, 6 tests: for all 16 divisions the steps land on ticks 0, n, 2n, 3n after START (SEQ1 CV changes at exactly those frames); CLOCK out follows MIDI every 6 ticks and the TEMPO clock is silent until 5 s after the last message, a note 3 s in extending it, then resumes within one TEMPO period; a 100-sample CLOCK 1 cable drives SEQ1 while CLOCK out stays on MIDI; START, STOP, CONTINUE and Song Position 0 move and stop the heads as [WM p.47] says, other positions ignored; note 67 in Major moves F sharp's output from F to F sharp (root +7 semitones), mode 1 ignores it; a note triggers only while stopped. Parity case midi-clock-48k: max diff 0.0 (the Node runner now sorts events by time like the native CLI).
Choice and reason: [WM p.47] says any MIDI clock takes over and 5 s without a MIDI message gives it back, so the timer counts every message, as written. START is a MIDI transport message announcing a clock, so it makes MIDI the master at once: RUN set by START then waits for the downbeat tick instead of stepping on TEMPO first. While MIDI is the master the TEMPO clock is ignored (CLOCK carries "the MIDI clock if present" [WM p.45]). A note stores its transpose whether running or not, so a note played while stopped sets the key the next run starts in; mode 1 ignores it (D-117 row 36). The channel filter is the host's (kit web MIDI input), as for Colander. A clock's first pulse lasts 5 ms because its period is not known before its second tick.

## D-134 Whisk programs: sequencer and buffer data blocks relative to the power-on state; loading puts the heads on bit 1; bit lights in the kit's bits code (W3.8, 2026-12-13)
Options considered: one block or two (the playing state and the buffer); absolute values (an init patch with lengths 8 and mode 3 written out) or values relative to the power-on state, so a block's default 0 is that state; loading keeping the play heads or putting them on bit 1.
Evidence: crates/whisk/tests/state.rs, 8 tests: blocks `sequencer` (41) and `buffer` (39), all zero at power-on; a rich state (bits, voltages, lengths, offsets, rotations, chain with a chained rotation, mode, a saved buffer) round-trips exactly, rotate-back and recall then agree; loading puts the heads on bit 1; with CORRUPT 0 three seeds play identical SEQ CV, TRIG and EG jacks; with CORRUPT the same seed renders bit-identically and another seed differs; junk values (±99, NaN) load as a valid state; the light codes. tests/python/test_w3_state.py: --dump-patch writes the blocks back, a program sounds and renders identically twice, the init patch's empty pattern is silent. Parity case program-96k: max diff 0.0.
Choice and reason: two blocks match the two things a player keeps, what plays and what BUFFER holds. Values relative to the power-on state let the generic init patch (every block value 0) mean exactly that state, as Skillet's blocks do. Loading resets the heads and held CVs so a program plays the same whatever ran before. Each row's lights are one indicator in kit/ui/leds.ts's "bits" code: colour 1 an on bit, 2 a play head (either sequencer's, so a chain shows both heads), blink an offset write head; LENGTH, the mode and the MIDI division are numeric indicators, 1-based as the panel counts.

## D-135 Whisk patch bay: audio jacks at the voice's oversampled rate, U MIX bent at 5 V, the output ranges the fuzz measures (W4.1, 2026-12-13)
Options considered: the voice's jacks read and written once per output frame (a cable then carries a held, aliasing copy of the oversampled signal) or at the oversampled rate, as Skillet's; the VCA jack between frames holding the oversampled or the decimated value; the U MIX 1+2 output unbounded (two 5 V inputs sum to 10 V) or bent at 4.8 V towards 5 V as the mixer's sum; the SPEC §3 ranges asserted as they are or with the margins the fuzz measures.
Evidence: crates/whisk/tests/jacks.rs, 9 tests. Every normal by cable against unpatched, all three ORDERs: EG1 into FOLD and CUTOFF and EG2 into both VCA CVs differ by < 2 %, MIXER into VCW IN / VCF IN where ORDER feeds it by < 5 % (the bay's one oversampled sample); a dummy plug equals "no EG1" exactly, closes a VCA (< 1e-3 RMS), silences a path and, in series, the path after it, and leaves the other path untouched. FOLD +3 V at full amount = the knob 3 units up and CUTOFF +1 V = one octave (exact once settled); 1V/OCT ±1 V within 1 %; BLEND ±5 V = the knob's ends (< 1e-4); SYNC holds the triangle at 0 V above 2.5 V; U MIX 2 at unity, U MIX 1 LVL at noon a half within 2 %. 300 random patches with 6 random cables each, sequencers running, at 44.1/48/96 kHz: MIXER and U MIX ±5.000 V, EG1/EG2 0..8 V, SEQ CVs ±5 V, pulses 0..5 V; M VCO −7.1..7.4 V (only an audio-rate gate into SYNC at the top of the range: the hold edges' polyBLEP and polyBLAMP corrections overlap; 4.55 V with NOISE into SYNC at noon, 5.0 V otherwise); NOISE −13.3..12.0 V (Gaussian at 2.5 V RMS, row 8: 5σ peaks); VCA −17.9..16.8 V (the VCF path's resonant peak, D-127 and W2.4).
Choice and reason: the oversampled rate, so a cable between audio jacks is as clean as the internal path (the clock and trigger inputs stay per frame, as W3.5 has them); the VCA jack holds the decimated value between frames, for the rack and the meters, and the oversampled one within a frame for a cable back into the voice. U MIX bent at 5 V like the mixer's sum: its output is specified at −5..+5 V [WM p.43] and two full inputs would double it (UNVERIFIED, SPEC row 43). The fuzz asserts SPEC's ranges where the model meets them, ±8 V for M VCO, ±15 V for NOISE and ±20 V for the VCA jack; the VCA's excess against the stated 10 Vpp [WM p.40] is a model question (the filter's level at resonance) for W4.1a, not a patch bay one.
Amended W4.3a (2026-12-13): cables read every output at the voice's rate, the VCA jack included (it was overwritten with the decimated value at each frame's end, so a cable from it read a stale sample once a frame); `jack_out`, read once per frame by the rack and meters, gives the VCA's decimated output and M VCO, NOISE, MIXER and U MIX through a 4-lane decimator of their own (dsp OversamplerN, the same filter), the other jacks their last value. Fuzz (tests/jacks.rs, both views): at the voice's rate MIXER and U MIX ±5.000 V, M VCO ±7.5 V, NOISE ±13.3 V, VCA ±18.0 V; per frame MIXER ±7.9 V, U MIX ±7.5 V (the band-limited peaks between the voice's samples, as D-127), asserted within 1.6 × the cable bounds; SPEC §3's range column points here. (Since bounded: NOISE ±10 V by D-137, the VCA jack ±5 V by D-138.)

## D-136 Skillet MIDI out: a note per new note (gate rise or new pitch under a held gate), ended by the gate's fall, velocity 127/95 by accent (S5.6, 2026-12-13)
Options considered: notes from the gate indicator alone (misses retriggers between the ~60 Hz indicator reports) or from an engine counter; a tie into a new pitch as one held note or a new note; velocity fixed, from the accent, or from MIDI in; the note ended by the next note (as Kettle's hits) or by the gate's fall.
Evidence: crates/skillet/tests/midi_out.rs (accented step 1 at 0 V, a tie into the same pitch counts no new note, a tie into a new pitch counts one, a rest drops the gate, a played key counts while stopped); web/tests/skillet-page.spec.ts: the power-up pattern sends [0x91, 48, 95] per step on channel 2, each note-off before the next note-on, nothing with the setting off.
Choice and reason: the engine counts notes (indicators notes, note_v, velocity appended after memory, so earlier indices stay), the page sends through the kit's NoteOut only while the sequencer runs (D-073) and ends the note when the gate falls or the sequencer stops, so a note's MIDI length follows KB/GATE. A tie into a new pitch is a new note: MIDI has no pitch slide on a held note. Velocity 127 accented, 95 otherwise, so accents carry. The setting is the page's own and off by default: the original has no MIDI out [SS].

## D-137 Whisk NOISE bent from 9 V towards 10 V inside the rails; M VCO's sync-edge overshoot kept (W4.3b, 2026-12-13)
Options considered: the Gaussian noise source as it was (peaks to ±13.3 V in the W4.1 fuzz, more than ±12 V rails can supply); a hard clip at the rails; the kit's soft limit with knee 9 V towards 10 V (an op-amp's swing inside ±12 V); a lower RMS. For M VCO: a limit after the band-limited triangle, or none.
Evidence: tests/jacks.rs the_noise_stays_inside_the_rails_at_its_level: dark noise (tone 0) per-frame RMS 2.6390 V at 48 kHz (2.6393 V before) and 2.6581 V at 96 kHz (2.6584 V), every value at the voice's rate within −9.40..9.93 V over 10 s; bright noise within ±10 V; the fuzz's NOISE cable range −10.000..9.999 V (was ±13.3 V). M VCO exceeds 5 V only with an audio-rate gate into SYNC at the top of its range (7.5 V; 5.0 V otherwise, D-135).
Choice and reason: the soft limit on the noise source, shared by the NOISE jack and the mixer: the level is unchanged (0.01 %), the rare peaks a real stage could not deliver are bent smoothly rather than clipped, and the mixer channel's own 5 V limit already acted on them. UNVERIFIED (SPEC row 44): the original's noise crest factor and output swing are not stated. M VCO is left as it is: the overshoot is the band-limited form of hold edges driven faster than they can settle, an input no patch tip uses, and a limit after the triangle would add aliasing to every patch for that case.

## D-138 Whisk VCF output bent from 4.8 V towards 5 V, as the VCW stage (W4.1a, 2026-12-13)
Options considered: the filter path as it was (its resonant peak reaches ±18 V at the VCA jack, against the stated −5..+5 V, 10 Vpp [WM p.40]); the kit's soft limit on the filter's output, knee 4.8 V towards 5 V, as the VCW stage (D-127); a lower limit on the integrators' tanh (D-116 row 14), which would change the filter's measured response; a gain after the filter, which would lower the unresonant path too.
Evidence: tests/jacks.rs fuzz (300 random patches, 6 cables each): the VCA at the voice's rate −5.000..5.000 V (was −18.0..17.1 V), per frame (decimated) −7.15..7.66 V; tests/headroom.rs 500 random patches: worst 0.990 full scale after the output's bend and 1.045 before it (was 1.486), the VCA jack 7.67 V (15.05 V); the worst-case patch rows unchanged in kind (all < 1.0 before the bend); dsp svf2 (W2.4's response tests) unchanged and green, the filter itself untouched; test_w2_render 8/8 (CUTOFF ends at full RESONANCE with low-level noise, below the knee).
Choice and reason: the bend after the filter, so the filter's response at levels below 4.8 V is exactly as W2.4 measured and the path stays inside the VCA jack's 10 Vpp at every RESONANCE, as the VCW path does. A loud input at high RESONANCE now saturates at the filter's output, so its resonant peak no longer rises above the input's level; quieter inputs keep the full peak. UNVERIFIED (SPEC row 45): where the original's filter path limits is not stated.

## D-139 Whisk page: a button press seen between two frames lasts one frame; programs read the sequencer state back (W5.1, 2026-12-13)
Options considered: the engine's buttons read once a frame (a click's press and release arriving in one audio block were lost: the page's BIT FLIP did nothing in Playwright); a minimum press time in the kit's momentary buttons (every instrument's timing changes); edges handled in `set` as Skillet does (the combos and 1 s holds are counted per frame in panel.rs); a press latched by `set` and OR-ed into the next frame's buttons.
Evidence: tests/panel.rs a_press_and_release_between_two_frames_is_still_a_press (BIT FLIP, BIT SHIFT + LENGTH, ADVANCE twice) and a_trigger_press_between_two_frames_still_triggers (TRIGGER, read once a frame too: its press sets the trigger line's pending flag, as a MIDI note while stopped does); the panel tests unchanged and green; whisk-page.spec 5/5.
Choice and reason: the latch: a press lasts at least one frame wherever it comes from, the combos keep their frame-counted rules. Programs carry the sequencer state and the buffer (D-134), which the engine changes as it plays: the page and the rack slot read both blocks back twice a second (as Skillet's pattern, S5.3), kept at 1e-4.
Amended W5.5c (2026-12-13): the latch counts presses of the button set (a rising edge only), not every held button on any set; each counted press gets one frame down, after a frame up if the button was down at the last frame, so two taps in one block are two presses and a knob moved while a button is held no longer holds it a frame longer.

## D-140 Whisk sequencer strip: the combos as controls under the panel; MIDI division beside QTZ; no keyboard chords (W5.2, 2026-12-13)
Options considered: the original's held-button combos only [WM p.37] (two buttons at once: no keyboard or one-finger way); a page-only strip of buttons and selects outside the panel; controls in controls.json without a panel place, which the kit draws in a strip under the face (D-077) and on a swipe page of their own on phones; MIDI clock division as a boot setting (as PLAN says) or beside the QTZ selector; computer-key chords (held key + key) for the combos.
Evidence: tests/panel.rs the_sequencer_strip_does_what_the_combos_do (each action leaves the engine's state, buffer included, as its combo), the_qtz_and_division_selectors_set_the_mode_and_follow_the_combos, the_running_and_transpose_indicators; whisk-page.spec (strip, settings, MIDI).
Choice and reason: a "Sequencer Functions" section of 13 controls in controls.json (QTZ mode with the 16 names, MIDI division as note values, length reset, rotate reset (chained SEQ2: snap), write ahead and write reset per row, Save / Recall / Clear): one source of truth, the kit draws and announces them, the rack gets them too, and every one is a single press or a select, reachable by Tab and Enter. The two selectors are performance controls that follow the engine (indicators qtz_mode, midi_division), since the combos and programs change the same values; MIDI division sits beside QTZ rather than in the settings sheet for that reason (a setting would go stale on a combo). Chain offset needs no control: BIT SHIFT 2 is the offset while chained (D-131). Keyboard chords are not added: the computer keys play notes, and every combo now has a control of its own. Two indicators are appended: running (the RUN switch follows MIDI Start / Stop) and transpose (volts, for tests and a readout).

## D-141 Whisk factory bank: the manual's twelve patch sheets read off their drawings, under our own names (W5.3, 2026-12-13)
Options considered: programs of our own design; the manual's patch sheets (pp.48–53: twelve sheets, among them a percussion kit, a kick-and-lead patch and a slowest-tempo piece) read off their drawings; for each sheet's random sequencer voltages, values of ours or seeded draws.
Evidence: the sheets rendered from refs/laby/manual.pdf and read to half a knob unit (a small knob's white notch is a line from the centre to the rim); reports/presets-whisk.json: 12 programs at −28.0 ± 1.0 LUFS, peaks 0.14..0.49; tests/python/test_w53_presets.py.
Choice and reason: the sheets, since they are the original's own starting points: knob positions, ORDER, cables, bit rows (lengths where a row draws fewer lights) and the QTZ mode each sheet's notes name (Major where none is named); a voltage per set bit drawn from a seeded stream in ±5 V, as a flip draws one; the buffer empty. Our own names throughout (one sheet's title names the product). Changes from the drawings: VOLUME levels the bank (linear gain, `tools/whisk_bank.py --suggest-levels`); Satellite Chatter's VOLUME, drawn at 0 with a sweep up, starts on the sweep; Hedge Maze's BLEND moves along its drawn sweep from the filter side to 6 (at the drawn 10 it is 13 LU under the bank, beyond what VOLUME can make up); Violet Eddy leaves out the sheet's EG2 → TRIGGER cable, which in this model replaces the sequencers' triggers (SPEC §2, the TRIGGER normal) so nothing would start — task W5.3a. Four sheets start with empty bit rows and CORRUPT near full: their patterns are written as they run.

## D-142 Rack cables in each module's bay: listed there and removed by tapping their input (R6, 2026-12-13)
Options considered: rack cables only in the rack's top-bar list (users look in the module and find nothing); copying them into the bays' own cables (the bay would send them to its own engine, and the rack and bay could disagree); the kit bay told of "external" cables it lists and draws as patched but does not own, removed through the owner.
Choice and reason: external cables: the rack stays the one owner, the bay shows and removes them the way it does its own (tap the patched input, or Remove in its list); tapping an output still selects it, since an output can feed several cables. Kit code names no instrument or rack: the option is a list callback.

## D-143 Whisk TRIGGER jack: a cable replaces the trigger mix and button (W5.3a, 2026-12-13)
Options considered: a cable into TRIGGER replaces the normalled sum of EG TRIG MIX and the button (the signal-flow drawing [WM p.58] shows the sum on the jack's switch contact, as the other normals); it adds to them (an OR, as RESET IN is drawn with a summing node on the same page).
Evidence: WM p.58 draws TRIGGER IN as a normal; WM p.45 says a gate patched there triggers both envelopes, and says nothing about the sequencers' triggers; the patch sheet on WM p.50 patches EG2 → TRIGGER, which with a replacing normal never starts (EG2 is decay-only and needs a trigger to rise) and is silent (EG2 also opens both VCAs). A web search found no owner's report either way.
Choice and reason: keep the drawing, the one explicit statement of the circuit; the sheet is an indirect hint and could rely on something else. UNVERIFIED as SPEC §5 row 46; Violet Eddy keeps the sheet's other four cables and leaves this one out (D-141). If a source settles it as an OR, the change is one line in the trigger line plus the cable back in tools/whisk_bank.py.

## D-144 Factory banks voiced for playing after the first listening (W5.4a, S5.5a, 2026-12-13)
Options considered: keep the sheet readings (D-141) as drawn; change the models' laws (CV RANGE, EG and VCO MOD depth); voice the programs.
Evidence: the user heard Whisk's bank as unmelodic (drums and very high chirps) and Skillet's Tom Run as "a laser show". Whisk renders: notes spanning 30 Hz–3.5 kHz at ~40 ms, from CV RANGE near full (the manual's full 10 octaves [WM p.14]) and decays near 2; Satellite Chatter silent 91 % of the time (U MIX 1 LVL at 0 shuts its VCW VCA; rows empty). Tom Run: a ~4.8-octave EG sweep. With CV RANGE 3–4 and decays 4.5, First Steps plays 144–531 Hz.
Choice and reason: voice the programs. The models follow their manuals (CV RANGE's 10 octaves and the 9-o'clock octave are stated; Skillet's VCO MOD depth is UNVERIFIED but one program is no evidence against it). The sheets are starting points [WM p.48], and the manual's own melodic tutorial uses CV RANGE at 9 to 12 o'clock. tools/whisk_bank.py playable(): in the sequence and drone programs, a sequence playing a VCO's pitch keeps CV RANGE ≤ 4 (~2.5 octaves), EG1/EG2 DECAY ≥ 3.5/4.5; rows the sheet leaves empty start with three seeded bits; Satellite Chatter starts U MIX 1 LVL at 5 along its sheet's sweep. Percussion and effects programs keep their sheet values. Tom Run: VCO MOD AMOUNT 4.5, DECAY 5.5, CUTOFF 7 (about an octave per hit).

## D-145 Mouse latches for button combinations (J15, 2026-12-13)
Options considered: Shift-click to hold (the user's first idea); Alt-click or right-click to hold; a long press on touch screens.
Evidence: on Skillet, Shift is already SHIFT (Shift-click on a step is SHIFT + step), so Shift-click cannot also hold; a long press would block hardware gestures that hold a button (holding RESET).
Choice and reason: the user's design. Alt-click (Option-click) holds a momentary button until the next button press ends, then lets go: one combination with two clicks. Right-click holds it until it is clicked or right-clicked again, for several presses under one held button. Esc lets every latch go. Kit-wide in panel.ts `momentary()`, so every instrument gets it; a dashed ring marks the Alt latch, a solid ring the right-click latch. Touch screens keep two fingers and `touch_latch`.

## D-146 The rack becomes a desk, with pedals from FXboard (desk plan, 2026-12-13)
Options considered: keep the 2 × 2 rack and add pedals to it; a free desk with FXboard's board model; pedals as separate worklets joined by Web Audio nodes, or as engines inside the one rack worklet.
Evidence: the user's request (2026-12-13); FXboard (refs/fxboard) runs its boxes in patch order on one audio thread with per-cable send levels; Web Audio cycles and separate worklets add at least a 128-sample block per hop, and CV between engines already runs inside one worklet (D-085).
Choice and reason: a free pan/zoom desk replaces the rack (its state migrates); pedals are kit engines with audio in, rendered in topological order inside the one host worklet, so chains add no latency; audio loops are refused, CV keeps its block-rate model. FXboard's native engine and device inputs stay in FXboard. Plan and tasks: docs/desk/PLAN.md, phases DK0–DK6.

## D-147 Audio in and stereo out for engines; one WASM module per pedal kind (DK0.1, 2026-12-14)
Options considered: (a) a second `process` signature for pedals only; (b) `process_audio(inp: [&[f32]; 2], out: [&mut [f32]; 2])` on every engine, defaulting to `process` into the left output, with `AUDIO_IN` (0/2) and `AUDIO_OUT` (1/2) constants. For pedal modules: (c) one `pedals-wasm` holding every kind, picked at start by `inst_select(kind)` (the plan's first idea); (d) one module per kind, built from one crate.
Evidence: with (b) the five instruments' native/WASM parity stays bit-identical (max_abs_diff 0.0 for every case) and the render CLI writes the same mono files; the probe test engine (`kit::probe`) passes audio through sample for sample natively (`--audio-in`), through the exports, and allocation-free (`probe-wasm/tests/realtime_alloc.rs`). `export_wasm!` builds every table from the engine type's constants (PATCH, SETTINGS, DATA, jacks), so (c) needs a second macro that dispatches every export at run time.
Choice and reason: (b), ABI 10 (`inst_audio_in_channels`, `inst_audio_out_channels`, `inst_audio_in_ptr`; output and input are left then right, 128 frames apart; a mono engine's output is copied to the right side so hosts read both). (d) for pedals: the ABI and host stay one shape for instruments and pedals, and a desk loads only the kinds it uses. `inst_select` is dropped.

## D-148 The desk host (DK0.2, 2026-12-14)
Options considered: keep one output per engine and patch audio with Web Audio nodes (a 128-frame delay at every cable into a worklet, and no loop check); a second processor for the desk beside the rack's; the rack's processor becomes the desk host.
Evidence: web/tests/desk-host.spec.ts: an impulse through A → B → OUTPUT lands on frame 0, as from A alone (rendering in slot order puts it at frame 128: checked by breaking the order); a send of 0.5 measures −6.02 dB; inputs and OUTPUT sum; a loop is refused and the cables before it keep playing. The rack and host specs pass on it (31 Chromium tests).
Choice and reason: one processor, "kit-host", replaces "kit-rack": up to `slots` engines (default 16), one stereo output that is the mix. Engines render in the order `audioOrder` (graph.ts, Kahn's algorithm; also used by pages to check before patching) gives; each audio input sums its cables at their gains; OUTPUT sums its cables and every engine with no audio cable out, so the rack sounds as before. An engine in a host has no output of its own (`Synth.connect` throws); the rack connects the host's node to its master gain.
Follow-up (DK0.5, verifier): audio cables are the page's; the host keeps them when an engine is added or removed (a cable to an empty slot carries nothing) and refuses a cable into an engine without audio in. A stand-alone "kit-instrument" node has one input, which an engine with audio in takes.

## D-149 Desk transport (DK0.3, 2026-12-14)
Options considered: each engine follows MIDI clock itself (as Whisk, Skillet and Kettle do); one clock in the host that tells every engine. For the host's clock: run the Rust clock in a WASM module of its own, or keep a TypeScript copy of the same rules.
Evidence: `kit::transport` tests (120 BPM at 48 kHz exact to one sample over 1.3 M samples in uneven blocks; 24-ppq MIDI clock beats, tempo within 1e-3 BPM, START, CONTINUE after SONG POSITION) and the same cases on `DeskClock` (web/tests/desk-transport.spec.ts); 1 s at 120 BPM in the host ends at beat 2 within 1/24000 and the probe engine reports what it was told.
Choice and reason: one clock in the host, given to every engine at each block start through `Instrument::transport` (ABI 10 `inst_transport`), so clocked pedals agree. The clock is small, so the host keeps a TypeScript copy and the browser test runs the Rust cases on it. MIDI real-time bytes reach the host by message, so they take effect at a block boundary (up to 2.7 ms late at 48 kHz); between ticks the beat moves on at the measured rate but never past the next tick.
Follow-up (DK0.5, verifier): a source change clears the pending downbeat, so switching to MIDI clock while running never steps back; intervals across START or longer than a 20 BPM tick are pauses, not tempo.

## D-150 The desk's surface (DK1.1–DK1.3, 2026-12-14)
Options considered: draw the desk on a canvas; scale each item on its own; one DOM layer under a CSS `translate() scale()` that holds the items and the cable layer.
Evidence: web/tests/desk.spec.ts (the wheel keeps the point under the pointer within 1 px; Fit frames every item; a two-finger pinch from 100 to 200 px doubles the zoom about its middle) and desk-cables.spec.ts (cable ends stay on their jacks within 1 px after an item moves and the view zooms), Chromium and WebKit.
Choice and reason: one transformed layer. The kit's knobs, bays and menus keep working unchanged, and one transform keeps items and cables together. Cables are measured on screen and divided by the zoom. The browser's own scroll of the viewport (focus, scrollIntoView) is folded into the pan, so the transform stays the only offset. Items stack at z 1..16 under the cable layer (20); the item a jack drag starts from rises above it (21). A placed panel is as wide as its face; a panel of wrapping sections takes 1360 px, its width in a wide rack slot. Every item has its bay on the right: the rack turned the right-hand column's bays to face the middle, but on a desk items have no fixed columns.
Follow-up (DK1.7): two touches anywhere in the viewport move the desk, even on an item; the item's drag under the first finger gets a pointercancel and sees no more of either finger. One finger on an item stays the item's.
Follow-up (DK1.6, verifier): a new zoom redraws every bay too, since a bay sizes its drawing from its on-screen box (the cable in the hand of a jack drag was drawn at the old scale, up to 137 px off).

## D-151 Fivefold on the desk (DK1.4, 2026-12-14)
Options considered: bring Fivefold's settings sheet (voices, quality, key map, extended panes) onto its desk item; or only its panel and programs, the engine at its default settings, the extended panes hidden as on its page by default.
Evidence: web/tests/desk-audio.spec.ts (MIDI on its channel and the on-screen keyboard sound it); desk-theme and desk axe runs clean with it; desk-cables-audio.spec.ts: with Kettle, Skillet and Whisk on one page the engines held no own cable before the fix (Kettle `{}` against `{in_trigger: out_vco1}`), all three match their bays after it.
Choice and reason: panel and programs only; its page keeps the full set. The settings sheet reads the page's one registered instrument, so on a desk of several it needs its own design (a per-item settings menu, later). Found on the way: `Synth.setCables`, `setSettings` and `debug` used the page's registered instrument (the last imported, Whisk), so the rack and desk sent wrong cable indices to the other engines; `SynthOptions.def` now gives each engine its own.

## D-152 Audio cables on the desk (DK2.1, 2026-12-14)
Options considered: audio jacks inside each patch bay, or one OUT/IN pair in each item's header; patching by drag only, or also by picking two jacks (click or Enter on each); refusing loops in the host only, or on the page first.
Evidence: web/tests/desk-audio-cables.spec.ts (click, keyboard and drag patching; fan-out and summing kept as four cables; loop, self, out-to-out and duplicate refusals with their messages; cables on their jacks within 1 px after a move, a zoom and a viewport scroll), desk-cables-audio.spec.ts (Fivefold patched only into a pass-through at gain 0 is silent, under 1e-4, and sounds again at gain 1), Chromium and WebKit.
Choice and reason: header jacks, since bays are the instruments' own CV and Fivefold has none; picking two jacks gives a keyboard path, and drag stays for the mouse. The page checks a new cable with the kit's `audioOrder` and says why in item names, so the host's refusal is a last guard. The Output item takes the slot after the 16 engine slots and sends as kit `OUTPUT`; it is optional, since an item with no audio cable out plays to the mix anyway. A test-only pass-through (the kit probe engine) has an audio in until the pedals come; only `window.desk.add("probe")` adds it.

## D-153 Send tags (DK2.2, 2026-12-14)
Options considered: the level in dB or in linear %; a tag that unplugs on one tap, or asks first.
Evidence: web/tests/desk-send-tags.spec.ts (drag +50 px → 150 %, Shift −50 px → −10 %, clamped at 200 %; arrows ±5 %, Shift ±1 %, Home/End; Delete, double-click and tap-tap unplug; kept over a reload), desk-cables-audio.spec.ts (the host's read-back follows the tag: 50 % → gain 0.5; an offline render of that chain measures −6.02 dB within 0.1 dB against 100 %), Chromium and WebKit.
Choice and reason: linear %, as FXboard's send levels and the kit's `AudioCable.gain` are; 100 % is unity and 200 % is +6 dB. A first tap (or click) shows "Unplug?" for 3 s and a second unplugs, so a touch screen has no accidental unplug and needs no double-tap; Escape or leaving the tag lets it go. `host.audioState()` reads back the cables the worklet plays.

## D-154 The desk's output stage (DK2.3, 2026-12-14)
Options considered: a DynamicsCompressorNode after the host (its knee and look-ahead are the browser's, it adds latency and lets fast peaks through) or our own limiter in the host worklet (kit/audio/output.ts); the limiter only with an Output item, or always.
Evidence: desk-host.spec.ts (offline: four probe engines at DC 1.0 sum to 4.0 without it; with it the peak is ≤ 1.0 and holds at −1 dBFS (0.8913), also with +12 dB in front; 0.25 passes within 1e-6; LEVEL 0.5 gives exactly half), desk-output-audio.spec.ts (live: LEVEL −6 dB measures −6 ± 0.2 dB after the host; four engines at full peak ≤ 1.0 over 1.5 s, and with LEVEL at +6 dB; meters read −12 dBFS for 0.25 and the ceiling for the worst case).
Choice and reason: our own: instant attack, 80 ms release, no look-ahead (no latency); the limiter's gain alone keeps every finite sample at or under −1 dBFS (the gain drops to threshold/peak at once and recovers only towards a gain that still holds), and a tanh soft clip from 0.9 behind it only guards against rounding; non-finite samples are silenced (verifier DK2.5); deterministic and the same offline. Always on, as the desk's mix is the user's speakers: LEVEL (−60…+6 dB, the bottom is off, kept in desk.output.v1) applies only while an Output item is on the desk. The meters read the host's own output, after the limiter, as peak dBFS.

## D-155 Desk scenes (DK2.4, 2026-12-14)
Options considered: scenes in localStorage (small quota, shared with programs) or IndexedDB; an item's sound as raw control values or as the instrument's own patch file; loading by writing the desk keys and reloading the page (audio would need a new Start) or rebuilding the desk in place.
Evidence: web/tests/desk-scenes.spec.ts (save as / clear / reload / load gives back items, places, programs with their edited flags, knobs, patch bay and desk cables, send levels and LEVEL exactly; load then "previous desk (auto)" restores the first; export/import round trip; five bad files refused with nothing changed; two mutants (no sound restore, no automatic keep) each caught), desk-cables-audio.spec.ts (a scene loaded while audio runs reaches the host without a restart), Chromium and WebKit.
Choice and reason: IndexedDB (database "desk", store "scenes", keyed by name), as the plan has samples there too. One versioned JSON per scene ({format: "desk-scene", version: 1, name, desk, cables, audio, output, states}); each item's sound is `ProgramsView.snapshot()`, the program id plus a patch file, so a scene goes through the same checks as an imported program and stays readable as instruments change. A file is checked whole (items, cables, a loop in the audio cables, each patch) before anything changes. Loading rebuilds the desk in place, so running audio keeps running. Load, Clear and Import first keep the desk as "previous desk (auto)"; Delete asks for a second press.
Follow-up (verifier DK2.5, 2026-12-14): the check missed control ids in `values`, so a file could throw part way through a load. Now every sound's controls are checked against its item kind (Output takes none), CV cable ends against the items' jacks (one plug per input), audio cable ends against their audio jacks, slot keys must be plain numbers and places within ±1e6. Loading is all or nothing (a failure puts the desk before back), and an import is stored only once it is on the desk. desk-scenes.spec.ts refuses eight more bad files with the desk and list unchanged after each.
Follow-up (DK2.5a, 2026-12-14): a value must suit its control (booleans only on buttons); Load, Clear and Import keep "previous desk (auto)" only once the new desk is on; a rollback puts the desk's storage keys back byte for byte. desk-scenes.spec.ts covers the rollback through the desk and through the Scenes control.

## D-156 Item sounds over a reload (DK2.4a, 2026-12-14)
Options considered: save on every control change (each item would need a change hook into the desk) or when the page is hidden or left (pagehide, visibilitychange); restore without checks or through the scene rules.
Evidence: web/tests/desk-sounds.spec.ts (a turned knob, a factory program and a bay cable come back with the same edited flags; the pass-through keeps its knob; a removed item's sound is forgotten; a broken entry or a file that is not JSON leaves those items at Init; a mutant without the restore fails both tests).
Choice and reason: one key, desk.sounds.v1 ({slot: sound}, the scene format's ItemSound), written when the page is hidden or left, as the view is; a page hidden first (switching tabs, closing a phone browser) is covered by visibilitychange. At start each entry goes through the scene rules, so a broken one only costs that item its sound.

## D-157 The pedal kit (DK3.1, 2026-12-14)
Options considered: each pedal implementing kit::Instrument itself, or one generic `pedals::Engine<P: Pedal>` that implements it and owns the bypass; one WASM crate per pedal, one module with every pedal chosen at start, or one crate built per pedal with a cargo feature; pedals in tools/instruments.py's INSTRUMENTS (which the render CLI, fuzzing and parity iterate) or a table of their own; a pedal face of its own or a look of the kit panel.
Evidence: crates/pedals tests (Thru bit-exact engaged and bypassed, bypass takes the pedal out, clamping, safe short inputs, allocation guard), pedals-wasm's export test, tests/python/test_dk3_pedals.py (schema and lint, one `bypass` footswitch, generated files current), desk-host.spec.ts (Kettle → Thru → mix equals Kettle → mix in every sample, engaged and bypassed; LEVEL 0.5 halves exactly), desk-pedals.spec.ts (face, lamp, footswitch by click and Enter, audio jacks, kept over a reload and in a scene, enclosure colour under any desk theme), axe with a pedal on the desk; Chromium and WebKit.
Choice and reason: a pedal writes only its effect (`Pedal::process`); the engine clamps and quantises controls, keeps `bypass` (a stored switch, so programs and scenes keep it) and while bypassed copies the input, bit for bit, without running the pedal (a hard switch, as FXboard's). One WASM per pedal (one engine per module instance, D-147) from one crate by feature keeps the crates few; a `PEDALS` table lets gen_patch and build_wasm treat pedals like instruments while the render CLI, fuzzing and parity stay instrument-only (pedal tests live in crates/pedals). controls.json gains a top-level `pedal` block (tagline, colour), `size: "big"` and `footswitch` (lamp lit when off or on); the panel's `pedal` look draws them, so pedals reuse every control and its keyboard and readout behaviour. On the desk a pedal is an item with audio IN and OUT, keeps its own colour (no theme picker) and has no programs (scenes keep its control values). The generator now names an unused `live` `_live` and derives `Default` for an empty group.

## D-158 SIEVE and BITCRUSH from FXboard (DK3.2, 2026-12-14)
Options considered: RAW CRUSH as its own pedal (FXboard has two kinds on one node) or a RAW switch on BITCRUSH; FXboard's log knobs (CUTOFF, RATE) as panel ranges in Hz or as 0–1 travel with an `exp` value law; CUTOFF's 10 ms smoothing from the default on load (FXboard) or a jump to values set before any audio.
Evidence: FXboard's three bitcrush tests pass unchanged in crates/pedals; SIEVE −3 dB corners at RESO 0.3: LP 99.8 / 999.6 / 4997.6 Hz for 100 / 1000 / 5000 Hz, HP 200.1 / 2001.1 Hz for 200 / 2000 Hz (within 0.3 %); BP unity at CUTOFF; bounded at full RESO and DRIVE with CUTOFF jumping; desk-host.spec.ts: a Kettle trigger through SIEVE at its lowest CUTOFF kept 0.60 of its level until the pedal stopped gliding from 1200 Hz on load, under 0.3 after.
Choice and reason: one BITCRUSH with RAW (the plan's "with RAW mode"; one module, and a scene can switch it). Log knobs travel 0–1 with `exp` laws, so the panel's readouts (Hz, kHz) and travel match FXboard's. A CUTOFF set before the pedal's first block applies at once, so a pedal loaded from a scene or a reload starts where it was; changes while running glide as FXboard's. The DSP is otherwise FXboard's, with libm for no_std.

## D-159 CHORUS and REVERB from FXboard (DK3.3, 2026-12-14)
Options considered: delay lines as fixed arrays sized for a top sample rate (REVERB's would be about 512 KB at 96 kHz, built by value through `new` and `Some`, risking the 1 MB WASM stack) or allocated once in `new` as FXboard does, which needs an allocator in the pedal modules; for REVERB's decay, FXboard's linear reads and loop filter as they are, or measuring RT60 in a low band only, or fixing the loop.
Evidence: on std, pedal-thru.wasm grew 39.7 → 56.6 KB with no imports; the host already re-reads memory when it grows (processor.ts). FXboard's chorus test and both reverb tests pass unchanged. RT60 at DAMPING 0 by Schroeder T30, ported as is: broadband 0.387–0.510 s at DECAY 0.5 s, 1.91–2.33 s at 2.5 s, 7.94–9.05 s at 10 s (SIZE 0 to 1); the 500 Hz and 1 kHz octave mean still 0.445 s and 8.65 s at SIZE 0 (−11 %, −13.5 %): linear reads lose about 0.02 dB a pass at 1 kHz and the 18 kHz loop low-pass about 0.01 dB, at about 55 passes a second in the smallest room. With Hermite reads and no loop filter at DAMPING 0: mid-band 0.452–0.537 s, 2.42–2.52 s and 9.92–9.97 s.
Choice and reason: pedals may allocate in `new` (CLAUDE.md forbids allocation only in the real-time paths; the allocation guard covers set, load_patch, transport and process for every pedal), and pedals-wasm is built on std for its allocator. REVERB keeps FXboard's network and laws but reads its lines by 4-point Hermite interpolation and scales DAMPING's coefficient so 0 is no filter (the rest of the travel stays near FXboard's 18 kHz to 540 Hz), so DECAY holds in any SIZE. RT60 is measured as room acoustics quotes it, the mean of the 500 Hz and 1 kHz octave bands; the highs fall faster by design ("the highs die first").

## D-160 DELAY on the desk transport (DK3.4, 2026-12-14)
Options considered: the tempo from the desk transport that every engine already gets each block, or a tempo control of the pedal's own; SYNC and MODE as switches or two-way selectors; FXboard's keys (`sync`, `mode`) or new ones.
Evidence: FXboard's two delay tests pass unchanged (free 0.25 s echoes within 30 samples, 1/8. at 120 BPM = 0.375 s, 1/4 at 100 BPM = 0.6 s, ping-pong left/right/left, bounded at full feedback); a tempo change from 120 to 90 BPM before the first echo puts it at 0.667 s (Rust, and in the browser through the host's transport with the render suspended), SYNC off ignores the tempo; DK3.4 adds no change to FXboard's DSP.
Choice and reason: the pedal takes the desk transport's tempo each block (a tempo of 0, a transport that never ran, counts as 120 BPM as FXboard's board did), so DELAY follows the desk's tempo or its MIDI clock like the instruments' sequencers. SYNC and PING-PONG are two-way, so switches; the keys stay FXboard's so a board's values map one to one.

## D-161 The desk's browser INPUT: the host node's own input, chosen each load (DK6.1, 2026-12-14)
Options considered: an INPUT engine (a WASM module in a slot that plays a buffer fed over a port: a copy and a block of delay) / the host AudioWorkletNode's own input as a cable source, INPUT = -2 in kit graph.ts beside OUTPUT = -1 (no engine, no extra copy, rendered before every engine so it takes no place in the order).
Evidence: web/tests/desk-host.spec.ts DK6.1 (INPUT → probe → mix is bit for bit the input with no delay; unpatched silent; a mono input on both sides; a cable into INPUT refused); web/tests/desk-input.spec.ts with Chromium's fake device (heard only when patched: a mutant that mixes the input straight in fails at 0.89 peak).
Choice and reason: the host node's input. The device is never saved: each load starts Off, so nothing opens a microphone unasked, and unpatched it reaches nothing (no feedback by default). GAIN and the channel choice are this browser's (desk.input.v1), not a scene's: devices differ between machines.

## D-162 Desk CPU budget re-based: a full desk ≥ 2.2× real time in WASM (DK3.5, 2026-12-14)
Sets the plan's desk budget below its 3×, so it needs this entry. The user chose this (option (a) of BLOCKERS DK3.5, "rebudget") on 2026-12-14.
Options considered: (a) re-base the budget on what a full desk measures; (b) a 2× oversampling setting with a CPU fallback for Kettle, Skillet, Colander and Whisk (changes their sound at 2×, four model tasks); (c) optimise the instrument engines (open-ended).
Evidence (web/bench/desk-bench.spec.ts, dev PC, desktop Chromium, best of 3 × 5 s): the four costliest instruments + 5 pedals 2.56× and 2.54× in two runs; on fallback settings 2.94× / 2.93×; every instrument 2.27× / 2.29×; the pedals alone 78× (1.3 % of the load); Fivefold alone 5.2×. Tried first: the plan's desk at defaults, the instruments' fallback settings, and a second host for the pedals (ruled out: 1.3 % of the load, and one render thread either way).
Choice and reason: (a). cpu.wasm_desk_realtime_factor min = 2.2: about 15 % under the measured 2.55×, as the single-instrument WASM bench has varied by about 12 % between runs here (3.9× and 4.38×); a 2.5× floor would fail on noise. At 2.2× a full desk uses 45 % of the audio thread on the dev PC.

## D-163 FRAY: its seed a hidden patch control, DICE and UNDO on the face; its ticks from the desk's beat (DK4.1, 2026-12-14)
Options considered: DICE and UNDO as engine actions (the engine would have to send its new seed back to the page to be saved) / as FXboard does them, outside the audio path: SEED and PREV are patch controls (FXboard's hidden params), and the face's DICE and UNDO set them like a turned knob.
Evidence: crates/pedals/src/fray/tests.rs (FXboard's 6 tests unchanged in substance, plus the same seed and events rendering bit-identically through the engine, and another seed differing); a mutant freezing the transport's ticks fails the REPEAT test; web/tests/desk-fray.spec.ts (DICE, UNDO, kept over a reload).
Choice and reason: the controls. A new `hidden` flag in the control schema (kit Panel: an entry with no element), so patches, scenes and the reload store keep the seed with no special case. DICE's next seed is a fixed 24-bit hash of the current one (all randomness seeded: a run of DICE is the same every time; FXboard drew a random one). FXboard's ticks (24 a beat, 96 a bar) are the desk transport's beat × 24, advancing while it runs. FXboard's control `mod` is `vibrato` here (`mod` is a Rust keyword in the generated table).

## D-164 The sample library: IndexedDB in the kit; samples reach engines through sample slots, not data blocks (DK4.2, 2026-12-14)
Options considered: the plan's route, the data-block ABI (`set_data`): blocks are fixed-length, range-checked, saved in patches unless `memory`, and copied through a static exchange buffer as long as the longest block (a 30 s slot would double its memory in every module) / FXboard's route, an owned buffer allocated off the audio thread and handed over (needs an allocator in every instrument module, which have none) / sample slots: the engine makes its storage in `new()` and lends it to the host (`sample_room`), the host writes the sample straight in between quanta and says so (`sample_loaded`, refused if a value is not finite), and reads a slot back the same way (`sample`) for takes.
Evidence: crates/kit/tests/samples.rs (the room is the engine's own storage: same pointer, nothing copied or allocated; refusals); pedals test `thrus_sample_slot_keeps_what_is_put_in`; web/tests/desk-samples-audio.spec.ts (a 4 s 48 kHz sample bit for bit through the worklet; 480 001 frames refused, the slot kept); desk-samples.spec.ts (import, list, reload, export header byte by byte, bad file, delete).
Choice and reason: sample slots (ABI 11): variable length up to what the engine set aside, no allocation anywhere, no second copy, and never in patches (a scene keeps sample ids). The library is kit code in IndexedDB (`kit-samples`), 32-bit float stereo with an id and metadata, export as 32-bit float WAV so a sample leaves exactly as kept; the desk shows it as SAMPLES. The test pedal (Thru) holds one 10 s slot it only keeps.

## D-165 The desk transport: PLAY / STOP in the top bar, tempo and source kept with the desk and in scenes (DK4.3a, 2026-12-14)
Options considered: FXboard's board, whose own clock always runs (no PLAY) / an explicit PLAY / STOP, as a sequencer has.
Evidence: web/tests/desk-tempo.spec.ts (PLAY from bar 1, STOP, tempo typed and clamped to 20–300, source, MIDI START / STOP from the desk's MIDI input, kept over a reload, a scene keeps it and an older scene leaves it).
Choice and reason: explicit PLAY / STOP: a synced TAPE take, a FRAY repeat or a clocked LFO starts on a bar line the player chose, and MIDI START / STOP from a sequencer drive the same clock. The desk had the kit transport (DK0.3) but no way to run or set it; the tempo and source are kept in `desk.tempo.v1` and in scenes as an optional `transport` (scenes without one leave the tempo as it is). Its controls are compact so the top bar stays one row at 1600 px.

## D-166 TAPE: no bypass; takes read out of a ring by the page into the sample library (DK4.3, 2026-12-14)
Options considered: a whole-take buffer in the engine (a 16-bar take at 20 BPM is 192 s, 74 MB at 48 kHz) / FXboard's tap ring streamed to disk (no disk here) / a ring of 10 s (3.8 MB at 48 kHz) the engine writes and the page reads out as the take's frame count (an indicator) grows, with ranged reads of the sample slot.
Evidence: crates/pedals/src/tape/tests.rs (FXboard's two tests, with a tighter bound: ±1 frame; a FREE bar at 120 BPM is exactly 2 s at 44.1, 48 and 96 kHz; ARMED waits for a running transport; REC during a clocked take ends it at the bar line; frame k of a take at k mod the ring); a mutant moving the CLOCK stop a bar later fails; web/tests/desk-tape-audio.spec.ts (a 1-bar take at the desk's 120 BPM is 2 s ±1 frame and the input exactly; a FREE take as long as the engine counted; the WAV download).
Choice and reason: the ring: no allocation, any take length (up to 2^24 frames, exact as an indicator), and a page that falls more than 10 s behind fills the gap with silence and says so. Any length up to 2^24 − 1 frames (an indicator is an f32, exact to there): 349 s at 48 kHz, 175 s at 96 kHz, where a 16-bar take below 22 BPM ends early (DK4.3b, verifier note). TAPE has no bypass (FXboard's has none: a recorder is always in); the pedal Engine now takes a pedal without a `bypass` control, and the rule is at most one footswitch, `bypass`. REC is an action, hidden from the generic panel and drawn as the footswitch on TAPE's own face. A synced take counts bar lines rather than comparing bar numbers, and a transport that lands more than 2 ticks behind where it was going (MIDI START while playing, a DAW's loop or song position) starts again there, a landing on a bar line being a bar line: a 4-bar take in a 4-bar loop is the 4 bars, and an 8-bar take that jumps back to bar 1 from bar 4¼ holds 7¼ bars of audio (8 bar lines). A jump forward is the clock running on (a MIDI clock catching up after a stall counts the bar line it crosses, once; a song position far ahead counts one). A START within 2 ticks of beat 1 is not seen as one (DK4.3e); STOP ends a synced take (DK4.3b, DK4.3d, from the DK4 verifier).

## D-167 The desk's tempo reaches 10 000 BPM, the instruments' own clock ranges (DK4.3c, 2026-12-14)
Options considered: a song's range, 20–300 BPM (DK0.3) / the widest instrument clock: Kettle's 10 000 BPM at sixteenths, Colander's 3000 BPM (spec/kettle, spec/colander controls.json).
Evidence: the user's note on reading DK4.3a ("the moog instruments go way way higher"); kit test `internal_stop_continue_start_and_tempo_range` and web/tests/desk-transport.spec.ts (3000 and 10 000 kept, 20 000 clamps to 10 000); desk-tempo.spec.ts (the field keeps 3000, clamps 20000 to 10000). The pedals' bar and beat lengths stay positive there (a bar is 24 ms at 10 000 BPM).
Choice and reason: 20–10 000, one limit in the kit (`MAX_BPM` in transport.rs and its copy in transport.ts; the desk takes it from there), so a desk clock can drive an instrument's sequencer at audio-ish rates as the instrument's own clock does. The low end stays at 20: MIDI clock pause detection waits a tick at MIN_BPM. The DK0.3 acceptance test's 300 BPM clamp moves to 10 000 with this entry.

## D-168 TANGLE: the pattern history on its face, kept with the item's sound; seeds from a fixed hash; captures through sample slots (DK5.1, 2026-12-14)
Options considered: the history in the engine (variable length: allocation, and not a patch value) / in the sample library / on TANGLE's face, as FXboard kept it on its control thread, saved as the face's own state with the item's sound (desk.sounds.v1 and scenes, beside the control values). Seeds: random, as FXboard's control thread drew them (not reproducible) / the next from a fixed hash of the slot's newest seed (FRAY's DICE hash, D-163). Samples in: resampled in the engine / on the page to the engine's rate (linear; only when the rates differ).
Evidence: crates/pedals/src/tangle/tests.rs: FXboard's 12 TANGLE tests through the kit (seamless at WEAVE 0, every cycle repeats to 1e-4, saved patterns bit-exact after envelopes, synced and forward captures, pause, LISTEN, capture out and back identical) plus 2 of the port's (SLOT picks the slot, the hidden values set the pattern, a slot holds 4 s); web/tests/desk-tangle.spec.ts (detents, MODE, BACK / FWD / a line, slots, reload, scene, a broken history refused) and desk-tangle-audio.spec.ts (a capture of DC into the library and history, CLEAR and recall, a 44.1 kHz WAV loaded at 48 kHz, slots back after a reload).
Choice and reason: the face, as FXboard: the engine plays each slot's hidden seed, weave, mode and pitch (patch values, so a scene without a history still sounds the same), and a Face may now keep state (`state()` / `restore()`, checked by the pedal's `faceState` like any part of a scene). Up to 500 entries a slot. Seeds from the hash, so the same knob moves give the same patterns. CAPTURE and CLEAR act on the SLOT control (kit actions take no argument). A capture leaves the engine through the slot's sample slot (an indicator counts captures); a library sample goes in through the slot's spare buffer. With SYNC on and the desk transport stopped, the steps hold (FXboard's own clock always ran).

## D-169 SPOOL: pedals that play notes; FXboard's MIDI CH is the desk item's MIDI channel; ROOT as note choices (DK5.2, 2026-12-14)
Options considered: notes as SPOOL actions with an argument (FXboard's A_NOTE_ON, note | velocity << 8; kit actions take none) / the kit's own note calls, forwarded by the pedal Engine to a new `Pedal::note_on` / `note_off` (default: ignored). The MIDI channel: FXboard's MIDI CH control in the engine (the kit's notes carry no channel) / the desk item's MIDI select, as every instrument on the desk has (off, all, 1 to 16). ROOT: a number stepper (FXboard) / a stepped knob whose choices are the note names C1 to C7 (its readout says the note). The sound: FXboard's boxed buffers passed between threads / two buffers made in `new()`, held and spare, the spare taking captures and library samples (12 s each: 3 × 2 × 576 k floats at 48 kHz).
Evidence: crates/pedals/src/spool/tests.rs: FXboard's four engine tests through the kit (notes change pitch not length within 3 %, SPEED 0 freezes and a note off releases to < 1e-3, LIVE an octave up within 15 Hz, a capture copy) plus 4 of the port's (a library sample through the room plays at its pitch; ROOT C3 plays an octave up; CLEAR; 8 voices then the oldest taken; notes through the kit and the bypass bit-exact); the allocation guard now plays notes on every pedal. web/tests/desk-spool-audio.spec.ts: FXboard's channel test on the desk (a SPOOL on channel 3 ignores channel 1 and plays channel 3), the computer keys, the face's strip, CLEAR, a 44.1 kHz load at the engine's rate, the sound back after a reload.
Choice and reason: the kit's note calls (the same path as every instrument: the desk's router, `handleMidi`, all-notes-off on CC 120/123 and on a channel change); a pedal registered with `notes: true` gets its own NoteRouter, the item's MIDI select and the Keys mark; the face's strip plays through that router. The desk item's channel, so a channel is chosen in one place on the desk. Note choices for ROOT. Fixed buffers (no allocation in process()). The sound held is the face's state (D-168's mechanism), so it comes back from the library after a reload and with a scene.

## D-170 Multitrack recording: one REEL pedal with channels as audio ports (DK7.1–DK7.3, 2026-12-14)
Options considered: (a) several TAPEs with an arm-all and a download-all; (b) one recorder item whose channels are separate TAPE engines (each a host slot); (c) a kit change so that an engine may take several stereo audio inputs ("ports", the cable naming its port) and one REEL engine with a port per channel. Downloads: one WAV per channel, or one ZIP of them.
Evidence: the user's request (one recorder, named channels, + to add). Slots: the desk host holds 16 engines, which (b) would spend on channels. Memory: 8 channels × 2 sides × a 5 s ring is 15 MB at 48 kHz (TAPE's ring is 10 s for one channel).
Choice and reason: (c). One engine means one state machine (TAPE's, shared), so every channel starts and ends on the same sample by construction; it costs one slot; ports are kit-level, with no instrument named (a mixer could use them later). Up to 8 ports, a 5 s ring each (the page reads them out as TAPE's does, and frames lost behind it become silence and are reported). The face owns the channel list (port, name, arm) as face state (D-168); the engine records all 8 ports and the face keeps the armed channels. REEL's output is the sum of its ports. One ZIP (stored, not compressed, written in the page) so a take arrives as one file with its channels named; each channel is also in Samples.

## D-171 Desk and panel notes: one panel scale on the desk, legends kept in their room (DK8.1–DK8.7, 2026-12-14)
Options considered: for the panel scale on the desk, keep the rack's rule (face width from the window's height), a fixed 3.2 px/mm, or the instrument pages' 4.2 px/mm; for legends that collide, smaller fonts, or room measured per control.
Evidence: at the pane's height the rack rule drew Skillet 406 px wide (1.64 px/mm), and its legends, with their 8–9 px minimum size, spilled up to 13.5 px off the face. At 3.2 px/mm, Skillet, Colander and Whisk still had legends over neighbouring faces (7 cases). At 4.2 px/mm none did, and the desk matches the pages. web/tests/panel-layout.spec.ts DK8.5 checks the desk at 1280 × 720 and 3440 × 1392 and the four pages at 1280 × 800: no legend off its face, over another face or across a frame line; button gaps ≥ max(2 px, 0.6 mm); frames within 0.3 mm of their measured boxes.
Choice and reason: 4.2 px/mm on the desk (it zooms, so an item no longer changes size with the window), as the pages are drawn. Room is measured per control: a legend's width comes from its row, and a lever's middle legend runs to the next face or frame line, wrapping. Colander's frames are drawn border-box, so their measured boxes are their outlines; the others' drawings have no printed frames. The bay side and the Add groups are saved or derived plainly, with no design choice beyond the user's request.

## D-172 The temporary check list reads TASKS.md at build time (U1.1, 2026-12-14)
Options considered: a hand-kept list in the page; a JSON written by a script; TASKS.md read through Vite's ?raw import.
Evidence: web/tests/desk-todo.spec.ts compares the list with the file's open HUMAN-tagged lines.
Choice and reason: the ?raw import, so the list follows TASKS.md on every build without a second copy; ticks and notes stay in the browser and go back to Claude by "Copy for Claude".

## D-173 CRUMB: the user's granular looper as our own pedal (DK9 plan, 2026-12-14)
Options considered: the original's name; a new name with the original's effect words; new names for everything. Algorithms: guess the original's, or write our own to the manual's one-line descriptions.
Evidence: the owner's manual (the user's PDF in docs/, gitignored, source GL in spec/pedals/sources.md) names the controls and says what each effect does in a line; it gives no algorithms, and the pedal is digital, so there is no circuit to model.
Choice and reason: the pedal is CRUMB (kitchen names, like the instruments) and the maker's and product's names appear nowhere; the eleven effect names (MOSAIC, SEQ, GLIDE, HAZE, TUNNEL, STRUM, BLOCKS, INTERRUPT, ARP, PATTERN, WARP) and the knob names are plain words for what they do, so they stay, as the panel layout may follow an original. It is a feature, not a model: every algorithm is ours, tested against what the manual says it does, not against the hardware. Left out, as the desk has no such thing: input mono/stereo and level, the expression input, true bypass, MIDI thru and firmware, the selector's scroll style.

## D-174 CRUMB's phrase looper keeps 16-bit layers, a minute at up to 48 kHz (DK9.6, 2026-12-14)
Options considered: f32 layers (46 MB at 48 kHz for the phrase and the overdub layer), 16-bit layers (23 MB), a minute at any rate (184 MB of 16-bit at 384 kHz).
Evidence: crates/pedals/src/crumb/tests.rs plays a phrase back within 2e-4 and two overdubs within 5e-4 of the input (16-bit with 6 dB of headroom); the memory is allocated once, when the pedal is made.
Choice and reason: 16-bit, 60 s at up to 48 kHz (30 s at 96 kHz); in DK9.7 the first phrase became f32 (23 MB, 35 MB with the overdub layer) so the page reads and loads it as the sample slot "loop" without a copy; undo returns to the first phrase as the manual says, so every overdub shares one layer, cleared a slice a block after an undo so no block does the whole loop.

## D-175 CRUMB's face: one selector for 60 presets, SHIFT latched, user presets with their loop, MIDI through the face (DK9.7, DK9.8, 2026-12-14)
Options considered: a menu of effects and a separate preset list; SHIFT only while held (one mouse cannot hold it and turn a knob); user presets as desk scenes; MIDI CCs as a kit control mapping.
Evidence: web/tests/desk-crumb.spec.ts (selector, SHIFT, footswitches, options, MIDI) and desk-crumb-audio.spec.ts (a preset's loop over a reload, sample-exact).
Choice and reason: as the manual has it, the selector walks the 44 effect presets and then the 16 user presets, which is also the program change chart (PC 1–60); a ring button picks an effect and, again, its next variation. SELECT held latches SHIFT until the next tap (the computer's Shift key over the pedal is the held form). A user preset is the face's state (D-168) with every control but BYPASS and HOLD and the loop, flattened and kept in the sample library like TANGLE's captures. CCs go to the face (PedalInfo.midi), which knows the looper's state for record/play/overdub; the extracted CC table puts its four-range row ambiguously, so stepped controls (the reverb mode) take equal quarters and Shape stays continuous.

## D-176 CRUMB soft-limits what it adds at 2.0 (DK9.12, 2026-12-14)
Options considered: a limiter on the overdub layer (its 16-bit store already clamps at ±2, and it was not the source); saturating the low-pass's resonance; a soft limit on everything CRUMB adds to the input.
Evidence: the verifier's seeded fuzz peaked at 5.0 from a 0.6 input; tracing it (seed 3) showed a fed-back PATTERN (wet 1.5) through the low-pass at high resonance and +6 dB of effect volume, with the looper off. crates/pedals/src/crumb/tests.rs the_level_stays_bounded: 6 fuzz runs of 20 s at 44.1/48/96 kHz now peak under 2.6.
Choice and reason: the wet path, a pre-FX loop and a post-FX loop pass x up to 1.0 and 2 − 1/|x| above (slope 1 at the knee, never past 2.0); the input itself is untouched, so MIX 0 stays bit-exact and the resonance keeps its character below the knee. The overdub test now records at half level, since its stacked layers reached 1.25 (the 5e-4 tolerance is unchanged).

## D-177 A selection in one bay finishes in another (DK8.11, 2026-12-15)
Options considered: drags only between items (as before; the help line already said "select one jack and then the other", which worked only inside a bay); a desk-wide patch mode; the bay telling the host its selection.
Choice and reason: the bay reports its selected jack (`onPick`) and, with nothing selected, asks the host to finish another bay's selection (`onForeignPick`); the desk keeps one selection at a time and makes a desk cable. Kit code stays instrument-free; a dummy plug stays in its own bay.

## D-178 The desk's Settings; the value bubble off the zoomed surface (DK8.12, DK8.13, 2026-12-15)
Options considered: the kit's SettingsSheet (tied to one instrument's settings and Reset); a desk sheet of its own with the kit's KeyMapEditor; for the bubble, counter-scaling it by the zoom or moving it to the page body.
Choice and reason: a desk sheet (desk.settings.v1) with Knob values ("touch", the default, or "always") and the shared key map. "Touch" now also hides Fivefold's values on the desk (they were always on there), so every instrument follows the one setting; effects keep theirs. The bubble is appended to the body while shown: a fixed element inside the transformed desk was placed in the surface's coordinates (70 px off at 58 %) and scaled with it.

## D-179 The desk clock reaches instruments as MIDI clock (DK8.14, 2026-12-15)
Options considered: a new kit hook for instruments to read the transport (every engine changed); CV clock cables from a desk clock item; the transport sent as MIDI real-time bytes, which Kettle, Skillet, Colander and Whisk already follow.
Choice and reason: MIDI clock from the host (ClockOut: START on a start or restart, CONTINUE, a tick per 1/24 beat at each block's start, at most 96 a block, STOP) to the slots marked as following; no engine changes. Block-start timing is within 2.7 ms at 48 kHz. Kettle follows MIDI clock only with its clock source on MIDI, so the desk sets that while it follows; the others follow MIDI clock by default. A follower ignores MIDI real-time bytes from the MIDI input (the host's clock already carries an external MIDI clock when the desk follows it). Fivefold has no clock to follow and is not listed.

## D-180 One repo map in docs/MAP.md; the open tasks from a script that shares the stop hook's parser (M5, 2026-12-15)
Options considered: a README in every folder; one map file; generating the map from the tree. For the tasks: read TASKS.md whole at session start (185 KB, 444 tasks, 15 open); a second parser; the stop hook's own.
Choice and reason: one hand-written map (docs/MAP.md) that points to the deeper documents (kit README, plans, DECISIONS) instead of repeating them, kept current by a CLAUDE.md rule; folder READMEs would scatter it and a generated one could not say how the parts connect. tools/tasks.py loads .claude/hooks/stop_gate.py's parser, so the session's view of runnable work and the hook's always agree.

## D-181 The rack removed: its live parts become the desk's, the rack migration goes (M6, 2026-12-15)
Options considered: keep web/src/rack/ as it was (the desk imports it); move and rename its parts but keep the rack.*.v1 migration and the /rack/ redirect for browsers that never opened the desk; move them and drop the migration and the redirect.
Choice and reason: the last. The site runs only on the user's computer, where the desk has long replaced the rack (the user, 2026-12-15), so nothing needs the migration or the old address. The tests that seeded a desk through a saved rack now write desk.v1 directly; its items carry no place, and the desk arranges such items two by two and fits the view (the old migration's layout code, kept as that rule), so the tests' layouts are unchanged.

## D-182 RECIPE: the desk's step sequencer runs in the worklet; events land on their frame by sub-block rendering; locks and LFOs through one table of destinations (DK10 plan, 2026-12-15)
Options considered: where it runs: the page, with a look-ahead timer (jitter of a frame or more, and events land at block starts); a Rust engine through a new events-out ABI (pattern edits through data blocks, a fixed layout); TypeScript in the worklet beside the desk transport, built in the kit. How events land: at the next block start, as the desk clock's ticks do (up to 2.7 ms late at 48 kHz, which smears micro-timing of 1/24 step); a new ABI export that renders at an offset; the host calling `inst_process` in pieces split at the events' frames and copying each piece into place (no ABI change). How locks go back: the page restores the knob's value (it lags the worklet); the worklet keeps each locked control's own value (its base) read with `inst_get`, a change it did not write becomes the new base.
Choice and reason: TypeScript in the worklet (web/src/kit/seq), structured programs from the page over a port of its own (the host port answers commands in order and cannot carry unsolicited positions). Events land on their frame by split rendering: exact to the sample, no ABI change, and engines with no events this block render as before. Locks and LFOs share one destination table per (engine, parameter) holding the base; a value the engine reads back after our own write is taken as ours (stepped controls quantize). Pure engine code is tested in Node through Playwright's runner (no new test tool). The name is our own; the features follow what groove boxes generally offer (locks per step, trig conditions, micro-timing, retrigs), not any one product.

## D-183 FERMENT: an algorithmic sequencer on RECIPE's engine path, seven modes (DK11 plan, 2026-12-15)
Options considered: modes as one generic probability engine with presets; a fixed set of classic generators; generators as RECIPE track modes.
Choice and reason: a separate desk item with seven named modes (DRIFT, WALK, EUCLID, CELLS, ECHO, CHAIN, ARP), each a small, well-known technique with a few shared controls (rate, length, density, change, scale, root, range), so each is easy to understand and to test from a seed. It runs in the same host path as RECIPE (same transport, sub-block events, destination table for its MOD output) and takes notes from MIDI, the keys or a RECIPE track, so RECIPE → FERMENT → instrument chains work inside one block.

## D-184 RECIPE's face: one grid of eight tracks, a tabbed editor, its state kept as the item's sound (DK10.3–DK10.6, 2026-12-15)
Options considered: a track-at-a-time view with sixteen big pads (as hardware does it, a page per track) against all eight tracks on one grid; locks edited per step only, or also drawn as lanes; RECIPE's state in its own storage key, or as the item's sound.
Evidence: desk-recipe.spec (7) and desk-recipe-audio.spec (4): steps, editor fields and tools reach the compiled program; a lane on CRUMB's FILTER holds in the host; a knob turned under REC becomes a lock on the playing step; notes played while running land on the playing step.
Choice and reason: all eight tracks on one grid (a screen shows what a pad page hides; a click toggles, Alt-click a lock trig, Ctrl-click edits); a tabbed editor below (Step, Track, Locks, LFOs) with lanes drawn as bars per step, since drawing a lane is quicker than visiting steps; the state is the item's sound (`face`), so the desk's reload and scenes keep it with no new storage. Knob recording reaches RECIPE through a new kit hook, `Panel.listen`, that any panel offers. A track aimed at an item whose own sequencer follows the desk clock shows a ⏱ button that takes it off the clock (that instrument ignores notes while its sequencer runs). Sequencers take desk slots of their own after Output and Input (18–21, four at most), so they never use one of the 16 engine slots; the host takes sequencer ids 0–63 apart from its engines.

## D-185 FERMENT's face: mode buttons over shared knob sections, a note strip, DICE/UNDO of seeds; notes into a sequencer routed in the host (DK11.1–DK11.2, 2026-12-15)
Options considered: one face per mode, or one face with the mode's own knobs shown; notes into FERMENT through the page (RECIPE's notes posted back out of the worklet) or routed inside the host; randomness from a free-running generator or from hashes of (seed, step, generation).
Evidence: seq-gen.spec (11, Node): each mode from fixed seeds, the same seed gives the same notes; desk-ferment (2) and desk-ferment-audio (4): Kettle sounds from DRIFT, ARP plays only the held notes, a RECIPE track into ECHO comes back two degrees up (C4 → E♭4), MOD is live in the host.
Choice and reason: one face (the mode radio group, then Time/Notes/Feel/Mod for all and the mode's own section), since the shared knobs mean the same in every mode; a 32-box strip of the notes played instead of a grid, since there is nothing to edit per step. Steps come from hashes of the seed, the step and its generation, so CHANGE 0 repeats exactly and DICE/UNDO is only a seed (kept, 32 back). A sequencer's notes aimed at another sequencer go through `Dests.route` in the host, to its `input` on their beat, so RECIPE → FERMENT → instrument stays sample-timed inside one block (sequencers run in slot order: RECIPE, in a lower slot, comes first).

## D-186 Knob moves under a sequencer's writes: the host takes the page's events before the table reads, and reads back its own writes after (DK10.10, 2026-12-15)
Options considered: forward Set events from each engine's ring into the table (a hook in the hot apply path); drain the rings early and compare (D-182's read-back, reordered).
Evidence: the DK10 verifier's case (LFO on the probe's DC, knob to 0.3 at 0.25 s): before, the output after the turn was the LFO alone (block 120: 0.4222) and STOP restored 0; after, 0.3 + LFO within 1e-4 and 0.3 after STOP (desk-seq-audio).
Choice and reason: drain early. The host drains every engine's ring before `Dests.begin`, so the table reads the knob's value before any of this block's writes; after the engines ran, `Dests.settle` reads back what the table wrote (a stepped control as quantized), so only other changes count as knob moves. No new path per event.

## D-187 The manuals on the site: one /manual/ page, the Markdown bundled and rendered by a small renderer of our own (MAN.2, 2026-12-15)
Options considered: a Markdown library (a new dependency) or a renderer for the subset the manuals use; a page per manual (/manual/<id>/, an HTML file each) or one page that takes `?m=<id>`; fetch the .md at run time or bundle it.
Choice and reason: one page (`/manual/?m=<id>`): a static host needs no route per manual and a new manual needs no new HTML file. The manuals are bundled with `import.meta.glob` (no fetch, works offline); `web/src/manual/md.ts` renders the subset they use (headings with ids, paragraphs, lists one level nested, tables, bold, italic, code, links), escaping all text and keeping only page or web links. manual.spec: the renderer's pieces, the list of manuals, the lander's and the desk items' links.

## D-188 The host runs a sequencer before those it plays (DK11.6, 2026-12-16)
Options considered: step sequencers before generators (fixed by kind); an order worked out from what each one plays; deferring routed notes to the next block on purpose.
Evidence: the DK11 verifier's probe: with FERMENT in a lower slot than RECIPE, an ARP missed the chord's downbeat (first note at b1.25 instead of b1.0); desk-ferment-audio DK11.6: step 1 plays −1 in slot order, 60 with the order.
Choice and reason: each sequencer keeps the slots its program plays (`HostSeq.aims`, set when a program arrives), and each block the host orders them so none runs before one that plays it (a loop, which the desk prevents, falls back to slot order). No allocation; four sequencers make it a few dozen comparisons a block. A kind-based order would break a generator playing a generator.

## D-189 Outside gear: MIDI out and clock out from the desk host, timestamped by the browser; lining up by delaying the desk's own instruments (DK12 plan, 2026-12-16)
Options considered: a native engine on ASIO like FXboard's (lowest latency, but a second program to install, and D-146 keeps it in FXboard); MIDI sent from the page as the sequencers' positions arrive (jitters by the page's timer and message delay); MIDI stamped in the host and sent with Web MIDI timestamps. For lining up: running the sequencers ahead of the audio (live input to FERMENT and knob-recorded locks cannot be known ahead, and every sequencer path changes); delaying the whole mix (would delay the INPUT too); delaying only the engines' outputs.
Evidence: none measured yet. The INPUT item's latency in Chrome on Windows (WASAPI shared) is expected at 20–40 ms; FXboard's README gives about 10 ms per direction for WASAPI and 1.5–3 ms for ASIO.
Choice and reason: the host stamps each outgoing message with its frame, and the page sends it with the frame's heard time (getOutputTimestamp), so timing is the browser's MIDI scheduler's, not the page's. A MIDI DEVICE item is a sequencer target like an instrument: a channel per RECIPE track and CC knobs with a base. With LINE UP, the engines' outputs are delayed by A = max(0, largest HEARD AFTER + 5 ms − output latency), and MIDI goes out at heard + A − L. The sequencers stay as they are, and the gear's sound, coming back through INPUT, lands with the desk's. The cost is A of extra latency on the desk's own instruments, so LINE UP can be switched off. MEASURE finds L from a note's onset in the INPUT.

## D-190 Outside devices are aimed at per (device, channel); their CCs are parameters; the host posts each block's MIDI (DK12.1, 2026-12-16)
Options considered: a channel field on each sequencer track (a model change in every sequencer and in the event queue); an aim id per (device, channel). For the out path: a SharedArrayBuffer ring read on a page timer (timers are throttled in a hidden tab); a batch posted after a block that made MIDI.
Evidence: desk-midi-out.spec (7 tests): notes on the steps' exact frames and the aim's channel; lock, knob under a lock, STOP; a fast LFO spaced by the 5 ms gap (each check fails with its part removed).
Choice and reason: aim ids DEVICE_BASE + device · 16 + channel, so a RECIPE track picks a channel by picking an aim and the sequencers, the queue and the destination table stay as they are; a device parameter is a CC number in CC units, with the page's knob as its base (unknown CCs refuse a lock, so nothing is sent back to a made-up value). The batch is a preallocated object posted only when a block made MIDI, like the engines' indicator reports; posting copies it, which the worklet already does for indicators.

## D-191 The MIDI DEVICE item: knobs as CCs with a value per channel, loaded without sending, learnt from the gear; a RECIPE track picks its channel (DK12.2, 2026-12-16)
Options considered: lanes on any CC number (a value the gear never told us would be sent back when a lock ends); knob values sent to the gear when the desk loads (it would overwrite the gear's sound); one item per channel.
Evidence: desk-device.spec (4 tests): port, name and channel over a reload; channel 3 notes and the lock's CC on the right port, the knob's 40 back at STOP; a knob's CC; Learn; removal sends the held note's off and CC 123 (the channel and removal checks fail with their parts removed).
Choice and reason: one item per piece of gear, with up to 16 named knobs, each a CC with a value per channel, which is the base a lock goes back to. Lanes list the knobs only. Loading tells the host the values without sending them; turning a knob sends. Learn takes the CC of the next knob turned on the gear. A RECIPE track aimed at the item picks a channel (the item's by default), so one item plays every track of a multi-track groove box.

## D-192 Clock out: each tick on its frame; CONTINUE from the next sixteenth; none while the desk follows MIDI clock (DK12.3, 2026-12-16)
Options considered: the engines' clock (ClockOut, ticks at a block's start: up to 2.7 ms of jitter at 128 frames); a song position at the sixteenth just passed; greying out only the port the clock comes from (the desk's MIDI in does not say which port a message came from).
Evidence: desk-midi-out: 120 BPM ticks at k · 1000 frames exactly, STOP at 23 040, a song position of 4 and CONTINUE at 30 720, the next tick 960 frames on; 133 BPM: 54 ticks in a second, each within a frame of k · 902.26; desk-device: the Clock menu sends START, ticks and STOP to the ticked port only.
Choice and reason: ClockTicks places every tick on the first frame at or after its 1/24 beat (the sequencers' rule), and the browser sends it at that frame's heard time. On CONTINUE the song position is the next sixteenth, and the first tick sent after it is that sixteenth's, so the gear lands exactly on the desk. A port switched on while running joins the same way. While the desk follows MIDI clock it sends no clock at all: no loop is possible, and relaying clock back out is rarely wanted.

## D-193 LINE UP delays the instruments (an audio out, no audio in); it comes on by itself once a port in use has a HEARD AFTER (DK12.4, 2026-12-16)
Options considered: delaying every engine (a pedal fed by a delayed instrument would add the delay twice); a delay per item the player picks; LINE UP always off until switched on.
Evidence: desk-midi-out: the probe's DC lock comes out exactly 1440 frames late, every sample matching the undelayed run; a port's shift moves its messages (+25 ms, −15 ms, a time past goes at once); desk-device: HEARD AFTER 30 ms on a device's port turns LINE UP on, the delay is 35 ms less the output latency, only Kettle is delayed (not the DELAY pedal), off stays off over a reload.
Choice and reason: the host delays the engines with an audio out and no audio in (the instruments), so pedals, the recorders and INPUT carry the instruments' delay once, without adding their own. The delay is the longest HEARD AFTER of the ports in use (the devices' and the clock's) + 5 ms of margin − the context's output latency, at most 150 ms. Each port's messages move by the delay less its own HEARD AFTER. It comes on by itself when a port in use has a HEARD AFTER, since the player set one to line up, and stays as the player sets it after that (desk.lineup.v1).

## D-194 Program changes per track and pattern, on the track's channel, when the pattern starts (DK12.6, 2026-12-16)
Options considered: one program change per pattern to each device (on the device's own channel); one per track and pattern, on the track's channel.
Evidence: desk-midi-out DK12.6: a chain of two one-beat patterns gives 5 at frame 0, 9 at 24 000 and 5 at 48 000, each before the note on the same frame; desk-device DK12.6: the Track tab's menu reaches the compiled program, and is absent on an instrument's track.
Choice and reason: per track and pattern, so gear that changes pattern from a program change on one channel (a groove box's auto channel) and gear with a sound per channel both work; it goes out when the pattern starts, not when a chain repeats it, so the gear is not told to reload what it plays.

## D-195 MEASURE: the onset found in the host to the frame, five takes after a quiet input, the median (DK12.5, 2026-12-16)
Options considered: an AnalyserNode read on the page (its window and the page's timers blur the onset by tens of ms); the onset found in the host's own input, to the frame; one take or the mean of several.
Evidence: desk-midi-out MEASURE: echoes of 37 ± 1 ms give a median within 0.03 ms and a spread of 2 ms; no echo and a never-quiet input give their errors. desk-device DK12.5: gear answering a note with a burst heard 37 ms later measures within 3 ms, sets HEARD AFTER, and the note goes out five times on the device's channel; a silent port says no sound came back (the check fails with the onset reported 10 ms late).
Choice and reason: the host compares each input frame with a fixed level (0.05, about −26 dBFS) in a window that opens when the note is due, and the page takes that frame less the frame the note is heard at, both in context frames from one reading of the output clock taken as the note is sent, so the result is what LINE UP needs: MIDI out to sound in the speakers through the desk. WebKit CI read 41 ms for the 37 ms echo, first with two clock readings and then with one: WebKit adds a fixed lag between a source and the host's input, which a player hears too, so MEASURE counts it; the DK12.5 test now times a burst sent straight to the host first (at most two render quanta late) and expects 37 ms plus that lag, within 3 ms as before. A later WebKit run was again 4 ms off: WebKit's output clock wobbles against the page's clock between readings, and the fake gear and MEASURE each take one, so the test measures that wobble (50 readings over a second, under 10 ms) and allows it on top of the 3 ms; Chromium shows none, so there the test is as strict as before. In real use the same wobble is MEASURE's error in a browser that has it (Safari, which has no Web MIDI, is the WebKit one). Each take waits for a quiet input first (a long release does not count as the next onset). The median of five ignores one odd take; a spread over 5 ms is reported as uneven but still set.

## D-196 DK12 follow-ups: MIDI packets sized to their records, no CC lost to a full list, a new LINE UP delay crossfaded, no CC 123 on STOP (DK12.10–DK12.12, 2026-12-16)
Options considered: posting a view of the batch (structured clone copies the whole buffer anyway) or a transferred new buffer (an allocation each block) against copying into the smallest of five reused buffers; dropping or sending early a CC the full waiting list cannot hold; clearing the delay line on a new delay (a cut to silence, which clicks too) against a crossfade; CC 123 on STOP against the sequencer's own note-offs only.
Evidence: desk-midi-out DK12.10: two records go in a 4-record buffer, 100 in a 256-record one, the same buffers every block; 1100 waiting CCs all reach the gear; the host's packets with the clock running are at most 16 records (a 1024-record post fails it). DK12.12: a 50 Hz sine through 100 → 50 → 400 frames moves at most 0.012 per frame (1.48 without the fade) and is the new delay exactly after 480 frames.
Choice and reason: reused buffers by size (no allocation, a post costs what it holds); a CC with no room to wait goes at once (early, never lost); a 10 ms crossfade (no jump and no gap); STOP ends the sequencer's notes exactly and sends no CC 123, which would also cut notes the gear plays by itself or from its own keys (CC 123 stays for removal, a port change and leaving the page). The song position wraps past 16 383 sixteenths, as MIDI's 14 bits do; the code and manual say so.

## D-197 TIMER drives a step sequencer by its ADVANCE and TRIGGER actions on frames, reading the target's step (DK13.1, 2026-12-17)
Options considered: pulses on CV cables into the target's ADV/CLOCK and RUN/STOP jacks, as the hardware add-on does (the desk's cables are block-rate, D-085: a burst of up to seven advances inside one step cannot be timed, and the target's position would need the add-on's "Align step 1"); TIMER playing the target's step values itself as notes (it would not be the target's own sequencer, and would need a per-instrument map of step controls); events from the host's sequencer queue.
Evidence: the product pages' description (refs/timer/notes.md); Kettle's ADVANCE moves without playing and TRIGGER plays without moving (spec/kettle/controls.json), and the host already applies queued events on their frames.
Choice and reason: TIMER is a sequencer in the desk host that sends the target's ADVANCE action (step − current, modulo the target's step count) and then TRIGGER on each step's frame, holding the target's RUN off with a lock while it runs, and reading the target's current step from its step light at each block (so a hand on the target's ADVANCE is followed, and nothing needs aligning). Instrument-neutral: the program names the actions, the run switch, the light and the step count; the desk offers any item that has them. Bounce plays its end steps once (the pages do not say; a repeated end step is what NORMAL with MULTI gives). Swing and micro move a step's events by a fraction of a step; a step never plays before the step before it. On its own clock a note routed from another sequencer comes with the desk's beat, which means nothing to TIMER's clock: it is taken at once, as a note from the keys is (DK13.6).

## D-198 DK12.5's MEASURE test allows WebKit one render quantum more (DK12.13, 2026-12-18)
Options considered: keep 3 ms plus the clock wobble in WebKit (red in 3 of the last 4 CI runs); skip the test in WebKit; one render quantum more in WebKit only (the user's choice).
Evidence: WebKit CI runs on e06d1a5 (first attempt), 0296cf0 and 4d38e90 read 4 ms off the 37 ms echo plus the calibrated source-to-host lag, against an allowance of 3.01 ms (clock wobble 0.01 ms); the rerun of e06d1a5 passed. Chromium is within 0.03 ms. Tried first, under DK12.5 (D-195): MEASURE from one output-clock reading (still 41 ms for 37), calibrating WebKit's source-to-host lag before MEASURE (passed, then failed again), measuring the clock wobble and allowing it (passed, then failed 3 of 4 runs with a wobble near 0).
Choice and reason: WebKit's lag from a source to the host's input moves by up to a render quantum (2.67 ms at 48 kHz) between the calibration burst and the five takes, which the calibration cannot see; the allowance in WebKit is 3 ms + wobble + one quantum (about 5.7 ms). Chromium keeps 3 ms + wobble. The test records each run's error as an annotation. In real use the same quantum is MEASURE's error in WebKit, and WebKit (Safari) has no Web MIDI, so no player measures there.

## D-199 Ladder LP bass compensation: resonance no longer buries the note (J16, 2026-12-19)
Options considered: the bare ladder as D-062/D-112 chose (DC gain 1 / (1 + k), −14 dB at the onset); a gain after the filter (also raises the self-oscillation, whose level D-062 set); an input gain 1 + c k inside the loop, c 0.4 / 0.5 / 0.6 / 1; that gain capped at the onset; that gain faded out from the onset to full resonance.
Evidence: the user heard resonance lower the volume and hide the squelch on the ladder instruments (Kettle, Skillet, Colander share `dsp::ladder_bjt`). A 10 Vpp 110 Hz saw through the bare ladder at 192 kHz lost 3.9–6.5 dB RMS at r 0.25 and up to 11.4 dB at r 0.7 (cutoff 440 Hz / 1 kHz / 2.5 kHz), before any audible peak: k rises linearly, so half the knob is already k 2.5. With c 0.5: 0.0 to −3.5 dB over the travel, the fundamental still 1–4 dB down (the stated bass loss [KV][CB]), the harmonic at a 440 Hz cutoff 1.28 V against a 1.95 V fundamental at r 0.79 (bare: 1.26 against 0.67 under a quieter note). c 0.4 left up to −4.6 dB; c 0.6 was +0.8 dB at 440 Hz (a boost, not a loss). Skillet renders (low C, VCO saw, cutoff 500 Hz / 1.5 kHz, RESONANCE 3/5/7/8 against 0): bare −7.2 to −12.3 dB, now −2.5 to −4.0 dB. Compensation through full resonance pulled Skillet's self-oscillation with the VCO feeding it 4.1 % flat at 125 Hz (test_s2_render, 3 % allowed; bare 2.4 %); capped at k 4 still 4.1 % at 125 Hz and 3.2 % at 500 Hz.
Choice and reason: `LadderConfig::lp_comp`, default 0.5 for every ladder user (kit option, LP only: the HP pass band is unity at any k). The input is driven by 1 + 0.5 k up to the onset, then the extra drive fades to none at `lp_k_max`, so full resonance is the bare ladder's clean sine, pitched as before (bit-identical at r 1). The depth of the hardware's bass loss is UNVERIFIED (the sources say it drops, not by how much); this is a playability choice at the user's request. Tests: dsp ladder_bjt lp_pass_band_follows_the_compensation, resonance_keeps_the_level_and_the_peak_stands_out (fails on the bare ladder), full_resonance_is_the_bare_ladder, hp_pass_band_is_not_compensated.
Factory banks: the resonant programs came up 2–7 LU (Kettle Ringing Toms +7.0, Rubber Bass +6.9; Skillet Acid Steps +6.9; Colander's medians +2.3 to +6.5), out of the ±3 LU band. Each program is brought back to its loudness before this entry (within 0.2 LU): Skillet and Colander by their VOLUME in the bank scripts' LEVEL (medians −29.5 LUFS as before), Kettle (VOLUME not programmable) by scaling its mixer levels, except Click Kick and Snare Crack, which kept theirs and now sit nearer the median (+0.8 LU; Snare Crack's noise must stay ≥ 8).

## D-200 The desk plays only what is wired to the Output; older desks and scenes are wired once (DK2.6, 2026-12-19)
Options considered: keep D-148's rule (an engine with no audio cable out plays straight into the mix); change the host for every page; a host option the desk sets. For desks and scenes saved under the old rule: leave them (they would go silent), or wire each loose item to the Output once at load, adding an Output item where there is none.
Choice and reason: the user's request: an item is heard only when patched into the Output. `EngineHost.create(ctx, slots, unwired)` with "mix" (default, the harnesses and D-148's tests) or "silent" (the desk). A desk layout saved before (v 2 or older) and a version 1 scene get a gain-1 cable to OUTPUT from every item with an audio out and no audio cable out (the same signal the mix took: the host's direct sum and an OUTPUT cable both read the engine's output after LINE UP), and an Output item to the right of the items, level with the top one, if the desk had none; the desk is saved as v 3, so this happens once; an imported version 1 scene is stored as the desk has it after the wiring. New items start unwired, so silent. Tests: desk-host DK2.6 (the silent host: alone, chain, sum, unplug), desk-cables-audio DK2.1/DK2.6 (a held note is silent unwired, heard into the Output, silent again unplugged), desk-audio-cables DK2.6 (a v 2 desk wired once, an Output added, a v 3 desk left; a version 1 scene wired and kept wired).

## D-201 Colander starts with EG and RHYTHM 1 → SEQ 1 lit (C5.6, 2026-12-20)
Options considered: every button off at start (ours, C1, "the panel drawings do not show button lights"); EG on only; the state the manual's first session plays from.
Evidence: renders of Init with PLAY on and VOLUME 7: silent with EG off or on while no rhythm generator drives a sequencer, sound only in Held (rms 0.17); with EG on and RHYTHM 1 → SEQ 1, rms 0.029, peak 0.18. [CM p.15]: "Rhythm Generator 1 is currently producing a division of the master tempo to drive Sequencer 1, indicated by the illuminated SEQ 1 button", after "Press the blinking EG button so that it remains lit … press the PLAY button".
Choice and reason: EG default On and RHYTHM 1 → SEQ 1 default lit, from that session; VOLUME stays at 0, as the setup text and basic settings have it [CM p.7, p.11]. The factory bank keeps every program as it was (its programs were written over an all-off Init: the bank script keeps RHYTHM 1 → SEQ 1 off where a program does not set it).

## D-202 SUPPER, the desk's song arranger, and the common item hook it reaches items through (DK14, 2026-12-20)
Options considered: (a) a song as a list of whole desk scenes loaded in turn (exists today by hand; every change rebuilds engines: a gap, and nothing on the beat); (b) a page-side player that restores item sounds at section starts on a timer (tens of ms late and jittery: a note on the downbeat plays the old sound); (c) a sequencer in the host, like RECIPE, with the sounds compiled ahead into timed host operations, and the page doing only what it alone can, a block or so later. For reaching items: more `instanceof` branches in the desk (what RECIPE, FERMENT, TIMER and scenes do now), or one hook every item implements.
Choice and reason: (c), with (a) kept as a song entry for changes a section cannot make (a different desk). One hook (`ItemHook`) for every item, which the desk code uses instead of class tests; the host gains `set`, `cable`, `data`, `mute`, `cue`, `tempo` and `stop` so a sound changes for good on a frame (locks only hold). The name is a meal served course by course. Plan in docs/desk/PLAN.md DK14.
Addendum (DK14.8, 2026-12-20): the verifier found SUPPER ran after RECIPE, FERMENT and TIMER in a block (sequencers run in slot order unless one aims at another), so a note on a section's first frame reached the engine before the section's changes (a Fivefold unison or arpeggiator switch would cut or misroute it). SUPPER now aims at every slot and runs first; same-frame events keep their order in the queue. seq-order.spec proves the order. A tempo ramp with no start tempo now ramps from the tempo the section starts at; a section holds 32 ramps at most (refused, not dropped).

## D-203 On one frame, sets and cables reach an engine before notes and actions (DK14.11, 2026-12-20)
Options considered: (a) keep insertion order on a frame (a locked knob's write is queued at the block's end, after every note, so a note on that frame came before a RECIPE lock or a SUPPER change on that knob); (b) queue the song's table writes at once, which fixes SUPPER only; (c) order each frame in `EventQueue.select`: sets and cables first, then notes, actions and the rest, each in insertion order.
Choice and reason: (c): one rule for every sequencer, so a note hears whatever is set on its own frame (an engine that reads a value at note-on, a unison or arpeggiator switch). seq-queue.spec proves both the rule and the locked-knob case; the 146 sequencer and desk audio specs pass unchanged.

## D-204 Curdle: a swarm synthesizer of coupled phase oscillators (CU1.1, 2026-12-20)
Options considered: a new physical model (bowed or struck bodies, bubbles in a boiling pot); a chaotic circuit (Chua-style oscillators); spectral modal synthesis with non-physical spectra; a swarm of coupled phase oscillators (Kuramoto–Sakaguchi with inertia, harmonic coupling, noise and n:m coupling between voices).
Evidence: the others each have instruments or modules that sound like them; no instrument plays the synchronisation transition itself. The swarm's states are audibly different without any filter or waveform change: scattered pulse trains smear their upper harmonics into noise and spread across the stereo field; locked ones sum coherently and draw to the centre; harmonic (m) coupling condenses the crowd into m clusters and lifts the note to its m-th harmonic; n:m coupling between voices pulls an equal-tempered chord into just ratios. 32 oscillators a voice and 4 voices fit the CPU (measured in CU1.3); the oscillators' pulse is a periodic Gaussian at least 1.3 samples wide, band-limited without oversampling.
Choice and reason: the swarm (docs/instruments/curdle/PLAN.md). COUPLE is scaled by the critical coupling of the current spread (K_c = 2σ·√(2π)/π for a Gaussian spread of σ rad/s, plus a 1.5 Hz floor) so the edge sits at the same knob place for every spread and pitch; the coherent sum's rise is partly compensated so a curdling voice blooms by a few dB instead of 15.

Follow-ups in the same phase (CU1.4, CU1.5, 2026-12-20): a long fuzz run (seed 7, case 132: HEAT, COUPLE, the tide and the mod wheel near full, notes above 100) diverged to NaN: velocity plus heat noise left the phasor rotation's Taylor range and the Newton renormalisation blew up. The phase step of one sample is now clamped to 0.207 turns (1.3 rad; error < 2e-4) after the noise, not only the velocity before it (test the_hottest_swarm_stays_finite; 500 fuzz cases pass). The desk's 16 engine slots are a saved-format constant (Output, Input, the sequencers and devices sit at fixed numbers after them), so a 17th Add-menu kind does not raise it; desk.spec's add-every-kind test removes each engine item after checking it. Stereo instruments in the tools: render_presets' loudness sums the channels' mean squares (BS.1770), wasm_render writes interleaved frames and parity compares them, fuzz checks each channel. Verifier CU1.8 (first run FAIL): a voice-count change with notes held left them stuck (the new allocator knew no held keys; measured rms 0.131 vs 0.018 after release, 4→3): every voice is now released on a change, as in Fivefold (test a_voice_count_change_leaves_no_stuck_notes). The generic "Q" readout was dropped again: it had changed Whisk's resonance readout; both read "0.50 Q".

## D-205 Curdle's dish on the desk: an item's extra view, shown by a header button (CU1.11, 2026-12-20)
Options considered: the dish always under the panel (a tall item on every desk); a popup window; a per-slot localStorage key in the Curdle item; an optional `extra` view on SlotModule that the desk toggles and keeps in the saved item.
Choice and reason: the `extra` view: hidden by default (the desk stays compact), one header button, kept with the desk and its scenes like the bay side; generic, so any item can offer one. A hidden dish does not draw.
