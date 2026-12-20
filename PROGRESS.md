# PROGRESS

<!-- Run summary (written when no runnable task remains): what is done, what is blocked,
which HUMAN tasks are waiting. -->

## Run summary (2026-12-20, end of run after CU1: Curdle)
- Done:
  - Phase CU1 is signed off (D-204). The first verifier run failed one blocking item: changing the voice count with notes held left them stuck. It is fixed (every voice is released) and the re-run passed. Curdle is a swarm synthesizer of our own:
    - Each voice is 32 coupled phase oscillators. Below the edge a note is a hissing, fluttering cloud spread across the stereo field. Past it the swarm falls into step and condenses into a tone in the middle.
    - COUPLE (also on the mod wheel), SPREAD, CLUSTERS (2–4 clumps: the note jumps to a harmonic), TWIST and HEAT (melt it), INERTIA, START and SET (how a note begins), the tide (COUPLE breathing).
    - BOND: voices pull each other to n:m ratios, so a held chord settles from equal temperament into just intonation (a major third to 388.6 ¢, a fifth to 704.1 ¢).
    - Page /curdle/ with the dish (every oscillator drawn live), /curdle/listen/ (12 factory programs at −26 LUFS), the desk item, manual docs/manuals/curdle.md.
  - Native and WASM renders are bit-identical (stereo parity). 500 fuzz cases pass after a phase-step clamp, added when one case diverged.
  - check.py is green at HEAD.
- Blocked (unchanged):
  - S4.4a and S5.7 wait on S5.5 (Skillet listening).
  - DK3.7b waits on DK3.6.
- HUMAN tasks waiting (how-tos are in each task line, and in the desk's "To check" list):
  - CU1.7: listen to Curdle (new).
  - DK14.7: make a song with SUPPER. DK13.4: try TIMER with Kettle. DK12.8: try the desk with your groove box. DK10.8: try RECIPE. DK11.4: try FERMENT.

## Run summary (2026-12-20, end of run after DK14: SUPPER)
- Done:
  - J16: resonance no longer buries the note in the shared ladder (D-199). DK2.6: the desk plays only what is wired to the Output (D-200). C5.6: Colander starts with EG and RHYTHM 1 → SEQ 1 lit (D-201).
  - Phase DK14 is signed off (D-202). The first verifier run failed one blocking item, SUPPER running after the other sequencers in a block; it is fixed and the re-run passed. SUPPER is the desk's song arranger:
    - Add → Sequencers → Supper. Sections take every item's sound (Take) or carry changes: a stored program, mute/unmute, a RECIPE pattern, any control set, a button press, a knob ramp, a MIDI program change, the tempo and a tempo ramp, or a whole saved desk scene first.
    - SONG plays entries (repeats, then next / stop / go to, once); LIVE launches sections from ▶, notes from C3 or program changes, quantized to the bar, beat, section end or at once. Songs export and import as files.
    - All of it runs in the desk host on the beat's exact frame, through one hook every item now implements (DK14.1). That hook replaced a dozen class tests in the desk code.
    - On one frame, sets and cables now reach an engine before notes for every sequencer (D-203). A song edited while it plays plays on (DK14.9).
    - A manual: docs/manuals/supper.md, on the site and behind the item's "?".
  - check.py is green at HEAD; the deploy and the WebKit audio run for HEAD passed.
- Blocked (unchanged):
  - S4.4a and S5.7 wait on S5.5 (Skillet listening).
  - DK3.7b waits on DK3.6.
- CI note: RECIPE's "LFO live in the host" test failed once on WebKit (the table entry still active 5 s after STOP) and passed on the next run; no DK14 change touches that path. Watch for it again.
- HUMAN tasks waiting (how-tos are in each task line, and in the desk's "To check" list):
  - DK14.7: make a song with SUPPER (new).
  - DK13.4: try TIMER with Kettle. DK12.8: try the desk with your groove box. DK10.8: try RECIPE. DK11.4: try FERMENT.

## Run summary (2026-12-17, end of run after DK13: TIMER)
- Done: phase DK13 is signed off. The first verifier run failed two blocking items: an object allocated at each stop on the audio path, and own-clock notes timed against the wrong beat. Both are fixed in DK13.6; the re-run passed (D-197). TIMER is a step-order clock for Kettle's own sequencer, after a hardware add-on for the drum synth Kettle follows:
  - Add → Sequencers → Timer, PLAYS → a Kettle. It holds Kettle's RUN off and steps it with ADVANCE and TRIGGER on exact frames, reading Kettle's step light, so nothing needs aligning (DK13.1, DK13.2).
  - Patterns NORMAL, REVERSE, BOUNCE, ODD/EVEN, SHUFFLE, RANDOM and CUSTOM (up to 16 steps); LENGTH 1–8; RATE ×1–×4 and ÷2–÷4; the desk clock or its own TEMPO; SWING; per-step MICRO (±1/3 step) and PLAYS (×1–×8).
  - Notes C D E F G A B♭ B pick steps 1–8, from its MIDI channel, the keys, a RECIPE track or FERMENT.
  - A manual: docs/manuals/timer.md, on the site and behind the item's "?" (DK13.3).
  - The verifier's non-blocking findings are fixed (DK13.7, DK13.8), and check.py's tree hash now leaves out REPORT.md and reports/.
  - check.py is green at HEAD.
- Blocked (unchanged):
  - S4.4a and S5.7 wait on S5.5 (Skillet listening).
  - DK3.7b waits on DK3.6.
- CI note: WebKit's DK12.5 MEASURE test failed once more (4 ms off against 3 ms allowed) and FERMENT DRIFT once; both passed on a rerun. DK12.5 stays a known WebKit flake.
- HUMAN tasks waiting (how-tos are in each task line, and in the desk's "To check" list):
  - DK13.4: try TIMER with Kettle (new).
  - DK12.8: try the desk with your groove box. DK10.8: try RECIPE. DK11.4: try FERMENT.
  - Earlier ones: DK9.9, DK8.10, DK7.5, DK5.3, DK3.6, DK1.5, W5.4, S5.5, K5.3, P14.4, P14.5, P1.8.

## Run summary (2026-12-16, end of run after DK12: outside gear)
- Done: phase DK12 is signed off. The first verifier run failed one item: DK12.5 in WebKit CI, fixed in e9749ea and 31dcbd2. The re-run passed (D-189 to D-196). The desk now reaches outside gear over Web MIDI:
  - Add → Outside gear → MIDI device: a port, a channel, and knobs that send CCs, with Learn (DK12.2).
  - Recipe tracks play it on a channel per track. Locks and LFOs move its CCs, and each pattern can send a program change when it starts (DK12.1, DK12.6). Ferment plays it too.
  - Clock out: 24 ticks per beat on their exact frames, plus START, STOP and CONTINUE, to the ports ticked in the Clock menu (DK12.3).
  - HEARD AFTER per port, and MEASURE, which times a note's sound coming back through the Input item (five takes; DK12.5). LINE UP delays the desk's instruments and sends the MIDI early, so the gear lands in time (DK12.4).
  - A manual: docs/manuals/mididevice.md, on the site and behind the item's "?" (DK12.7).
  - The verifier's non-blocking findings are fixed and tested (DK12.10–DK12.12): smaller MIDI packets, no CC lost, a crossfade when the LINE UP delay changes, and closed test gaps.
  - check.py is green at HEAD.
- Blocked (unchanged):
  - S4.4a and S5.7 wait on S5.5 (Skillet listening).
  - DK3.7b waits on DK3.6.
- HUMAN tasks waiting (how-tos are in each task line, and in the desk's "To check" list):
  - DK12.8: try the desk with your groove box (new). Use Chrome or Edge; Safari has no Web MIDI.
  - DK10.8: try RECIPE. DK11.4: try FERMENT.
  - Earlier ones: DK9.9, DK8.10, DK7.5, DK5.3, DK3.6, DK1.5, W5.4, S5.5, K5.3, P14.4, P14.5, P1.8.

## Run summary (2026-12-16, end of run after DK11: the desk's sequencers and the manuals)
- Done:
  - Phase DK10 signed off (verifier: first run FAIL with two blocking findings, fixed in DK10.10 and DK10.11; re-run PASS). RECIPE is the desk's step sequencer, at Add → Sequencers → Recipe (D-182, D-184).
    - It has 8 tracks of up to 64 steps and 16 patterns with queue and chain.
    - Each step can hold notes or a chord, velocity, gate, micro-timing, a condition (A:B, 1ST, PRE, NEI, FILL, chance), retrigs and a slide.
    - Lock lanes move any desk item's knob per step, and each track has two LFOs.
    - It records live, by step and from knob moves. A track whose instrument follows the desk clock shows a ⏱ hint.
    - It runs in the audio worklet, sample-accurate, and knobs go back to their own values at STOP.
    - Manual: docs/manuals/recipe.md.
  - Phase DK11 signed off (verifier: first run FAIL with one blocking finding, fixed in DK11.6; re-run PASS). FERMENT is the algorithmic sequencer, at Add → Sequencers → Ferment (D-183, D-185, D-188).
    - It has seven modes. DRIFT, WALK, EUCLID and CELLS generate notes on their own. ECHO, CHAIN and ARP answer the notes played in from the keys, MIDI or a RECIPE track.
    - Every mode works in a scale, from a seed, with DICE and UNDO. A MOD output moves any knob along with the notes.
    - Manual: docs/manuals/ferment.md.
  - Manuals: MAN.1 covers Fivefold, Kettle, Skillet, Colander and Whisk; their labels are checked against controls.json by a test. MAN.2 puts every manual on the site at /manual/?m=<id>, linked from the lander and from a "?" on each desk instrument and sequencer (D-187).
  - All verifier findings, blocking and non-blocking, are fixed and tested (DK10.10–DK10.16, DK11.6–DK11.9).
  - check.py is green at HEAD.
- Blocked (unchanged):
  - S4.4a and S5.7 wait on S5.5 (Skillet listening).
  - DK3.7b waits on DK3.6.
- HUMAN tasks waiting (how-tos are in each task line, and in the desk's "To check" list):
  - DK10.8: try RECIPE on the desk (new).
  - DK11.4: try FERMENT on the desk (new).
  - Earlier ones: DK9.9, DK8.10, DK7.5, DK5.3, DK3.6, DK1.5, W5.4, S5.5, K5.3, P14.4, P14.5, P1.8.

## Run summary (2026-12-14, end of run after DK9.13: CRUMB and the to-check list)
- Done:
  - U1.1: a temporary "To check" dropdown in the desk's top bar lists the HUMAN tasks from TASKS.md, with a tick and a note on each and "Copy for Claude" (D-172).
  - Phase DK9 signed off (verifier PASS after one fix, DK9.10a): CRUMB, a granular looper after the user's pedal under our own name (D-173). It has 11 effects × A–D, a hold sampler, a 60 s phrase looper (overdub, undo, reverse, ¼–4×, fades, pre/post-FX, quantize, burst, D-174) and its own face. The face has a 60-place preset selector, SHIFT's second functions and 16 user presets that keep their loop in the sample library (D-175). MIDI CCs and program changes 1–60 come on its item's channel. A soft limit stops what it adds at 2.0 (D-176). Follow-ups DK9.11–DK9.13 are done too.
  - check.py green at HEAD; WebKit CI green through DK9.8.
- Blocked:
  - S4.4a and S5.7 still wait on S5.5 (Skillet listening).
  - DK3.7b (the bypass tail of DELAY, REVERB and CHORUS) waits on DK3.6.
- HUMAN tasks waiting (how-tos are in each task line, and in the desk's "To check" list):
  - DK9.9: try CRUMB on the desk (new).
  - DK8.10: check the desk and panel notes.
  - DK7.5: record parts on REEL and try the stems in a DAW.
  - DK5.3: try FRAY, TAPE, TANGLE and SPOOL on the desk.
  - DK3.6: listen to the pedals, dry against wet.
  - DK1.5: the desk on a phone and a tablet.
  - W5.4, S5.5, K5.3: listening sessions for Whisk, Skillet and Kettle.
  - P14.4, P14.5, P1.8: Fivefold on a phone, final listening, optional SPEC skim.

## Run summary (2026-12-14, end of run after DK8.9: REEL and the user's desk and panel notes)
- Done:
  - Phase DK7 signed off: REEL, a multitrack recorder with up to 8 named channels (+ to add), one take on every channel from the same sample, stems to Samples and as one ZIP; its follow-ups (DK7.6: meters before REC, and more).
  - Phase DK8 signed off (verifier PASS after one fix): the user's notes. The desk's grid pans, Shift + wheel zooms finely, the Add menu is grouped, audio jacks look like the bay's sockets, each patch bay can sit left or right, panels on the desk at one scale (Skillet's text no longer spills), button legends clear of their caps, Colander's frames as drawn and its VCO WAVE legend clear. DK8.9: themed header sockets, older desks spread out once.
  - check.py green at HEAD; WebKit CI green on the DK8 commits.
- Blocked:
  - S4.4a and S5.7 still wait on S5.5 (Skillet listening).
  - DK3.7b (the bypass tail of DELAY, REVERB and CHORUS) waits on DK3.6.
- HUMAN tasks waiting (how-tos are in each task line):
  - DK7.5: record parts on REEL and try the stems in a DAW (new).
  - DK5.3: try FRAY, TAPE, TANGLE and SPOOL on the desk.
  - DK3.6: listen to the pedals, dry against wet.
  - DK1.5: the desk on a phone and a tablet.
  - W5.4, S5.5, K5.3: listening sessions for Whisk, Skillet and Kettle.
  - P14.4, P14.5, P1.8: Fivefold on a phone, final listening, optional SPEC skim.

## Run summary (2026-12-14, end of run after DK5.4: all of FXboard's pedals on the desk)
- Done:
  - Phase DK4 signed off (verifier PASS on its fourth run): the desk transport bar (PLAY / STOP, tempo 20 to 10 000 BPM, MIDI clock), the sample library, FRAY and TAPE (takes on bar lines, through DAW loops and MIDI clock bursts).
  - Phase DK5 signed off (verifier PASS after one fix, DK5.1a):
    - TANGLE: FXboard's 13 tests pass. Its face keeps the pattern history (WEAVE detents, BACK / FWD / a line), kept over a reload and in scenes (D-168). Captures go to the library and samples come back.
    - SPOOL: FXboard's engine tests pass. It plays notes from its MIDI channel (FXboard's channel test runs on the desk), the computer keys and its own strip (D-169). Captures and samples go through the library.
  - check.py green at HEAD; WebKit CI green.
- Blocked:
  - S4.4a and S5.7 still wait on S5.5 (Skillet listening).
  - DK3.7b (the bypass tail of DELAY, REVERB and CHORUS) waits on DK3.6.
- HUMAN tasks waiting (how-tos are in each task line):
  - DK5.3: try FRAY, TAPE, TANGLE and SPOOL on the desk (new).
  - DK3.6: listen to the pedals, dry against wet.
  - DK1.5: the desk on a phone and a tablet.
  - W5.4, S5.5, K5.3: listening sessions for Whisk, Skillet and Kettle.
  - P14.4, P14.5, P1.8: Fivefold on a phone, final listening, optional SPEC skim.

## Run summary (2026-12-14, end of run after DK6.1: the desk through its first pedals and INPUT)
- Done:
  - The desk (/desk/, the rack's successor) phases DK0–DK2 signed off: one engine host for every item, audio cables with send levels, the Output item with LEVEL, meters and a limiter, desk cables, scenes.
  - DK3.1–DK3.4: the pedal kit and five pedals ported from FXboard with its tests unchanged: SIEVE, BITCRUSH, CHORUS, REVERB, DELAY (its tempo from the desk clock).
  - DK3.5 re-based by your choice to ≥ 2.2x (D-162; a full desk measures 2.57x); DK3 signed off by the verifier (DK3.7).
  - DK6.1: the Input item (a mic or line in, Off until chosen, heard only when patched).
  - check.py green at HEAD.
- Blocked:
  - S4.4a and S5.7 still wait on S5.5 (Skillet listening).
- HUMAN tasks waiting (how-tos are in each task line):
  - DK1.5: the desk on a phone and a tablet.
  - W5.4, S5.5, K5.3: listening sessions for Whisk, Skillet and Kettle.
  - P14.4, P14.5, P1.8: Fivefold on a phone, final listening, optional SPEC skim.
  - DK3.6: listen to the pedals: /desk/listen/ (dry against wet), then live on /desk/ (then DK3.7b, the bypass tail).

## Run summary (2026-12-13, end of run after W5.5: all five instruments built)
- Done:
  - Whisk (the generative dual-sequence synth): phases W0–W5, every phase signed off by the verifier. Page /whisk/ with the sequencer strip, settings and MIDI; 12 factory programs from the manual's patch sheets under our own names (D-141), listening page /whisk/listen/; the rack plays it.
  - Colander signed off; Skillet built through S5 except the items below; Skillet MIDI out (S5.6).
  - Rack: plays Kettle, Skillet, Colander and Whisk on one audio context; cables between modules drag correctly (R5), and show in each module's cable list, where tapping the input removes them (R6, user report).
  - Whisk follow-ups from the W5 sign-off fixed (W5.5a–c): program loads no longer race the data poll, RUN does not flick back, button presses are counted per button.
  - check.py green at HEAD.
- Blocked:
  - S4.4a (Skillet HP feedback recipe) waits on S5.5, your Skillet listening session; S5.7 (Skillet sign-off) waits on S4.4a.
  - Not blocked but open as a hardware unknown: whether a cable into Whisk's TRIGGER replaces or adds to the sequencer triggers (SPEC row 46, D-143). The manual's diagram and one of its patch sheets disagree; the model follows the diagram. "Violet Eddy" leaves that one cable out.
- HUMAN tasks waiting (how-tos are in each task line):
  - W5.4: Whisk listening session (/whisk/listen/, then FOLD, BIAS, the filter and CORRUPT on /whisk/).
  - C5.3: Colander listening session.
  - S5.5: Skillet listening session (unblocks S4.4a and S5.7).
  - K5.3: Kettle listening session.
  - P14.4: Fivefold on a phone; P14.5: Fivefold final listening; P1.8: optional SPEC skim.

## Run summary (2026-12-12, end of run after K5.6: Kettle built)
- Done: Kettle phases K0–K5. The verifier passed every phase: K2 (hardware mode), K3, K4, and K5 on a re-run after the K5.4a fixes.
  - Engine: the voice, the 8-step sequencer, MIDI clock with Clock Scale, play mode, a 24-point patch bay with cables saved in programs (patch format v2), and a soft limit on the output.
  - Page /kettle/:
    - panel and step lights;
    - patch bay by drag, tap or keyboard;
    - settings: MIDI channel, clock source, MIDI out and its port;
    - 12 factory programs, with a listening page at /kettle/listen/.
  - Kit:
    - patchbay, stepseq, the listening page and MIDI out;
    - WASM ABI 7;
    - per-instrument factory banks;
    - kit code names no instrument.
  - check.py is green (49 pytest groups, 24 thresholds). Native and WASM renders are identical for both instruments.
- Blocked: nothing.
- HUMAN tasks waiting:
  - K5.3: listen to the Kettle programs and the filter. How-to is in the task line.
  - K1.1: optional manual in refs/kettle/.
  - P14.4: phone test of Fivefold.
  - P14.5: final listening session for Fivefold.
  - P1.8: optional SPEC skim.

## Run summary (2026-12-12, after the meta tasks M1–M4)
- Process (M1, D-056):
  - check.py runs in about 4 min;
  - the verifier is diff-scoped and fails only on blocking findings;
  - the stop hook lets a stop through while waiting;
  - CLAUDE.md splits model tasks from feature tasks.
- Kit (M2, D-057): shared Rust and web parts, WASM ABI 4, docs/kit/README.md. The lander is at / and Fivefold is at /fivefold/ (M3).
- Kettle plan (M4): docs/instruments/kettle/PLAN.md, phases K0–K5 in TASKS.md.
- HUMAN tasks waiting:
  - K0.0 approve the plan;
  - K1.1 manual into refs/kettle/;
  - P14.4, P14.5, P1.8.

## Run summary (2026-12-12, end of run after P15.5)
- Phase 15 (post-original extended features, user request): arpeggiator behind
  Settings → Extended features; verifier PASS on the third pass (P15.5). check.py now has
  a web-cpu step that measures the WASM real-time factor alone (D-055).
- Still waiting on HUMAN tasks P14.4, P14.5 and P1.8 (below). Nothing blocked.

## Run summary (2026-12-11, end of run after P14.3)
- Done: every task outside the HUMAN ones. Phases 0-11 each have a verifier PASS; phases
  12-14 are covered by the final full pass (P14.2 PASS).
  - check.py is green: 24 thresholds, 23 measured and passing.
  - WebKit audio CI is green on 3 runs after the fallback fix (P13.4a, D-051).
  - Site: https://andrejohanssonlindh.github.io/analogue/; listening page at /analogue/audition/.
  - REPORT.md is generated by tools/make_report.py, which check.py runs.
- Blocked: nothing. BLOCKERS.md holds only resolved items and one note (P10.4, virtual
  MIDI input).
- HUMAN tasks waiting:
  - P14.4 phone test: audio start, touch UI, CPU meter <= 50 % at 2x quality. This is the
    one unmeasured threshold, cpu.mobile_quantum_load_pct.
  - P14.5 final listening session on the listening page.
  - P1.8 optional SPEC skim.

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
2026-12-10 P2.4a PASS measure_env guard band (held samples within 6 noise sigma of the max, sigma from first differences) + outward-doubling intersection search: 5 CASES x 20 seeds at -100/-90/-80/-70 dB noise, 0 exceptions, worst time error 0.018/0.058/0.183/0.577% (was 3-16 of 25 raising brentq); -60 dB 1.8% documented as bound
2026-12-10 P2.4b PASS measure_env reports residual_rms + shape_residual per segment and noise_rms: RC segments 1e-16 clean, residual = noise (1e-4) within 20% at -80 dB; linear ADSR runs without exception, decay/release shape_residual 0.043/0.054; linear attack is the RC limit, flagged by target 8330 x peak
2026-12-10 P2.5a PASS click-detector scope widened in docstring and D-002 addendum: band-limited triangle 220 detections/s at 110 Hz; saw through 4-pole LP: 0 at <=2 kHz, 1/period at >=3 kHz (110 and 440 Hz); 3 pinning tests, 26 click tests pass
2026-12-10 P2.5b PASS recommended click-test sources now only sine and saw through 4-pole LP at 300 Hz: both 0 detections clean and exactly 1 within 1 ms for steps 1e-3/3e-3/1e-2, f0 82.4-880 Hz at 44.1/48 kHz (20 combos x 2 sources, pinned); the wrong "LP <= 2 kHz" claim corrected in D-002 and docstring, 2 kHz saw now pinned as invalid; 47 click tests pass
2026-12-10 P2.5c PASS recommended click-test source is the sine only; 300 Hz low-passed saw withdrawn and pinned invalid (0.015 step at 82.4 Hz/44.1 kHz gives 8 detections); sine grid 82.4-880 Hz x 44.1/48 kHz, steps 1e-3..0.1 at 5 positions, x1.1 gain jump at 8 phases: all exactly 1 detection within 1 ms; D-002 second correction
2026-12-10 P2.7 PASS verifier Phase 2 sign-off (4th run; runs 1-3 FAIL gave fix tasks P2.4a, P2.4b, P2.5a, P2.5b, P2.5c): check.py exit 0; independent checks: alias 0.000 dB vs exact DFT, response worst 0.0113 dB, selfosc worst 0.0026 cent, env 0 exceptions to -70 dB noise (worst 0.433%), clicks 0 failures in 373 randomised sine trials, fuzz 100/0
2026-12-11 P3.1 PASS dsp::smooth::Smoother (per-sample one-pole, linear input ramp per control block, exact snap, NaN-safe) + Steps quantiser for stepped mode (level count supplied by caller; rev3 resolution still from P1.6): 12 unit tests; zipper click test 0 detections over 44.1/48/96 kHz x smooth/128/32 levels x 8 phases x gestures/instant jump, worst margin -18 dB; no-ramp one-pole gives clicks (D-003)
2026-12-11 P3.2 PASS dsp::oversample polyphase halfband 2x/4x (stage1 55 taps K=14, stage2 19 taps K=5; tools/design_halfband.py generates coefs, staleness tested): measured from implementation IRs stopband 113.6 dB (min 100), ripple 6.1e-5 dB (max 0.01) for up/down 2x/4x; latency round trip 27 base samples (0.56 ms @48k) at 2x, 31.5 (0.66 ms) at 4x; metrics in reports/metrics/oversampler.json
2026-12-11 P3.3 PASS dsp::denormal (OFFSET 1e-18 injection, flush < 1e-20) + 4 unit tests; bench (8 voices resonant 4-pole, Ryzen 7 5800X, ns/voice-sample): decay none 1.45-2.24 (92.6% subnormal) / flush 3.66 / offset 1.20; signal none 1.41 / flush 3.77 / offset 1.41; offset chosen (D-004)
2026-12-11 P3.4 PASS dsp::rng: xoshiro128++ seeded via SplitMix64 (first outputs pinned, cross-checked vs independent Python), WhiteNoise uniform/gaussian, RandomWalk (exact OU update: rms 0.2 and 1/e correlation at tau verified), ToleranceProfile (32 clipped N(0,1) per seed+voice, independent of voice count); 6 tests incl. determinism (bit-identical for same seed)
2026-12-11 P3.5 PASS crates/alloc-guard: counting global allocator (per-thread, armed scope; const TLS, no alloc in allocator); 4 tests prove it catches Box/Vec/String/growth, panics via assert_no_alloc, ignores other threads; engine/tests/realtime_alloc.rs runs engine.process/handle, smoother, oversampler 1x/2x/4x, noise, walk under guard: 0 allocations (metric realtime.allocations_in_process = 0)
2026-12-11 P3.6 PASS dsp::fastmath exp2/exp/tanh/tan with measured error table reports/fastmath.json (dense grids vs f64): exp2 rel 1.8e-7, exp rel 3.9e-6 (grows with |x|), tanh abs 1.3e-7 (small-x rel 8.3e-8), tan rel 1.34e-6 on |x|<=1.5; native speed vs libm f32: exp2 2.1/2.3, exp 2.3/4.6, tanh 3.6/8.7, tan 1.7/2.6 ns; bounds pinned in tests/python/test_p3_fastmath.py
2026-12-11 P3.7 PASS verifier Phase 3 sign-off (first run): check.py exit 0; independent: zipper 312 cases 0 detections (worst -8.9 dB), oversampler sines images/aliases <= -113.5 dB, ripple <= 1.0e-4 dB, latency 27/31.5 confirmed, denormal bench reproduced, PRNG byte-identical across processes + stats OK, alloc injections caught (101 and 6400), fastmath every-f32 scan within bounds; minor notes applied (D-004 range 1.40-2.24 ns, tan 1.374e-6, fastmath timings moved to untracked file)
2026-12-11 P1.1 PASS sources in refs/ (gitignored), logged in spec/sources.md with file, size, SHA-256, identity: primary rev3 TM1000D.2 tech manual (S1 image + S2 OCR, rev 3.0-3.2), CM1000D op manual rev 3.3 (S3), TM1000C 1980 + rev4 guide (comparison only), CEM3340/3345 original, V3320, Zavalishin 2.1.2, Huovilainen, Brandt, BLAMP, clipped-signal aliasing, Nam et al., KVR ZDF thread; not obtained (host refuses automation): AS3320/3310/3340; not found: CEM3320/3310 originals, L3/L5 (paywalled); pymupdf 2.2 added to requirements
2026-12-11 P1.2 PASS SPEC.md §2 signal flow + CV routing (common/patch/individual CVs, master summers, wheel-mod + poly-mod routes and summing resistors, unison routing); citation lint tests/python/test_p1_spec.py 4/4
2026-12-11 P1.3 PASS SPEC.md §3 oscillators (CEM3340, 1000 pF, 1 V/oct, 9 oct C0-C9 per D-005, LO FREQ 0.09-46 Hz, sync per D-011, LFO 0.04-20 Hz, tune C3-C9 + extrapolated C0-C2, 1/128 semitone)
2026-12-11 P1.4 PASS SPEC.md §4 filter (CEM3320, 4x 150 pF/100k sections, 18 mV/oct via 187k/1.82k divider, f=440*2^(V-5.75), cutoff 8.2 Hz-8.4 kHz knob range, res feedback x3.4 via 5.1k, KBD on/off 100%, self-osc ~7)
2026-12-11 P1.5 PASS SPEC.md §5 envelopes (CEM3310, 24.3k/0.039uF, time law D-006 1.5 ms-47 s), 3280 VCAs, mixer levels (saw=pulse, tri -6 dB), shared white noise, 159 Hz pink W-MOD noise, output stage; D-008 provisional depths
2026-12-11 P1.6 PASS SPEC.md §6 digital (6/11 ms loop, 7-bit knobs codes 0-120 per D-007, 14-bit OSC CVs, 38 S/H refreshed per loop, semitone cutoff steps, voice assignment D-009, unison low-note legato, glide D-010)
2026-12-11 P1.7 PASS spec/controls.json: 53 controls (24 programmable knobs + 22 switches in rev3 program order [S2 9-5], master tune/volume/A-440/retune, wheels, release pedal); schema spec/controls.schema.json + tools/controls.py validator; tests/python/test_p1_controls.py 7/7; every UNVERIFIED names D-005..D-010
2026-12-11 P1.9 FAIL first verifier run: rev 3.2 sheet SD354 unused; D-008 poly-mod filter ratio 1.82 should be 5.48; 9 minor notes -> P1.10-P1.12
2026-12-11 P1.10 D-012 follow rev 3.2 SD354 (R378 24.9k: master tune +-0.75 st, wheel gain 0.249; MOD wheel drives a 3280 VCA); SPEC/controls updated
2026-12-11 P1.11 spec/routing.json + test_p1_routing.py (4 tests); poly-mod filter = 5.48 x FREQ A (6 V bus: 2.0 / 10.9 oct); wheel-mod 0.30 / 4.1 oct
2026-12-11 P1.12 minor notes fixed (D-005/D-006 wording, S3 2-9, sources.md read status, S8 CA3280, switch resolution, AMP CV wording); check.py exit 0
2026-12-11 P1.9 FAIL second verifier run: wheel-mod PW not derived, R4357 typo, master tune centring, wording -> P1.13
2026-12-11 P1.13 wheel-mod PW 3.487 V/V -> 38.4 %; master tune -0.676..+0.818 st (TUNE ref 2.21 MOhm); routing tests 7 pass; check.py exit 0
2026-12-11 P1.9 PASS Phase 1 verifier third run (after P1.10-P1.13): 18 P1 tests pass, 19+ cited facts checked against sheets, check.py exit 0
2026-12-11 P4.1 dsp::expconv converter + TUNE bias table; slop0 max 0.0003 cent (thr 1); slop1 untuned 72 / tuned 3.2 cents, <=0.39 at C3-C9; D-013
2026-12-11 P4.2 dsp::osc naive core: saw 0-10 V, tri 0-5 V folded, pulse 0/13.5 V comparator, finite reset 0.6 us at slop 1 (D-014); 8 shape tests; tuning report now tunes converter+core (slop1 tuned 3.7 c)
2026-12-11 P4.3 polyBLEP4/BLAMP4 (cubic B-spline, latency 2): saw alias 440 -62.3 dB, 7040 -52.0 dB; pulse10 440 -53.7; tri 440 -102 dB; saw 10 kHz -2.6 dB droop; 6.1 ns/sample (naive 1.7); report reports/osc-alias-polyblep4.json
2026-12-11 P4.4 minBLEP/minBLAMP tables (Kaiser sinc 20-32 kHz transition, 106 dB stop, min phase, OS 64, L 32, Hermite): worst saw/pulse alias <=1k -104.9, <=4k -120.0, <=8k -111.9 dB (all pass); no droop; 47.8 ns/sample (3 outputs)
2026-12-11 P4.5 2x-oversampled polyBLEP2 + halfband decimation: saw alias 440 -64.9, pulse10 3520 -47.0 dB (fails -90/-70); saw 16 kHz -0.8 dB; 48.9 ns/sample; latency 14 samples
2026-12-11 P4.6 chose minBLEP (D-015): osc.alias <=1k -104.9, <=4k -120.0, <=8k -111.9 dB (all pass); 12 ns/sample at 440 Hz, 123 at 7 kHz (3 outputs); dsp::blosc::VoiceOsc
2026-12-11 P4.7 hard sync via step_sync/last_reset (D-011) with BLEP+BLAMP at the reset: worst saw/pulse alias -72.8 dB (thr -60) over f0 110/440/1760 x ratios 1.5-7.9; tri <= -77.3; reports/osc-sync.json
2026-12-11 P4.8 exponential FM (SPEC 3.1) with piecewise-linear frequency + exact-time FmBreak jumps/corners (BLAMP) (D-016, 3rd approach): poly-mod worst saw/pulse alias -73.1 dB at <=50 % (thr -60), -67.8 at 100 %; osc.sync_polymod.alias_db -72.75
2026-12-11 P4.9 OSC B LO FREQ (-7.5 V, knob 0-9 V linear) and KEYBOARD off (keyboard CV removed) in dsp::pitch (D-017); BlOsc TwoSum phase accumulation: rendered frequency within 3e-8 at 0.090-8372 Hz; LO FREQ 0.090-46.2 Hz (stated 0.1-40)
2026-12-11 P4.10 per-oscillator drift walk (1.5 c RMS x slop, tau 60 s, retune zeroes) + seeded start phase (0 at slop 0) (D-018): drift RMS 1.449 c at slop 1, 0 at slop 0, max 6.1 c/1 h; rendered pitch tracks drift within 0.001 c
2026-12-11 P4.12 alloc guard extended to oscillator steps (step/step_sync/step_full, PolyBlep4, Os2Osc), pitch path (pitch, drift, expconv+bias), filter ladder: realtime.allocations_in_process 0
2026-12-11 P4.13 D-016 FM threshold scope: saw/pulse only because OSC A has no triangle output [S3 2-4]
2026-12-11 P5.1 linear TPT 4-pole ladder, zero-delay feedback in closed form, + 3-tap warp-correction EQ (D-019): max dev 0.373 dB at 4x (thr 0.5); 1.84 dB at 2x (P5.9 must weigh)
2026-12-11 P4.11 Phase 4 report (reports/phase4.md: alias vs f0 per wave/method, saw spectra, sync ratios 1.5-7.9, poly-mod 0-100 %) + verifier PASS on re-check after P4.12/P4.13
2026-12-11 P5.2 nonlinear ladder (tanh per section + feedback, provisional scales D-020), trapezoidal + NR warm-started, bidiagonal+corner Jacobian: 400 fuzz cases/1.6 M samples finite, all converged, worst 4 iterations (cap 16); small signals = linear core
2026-12-11 P5.3 linearised (Mystran-style secant-gain) nonlinear ladder, one closed-form solve per sample: same 400-case fuzz finite/bounded; small signals = linear core
2026-12-11 P5.4 solver comparison vs tight NR reference (120 drive/resonance cases): NR worst same-rate error -65.3 dB (thr -60), linearised -2.2 dB; NR 171 ns/sample vs 45 at 96 kHz; chose NR (D-021); cross-rate NR 4x vs 8x ref worst -37.7 dB (input to P5.9)
2026-12-11 P5.5 resonance: k=4*knob/7, S=7 (self-osc THD 0.497 %), trim +47.80 cents, noise 1e-4 RMS; self-osc pitch error 50 Hz-10 kHz 1.12 cents at 4x (2x 4.07; thr 5); onset 0.42 s at 50 Hz; passband 1/(1+k); solver re-run NR worst -81 dB (D-022)
2026-12-11 P5.5a section asymmetry a=-0.07: pass-band H2 >= H3+7.1 dB at RESONANCE 0 (drive 0.5-8, fc 1/2 kHz); self-osc THD 0.98 % (V3320 max 1.5); self-osc pitch 1.10 cents; NR solver worst -80.7 dB (D-023)
2026-12-11 P5.6 cutoff control law (filter_cv.rs; depths from routing.json); audio-rate cutoff FM at 4x: worst alias -78.4 dB in scope (poly-mod <=50 %, fm <=2 kHz; thr -60), 2x -44.5; full depth -24.0 dB -> P5.6a (D-024); allocations 0
2026-12-11 P5.6a soft cutoff knee 0.3 fs (NlLadder4 default): full-depth cutoff FM alias -24.0 -> -62.6 dB at 4x (thr -60; 2x -58.1); <=50 % -78.5; self-osc pitch 0.66 cents; solver unchanged -80.7 dB (D-025)
2026-12-11 P5.7 per-voice filter tolerances (slots 10-12, x slop): offset 10 cents, CV scale 0.3 %, resonance 4.9 % sigma; slop 1 RMS within 5 % of sigma; service test 99.8 % in 7-9.5, 94.6 % of 5-voice sets within 1.5 marks; nominal threshold 8, trim +25.19; self-osc pitch 0.18 cents (D-026)
2026-12-11 P5.8 ngspice absent; cross-check vs continuous-time model (DOP853 rtol 1e-10): 4x worst -48.5 dB, 2x -36.5 dB, all linear warping (drive adds <=0.05 dB; 2x->4x 11.7-12.6 dB); report reports/filter-ct.json (D-027)
2026-12-11 P5.9 oversampling 4x default (D-028): 2x fails linear 1.84 dB (thr 0.5) and FM alias -57.3 dB (thr -60); 4x meets all (0.37 dB, 0.18 cents, -79.4 dB, -84.6 dB); NR 648 ns/voice/output sample at 4x = 6.4x realtime for 5 voices vs budget 40x -> P5.9a
2026-12-11 P5.9a filter CPU: Pade tanh + f reuse + linearised predictor + NR_TOL 1e-5 + 4-lane NlLadder4x4: scalar 132->62 ns, lanes 25 ns per voice-sample (modulated); 101 ns/voice/output sample at 4x vs target 42 -> not met, trade-offs in D-029; solver -66.2 dB, all filter thresholds met
2026-12-11 P5.10 filter audition page web/audition/filter.html: 13 rendered clips (sweeps res 0/5/7.5 + 2x, self-osc glide/keyboard, drive x0.25/1/4, bass line, cutoff FM, 5-voice slop 0/1) with spectrograms + manifest, 6.8 MB; Playwright chromium/webkit/pages-build pass
2026-12-11 P5.12a verifier finding fixed: cutoff FM test RESONANCE at 0/45/80/95 % of the self-osc threshold; filter.fm.alias_db -60.46 dB at 4x (was -79.44 at stale knobs; limit -60, margin 0.4 dB), 2x -57.08; D-030; P8.3 to re-measure
2026-12-11 P5.12 Phase 5 verifier PASS (second run, after P5.12a; first run FAIL on stale FM resonance coverage): check.py exit 0, reports regenerate byte-identically; linear 0.373 dB, selfosc 0.179 c, solver -66.16 dB, FM -60.46 dB
2026-12-11 P6.1 CEM3310 ADSR (D-006): RC segments, attack toward 1.5x peak cut at peak, retrigger from current level, f64 state (f32 stalled at 47 s settings); env.segment_time_error_pct 0.48 % worst over knobs 0-10 (limit 5); allocations 0
2026-12-11 P6.2 RELEASE switch + footswitch (SPEC 5.1, S3 2-9/1-4): env::effective_release_knob; on = programmed, off = minimum (1.5 ms) unless pedal down; pedal ignored when on; lifting pedal mid-release cuts it short at once; test within 2 samples
2026-12-11 P5.10a audition renders fixed: oscillator saw (0-10 V) now converted to voice units before the filter (was 5-10x overdrive + 5 V DC); re-rendered 13 clips; raw RESONANCE 0 sweep peak 0.99 vu, drive x1/x0.25 ratio 4.03
2026-12-11 P6.3 final VCA (SD431 read): Iabc via Q410 dead zone below V_EB (closed under 12 % env), diode-linearised limit at Id (headroom 1.39 vu, 1 vu peak -0.5 dB), bleed -80 dB; provisional values UNVERIFIED (D-031); CA3280 datasheet not in either scan; allocations 0
2026-12-11 P6.4 clicks (D-032, S3 2-9 read): instant VCA close detected -18.8..-36.8 dB re programme; minimal release (RELEASE off) 23.2-23.4 dB below it; knob >= 2 incl. retriggers <= -58.3 dB (envelope slope corners); fastest attack -44.8..-50 dB (allowed)
2026-12-11 P6.4a/b clicks phase-robust (verifier FAIL: events sat on zero crossings): 4 phases per case; worst re programme: instant close -0.0, RELEASE off -29.0..-29.1 (>= 23.2 dB below instant at every phase), retriggers <= -51.5 at stage changes (<= 0.1 ms), moderate <= -60.4, fastest attack -39.9..-40.2; smooth bound -50 dB (D-032 amended); supersedes the phase-0 numbers of the P6.4 line
2026-12-11 P6.5 Phase 6 verifier PASS (second run, after P6.4a/b): check.py green; independent 16-phase x 4-pitch click sweep within D-032 criteria (retrigger worst -51.6 dB); notes: thin margin on -50 dB bound, D-032 wording on D-006 fixed
2026-12-11 P7.2 noise per SD430/SD354: audio white with 7.58 Hz coupling HP, wheel noise 159 Hz LP gain 100/47; third-octave error mean 0.000 dB (wide bands), within 5 sigma per band; PSD independent of sample rate (wheel RMS 0.216 at 44.1/48/96 kHz)
2026-12-11 P7.3 output stage (D-033): 0.603 Hz AC coupling (-3.01 dB measured), DC step < 1e-3 in 3 s; 5 voices at VCA bound -> -1 dBFS, one nominal voice -17.8 dBFS; VOLUME law = final-VCA converter; hiss off by default, seeded -90 dBFS
2026-12-11 P7.1 mixer (D-034): 3280 Id off, tanh compression 1.5 % at +-11 mV; saw/pulse/triangle equal at OTA (triangle shifter gain 2 per SD431, SPEC 5.3 corrected); pulse inverted; DC-coupled saw; level linear in knob
2026-12-11 P8.1 LFO (D-035): 0.04-20 Hz exp (200 cycles in 10 s at 10); triangle +-1 via gain-2 shifter, saw 0..2, square 0..2.16 50 %; shapes sum; free-running; SPEC 3.5 corrected (triangle, not saw, shifted)
2026-12-11 P8.4 glide/bend (D-036): OTA tanh slew, 5 oct in 4.95 s at GLIDE 10, 2.75x per knob unit, tau = 0.05 oct / rate, GLIDE 0 3 oct in 0.12 ms, no overshoot; bend +-7 semitones, soft 20 % dead zone
2026-12-11 P7.3a/b P7.2a P7.1a Phase 7 verifier FAIL fixes: output HP state f64 (f32 stalled at 1.4e-3..3e-3 of a DC step, -56 dBFS worst), DC now < 1e-6 at 10 s for 0.1-7 vu at 44.1/48/96 kHz; hiss PSD rate-independent; AudioNoise band power within 2 % across rates; mixer saw peak 1.884 vu
2026-12-11 P7.4 Phase 7 verifier PASS (second run, after P7.3a/b, P7.2a, P7.1a): DC < 1.1e-11 of the step at 10 s across 22-192 kHz; noise/hiss PSD within 0.03 dB across rates; doc notes fixed (SPEC 7 register row, AudioNoise doc)
2026-12-11 P8.2 wheel-mod (D-037): SD354 source-mix currents (LFO 1.41 mA..0 at 9.4 V, noise 0 below 0.6 V..1.15 mA), OTA tanh + wheel VCA; depths from routing.json (freq 0.302 oct, filter 4.135 oct, PW 38.35 %); noise level placeholder
2026-12-11 P8.3 poly-mod (D-038): SD431 sources (saw/pulse/tri all on +, unipolar saw/pulse; env OTA limits at Id), routing per routing.json; P-MOD cutoff FM alias was -35.3 dB (saw) -> cutoff smoother 2x10 kHz in Hz: worst -61.17 dB; filter.fm re-measured -61.88 dB at 4x (was -60.46)
2026-12-11 P8.5 voice assignment (D-009) + unison: scripted sequences (rotation, repeat key, steal oldest, free before steal, reset to voice 1, 1/10 voices, unison low-note priority with retrigger rules)
2026-12-11 P8.6 Phase 8 verifier FAIL (documentation only; all numbers reproduced): fix tasks P8.6a-c added and done (D-038 knee fallback -42.82 dB and 2x effect recorded, SPEC 7 rows)
2026-12-11 P8.6 Phase 8 verifier PASS (second run): P8.1-P8.5 and fixes P8.6a-c; knee fallback -42.82 dB, 2x P-MOD -27.31 -> -51.76 dB re-measured; check.py exit 0
2026-12-11 P9.1 engine (5 voices default, full chain, D-039): pitch < 1 cent at 3 rates, release tail peak < 1e-3, Engine 56.7 KB; fuzz 1000 cases 0 failures (D-040 sub-audio DC rule)
2026-12-11 P9.2 patch model generated from controls.json (tools/gen_patch.py), versioned JSON, spec/init_patch.json; round trips Python, Rust and Python->Rust->Python
2026-12-11 P9.2a fuzz patches built from controls.json and validated by the patch model (incl. min/max extremes, set and retune events)
2026-12-11 P9.3 global settings (D-041): slop, stepped knobs, quality 2x/4x, voices 1-10, A4 415-466 Hz, MIDI channel, velocity; one test each; knob smoothing 5 ms; fuzz with random settings 1000 cases 0 failures
2026-12-11 P9.4 Retune: drift to 0, TUNE, assignment restart; after 8 s of slop-2 drift C4 back within 1 cent
2026-12-11 P5.8a ngspice 47 behavioural ladder: SPICE vs DOP853 worst -68.8 dB (median -94); NR 4x vs SPICE worst -48.46 dB (D-027 -48.5 confirmed); reports/filter-spice.json
2026-12-11 P9.5 BLOCKED: engine 5.00x -> 7.36x at 4x (10.26x at 2x) after 3 approaches (SIMD lane ladders, per-sample cuts, smoother skip; D-042); threshold 40x unreachable, ladder alone > budget; options in BLOCKERS.md
2026-12-11 P9.5 PASS after re-base (user chose option A, D-043): cpu.native_realtime_factor 7.38 >= 5 (was 40); wasm desktop threshold 15 -> 3; mobile H3 gate unchanged; tests/python/test_p9_cpu.py
2026-12-11 P5.11 user listened to all 13 filter clips: sounds good; sweep_res7_5_2x 'wobbly at low cutoff'; asked for defect examples (notes transcribed to refs/listening-notes.md)
2026-12-11 P5.13 notes answered (D-044): 2x vs 4x low-cutoff ripple identical (0.60 max both), diff -24..-42 dB -> resonance ringing, not an artifact; no DSP change
2026-12-11 P5.13a listening guide (web/audition/guide.html): 8 pairs, each defect measured present/absent (9 pytest), Playwright chromium+webkit
2026-12-11 P9.6 verifier PASS (check.py exit 0; fuzz 1000/0 failures; native 7.33x; tuning, retune, determinism spot checks). Notes fixed: Retune now covers voices above the count (test retune_covers_voices_above_the_count), setting_slop dead code removed, cpu-bench.json threshold_min 40 -> 5
2026-12-11 P12.1 27 original presets (presets/factory, index with category/demo): bells 4, sync leads 3, resonant basses 4, pads 4, unison 3, percussion 4, LO FREQ mod 3, brass, keys; all validate and render (reports/presets/, reports/presets.json), 0 non-finite
2026-12-11 P12.2 levels tuned: 25/27 within ±3 LU of median -30.25 LUFS (BS.1770 meter, checked against the -3.01 LKFS reference); 2 noted exceptions (Squelch -5.3, Closed Hat -11.6 LU); max peak 0.19
2026-12-11 P13.2 60-min held chord, slow modulation, slop 1: level worst minute 0.18 dB, last vs first 10 min -0.03 dB, DC 2.2e-5, drift RMS 1.59 cents (peak 5.84); thresholds D-047
2026-12-11 P10.1 WASM ABI 2, simd128, no imports; 201,368 bytes at opt-level 3 (187,299 at "s", D-046)
2026-12-11 P10.2 AudioWorklet host, SAB ring + MessagePort fallback; Playwright tone in both modes (rms > 0.01), modes bit-identical, Pages build plays via fallback (D-045)
2026-12-11 P10.4 Web MIDI (software input in tests; notes, bend, mod, pedal, channel), computer + on-screen keyboard, one router; 4 Playwright tests
2026-12-11 P10.5 CPU meter (load, worst quantum) from the worklet; WASM 3.90x real time in desktop Chromium (>= 3.0)
2026-12-11 P10.6 native/WASM parity max abs diff 0.0 (bit-exact) in 3 cases: 48k/4x live sets, 44.1k/2x/8 voices/slop 2 patch load, 96k unison
2026-12-11 P10.3 lifecycle (gesture start, iOS unlock, resume on visibility/gesture): 5 tests pass in Chromium locally and 13/13 audio tests in WebKit on Linux CI (run 48808628536) at 44.1/48/96 kHz
2026-12-11 P10.8 service-worker COOP/COEP shim for Pages: static build isolated after one reload, audio via SAB; with service workers blocked the message-port fallback plays (Playwright pages-chromium)
2026-12-11 P10.7 verifier PASS (check.py exit 0; WASM 3.94-4.08x; parity 0.0 incl. verifier's own Chromium worklet cross-check at 44.1/48/96 kHz; WebKit CI run on HEAD 48812381356 13/13, supersedes the run cited for P10.3)
2026-12-11 P13.4 quality governor: mean load > 0.7 or a quantum over real time for 2 meter reports (1 s) drops 4x -> 2x and tells the user; Playwright: simulated 2.5 ms/quantum overload triggers it, idle does not (Chromium; WebKit CI project)
2026-12-11 P11.1 panel generated from controls.json (gen_patch.py writes web/src/generated/controls.ts): 11 sections in spec order, 53 controls with roles/labels/ranges/defaults, physical-unit readouts, own styling; Playwright 6 tests + screenshots at 1440x900, 844x390, 390x844
2026-12-11 P11.2 knob/wheel interaction: drag (200 px full range), fine x0.1 with Shift or two fingers, double-click/double-tap default, wheel 2 steps/notch, arrows/PageUp/Home/End, value bubble in physical units on hover/focus/touch, pitch wheel springs back; 7 Playwright tests (Chromium + WebKit)
2026-12-11 P11.3 Programs view: 27 factory + user programs (localStorage), search, load as program change, edited flag, Save/Save as/Rename/Duplicate, export/import in the versioned patch format (TS port of patch_model rules); factory files stored canonical (snapped); 5 Playwright tests
2026-12-11 P13.1 fuzz: 10,000 random cases x 1 s (seed 1301) and 50 extreme cases x 10 s (seed 13: every mod route at full, resonance 8-10, 10 voices, slop 2, A4 415/466), 0 failures (reports/fuzz-p13-*.json)
2026-12-11 P11.4 settings sheet (voices, analog imperfection, filter quality, knob mode, A4 415-466, MIDI channel, velocity; stored, applied at start and live; Reset) + Retune button tested to reach the engine; WASM ABI 3 adds read-back (fivefold_get, fivefold_setting) as the debug hook, Synth.debug(); 8 Playwright tests (sheet in Chromium+WebKit, engine read-back in Chromium); wasm 205,162 bytes
2026-12-11 P11.5 mobile layout: swipe pages per section + section strip chosen over zoom/pan (D-049: zoom-to-fit gives 28 px knobs at 844x390, 13 px at 390x844; pages keep 48 px knobs); all touch targets >= 44 px; keyboard strip 7-15 white keys with octave shift; landscape page + keyboard fit 390 px; 8 Playwright tests (Chromium + WebKit)
2026-12-11 P11.6 accessibility: axe (WCAG 2.1 A/AA) 0 violations at 1440x900, 844x390, 390x844 and with the settings sheet open; Tab reaches all 53 controls in panel order; focus ring; aria-valuetext in physical units, aria-pressed on switches; 7 Playwright tests (Chromium + WebKit)
2026-12-11 P11.7 wiring: all 53 controls operated through the panel change their engine parameter (debug read-back: knobs/wheels to max and min, switches both ways, pedal held/released, Retune via P11.4 test); program load sets every patch value; pitch wheel +7.0 st (ratio 1.4999), wheel-mod vibrato spread 1.47 vs 1.0006 off; 3 Playwright tests
2026-12-11 P11.8a Osc B Frequency readout in Hz when Lo Freq is on (0.09-46 Hz, D-017), re-rendered on switch change and program load; controls.json effect.target (schema extended); Playwright test (Chromium + WebKit)
2026-12-11 P13.3 profile (part_bench) + filter resamplers in SIMD lanes across voices, output bit-identical (tests): native 7.20x -> 7.79x at 4x, 10.00x -> 10.46x at 2x; WASM (Node) 3.94x -> 4.18x, 5.56x -> 5.78x; wasm 227,622 bytes (D-050)
2026-12-11 P11.8 Phase 11 verifier PASS (second run, after fix task P11.8a for the first run's one finding): check.py exit 0 on ca4335e, 82 targeted Playwright tests pass, no threshold changes, no spec mismatches
2026-12-11 P14.1 listening page web/audition/index.html: all 27 factory presets with their offline renders (16-bit WAV, TPDF dither, built by tools/build_audition.py in check.py and CI, 9.7 MB) and live play (program change + the same demo phrase, keyboard/MIDI/computer keys); tests: every file served and RIFF/WAVE, plays, live play reaches the engine, Pages build serves every render
2026-12-11 P13.4a fallback flake fixed: CI meter logs show late quanta at mean load 0.17-0.43 (host pauses); governor counts a late quantum only at mean >= 0.5 (D-051); governor rule test; WebKit CI green on 3 runs of fa90619 (1 push + 2 dispatched), each of which the old rule would have failed
2026-12-11 P14.2 final verifier pass: PASS (check.py exit 0; re-ran extreme fuzz 0/50 failures, 60-min stability reproduced exactly, LO FREQ 0.0907-46.44 Hz, filter calibration 440.000 Hz; hard rules clean); non-blocking notes fixed as P14.2a-c
2026-12-11 P14.2a D-051 restated: worklet meter clock is Date.now() (1 ms; logged as `meter timer: date`), peak > 1 only proves > 2 ms; real late quanta in CI read 4-9 ms at mean 0.27-0.43
2026-12-11 P14.2b D-005 points to D-012/D-039 for MASTER TUNE's +0.071 semitone centre
2026-12-11 P14.2c native CPU re-measured after D-050: 7.84x High (threshold >= 5), 10.47x Standard
2026-12-11 P14.3 REPORT.md: generated by tools/make_report.py (check.py step) after the P14.2 sign-off; summary, what was built, all 24 thresholds with measured values, CPU and loudness plots (reports/report/), all 51 decisions, open items, UNVERIFIED register and product differences; staleness test
2026-12-11 P14.6 PASS key map setting: 17 note keys + octave down/up learned by position (KeyboardEvent.code) in Settings, swap on conflict, localStorage, listening page too; keymap.spec 8 tests chromium+webkit, axe clean
2026-12-12 P14.7 PASS FM bells synced (D-052): pitch spread over C3-C4 was up to 12 semitones (Glass Bell), now 0.0 for all four; levels +0.52/-0.34/-1.73/+0.69 LU; check.py all PASS except web-test cpu.spec (WASM RTF 2.96-2.99 in the parallel suite, same 2.97 with the change stashed: machine load from other apps; 4.25 alone)
2026-12-12 P14.8 PASS computer keys play the keys shown: shared octave with the on-screen strip, key letters on the strip; keymap.spec 10 tests chromium+webkit, axe clean; check.py all PASS except web-test cpu.spec WASM RTF 2.97 (machine load, fails identically at HEAD~1; 4.25 alone)
2026-12-12 P15.1 PASS D-053; controls.json section "arp" (extended) with 8 controls, scope "extended" in schema/validation/gen; params.rs Live gains them; not stored in programs
2026-12-12 P15.2 PASS engine/src/arp.rs: 13 patterns, 1-4 oct, 40-240 BPM, 6 divisions, gate, swing, latch; 9 unit tests (grid within 1 sample over 2M samples, gate/swing lengths exact)
2026-12-12 P15.3 PASS arp between keys and allocator, handover on/off, allocation guard covers it; render CLI via set events; fuzz now sets the arp (D-054: draining DC step not flagged); fuzz 1000 cases seed 7 1 s: 0 failures
2026-12-12 P15.4 PASS Settings → Extended features (off by default) shows the Arpeggiator pane + mobile strip page; extended.spec 4 tests chromium+webkit, arp-audio.spec plays steps; wiring/a11y cover the pane; check.py all PASS
2026-12-12 P15.5a PASS arp note list: distinct notes in ascending pitch over all octaves (D-053 amended); Random compares notes, Walk always moves; tests {60,72}x2 (200 steps, 0 repeats), {60,80}x2, {60,120}x2
2026-12-12 P15.5b PASS Chord steps through real octave blocks; {60,120}x3 = [60,120],[72],[84]
2026-12-12 P15.5c PASS arp-on handover releases every key the allocator holds (Allocator::is_held); 17 keys poly and unison: 0 gated after release; Arp::clear removed
2026-12-12 P15.5d PASS tests/python/test_p15_arp.py: render CLI arp onsets 7-22 samples after the 6000-sample grid, gate gaps, C4/G4 alternation; arp off holds the chord
2026-12-12 P15.5e PASS mobile.spec extended-on variants (swipe pages incl. Arpeggiator tab, 44 px targets): 24 passed chromium+webkit
2026-12-12 P15.5f PASS D-055: cpu real-time factor runs alone in project chromium-cpu after the suite; alone 3.31/3.32/3.36 (min 3.0), was 2.77-2.99 beside 8 workers; check.py all PASS
2026-12-12 P15.5g PASS D-055 corrected: WASM real-time factor in its own invocation (web/bench, playwright.cpu.config.ts, check.py step web-cpu); 5 suite + web-cpu rounds: suite exit 0 each, factor 3.81/3.80/3.79/3.78/3.77 (min 3.0); check.py all PASS incl. web-cpu
2026-12-12 P15.5 PASS verifier third pass: Phase 15 signed off (first pass FAIL -> P15.5a-f, second FAIL -> P15.5g); check.py exit 0 x4 web-test+web-cpu, factor 3.77-3.81; fuzz 300 seed 13 0 failures; low notes left: Pinky/Thumb place after a mid-run change (arp.rs build), keys past 16 not re-sounded on arp off (D-053)
2026-12-12 M1 done: check.py ~4 min (cargo test 125→6 s, pytest 420→153 s), fuzz per-control streams, scoped verifier, stop-hook quiet window, CLAUDE.md rewritten (D-056)
2026-12-12 M2 done: crates/kit + web/src/kit, WASM ABI 4 (inst_*), Fivefold as first instrument; cargo 199 + web chromium 91 green (D-057)
2026-12-12 M3 done: lander at /, Fivefold at /fivefold/; lander and Pages tests pass
2026-12-12 M4 done: Kettle plan (docs/instruments/kettle/PLAN.md), phases K0–K5 in TASKS
2026-12-12 K0.0 user approved the Kettle plan ("Yes, start K0")
2026-12-12 K0.1 done: tools/instruments.py registry; gen_patch/patch_model per instrument; kit::params (ControlInfo, Kind, quantise) shared; toy-instrument test generates params.rs, init patch, TS table
2026-12-12 K0.2 done: kit::Instrument gains ID/PATCH/PATCH_VERSION/SETTLE_S/DEFAULT_SEED/with_settings/is_action/setting_range; render CLI generic (--instrument, --setting, action events): 5 Fivefold cases bit-identical to the old binary; build_wasm, fuzz (--instrument, SETTINGS_MAKERS), parity per instrument
2026-12-12 K0.3 done: web/tests/instrument-ui.spec.ts over every lander instrument (20 tests per instrument per browser, chromium + webkit green); duplicate Fivefold panel/a11y/mobile checks removed
2026-12-12 K0.4 verifier PASS (feature, base 3db8fd1): 0 blocking, 8 non-blocking; own 5 render cases bit-identical to 3db8fd1 → K0.5
2026-12-12 K0.5 done: 7 of 8 findings fixed (setting_step, named errors, parity named settings via render --metrics settings, Octave-down test, PLAN/doc comments); #7 (CLI builds a probe engine for setting defaults) kept: once per run, no measurable cost
2026-12-12 K1.2 done: spec/kettle/{SPEC.md,sources.md,controls.json}: 44 controls (6 sections), 24 jacks (15 in, 9 out); 10 UNVERIFIED controls provisional per D-058, clone features per D-059; controls lint generic (sources per instrument, jacks in the schema); test_k1_controls.py 6 passed
2026-12-12 K2.3 done: dsp::decay_env (RC attack-decay, f64 state); decay 1 ms–10 s and attack 1 ms/100 ms within 2 % (+1.5 samples); velocity peak linear, decay ×(0.8+0.2v); velocity 0 silent; retrigger continuous; D-060. Render-level check split out as K2.4a
2026-12-12 K1.3 verifier PASS (hardware, base 11ae796): 0 blocking, 10 non-blocking; all 24 jack ranges and the main facts checked against the fetched sources → K1.4
2026-12-12 K1.4 done: all 10 findings fixed (SPEC §3 normals and §5 UNVERIFIED list, citations, RUN gate, taper convention, selector levels, lint refs, jack ranges test)
2026-12-12 K2.2 done: dsp::vco (blosc tri/square ±5 V, 1 V/oct, linear FM 209 Hz/V not through-zero, sync), dsp::pink (Kellet, corners in Hz: −3±0.5 dB/oct 50 Hz–10 kHz at 44.1–192 kHz), dsp::softsat (9 V tanh); tracking 0 cents C1–C7; FM depth 0 bit-identical; D-061
2026-12-12 K2.1 done: dsp::ladder_bjt (bipolar ladder, secant ZDF, LP/HP): slope LP 23.97 / HP 23.49 dB/oct; LP osc from r 0.8, THD 0.26 % at full; HP osc 990 Hz at cutoff 1 kHz only; aliasing −103 dB at 4x; 400 random settings bounded; D-062. Engine-level fuzz runs with K2.4
2026-12-12 K2.4 done: crates/kettle (voice at 4x/2x/1x, map laws checked against controls.json, AC-coupled output) + crates/kettle-wasm (85 kB); render CLI renders Kettle hits; allocation guard 0 at 48/96/192 kHz; WASM RTF 23.5 in Node (test_k2_wasm_rtf, min 10); fuzz 230 cases 0 failures and fuzz test per instrument; fuzz draws the instrument's actions; D-063
2026-12-12 K2.4a done: tests/python/test_k2_envelopes.py, measure_env on renders (VCA amplitude, VCO and self-oscillating VCF pitch): VCA decay 10 ms/316 ms/2.51 s, VCO decay 13.6/185 ms, VCF decay 79/631 ms all within 0.2 %; VCA attack 0.99 ms / 100 ms; hit aligned with the engine's stated latency (new kit::Instrument::latency_s, render metrics)
2026-12-12 K2.5 verifier PASS (hardware, base 4d4c302): 0 blocking, 11 non-blocking; own probes: HP oscillates only for cutoffs 895–1093 Hz, envelope peaks scale with velocity, WASM RTF 23.7 → K2.6–K2.8
2026-12-12 K2.6 done: 8 of 11 findings fixed (docs, rate-independent noise-mod depth, kit wording, velocity test); #6 (ladder constants → config struct) deferred to a second user (D-062); #9/#10 → K2.7; #7 → K2.8
2026-12-12 K3.1 done: kit::stepseq (f64 step phase, sub-sample step times; kit grid 2/8/700 Hz within 0.001 sample) in the Kettle engine: steps fire at the oversampled sub-sample; engine grid within ±1 sample at 8 Hz and 700 Hz; RUN plays the current step, ADVANCE moves the pitch without playing, TRIGGER plays without moving; velocity 0 silent
2026-12-12 K4.1 done: kit::patchbay (D-064) in the Kettle engine with 15 in / 9 out (jacks.rs, order checked against controls.json); the 4 normals work unpatched and break with a cable; 1 V/oct 2.00x; external clock 19–21 steps/2 s at 10 Hz; RUN/STOP gate starts silent and stops; 0 allocations with all inputs patched (D-065)
2026-12-12 K3.2 done: MIDI clock in (clock_source setting; START plays step 1 on the first tick, CONTINUE resumes, STOP holds); steps on exactly the expected ticks for SCALE 24/12/8/6/4/3 (20 steps each); WASM ABI 5 (inst_midi_realtime), render event `midi`, web MIDI forwards clock/start/continue/stop through the router (D-066)
2026-12-12 K3.3 done (engine part): stopped sequencer: a note is a hit at its pitch (C5/C4 = 2.00x) and velocity (peak within 0.03 of v/127), PITCH/VELOCITY/TRIGGER outputs follow; ignored while running (D-067). The Playwright part needs the Kettle page and moved into K5.1's acceptance
2026-12-12 K2.7 done: range ends on renders (tests/python/test_k2_ranges.py): VCA 10 s → 10.0 s, VCO 6 s → 6.00 s, VCF 10 s → 9.99 s (log slope against an unhit reference), VCO 1 ms → 1.007 ms (+0.7 %, 192 kHz); pink slope on the output at 192 kHz −3.14 dB/oct, ripple 0.49 dB (Welch, pink/white ratio)
2026-12-12 K3.4 verifier PASS (feature, base 7115eb3): 0 blocking, 8 non-blocking; probes: grid ≤1.000 sample at 44.1–192k, tempo change keeps phase, SCALE change mid-run, 0 allocations on MIDI paths → K3.5, K5.0
2026-12-12 K3.5 done: ADV/CLOCK cable replaces the MIDI clock (no double steps); CONTINUE and gate start restore the step's PITCH/VELOCITY outputs; allocation guard covers clock_source=1 + midi_realtime; running-sequence renders repeat per seed; Playwright: handleMidi forwards F8/FA/FB/FC only
2026-12-12 K2.8 done: output soft limit above 0.9 FS (D-068): 500 random patches at 44.1/48/96 kHz peak ≤ 1.000 (was 1.17); worst-case patch 0.66–0.85; normal levels untouched
2026-12-12 K5.0 done: kit key map stored as kit.keymap.v1, migrated from fivefold.keymap.v1 on load (Playwright, chromium+webkit 22/22); coi session key and kit doc comments name no instrument; kit grep clean apart from the migration's old key
2026-12-12 K5.1 done: /kettle/ page from the kit (panel, 8-column step grid with lights, transport, programs, settings: MIDI channel + clock source, keyboard strip), lander card; engine indicators step/running via WASM ABI 6; controls.json `choices` for named stepped readouts; Playwright: generic instrument-ui specs for Kettle (chromium+webkit), kettle.spec 3, kettle-audio.spec 4 (lights, MIDI clock, play mode + channel), lander lists both (D-069)
2026-12-12 K4.1a done: patch format v2 with `cables` (Python/Rust/TS models, D-070); kit jack API + WASM ABI 7 (inst_set_cable etc.); render CLI applies cables (0 V cable at EXT AUDIO silences the hit; --dump-patch keeps them); Kettle parity cases (sequencer + cables at 44.1k, MIDI clock at 96k): native = WASM, max diff 0.0
2026-12-12 K4.2 done: kit ui/patchbay.ts (24 jacks, drag/tap/keyboard, cable list, D-071); programs save/export/import cables (v2), edited flag counts cables; Synth.setCables + debug cables; Playwright: 6 patch bay tests (desktop, 390 px touch phone, round trip) chromium+webkit, engine cables via debug hook
2026-12-12 K4.3 PASS: K4 verifier (feature, base 94f4e65), no blocking findings; 6 non-blocking -> K4.4
2026-12-12 K4.4 done: gate inputs read 0 V when unplugged (engine test), web refuses cables:null, touch-drag test (chromium CDP), setCables sends changes only, check.py 'clean (reports regenerated)', key map migration generic, kit README trait row
2026-12-12 K5.2 done: 12 Kettle factory programs (kick, snare, tom, hat x2; bass x2; FM clang; filter melody with PITCH->VCF MOD cable); peaks 0.10-0.27, LUFS -31.7..-26.8 (median -29.4, all within ±3 LU); melody pitch error < 0.11 st; per-instrument banks; kit listening page; /kettle/listen/ (D-072)
2026-12-12 K5.4 done: MIDI out of hits (kit input/midiout.ts; engine indicators hits/pitch_v/velocity, D-073); Playwright mock output: notes 60@127 and 72@64 on channel 3, none for velocity 0, every note ended, nothing when off
2026-12-12 K5.5 FAIL (first run): K5 verifier, 2 blocking in K5.4 (note-off sent with MIDI out off; channel change left a stuck note) -> K5.4a
2026-12-12 K5.4a done: both blocking fixed with Playwright tests (off: zero messages after stop; channel 3 notes all end on 3); stopped hits not sent (no MIDI-in echo loop); WebKit CI race in the MIDI clock test fixed (wait for the engine's clock source before START)
2026-12-12 K5.5 PASS: K5 verifier re-run of the failed items (both K5.4 blocking fixed, no new blocking); open notes: no output choice (-> K5.6), the hit count restarts with audio (harmless)
2026-12-12 K5.6 done: MIDI out port setting (all outputs or one by name; a disconnected saved port stays listed); Playwright with two mock outputs
2026-12-12 L1 done: Kettle compact module 1553x385 px (was full-width 3440x~760 plus keyboard); programs dropdown (kit ProgramsOptions.dropdown); WASM RTF in Node: Kettle 25.3x (about 4 % of a core), Fivefold 5.3x (about 19 %)
2026-12-12 K1.1 done: the original's manual in refs/kettle/ (44 pages, user-requested download); lever directions and the 3x8 bay taken from p.8
2026-12-12 L2 done: scale knobs, levers, values setting (off), tempo BPM, grid bay; Kettle module 1411x438 px
2026-12-12 R1 done: rack 2x2 at 3440x1392 uses 3424x995 px with all four slots; Kettle plays on the shared context; rack.spec 6/6
2026-12-12 V1 done: Skillet 43 controls/32 jacks, Colander 56/32, Whisk 45/32, from the owners' manuals; preview schema test 3/3
2026-12-12 K1.1a done: all Kettle numbers match the manual; 2 UNVERIFIED rows settled (VCO/VCF attack 1 ms, normals); 15 rows remain (not in the manual); no engine change (D-076)
2026-12-12 L3 done: push buttons in the desktop look; Kettle's Run/Trigger/Advance one style, only Run lit
2026-12-12 L4 done: cable list as a dropdown ("Cables: n"), status line for screen readers only
2026-12-12 L5 done: panels drawn at the original's places from controls.json layout/at (D-077); faces within 0.5 mm; phones unchanged
2026-12-12 L6 done: Kettle, Skillet, Colander, Whisk measured from the manuals' vector drawings (42/44, 43/43, 56/56, 45/45 placed); rack of four fits 3440 × 1392
2026-12-12 S0 done: Skillet PLAN (6 phases, 46 tasks) and SPEC (34 UNVERIFIED rows) from the owner's manual and one review
2026-12-12 C0 done: Colander PLAN (6 phases, 35 tasks) and SPEC (30 UNVERIFIED rows) from the owner's manual and four articles
2026-12-12 W0 done: Whisk PLAN (6 phases, 37 tasks) and SPEC (36 UNVERIFIED rows) from the owner's manual and two reviews
2026-12-12 L7 done: Kettle's two clone extras placed in free panel space; no strip under the face (D-078)
2026-12-12 N1 done: three plans merged into TASKS.md; shared kit phase J (10 tasks + sign-off) first
2026-12-12 R3a done: any module in any number of rack slots; programs ids per slot; computer keys follow the last slot touched (D-079)
2026-12-13 J1 done: kit::gate (Gate, Pulse) and kit::law (check_laws behind feature check); Kettle uses them, renders unchanged
2026-12-13 J2 done: kit::midiclock (fractional ticks per step, StepIn, tick period, timeout); Kettle's MIDI clock on it
2026-12-13 J3 done: kit::mono MonoNotes (last/low/high priority, 16 held)
2026-12-13 J9 done: kit::quantize Scale (cent tables above a root)
2026-12-13 J10 done: LadderConfig with HP Window (D-062 default) or Flat with an LP blend; flat HP no peak, 250 Hz −49 dB at r 0
2026-12-13 J4 done: WASM ABI 8 midi_message (channel messages, song position) from Web MIDI and render files; Kettle and Fivefold renders unchanged
2026-12-13 J5 done: patch format v3 data blocks in Python/Rust/web models, ABI 8 inst_data_*, render and parity renderer apply them; Fivefold/Kettle patches unchanged
2026-12-13 J6 done: parameter buttons (momentary multi-pointer, touch latch, cycle with light row, tri-state, long press/Shift+Enter second functions); buttons.spec 22 pass
2026-12-13 J7 done: kit light rows from indicator codes (index, span, bits); Kettle step lights moved onto them, Kettle specs unchanged
2026-12-13 J8 done: no-cable jack (MIDI IN) drawn with its light, refused by drag/tap/keyboard/program; Colander and Whisk MIDI In use it
2026-12-13 S1.2 done: D-083 settles Skillet voice rows 1-20; LFO law matches [SM p.50] within 3 %
2026-12-13 S1.3 done: D-084 settles Skillet sequencer/jack/MIDI rows 21-34; swing pages reconciled
2026-12-13 R2a done: ABI 9 external jack values; Kettle input driven from outside acts as a cable (5 pulses -> 5 hits); renders unchanged pending check
2026-12-13 J1 completed after verifier FAIL: kit::gate sub-sample edge time (1e-3 sample on a ramp) and opt-in minimum slope (0.5 V/ms ramp ignored, 2 V/ms clocks); kit comments no longer name an instrument; J12/J13 hold the non-blocking findings
2026-12-13 R2b done: one worklet hosts several engines; cables between them at the block rate; host-audio.spec passes
2026-12-13 R2c done: rack cables between slots, drawn across the middle, saved, sent to the engine host; rack-cables specs 5 pass (chromium + webkit)
2026-12-13 R2 done: cables between rack modules (R2a–R2c, D-085)
2026-12-13 J11 PASS on re-run (2 failed items fixed); gate reset clears edge time, step-from-above edge time 0 tested
2026-12-13 J12 done: midiclock in samples (< 1 sample, 60-240 BPM), ladder onset sustain test, Kettle ladder config explicit
2026-12-13 J5a done: programs keep data blocks (save, select, export v3, import, edited flag); programs-data.spec passes
2026-12-13 R3 done: MIDI channel per rack slot, floating keyboard on the Keys slot; rack-midi.spec passes (chromium + webkit)
2026-12-13 R4 done: five rack themes, per rack and per slot, kept; axe WCAG clean on each (rack-theme.spec 6 pass)
2026-12-13 S1.4 done: Skillet controls.json in engine form (48 controls, 32 jacks), params.rs generated in crates/skillet; D-087 octave
2026-12-13 S1.5 done: Skillet jacks match SPEC §3 (32, ranges, normals); UNVERIFIED cite decisions
2026-12-13 S2.1 done: input-tapped HP (23.5 dB/oct, fc/4 +49 dB with resonance, +12 dB peak at r 0.6); flat band from 100 Hz (D-088)
2026-12-13 S2.2 done: Skillet VCO, tracking ±0.01 cent over 6 oct, 4 kHz saw alias −134 dB at 2x; jack span per D-089
2026-12-13 S2.3 done: LFO 0.1–350 Hz (CV 0.185–189 Hz), square alias −88 dB at 300 Hz, noise 1.7 V RMS flat ±1 dB, mixers linear
2026-12-13 S2.4 done: Skillet EG ends within 0.5 % (1.26 ms–3.015 s, 1.25 ms–7.00 s), ASR/AD modes, VCA and VOLUME laws
2026-12-13 S2.5 done: Skillet mod routing, glide τ within 1 % (1 ms–3 s), accent +1 V / ×1.4
2026-12-13 S1.6 PASS (re-run): first pass FAIL on run_stop latching; now a momentary button; D-090 jack ranges; follow-up V3 readout curves
2026-12-13 S2.6 done: Skillet engine + WASM (107 kB, RTF 22.5), render CLI note+bend, parity exact (2 cases), fuzz 150/0, alloc guard 0; tracking within 5 cents at notes 48/60/72
2026-12-13 S2.7 done: Skillet render measurements (EG and glide ends within 5 %, LP self-osc 0.98–0.99 × cutoff); output 0.06 FS/V so the self-oscillating HP stays below the knee (D-091)
2026-12-13 S2.8 PASS: Phase S2 (Skillet voice) signed off, no blocking items; follow-ups S2.9 (VCF output level vs the manual's ±5 V) and S2.10 (engine-level EG and accent tests)
2026-12-13 S3.1 done: Skillet pattern model and memory, 4 playback orders, data blocks pattern + 8 banks relative to init (D-092)
2026-12-13 V3 done: squared/audio value curves and off_at_min in kit law, schema, Python and web readouts; Skillet VCO MOD 0.25 oct/V and VOLUME −22.2 dB at centre
2026-12-13 J13 done: Skillet is the first engine with MIDI messages and data blocks: bend through a render file, midi_message/data/set_data in its allocation guard; no Skillet jack is cable: false
2026-12-13 S3.2 done: kit::stepseq swing warp, ratchets, gate-offs and ties via tick_with/Host; manual's 66 % 1/8T example within 1 sample; ±100 % plays one parity
2026-12-13 S3.3 done: Skillet internal and MIDI clocks; steps within 1 sample at 20/120/300 BPM and on their ticks for all 24 divisions; swing 66 % 7920/4080 samples; TEMPO divider (D-094)
2026-12-13 S3.4 done: TEMPO jack modes; CV 20/300 BPM at both range ends, a step per SCA edge (0.25 V/ms ramp ignored), ratchet 2 at half the pulse period, ppqn 4/24, analog > MIDI > internal, step address bands, pre-arm (D-095)
2026-12-13 S3.5 done: transport (pause/resume next step, RESET repeat, HOLD), jacks at 3.2 V with last action winning and RUN/STOP clocking, live accent/mute/ratchet 3, transpose +1 V from note 60, delayed/immediate pattern change with and without saved timing (D-096)
2026-12-13 S3.6 done: KB mode and record; the KB-mode tutorial replayed gives its 8-step pattern (gates 1,T,1,1,1,1,T,4; accent 1, glide 3, rest 5, ratchet 2 on 6) and 6 gate rises per pass (D-097)
2026-12-13 S3.7 done: STEP mode; the STEP-mode tutorial replayed gives end 8, rests 5/8, G tied on 2, glide 3, accents 1/4/7, ratchet 2 on 6; KB x3 rotates the rests to 2/5 and STEP x3 back (D-098)
2026-12-13 S3.8 done: pattern/bank select, save (1 s hold; arrows/SHIFT+step/BANK+step; confirm/cancel; running sequencer kept), save modes manual/auto/write protect, restore/initialize; kit knob `alt` second functions: SHIFT held turns TEMPO into Swing and back in Playwright (D-099)
2026-12-13 S3.9 done: MIDI in per message (notes −5..+5 V, transpose, record/edit with velocity accent 96, PC 1–64 patterns and 71–86 ASSIGN, CC 5/64/65, pressure/CC 1/2/4/7/bend kept, LED 30 ms); Playwright part moved to S5.1 (D-100)
2026-12-13 S3.10 done: 13 setup settings with SPEC §2.5 defaults, every value round-trips, PPQN limited to 1–14/24/48 (render refuses 20), web settings form round trip (D-101)
2026-12-13 S3.11 PASS: verifier at 0b240fc, no blocking findings; 4 non-blocking → S3.12, 1 → S4.2
2026-12-13 S4.1 done: bay through the engine, 10 tests: the four normals made and broken, every CV input's span (VCF 632 Hz centre, 1 V/oct, LFO 0.18–190 Hz), GATE thresholds, output levels ±5 V nominal (BLEP ringing to ~7 V, D-102)
2026-12-13 S3.12 done: alloc guard over panel/memory/MIDI/TEMPO jack paths 0 allocations; a queued pattern change applies at STOP; restore/initialize reset timing asserted; CC 123 clears the pedal mask
2026-12-13 S2.9 done: VCF output stage holds the HP at 5.50 V (was 10.7–13.9 V), output scale 0.08 FS/V, worst of 500 random patches 0.882 before the limiter (knee 0.9) (D-103)
2026-12-13 S2.10 done: SUSTAIN ON holds 7.5 V through legato keys and the GATE jack, OFF retriggers each note and jack edge from the current level; accent +2.92 dB RMS
2026-12-13 S4.2 done: ASSIGN 16 sources, clock 6000/12000/24000-sample periods with 5 ms pulses, swing 9000/3000 locked or straight, PC 71–86 hold until the sheet's value changes (D-104)
2026-12-13 S4.3 done: dummy plug = output index O reading 0 V; EXT AUDIO noise normal rms < 1e-3 when plugged; "none" round-trips in Rust, Python and web; Playwright 2 tests (D-105)
2026-12-13 S4.4 done: LP sine source octave ratio 2.000, H2 < −56 dB; PULSE→EXT AUDIO blend 0.53/0.55 R² 0.9993; VC MIX 0..5.000 V; HP feedback recipe not met (loop gain ≤ 1), recorded as D-106 and S4.4a
2026-12-13 S5.1 done (rack module → S5.1a): /skillet/ page; engine lights as LED bits (leds.rs, 4 tests); page spec 4 tests in Chromium (WebKit audio in CI); the first arrow after Start audio was eaten (fixed) (D-107)
2026-12-13 S4.5 done: Skillet bay 8 × 4 in order (rows level within 2 px), 14 inverted outputs, 4 circled gate inputs, cables and dummy plugs round-trip through export/import; same bay in the rack (D-108)
2026-12-13 C0.4 done: dsp::ad_env with lockout, gate hold and held; 6 tests; no options = decay_env within 1e-6; Kettle untouched (D-109)
2026-12-13 C0.5 done: kit::clockdiv dividers 1..16 with OR/XOR merge; 6 tests; /2 /3 /5 /7 repeat after 210 pulses (D-110)
2026-12-13 S4.6 PASS: Skillet phase S4 verifier, no blocking; probes match SPEC §3 (1V/OCT 8.5 Hz–8.37 kHz, cutoff +5 V 20.2 kHz); follow-ups S4.6a (done), S4.6b
2026-12-13 S4.6a done: ASSIGN MIDI cases at +5 V, sine purity bound −40 dB, comments, S5.7 deps S4.4a
2026-12-13 C1.1 done: Colander controls.json in the engine form, 56 controls, 32 jacks (17 in); crates/colander params; registered without an engine
2026-12-13 C1.2 done: D-111, SPEC §5 rows 1–10, 30, 31 provisional values
2026-12-13 C1.3 done: D-112, SPEC §5 rows 11–29 provisional values
2026-12-13 C0.8 verifier FAIL (kit comment named an instrument): fixed; gate-hold option change now decays (7 ad_env tests)
2026-12-13 C0.8 PASS on re-run (the one blocking finding fixed)
2026-12-13 C1.4 PASS: Colander control table checked against SPEC §1–§3 and §5; C1.4a follow-ups done
2026-12-13 S5.2 done: pattern memory beside programs (kit memory blocks, localStorage, memory file); 3 Playwright tests; Skillet's data blocks were not registered on the page (fixed) (D-113)
2026-12-13 S5.4 done: Skillet factory bank 12 programs, median −29.5 LUFS, all within ±2.4 LU, peaks ≤ 0.35; listening page /skillet/listen/ (D-114)
2026-12-13 C2.1 done: dsp::saw_vco; tracking 0.01 cents C2..C9, duty 0.99 % / 99.01 % at ∓5 V, 4 kHz saw alias −107.6 dB (crates/dsp/tests/saw_vco.rs)
2026-12-13 C2.2 done: dsp::subdiv (counts VCO resets, reloads N at its own reset); every sub reset on a VCO reset for N 1..16 over 10 s, the change lands at the boundary (4,4,7,7), /1 alias −107.6 dB saw, −116 dB pulse
2026-12-13 C2.3 done: colander::osc (Wave, sub_div 16 − round(index + 1.6 V)); 5 tests: three waveforms per mode, PWM normal from SUB 1 saw and broken by a cable, ±5 V from centre reaches /1 and /16
2026-12-13 C2.4 done: colander::pitch (Quantize with ET/JI tables, step spans, ceiling, CV normal) and colander::map with tests/controls_map.rs; knob ends within 1 cent; every scale exact over C4..C8
2026-12-13 C2.5 done: colander::vcf (mix, cutoff_hz, ladder onset 0.7); slope 23.3 dB/oct; oscillation from 0.72 at 998 Hz for 1 kHz, THD ≤ 0.27 %; CUTOFF input ratio error ≤ 0.22 %; 400 random settings bounded
2026-12-13 C2.6 done: colander::env (two AdEnv with lockout + gate hold, Held, vca); ends 1.0 ms / 10.0 s attack, 5.0 ms / 10.0 s decay at the engine level (render measurement in C2.8); D-115 settles the verifier's gate-in-attack case
2026-12-13 C2.7 done: colander::Engine (voice at 4x/2x/1x, last-note notes from C4 gating both EGs, EG Held, CC 120/123; settings midi_channel, fine_tune; jacks declared and cables stored, effect in C4.1), crates/colander-wasm (111 kB, RTF 20.6 in Node, test_c2_wasm_rtf), render CLI held-note test, parity 2 cases max diff 0.0, fuzz 1,000 cases 0 failures (reports/fuzz-c27-colander.json), allocation guard 0 at 48/96/192 kHz
2026-12-13 C2.8 done: tests/python/test_c2_render.py: sub ratios for N 1..16, both subs of both VCOs at C8, worst 0.0005 cents; VCA EG attack 1.000 ms / 10.000 s, decay 5.00 ms / 10.001 s (measure_env); VCF EG decay 48.8 / 478 ms vs law 48.9 / 478 ms; crates/colander/tests/headroom.rs: worst case 0.91–0.93, 500 random patches worst 0.999 (soft limit), never above 1.0
2026-12-13 C2.9 verifier PASS (hardware, base 2774b95): every C2 criterion re-run or accepted; no blocking; non-blocking → C2.10 (>100 kHz output filtering), C4.1a (jack overshoot)
2026-12-13 W1.1 done: D-116; SPEC §5 rows 1–21 cite it (test_w1_spec.py); mixer soft limits put a 5 V sine at noon at 0.31 % THD, −0.014 dB (the draft's tanh gave 6.7 %); sine folder A 12 V clean at FOLD 0 (0.73 %), ~4.7 folds at full; TZFM deviation 0..5× carrier; SVF Q 0.5..12
2026-12-13 W1.2 done: D-117; SPEC §5 rows 22–36 cite it; CV RANGE t^1.5 (0.09 at 9 o'clock); CORRUPT piecewise linear through the manual's points; pulses 5 ms, half a period above 100 Hz
2026-12-13 C3.1 done: crate::transport; TEMPO pulses on the grid within 1 sample at 20 and 3000 BPM, the first at PLAY; CLOCK input then MIDI (6 ticks) take over, the input back 0.5 s after the ticks stop; no CLOCK out while stopped; D-118
2026-12-13 C3.2 done: /2 /3 /5 /7 repeat after exactly 210 pulses (no shorter period); XOR plays when exactly one fires; RHYTHM ±5 V from knob 7 gives /1 and /16; clockdiv pulse() under the allocation guard
2026-12-13 C3.3 done: steps move VCO 1 by ±5/±2/±1 V within 0.5 cent, VCO 2 unassigned stays; 12-ET step quantized; SUB 2 step ±1 V moves /9 to /7 and /11; SEQ out ±span, ±5 V with the SEQ OCT hold, unquantized with the QUANTIZE hold; step indicators
2026-12-13 C3.4 done: RESET rewinds (the next pulse plays step 1); held replays with an EG trigger per pulse, NEXT moves on and triggers; NEXT running or stopped without a trigger; EG on/off/Held per SPEC; TRIGGER out 5 V 48 samples at 48 kHz; PLAY input toggles
2026-12-13 C3.5 done: CC 103..106 bands, CC 4/36 12/44 ±2.5 oct, EG time CCs, CC 113, CC 91 (D-119); notes stopped gate, running transpose; START on the first tick, a step every 6 ticks; STOP/CONTINUE; transport setting
2026-12-13 W2.2 done: dsp::ringmod (carriers < −40 dB, sidebands 2.5 V), dsp::tilt (6 shelves every 2 oct from 10 Hz; slopes −6.04/−3.03/0.00/+1.51/+3.03 dB/oct; 2.54/2.50/2.50 V RMS at −6/0/+3, 5 seeds × 40 s), dsp::softmix (noon 5 V sine unity within 0.1 dB, THD 0.31 %, rising above; never past 5 V)
2026-12-13 W2.3 done: dsp::wavefold sine folder A 12 V with exact ADAA (f(mid)·sinc); FOLD 0 THD 0.73 %; harmonics above −40 dB 1→7 over FOLD 0..10, monotonic; BIAS 0 even < −60 dB, BIAS 1 V even > −40 dB; no breakpoints; 1 kHz at full fold, 4x at 48 kHz: worst non-harmonic −100.8 dB; fuzz bounded
2026-12-13 W2.4 done: dsp::svf2 TPT SVF with 5 V integrator-input saturation; LP 12 ± 1 and BP 6 ± 1 dB/oct; LP DC 0 dB at Q 0.5..12, BP peak 0 dB; Q 12 peak within 10 %, rings down; −3 dB at 20 Hz / 20 kHz; morph mean; 5 V 50 Hz harmonics < −80 dB; fuzz peak 30 V at 44.1 kHz
2026-12-13 W2.5 done: dsp::decay_env options (no velocity-decay scaling, jump to peak; defaults keep Kettle's tests), dsp::blend (linear VCA, crossfade, trigger mix); decay 10 ms / 6 s within 10 %, the peak on the first sample; trigger mix at CCW/noon/CW and coincident
2026-12-13 C3.6 verifier FAIL (2 blocking: PLAY jack must follow its gate [CM p.33]; RESET input untested) → fixed with tests; non-blocking fixed: MIDI START owns the downbeat, CCs under the allocation guard, per-sequencer start, SEQ CLK widths, one EG trigger per shared pulse (test); gates across PLAY noted in D-119
2026-12-13 C3.6 verifier PASS on re-run (hardware, base f524f8f, fixes fb8bd34): PLAY input follows its gate, RESET input tested; non-blocking items fixed
2026-12-13 W2.1 done: dsp::tzfm TzSine (f64 phase, thru-zero; mean pitch within 1 cent at index 0..5, 1:1 and 2:1; depth 0 exact; 1 V/oct < 5 cents over 6 oct) and HoldTri (0 V rising hold, polyBLAMP corners, polyBLEP hold edges; D-116 note); knob ends within 5 %; 5 kHz carrier at index 5, 4x at 48 kHz: aliases −119.2 dBFS (1:1), −128.2 (2:1); MOD 1.3 kHz −157 dBFS; fuzz bounded
2026-12-13 C2.10 done: dsp::butter (order-2S Butterworth, magnitude within 0.1 dB of the warped formula), 8th order at 24 kHz on Colander's 1x output (D-120); resonant VCF-EG chirps at 100,001 Hz +0.00/+0.69/+0.46 dB vs 50,001 Hz (was +11.3 dB)
2026-12-13 S5.1b done: Skillet had it too (+10.5 dB for a self-oscillating open filter at 100,001 Hz); the D-120 low-pass on its 1x output; five chirps within +0.01..+0.98 dB of 50,001 Hz
2026-12-13 S5.1a done: ProgramStore/MemoryStore/ProgramsView/patch functions take the instrument's definition (D-121); rack/skillet.ts plays Skillet in a slot (lights, programs with the active pattern, pattern memory, MIDI per slot); rack specs: own factory programs and cables beside Kettle, a MIDI note sounds; 37/37 rack tests
2026-12-13 C4.1 done: the voice's jacks read at the oversampled rate: VCO 1/2 1 V/oct (VCO 2 normalled to VCO 1's input), SUB 1.6 steps/V on both subs, PWM 1.0/50.1/99.0 % at −5/0/+5 V (normal: the sub saw in WAVE middle only, duty swept 8..92 %), CUTOFF ±5 oct, VCA in sums with the EG (4 V = half, clamped at 8 V); each normal broken by a 0 V cable; oscillator and VCA outputs on the jacks; MIDI IN takes no cable; 9 tests in tests/jacks.rs
2026-12-13 C4.1a done: oscillator jacks soft-limited (knee 4.8 V, limit 5.2 V, D-122): worst 5.200 V over a 60-patch fuzz (11.0 V before); the mix unchanged
2026-12-13 C5.1 done: /colander/ page (panel at the original's places, step light rows per sequencer, the kit's QUANTIZE/SEQ OCT cycle lights and EG tri-state, PLAY following the engine through a new `playing` indicator, long-press second functions, settings for MIDI channel, fine tune, rhythm logic, note priority, MIDI transport), lander entry, rack module (rack/colander.ts); engine: hold ids listed after the actions so pages set and read them by index; generic UI specs include Colander; colander-page.spec 3 tests (MIDI start + clock moves the lights, stop clears PLAY, long press QUANTIZE → seq_out_unquantized 1 via the debug hook)
2026-12-13 S4.6b done: patchbay.rs 4 new tests: 1V/OCT −5/+5 V at FREQUENCY centre 8.50 Hz / 8372 Hz (8 Hz–8 kHz ±10 %); VCF CUTOFF +5 V rings at 20.04 kHz; EXT. AUDIO gain 0.998 at 1 V p-p (unity) and 0.929 at 10 V p-p (the mixer's modelled saturation); VCO MOD −5 V and +8 V each an octave from −4/+7 V, unclipped (8.00/16.00 Hz, 8370/4184 Hz); skillet-bay.spec checks the outputs' legend colours inverted against the inputs'
2026-12-13 C4.2 done: the bay on the Colander page and in the rack is the kit's grid at the original's 8 × 4 positions (31 cable jacks, MIDI IN a fixed socket); its light follows a new engine `midi` indicator (30 ms on any MIDI data [CM p.36], midi.rs test); cables in programs (format colander-patch); colander-bay.spec 4 tests (desktop and phone grid, inverted outputs, 44 px on phones, export/import round trip with a dummy plug, the rack's bay); colander-page.spec: clock ticks light the MIDI IN socket
2026-12-13 W0.6 done: kit/ui/seed.ts (seed field, New seed from crypto.getRandomValues, hex cleaning, default 5eedf1e5 = the host's), SettingsForm `wire`, AudioRuntime `seed` option read at start; Colander's settings adopt it (D-123); colander-seed.spec (New seed persists over a reload, typed 0xABC cleans to abc, Reset restores the default); colander-page.spec: two offline renders with one seed sample-identical, another seed differs
2026-12-13 C4.1b done: VCO 1/2 CV inputs clamp to ±5 V through pitch::cv_inputs (verifier C4 blocking finding); 9 V took the VCO to 134 kHz before, 5.000 oct after; jacks.rs vco_inputs_clamp_at_5_v
2026-12-13 C5.2 done: tools/colander_bank.py writes 12 programs of our own (2 sub-ratio drones, a held-key undertone swell, polyrhythm riffs, Ping Kick, PWM Pad, Just Fifths in 12-JI, an 8-ET walk, a sub-divisor bass line, bells, hocket, resonant chirp); demos `play` (the PLAY switch 4.5 s) and `drone` in render_presets; levelled with VOLUME to −29.5 LUFS: median −29.50, worst −2.67 LU (Ping Kick at full volume), peak 0.297, no non-finite; factory bank on the page, /colander/listen/ page and lander link; colander-listening.spec 2 tests
2026-12-13 C4.3 verifier FAIL: 1 blocking (VCO inputs unclamped → C4.1b, fixed); non-blocking → C4.1c, C4.2a; re-run of C4.1 pending
2026-12-13 C4.3 done: verifier FAIL on the first pass (VCO inputs unclamped → C4.1b), PASS on the re-run of C4.1 (jacks.rs 11/11, allocation guard and reproducibility green); C4.1a and C4.2 PASS on the first pass; non-blocking → C4.1c, C4.2a
2026-12-13 S5.3 done: web/src/instruments/skillet/stepgrid.ts (32 steps × note, gate, accent, rest, glide, ratchet; past-end steps marked; the playing step highlighted), fed by the page's pattern poll, program loads and its own edits (setData, marks the step edited; D-124); behind Extended features (kit ExtendedToggle hint option); skillet-steps.spec 2 tests (hidden until Extended, 32 rows of controls, initialized step 1 C3 4/8, axe clean, phone 44 px and sideways scroll), skillet-page.spec: a grid edit changes the engine's pattern block, the engine's changes show in the grid
2026-12-13 C4.1c done: transport.rs a_dummy_plug_in_clock_stops_the_internal_clock (no clock over 0.2 s, TEMPO again unplugged); jacks.rs vco_2_pwm_normal_pwm_input_and_outputs (VCO 2's own sub saw sweeps its duty, 0 V cable 50 %, PWM ±5 V 1/99 %, saw and subs /3 /5 at their rates within 1 %, peaks ≤ 5.2 V); colander-page.spec: an imported program's cables (two cables and a dummy plug) reach the running engine
2026-12-13 C4.2a done: kit MidiInput `onActivity`; the Colander page lights the MIDI IN socket 60 ms on any incoming message, any channel; engine notes no longer flash the rack's indicator (CCs and real-time still do; D-125); midi.rs and colander-page.spec updated (a computer key leaves it dark, a note on channel 5 lights it)
2026-12-13 C5.4 done: verifier PASS (C5.1 and C5.2 criteria; check reused; 94 web tests, cargo test -p colander, the bank re-rendered byte-identical); non-blocking → C5.5
2026-12-13 W1.3 done: spec/whisk/controls.json in the engine form (preview removed; 34 knob laws from D-116/D-117 with their rows, ORDER a 3-choice stored lever, 10 momentary buttons, RUN and CHAIN switches; 32 jacks with SPEC §3 ranges, 11 normals, WM citations); D-116 row 9 amended to a square law (4·(k/10)², ≤ +1.0 dB from the draft) so the mixer knobs are one kit curve; Whisk in INSTRUMENTS with engine=False, crates/whisk stub with the generated params, init patch and web table; tests/python/test_w1_controls.py 5 tests (schema and semantic lint, laws, jack ranges and normals, positions unchanged against the preview, generated files current)
2026-12-13 W0.7 done: verifier PASS (Whisk PLAN/SPEC, W0.0, W0.6 seed setting, J8, J11; 13 targeted web tests); non-blocking → W0.8
2026-12-13 W1.4 done: verifier PASS (W1.1–W1.3 checked against the manual text: row values, CORRUPT, quantizer list, MIDI division, unipolar CV; 14 pytest); findings → W1.5
2026-12-13 W1.5 done: dsp::SoftMix::gain is gain_max·(k/10)² (whisk_sources test at k 2.5 and 7.5); D-116 row 9's difference corrected to ≤ +1.0 dB at k ≈ 7.2 (+0.9 dB at 3 o'clock), the index line notes the amendment; row 6 says 4x (as W2.1 measured); row 10 counts folds as turning points (13.3 rad at full); test_w1_controls reads the preview panel from tests/python/fixtures/whisk_preview_panel.json, not git history
2026-12-13 C5.5 done: tests/python/test_c5_presets.py (12 programs, canonical, no protected names, the plan's coverage, report current, peak < 0.9, ±3 LU); rack-audio.spec Colander case (PLAY sounds, step lights move, MIDI data lights the slot's socket for 60 ms); the rack slot's MIDI IN light from the rack's MIDI routing (rack main.ts midiActivity), as the page's (D-125 note); rack/colander.ts and D-119 state the slot's default settings; the listening page says drones play on
2026-12-13 W2.6 done: crates/whisk engine (map laws checked against controls.json, jacks declared, Engine on kit::Instrument), whisk-wasm (89 kB), render CLI and parity entries (max diff 0.0 at 48/96 kHz), fuzz 1,000 cases 0 failures (reports/fuzz-w26-whisk.json); init panel + TRIGGER: 316 Hz decaying sine (render CLI and engine tests); ORDER tests per SPEC §1 routing; allocation guard 0 at 48/96/192 kHz; WASM RTF 36 (≥ 10, test_w2_wasm_rtf); D-126
2026-12-13 R5 done: the kit bay marks itself pb-drag-active while a cable is in the hand; the rack lifts that slot (z-index 40, a grid item) above the other slots and its cable layer until the drop; rack-cables.spec R5 test (mid-drag stacking, back to auto after the drop); checked on a mid-drag screenshot
2026-12-13 W2.7 done: tests/python/test_w2_render.py (render CLI): EG2 decay 9.9 ms / 6.0001 s, EG1 10.0 ms / 6.0004 s (measure_env on the sine's amplitude and the VCO's pitch), VCO ends 20.000 / 5000.000 Hz, cutoff ends 21.2 Hz / 19.87 kHz (resonant peak of noise, the top at 96 kHz); crates/whisk/tests/headroom.rs: worst case per ORDER and BLEND ≤ 1.000, 500 random patches with TRIGGER and note hits ≤ 1.0 at 44.1/48/96 kHz; finding → W2.7a
2026-12-13 W2.7a done: D-127 option B, a soft limit (knee 4.8 V, limit 5 V) after the folder in every ORDER: FOLD 0 unchanged (THD 0.73 %), the VCW path at the jack 4.73 V at FOLD 0 and 4.5..5.11 V at FOLD 2.5..10 (engine test), level within +2.8 dB across FOLD (was +8.8 dB, 12 V peaks); W2.7's worst case now 0.61 full scale; D-116 row 10 and SPEC §5 row 10 amended; random patches still reach the limit through the resonant VCF path (D-116 row 14, noted in D-127)
2026-12-13 W3.1 done: crates/whisk/src/seq.rs Row and Sequencers: bits with voltages (uniform ±5 V, seeded per row), play and write heads (offset 0/1), LENGTH 8→1→8 and reset, BIT SHIFT within LENGTH with voltages and rotate-back, BIT FLIP press / held / jack (one flip per clock), RESET (keeps the offset), ADVANCE disabled while running, RUN/STOP without reset, off bits hold the last on CV; tests/seq.rs 15 tests with pages; same seed identical, another differs; allocation guard; D-128
2026-12-13 W3.2 done: CORRUPT at the write head per D-117 row 26 (map::corrupt_probabilities), three draws per write from a CORRUPT stream of its own; 100k writes: value change 0.25 ± 0.01 at noon, 0.50 ± 0.01 at full, flips 0 below noon, 0.50 ± 0.01 at full; CCW leaves bits and voltages unchanged over 10k clocks; a knob moved earlier leaves later draws identical (3 tests); D-128
2026-12-13 W2.8 done: verifier PASS (W2.1–W2.7a: dsp tests, engine, render-level measurements, headroom, D-127; no blocking findings); non-blocking → W2.8a
2026-12-13 W3.3 done: Sequencers chain (seq.rs): SEQ1's LENGTH bits then SEQ2's (D-117 row 33), heads in phase on their own clocks, BIT SHIFT 1 rotates all chained bits with their voltages and back, BIT SHIFT 2 moves SEQ2's head and + RESET snaps it, write offset over the chain, held flips and CORRUPT from the passing head's sequencer, rows resume when unchained; crates/whisk/tests/chain.rs 9 tests; D-129
2026-12-13 W3.4 done: crates/whisk/src/qtz.rs: 16 modes on kit::quantize (D-117 row 31 sets, Hang Drum over a root a 5th below, ties to the lower), map::cv_range_gain t^1.5 (span at 9 o'clock 0.894 V), unipolar (v + 5)/2 on the CV jacks only (setting cv_unipolar, D-130), held CV on off bits; engine SEQ AMT sums into VCO / MOD VCO / FOLD / CUTOFF; VCO at QTZ within 0.014 cents of SEQ1's steps (limit 5); tests/qtz.rs 9 tests
2026-12-13 W3.5 done: engine control() per frame: TEMPO clock on kit::stepseq (runs with RUN, first clock at once), CLOCK 1 ← internal, CLOCK 2 ← CLOCK 1 jack, patched jacks replace normals (kit::gate edges); CLOCK and SEQ TRIG pulses 5 ms at 5 V or half the clock's period; EG TRIG MIX velocities 1 − m / m limited to 1 on the TRIGGER line, which is the TRIGGER jack's normal; patched EG2 TRIG takes EG2 off the line; CORRUPT 1/2 knobs drive their rows; tests/clock.rs 10 tests (grid ±1 sample at 0.5 and 40 steps/s); parity seq-corrupt-48k 0.0; D-130
2026-12-13 W3.5a done: crates/whisk/src/panel.rs decoder (held BIT SHIFT / LENGTH act on release unless a combo used them; RESET, ADVANCE, BIT FLIP on press unless completing a combo); engine panel(): every SPEC §2 combo incl. QTZ mode and MIDI division (map::MIDI_TICKS_PER_STEP), held BIT FLIP, CHAIN SEQ, BIT FLIP jacks (flip per clock while high), RESET jack edges; TEMPO clocks now exact on the grid (no tick in the start frame); tests/panel.rs 9 tests; allocation guard with releases; D-131
2026-12-13 W3.6 done: seq::Snapshot (bits, voltages, lengths, write offsets, chain) with the engine's QTZ mode; panel BUFFER: 1 s hold saves, a shorter press recalls, BUFFER + RESET held 1 s clears (bits off, offsets 0, mode 1, D-117 row 34) and never resets; recall keeps the heads and sets the CHAIN SEQ switch; setting reset_recall (RESET IN recalls); tests/buffer.rs 6 tests (save → CORRUPT 2 s → recall exact); allocation guard; D-132
2026-12-13 W3.7 done: engine midi_realtime / midi_message / note_on on kit::midiclock: steps every 96…1 ticks per division (map::MIDI_TICKS_PER_STEP), MIDI master on a tick or START, kept while any MIDI message comes within 5 s (MIDI_TIMEOUT_S, counted in frames), TEMPO ignored meanwhile; CLOCK 1 cable wins; START / STOP / CONTINUE / Song Position 0; note − 60 semitones transposes the quantizer root (mode 1 ignores), stopped notes trigger; channel filtering is the host's (kit web MIDI, as Colander) and is checked by W5.2's browser test; tests/midi.rs 6 tests; parity midi-clock-48k 0.0 (tools/node/wasm_render.mjs now sorts events by time); D-133
2026-12-13 W3.8 done: controls.json data blocks sequencer (41) and buffer (39), relative to the power-on state (all 0 = init); engine data / set_data (Snapshot write/read, clamping, rotations, chain switch, heads to bit 1, held CVs 0); indicators seq1/2_lights (leds.ts bits code), seq1/2_length, qtz_mode, midi_division; tests/state.rs 8 tests (round trip, seed independence at CORRUPT 0, per-seed identity with CORRUPT); tests/python/test_w3_state.py 2 tests (--dump-patch round trip, reproducible program); parity program-96k 0.0; allocation guard over data, set_data, indicators; D-134
2026-12-13 W0.8 done: seed hint and D-123 say a new seed applies when audio starts, with audio on after a reload (the engine is created once per page); seedField keeps the last valid seed for invalid input (and shows it); SEED_DEFAULT shared by kit/audio/synth.ts; New seed beside the label (outside it), styled text field; worklet debug reply carries the engine's seed (Synth.debug().seed); colander-seed.spec + colander-page.spec tests (invalid inputs, accessible name/description, stored seed → engine for 3 cases)
2026-12-13 W3.9 done: verifier PASS (W3.1–W3.7 hardware, W3.8 feature; cargo test -p whisk 88 passed, clippy clean, test_w3_state 2 passed; no blocking findings); non-blocking → W3.10
2026-12-13 W3.10 done: Sequencers::rotations saves the chained count only while it is current (state.rs a_stale_chained_rotation_is_not_saved); the allocation guard sends MIDI clock, START/STOP/CONTINUE, Song Position 0 and a note; mode 15 named Handpan in code (the manual's name stays in SPEC as a citation); W5.2's criterion gains the wrong-channel note test; W3.8's "renders identically under any seed" is tested on the SEQ CV, TRIG and EG jacks, since the voice's start phases and noise are seeded too (D-134); check.py's summary ends with `tree <hash>` of the checked files and the verifier reuses a pre-commit run whose tree matches HEAD^{tree}
2026-12-13 W2.8a done: cause found and kept (D-127 amended): the VCW stage holds 5 V in the oversampled voice (a clean sine at FOLD 0..10 reads 4.83..5.09 V at the VCA jack, asserted ≤ 5.15 V); the decimator's band-limited form of the folded, bent broadband signal peaks higher (worst case 6.3..7.3 V at the jack at BLEND 0, asserted ≤ 7.5 V; 6.0 V even at FOLD 0 with noise and FM), as a true peak above the sample peak; BIAS 8 leaves a −1.8 V mean that the 5 Hz output coupling turns into up to ~1.5 V more swing; worst case 0.61..0.87 full scale over 3 rates × 3 ORDERs (D-127's 0.61 was its first row), every row < 1.0 before the output's bend (asserted, Engine::pre_limit); headroom peaks NaN-safe (and a test of that); random patches: worst 1.000 after the bend, 1.486 before it (the VCF's resonant path, D-127); pitch ceiling min(20 kHz, 0.45 × oversampled rate): 14.4 kHz at 8 kHz host, 20 kHz from 44.1 kHz (engine.rs test, D-126 amended); test_w2_render's EG1 rest pitch from a hit with EG1 AMT at noon and its peak 0.5..1.5 ms after the hit: 0.800 oct at knob 10 (was printed 0.729; asserted within 2 %)
2026-12-13 W4.1 done: jacks.rs names every jack; the voice reads VCO/M VCO 1V/OCT, M VCO SYNC (gate 2.5 V), BLEND (0.2 per V), VCW IN/VCF IN (cable or the ORDER normal), FOLD/CUTOFF (normal EG1 through EG1/CV AMT), both VCA CVs (normal EG2), U MIX 1 (normal ring) × LVL + U MIX 2, and writes M VCO, NOISE, MIXER, EG1, EG2, U MIX and VCA at the oversampled rate (VCA decimated between frames); U MIX bent at 4.8 → 5 V (SPEC row 43); tests/jacks.rs 9 tests (normals by cable within 2 % / 5 %, dummy plugs break them, all three ORDERs; CV scalings exact; 300 random patches × 6 cables: MIXER/U MIX ±5 V, EGs 0..8 V, SEQ CVs ±5 V, pulses 0..5 V, M VCO ±7.4 V (audio-rate SYNC), NOISE ±13.3 V (Gaussian), VCA ±17.9 V (VCF resonance) → W4.1a); D-135
2026-12-13 W4.2 done: tests/patches.rs 5 tests, one patch per tip over 4 s at 48 kHz: finite, ≤ full scale, |mean| < 0.01, the last 0.5 s ≤ 2× the loudest 0.5 s from 1 s on, identical twice per seed; MOD VCO → BIT FLIP 1 and EG2 → BIT FLIP 1 write bits from an empty pattern with CORRUPT off (none written uncabled); SEQ1 TRIG → VCO 1V/OCT raises the pitch in the 10 ms windows with a pulse and leaves it in the others; 6 V into VCW VCA CV holds a drone without triggers (silent without it); U MIX (ring + MOD VCO) into VCW IN sounds with the mixer off (silent uncabled); parity cases bay-tips-48k and bay-feedback-96k (6 cables each, incl. VCA → FOLD feedback and NOISE → SYNC): max diff 0.0, all 7 Whisk cases 0.0
2026-12-13 W4.3 done: verifier PASS (feature mode; cargo test -p whisk all pass, clippy 0, parity 7 cases 0.0; probes: dummy plugs everywhere, ±1e6 V and f32::MAX inputs, 9 feedback loops for 20 s at 48/96 kHz finite and bounded, block size 1 vs 48000 bit-identical); non-blocking → W4.3a, W4.3b
2026-12-13 S5.6 done: engine indicators notes / note_v / velocity (appended; a note per gate rise or new pitch under a held gate, velocity 1 accented else 0.75); Settings → MIDI out + MIDI out port (page-only, off by default); the page sends through kit NoteOut while running, ends a note on the gate's fall or the stop; crates/skillet/tests/midi_out.rs 3 tests; skillet-page.spec MIDI out test with a fake output; skillet-settings round trip updated; D-136
2026-12-13 W4.3a done: Engine::jack_out gives per-frame values (VCA decimated as before; M VCO, NOISE, MIXER, U MIX through an OversamplerN<4>), cables read the voice-rate `outs` (the VCA no longer overwritten); take_jack_range reports each output's min/max at the voice's rate; the fuzz bounds both views (cables: SPEC/D-135 ranges; per frame ≤ 1.6×: MIXER ±7.9 V, U MIX ±7.5 V); ring → U MIX 1 tested in all three ORDERs; each tip's own uncabled control; a 20 s feedback-loop test at 48/96 kHz; SPEC §3 range notes for VCA, M VCO, NOISE; D-135 amended
2026-12-13 W4.3b done: the noise source soft-limited from 9 V towards 10 V (SPEC row 44, D-137): per-frame RMS 2.6390 V (was 2.6393) at 48 kHz, voice-rate peaks −9.40..9.93 V over 10 s; fuzz NOISE ±10 V (was ±13.3); M VCO's sync-edge overshoot kept (only an audio-rate gate into SYNC at the range top)
2026-12-13 W4.1a done: the filter's output soft-limited from 4.8 V towards 5 V (SPEC row 45, D-138): VCA at the voice's rate ±5.000 V over the fuzz (was ±18.0 V), per frame ±7.7 V (decimator peaks); random patches before the output bend 1.045 (was 1.486); dsp svf2 and test_w2_render green (the filter untouched); fuzz VCA bound ±5 V
2026-12-13 W5.1 done: /whisk/ page (panel to scale in our own cream/teal, bit lights on kit/ui/leds.ts between CORRUPT and CV RANGE, bay with the MIDI IN socket's light, programs with the sequencer and buffer blocks read back, settings MIDI channel / CV polarity / RESET recall / values / seed), lander entry, the rack's Whisk slot plays (own MIDI channel, lights, programs); engine: a press between two frames lasts one frame (D-139, tests/panel.rs); whisk-page.spec 5/5 (RUN moves the play head, TRIGGER above −40 dBFS, MIDI light, a saved program keeps the bit state), rack-audio Whisk test, generic UI specs green for Whisk (axe at 3 sizes)
2026-12-13 W5.2 done: a Sequencer Functions strip of 13 controls in controls.json under the face (D-140): QTZ mode (16 names) and MIDI division (note values) selectors that follow the engine, length reset, rotate reset (chained SEQ2: snap), write ahead / write reset per row, Save / Recall / Clear buffer; chain offset is BIT SHIFT 2 while chained (D-131); no keyboard chords (every combo has a control); RUN follows MIDI Start/Stop (indicators running, transpose appended); settings MIDI channel, CV polarity, RESET recall, values, seed (whisk-settings.spec); tests/panel.rs: each strip action equals its combo; whisk-page.spec 9/9 (strip, selectors follow combos, MIDI clock moves the lights, notes on channel 3 transpose and trigger, channel 1 neither); the rack budgets a face's strip in its height
2026-12-13 W5.3 done: tools/whisk_bank.py writes presets/whisk (12 programs after the manual's twelve patch sheets, read off the drawings, our own names; sequencer states with seeded voltages; D-141); reports/presets-whisk.json −28.0 ± 1.0 LUFS, peaks ≤ 0.49; /whisk/listen/ (whisk-listening.spec), the bank in the page's programs; test_w53_presets.py; Violet Eddy without the sheet's EG2 → TRIGGER cable (W5.3a)
2026-12-13 R6 done: the kit bay takes `external` cables (ExternalCable: jack, text, remove; externalChanged()): listed with its own (class pb-external, counted in "Cables: n"), their sockets patched, a tap on the input end removes one as for an own cable; the rack gives each slot RackCables.touching(slot) and refreshes every bay on change; rack-cables.spec "a rack cable shows in both slots' cable lists; tapping its input removes it" (D-142)
2026-12-13 W5.3a done: unresolved from the sources — the signal-flow drawing (WM p.58) shows the trigger sum as TRIGGER IN's normal (a cable replaces it, as modelled); the p.50 sheet's EG2 → TRIGGER would need an OR; no owner report found. Model unchanged, SPEC §5 row 46 UNVERIFIED, D-143; Violet Eddy stays without the cable
2026-12-13 W5.5 done: verifier PASS (feature mode; check.py reused at HEAD's tree, cargo test -p whisk panel/realtime_alloc/state pass; every W5.1–W5.3 criterion traced to a test; no protected names; thresholds unchanged); D-135 and PLAN W5.2 notes fixed; non-blocking → W5.5a, W5.5b, W5.5c
2026-12-13 W5.5a done: kit-free EngineData in instruments/whisk/instrument.ts (one copy for the page and the rack slot): a read that overlaps a load or a send is dropped (a generation and a sending count); Follower holds a control the user just set for 300 ms against the indicators and applies the latest ones again when the hold ends (the engine sends them only on change); whisk-page.spec: a load during slow (400 ms) reads keeps its state and never shows edited over 2 s; RUN does not flick back over 600 ms after each of three clicks
2026-12-13 W5.5b done: whisk-page.spec "CV polarity, RESET IN recall, the MIDI channel and the seed reach the engine": the sheet's MIDI channel 5, SEQ CV 0..+5 V and RESET IN recall read back through the engine's debug hook; a typed seed is the engine's after a reload, with the settings kept
2026-12-13 W5.5c done: engine.rs counts presses per button on a rising edge (taps, last_down; BUTTON_IDS) instead of OR-ing every held button on any set; panel.rs a_knob_moved_while_a_button_is_held_does_not_hold_it_longer, two_taps_inside_one_block_are_two_presses (both failed before); D-139 amended
2026-12-13 W5.4 (user notes, partial) Whisk: nothing sounds very melodic; First Steps a drum plus a super high chirp; Hedge Maze a drum with light attack and chirpy notes; Satellite Chatter nothing for ~4 s, then a short chirp and a darkish delay → W5.4a
2026-12-13 S5.5 (user notes, partial) Skillet: Tom Run sounds like a laser show; the rest matches → S5.5a
2026-12-13 C5.3 (user notes) Colander: everything sounds as described
2026-12-13 W5.4a done: user's first listening (2026-12-13): "nothing sounds very melodic" — First Steps a drum plus a very high chirp, Hedge Maze a drum with chirps, Satellite Chatter silent for ~4 s. Measured: notes 30 Hz–3.5 kHz (5.8 octaves) at ~40 ms. tools/whisk_bank.py playable(): melodic programs' pitch CV RANGE ≤ 4, EG1/EG2 DECAY ≥ 3.5/4.5, empty rows start with 3 seeded bits; Satellite Chatter's U MIX 1 LVL starts at 5 along the sheet's sweep (at 0 its VCW VCA stays shut); re-levelled. Renders now: First Steps 144–531 Hz, Hedge Maze 138–747 Hz, Satellite Chatter sounding 84 % (was 9 %); test_w53 test_melodic_programs_are_playable; D-144
2026-12-13 S5.5a done: user's listening (2026-12-13): Tom Run "sounds like a laser show": VCO MOD AMOUNT 8 swept ~4.8 octaves (SPEC row 4 depth, squared taper) over a 220 ms decay. VCO MOD AMOUNT 4.5 and DECAY 5.5, CUTOFF 7: each hit drops about an octave (1160 → 590 Hz); VOLUME 9 (−30.0 LUFS); D-144
2026-12-13 J14 done: CI (WebKit on Linux) had failed on every push since W2.7a. Fixes: the kit Synth replays the latest indicators when a handler is attached (the engine reports only on change, and the first report could arrive while the runtime still awaited its settings: Whisk's start-up lights and transpose never showed in WebKit); kettle-audio.spec's MIDI-out channel test now checks note-offs against note-ons per channel (a slow browser plays one step on the new channel before the stop)
2026-12-13 J15 done: user's idea (2026-12-13): Alt-click holds a button for one press, right-click until released. Kit panel latches with rings; Esc lets go; Skillet PATTERN + step 5 by mouse loads the pattern; D-145
2026-12-13 Desk plan written (user request): docs/desk/PLAN.md, phases DK0–DK6 in TASKS.md, D-146; FXboard source copied for reading to refs/fxboard (gitignored); DK0.0 review waits for the user
2026-12-14 DK0.0 done: user's go-ahead for the Desk plan ("Please do build.")
2026-12-14 DK0.1 done: ABI 10 audio in/stereo out; probe engine bit-exact through native, exports and render --audio-in; parity max_abs_diff 0.0 (5 instruments); one WASM per pedal kind (D-147)
2026-12-14 DK0.2 done: desk host "kit-host": cable-order rendering (no block of delay, mutant gives 128), send 0.5 = -6.02 dB, summing, loop refusal; rack on the new host; 31 Chromium host/rack tests (D-148)
2026-12-14 DK0.3 done: desk transport, Rust Clock + TS DeskClock on shared cases; 120 BPM exact to 1 sample; MIDI clock 24 ppq; inst_transport per block (D-149)
2026-12-14 DK0.4 done: verifier PASS (feature mode, base c3502ae, HEAD e421444); 8 non-blocking findings → DK0.5
2026-12-14 DK0.5 done: DK0 verifier follow-ups (clock source switch and tick gaps, audio cables kept on add, deaf targets refused, stand-alone node input, alloc test and check.py cover inst_transport)
2026-12-14 DK1.1 done: /desk/ pan, wheel zoom about the pointer (<1 px), pinch, − / + / 100 % / Fit, view kept; /rack/ redirects; lander links the desk (D-150)
2026-12-14 DK1.2 done: desk items (Add, grip drag, front, two-step remove, desk.v1); a saved rack opens as four items 2 × 2 with channels, themes and cables
2026-12-14 DK1.3 done: CV cables across the desk follow moved items and the zoom (<1 px); the rack specs pass on the desk (Chromium, WebKit)
2026-12-14 DK1.4 done: Fivefold as a desk item (panel, programs, MIDI and keyboard sound it); engines map cables and settings by their own instrument, not the page's last registered (D-151)
2026-12-14 DK1.6 done: verifier PASS on re-run (base 0f5c13e, HEAD 586876f); the jack-drag cable after a zoom fixed (was 77–137 px off, now 0.000 px); follow-ups → DK1.7
2026-12-14 DK1.7 done: two-finger pan and pinch from anywhere on the desk (items too); tests for real view saves, migrated programs, every zoom path of the in-hand cable, pressing on a cable
2026-12-14 DK2.1 done: audio cables between desk items (OUT/IN jacks, Output item, fan-out and summing, loop refused with a message); the host plays them (patched into a silent pass-through: < 1e-4) (D-152)
2026-12-14 DK2.2 done: send tags 0–200 % (drag, Shift fine, keys, Home/End; Delete, double-click, tap-tap unplug); the host plays the level (50 % → −6.02 dB within 0.1 dB offline) (D-153)
2026-12-14 DK2.3 done: Output LEVEL and stereo meters; limiter at −1 dBFS with soft clip in the host worklet; worst case 4 × 1.0 peaks ≤ 1.0 (holds 0.891); LEVEL −6 dB measured −6 ± 0.2 (D-154)
2026-12-14 DK2.4 done: desk scenes in IndexedDB (save, save as, load, clear, delete, previous desk (auto), export/import); whole-desk round trip exact; 5 bad files refused; 2 mutants caught (D-155)
2026-12-14 DK2.5 verifier FAIL (blocking: scene values with unknown control ids half-changed the desk); fixed: full checks on sounds, cable ends, keys and places, all-or-nothing load, import stored after apply; limiter silences non-finite samples, tested with 5 signals × mono/stereo × level changes (≤ −1 dBFS)
2026-12-14 DK2.5 verifier re-run (DK2.4 + f97d53a) PASS: 8 earlier probe files and 16 new ones refused or rolled back cleanly; 4 non-blocking → DK2.5a
2026-12-14 DK2.4a done: each item's sound kept over a reload (desk.sounds.v1), broken entries ignored per item; mutant caught (D-156)
2026-12-14 DK2.5a done: scene values typed by control, automatic scene kept only after a successful load, byte-exact rollback; 109 desk tests green in Chromium and WebKit
2026-12-14 DK3.1 done: pedal kit (crates/pedals, pedals-wasm per feature, PEDALS table, pedal look, desk pedal item); Thru passes Kettle bit-exact engaged and bypassed (0 differing samples of 16384); pedal-thru.wasm 39.7 KB (D-157)
2026-12-14 DK3.2 done: SIEVE and BITCRUSH ported from FXboard; bitcrush tests 3/3 unchanged; SIEVE LP −3 dB at 99.8/999.6/4997.6 Hz for 100/1k/5k, HP 200.1/2001.1 for 200/2k; WASM 51.0 KB and 45.3 KB; 117 desk tests in Chromium and WebKit (D-158)
2026-12-14 DK3.3 done: CHORUS and REVERB ported from FXboard (delay lines allocated in new, pedals-wasm on std); REVERB mid-band RT60 within 9.6 % of DECAY at 0.5/2.5/10 s (was −13.5 % ported as is); WASM 68.1 and 73.6 KB; 118 desk tests in Chromium and WebKit (D-159)
2026-12-14 DK3.4 done: DELAY ported from FXboard (2/2 tests unchanged); CLOCK follows the desk transport (120→90 BPM: echo at 0.667 s, browser within 0.005 s); WASM 71.9 KB (D-160)
2026-12-14 DK3.5 [!] blocked: full desk 2.56x (4 instruments + 5 pedals), 2.94x on fallback settings, under the plan's 3x; pedals 1.3 % of the load; options in BLOCKERS.md
2026-12-14 DK6.1 [x] Input item: fake device heard only when patched (Input → Thru → mix, peak > 0.01; unpatched 0), host INPUT bit-exact with no delay; 4 + 1 new tests, desk suite 124 passed
2026-12-14 DK3.5 [x] re-based by the user to ≥ 2.2x (D-162): full desk 2.57x, fallback 2.98x; plus CI fixes: Skillet pattern poll race (stale answer undid grid edits), memory test waits for restore, WebKit project no longer picks up desk-input.spec
2026-12-14 DK3.7 [x] verifier PASS (feature mode, base 467e5ad): no blocking findings; desk 2.55x, pedals cargo 28 passed; follow-ups DK3.7a (sample-rate guards), DK3.7b (bypass tail)
2026-12-14 DK3.7a [x] every pedal refuses rates outside 1 kHz–384 kHz, NaN and infinity (shared rate_ok); pedals 26 lib tests pass
2026-12-14 DK3.6 prepared: pedal listening page /desk/listen/ (5 pedals, 18 rows, Kettle or Fivefold source, rendered in the browser through the host's INPUT); waiting for the user
2026-12-14 DK4.1 [x] FRAY ported: 9 Rust tests (FXboard's 6 + determinism, laws, stopped transport), WASM 84 KB; face with lamps, display, DICE/UNDO; desk-fray 5 web tests; desk suites 139 passed
2026-12-14 DK4.2 [x] sample library: kit IndexedDB store + WAV (export float32 stereo, import PCM 8-32/float/extensible), SAMPLES list, sample slots ABI 11 (D-164); 4 s 48 kHz sample bit-exact in the engine; 480001 frames refused; desk/engine/data suites 148 passed
2026-12-14 DK4.3a [x] desk transport bar: PLAY/STOP, tempo 20-300, desk/MIDI clock, MIDI realtime to the host, kept with the desk and in scenes (D-165); 2 Playwright tests
2026-12-14 DK4.3 [x] TAPE ported: 7 Rust tests (FXboard's 2 at ±1 frame + 5), takes via a 10 s ring into the library (D-166), face with REC/lamp/meters/download; 1-bar take at 120 BPM = 2 s ±1 frame, input exact; desk+pedal suites green
2026-12-14 DK4.4 verifier FAIL: DK4.1, DK4.2, DK4.3a pass; DK4.3 TAPE across STOP/START (2 blocking) -> DK4.3b; 4 non-blocking taken into DK4.3b
2026-12-14 DK4.3b [x] TAPE follows START/STOP: armed take on PLAY's downbeat after a stop in bar 1, STOP ends a synced take; 11 tape tests, mutant fails 4; face ring reads fixed; WebKit download name fix in desk-tape-audio
2026-12-14 DK4.3c [x] desk/kit tempo 20-10 000 BPM (user's note; D-167); kit, desk-transport and desk-tempo tests
2026-12-14 user note (towards DK5.3): played Kettle through FRAY on the desk: "Its amazing."
2026-12-14 DK4.4 re-run FAIL: DK4.3b and DK4.3c pass; TAPE on a transport jump while running (1 blocking) -> DK4.3d
2026-12-14 DK4.3d [x] TAPE counts bar lines; a jump >2 ticks restarts its bar count (START in play, DAW loop: 4-bar take in a 4-bar loop = 384000 frames); 16 tape tests; 2 mutants caught
2026-12-14 DK4.4 third run FAIL: DK4.3d's 4 scenarios right; a MIDI clock burst after a stall skipped its bar line (1 blocking) -> DK4.3e
2026-12-14 DK4.3e [x] TAPE restarts its bar count only on a step back (>2 ticks); a forward burst counts its bar line once; 17 tape tests
2026-12-14 DK4.4 [x] Phase DK4 verifier PASS (fourth run, f6ff339): TAPE stall probe at 120/174/300 BPM, loops, START in play all right; non-blocking: START within 2 ticks of beat 1 (in D-166)
2026-12-14 DK5.1 [x] TANGLE ported: FXboard's 12 tests (seamless WEAVE 0, cycles repeat < 1e-4, saved patterns bit-exact) + 2; face with the pattern history kept in desk sounds and scenes (D-168); captures to the library, samples back in; 8 face + 2 audio Playwright tests
2026-12-14 DK5.2 [x] SPOOL ported: FXboard's tests (pitch not length < 3 %, freeze, release < 1e-3, live octave < 15 Hz, capture copy) + 4; notes to pedals from the desk's MIDI channel, the keys and its strip (D-169); 3 face + 2 audio Playwright tests
2026-12-14 DK5.4 verifier run 1 FAIL: TANGLE's history list rebuilt on every indicator post (a slow click lost, scroll snapped back); fixed in DK5.1a
2026-12-14 DK5.1a [x] TANGLE's history redrawn only when it changes: slow click recalls, scroll held (was snapped to 205); plus SPOOL playhead test (C2 = C6, SPEED 0.5 halves), sample loads in the alloc guard, SPOOL restore onto a running engine
2026-12-14 DK5.4 [x] Phase DK5 verifier PASS on re-run (c6e2a4c): history list rebuilt 0 times/s (was 11), slow click recalls, scroll held
2026-12-14 DK7.1 [x] audio ports: an engine takes up to 8 stereo ins, cables name their port; host test: three probes into REEL ports 0/1/7 seen apart, mix = their sum; port 8 and a second port on a probe refused
2026-12-14 DK7.2 [x] REEL engine on TAPE's shared state machine: 8 channels from the same frame, 1 bar = 96000 frames at 48 kHz, out = sum; TAPE's 17 tests unchanged; pedals 81 lib tests pass
2026-12-14 DK7.3 [x] REEL face: + / × channels, names (blank = source's), arm, meters; takes per armed channel to Samples; one ZIP of named WAVs; desk-reel 3 + audio 2 tests; desk + pedal suite 108 passed (Chromium), 13 in WebKit
2026-12-14 DK7.4 [x] Phase DK7 verifier PASS on run 1 (387a6e7): no blocking findings; 6 non-blocking → DK7.6
2026-12-14 DK7.6 [x] REEL follow-ups: meters before REC, stale port cables dropped at load, no-armed-channel message, host port guard; 6 s take past the 5 s ring with nothing lost; ZIP read via its directory with CRCs; DK7.1 host test reads rings (fixes CI WebKit 1 failed / 105 passed on 387a6e7); desk + pedal 108 passed
2026-12-14 DK8.1 [x] desk grid pans with the view; Shift + wheel zoom step 1/5 (deltaX or deltaY)
2026-12-14 DK8.2 [x] Add menu in 5 groups with headings; pedal descriptions without the "pedal:" prefix
2026-12-14 DK8.3 [x] audio jacks drawn as bay sockets (silver ring, cyan when patched), cables end at the socket centre (< 1.5 px)
2026-12-14 DK8.4 [x] patch bay left or right per item, one click, saved and in scenes; desk cables follow (< 2 px)
2026-12-14 DK8.5 [x] placed panels at 4.2 px/mm on the desk at any window size (Skillet had been 406 px wide at the pane's height); extras strip 17 → 22 mm; no legend off its face on desk or pages
2026-12-14 DK8.6 [x] button legends ≥ max(2 px, 0.6 mm) below their caps on all four synths (were 0 px)
2026-12-14 DK8.7 [x] Colander frames as measured (to 0.3 mm; were 2.4 mm wide each); VCO WAVE middle legend within its room; no legend over another face or across a frame line on all four
2026-12-14 DK8.8 [x] Phase DK8 verifier: run 1 FAIL on DK8.3 socket size (30 vs 28 px); shared --socket-size + test; re-run PASS; CI WebKit 106 passed on the DK8 commit; follow-ups DK8.9
2026-12-14 DK8.9 [x] header sockets take the item theme's colour; desks saved before DK8.5 spread once (no overlaps, order kept, v: 2 saved, stable over reload); scene/bay, narrow screen and Add-every-kind tests; 122 desk/pedal/panel tests passed
2026-12-14 U1.1 [x] temporary "To check" dropdown on the desk: the open HUMAN tasks from TASKS.md (11 now, DK8.10 added for the desk notes), tick + note each, Copy for Claude
2026-12-14 DK9.1 [x] CRUMB core + MOSAIC: C an octave up (440 Hz over 220 Hz input), B adds 110 Hz, D 110/220/440/880; HOLD keeps the last bar; FILTER closed silent, half-open −35 dB at 6 kHz; reverb tails rise room < medium < hall < ambient; TAP 120 BPM; onsets 8 of 8 clicks; WASM 96 kB
2026-12-14 DK9.2 [x] SEQ and GLIDE: SEQ A sequences repeat and shuffle (10+ of 16 steps play input steps, under half in order), ACTIVITY spreads the filter; B 110/220 from 0 to >0.2 and the pad fills every rest; GLIDE A 110–220 Hz, B 110–440, C 220–440, D mirrored (speeds' product 1)
2026-12-14 DK9.3 [x] HAZE/TUNNEL/STRUM: HAZE density ×5+ with ACTIVITY, C/D add 2x/½x, REPEATS 1 keeps the wash 2 s on; TUNNEL drone kept or gone by REPEATS, A length ratio >1.5, D squeezed by onsets, B sub-octave; STRUM silent without onsets, density ×2 with ACTIVITY
2026-12-14 DK9.4 [x] BLOCKS/INTERRUPT/ARP: BLOCKS follows the previous step >80 % at ACTIVITY 0, <50 % at 1, stops after the input; INTERRUPT cut steps <35 % at REPEATS 0, >60 % at 1, no 220 Hz beside a glitch; ARP period 2/5/8 by ACTIVITY
2026-12-14 DK9.5 [x] PATTERN/WARP: PATTERN A taps at k steps (±3 frames), 1/4/8 by ACTIVITY, four distinct patterns, feedback by REPEATS; WARP taps follow ACTIVITY, C shifted bands > 2× the plain one, A brighter when louder; WASM 126 kB
2026-12-14 DK9.6 [x] phrase looper: plays the phrase back within 2e-4 (16-bit), overdubs add within 5e-4 and undo returns to the phrase, stop/replay/erase, reverse, 2x halves the period, SUBDIV rounds and TEMPO glides, quantize 1.1 s → 1.0 s at 120 BPM, burst and rec>dub>play, closes at 60 s, pre/post/looper-only routing, fades by shape; WASM 141 kB, ~31 MB memory at 48 kHz
2026-12-14 DK9.7 [x] CRUMB's face: 60-place selector, SHIFT second functions, looper footswitch roles and options, 16 user presets with their loop through the sample library (saved, erased, reloaded, recalled sample-exact); 4+1 Playwright tests pass in Chromium and WebKit (audio Chromium)
2026-12-14 DK9.8 [x] CRUMB's MIDI: CC map (knobs, switches, looper actions, SUBDIV and loop-speed steps, reverb mode in quarters, bypass 0–63) and PC 1–60; MIDI-only pedals get a channel but not the computer keys; 1 Playwright test
2026-12-14 DK9.10 verifier FAIL: 1 blocking (erase during the overdub clearing panics), 4 non-blocking → DK9.10a, DK9.11, DK9.12, DK9.13
2026-12-14 DK9.10a [x] erase and a loaded loop end the overdub clearing, clamped to the loop; regression test passes (undo/flatten × looper on/off-on, load mid-clear)
2026-12-14 DK9.13 [x] the manual cited as source GL only
2026-12-14 DK9.10 [x] phase DK9 signed off: verifier PASS on the re-run of its blocking item
2026-12-14 DK9.11 [x] SEQ on a click train (periods 237–240 at 1×, 480 at ½×) and PATTERN B–D taps on their grids (±3 frames)
2026-12-14 DK9.12 [x] soft limit on what CRUMB adds: fuzz peak 5.1 → under 2.6 from a 0.6 input (6 × 20 s, 44.1/48/96 kHz); the resonant low-pass on a fed-back PATTERN was the source, not overdubs (their 16-bit layer clamps at ±2)
2026-12-15 DK8.11 done: select a jack on one item, then one on another: a desk cable (Kettle ↔ Colander either way, two Kettles); dummy plugs stay in their bay; desk-cables 10/10, bay specs 20/20
2026-12-15 DK8.12 done: desk Settings (Knob values: bubble or always; computer keys, shared store); desk-settings 2 tests × 2 browsers
2026-12-15 DK8.13 done: value bubble on the page body: centred above its knob (< 2 px) at 12 px type at zoom 0.5 and 1.5 (was 70 px off and shrunk)
2026-12-15 DK8.14 done: desk clock to instruments as MIDI clock; probe got 48 ticks in 1 s at 120 BPM (a non-follower 0), STOP at beat 1 gave 24-25 ticks; a following Kettle runs and stops with PLAY/STOP, the other stays stopped
2026-12-15 M5 done: docs/MAP.md (repo map, where-to-change table, pedal recipe), tools/tasks.py (open tasks: 0 runnable, 3 waiting, 12 HUMAN of 444; ~2 KB against 185 KB), README.md front door, CLAUDE.md session start and kit README ABI/desk fixes; test_tasks 5/5
2026-12-15 M6 done: rack removed; web/src/rack → web/src/desk (instruments/, modules, slot, cables as DeskCables, themes, slots.css, dev/host-harness), rack-* → desk-* classes; rack.*.v1 migration, /rack/ page and 2 tests dropped; unplaced saved items arranged 2 × 2 (tests seed desk.v1 via support/desk.ts)
2026-12-15 DK10.1 [x] step sequencer engine in web/src/kit/seq: frames exact at 120 and 133 BPM, swing, micro, polymeter, conditions over 8 loops, retrig 4 hits with fade 100→50, ties and slides, queue at beat 4, chain, locks, LFOs, seed; 14 Node tests
2026-12-15 DK10.2 [x] sequencers in the desk host: lock lands on frame 6000 exactly and lets go at 18000, knob turned while locked kept, STOP restores the base, LFO within 1e-4, a note sounds Kettle; split rendering at event frames
2026-12-15 DK10.3 [x] RECIPE on the desk: Add → Sequencers, 8 tracks × 16 steps a page, 16 patterns, chain, saved as the item's sound (reload and scenes); 7 UI tests, playhead and Kettle peak > 0.01 with audio
2026-12-15 DK10.4 [x] step editor and track tools: every field and tool reaches the compiled program (notes C4 E4 G4, vel 77, gate 2, micro +6, 1:2, retrig 3, slide; length 12, 2×, −12, swing 60; Euclid 5/16, shift, reverse, copy/paste, clear)
2026-12-15 DK10.5 [x] lock lanes and LFOs on the face; Panel.listen; a CRUMB FILTER lane from a Kettle track active in the host while running and 0 after STOP; REC knob turn → lock 0.3 on the playing step
2026-12-15 DK10.6 [x] live and step recording, FILL held/latched, ⏱ clocked-target hint with its one-click fix; a live note lands on the playing step
2026-12-15 DK10.7 [x] RECIPE manual docs/manuals/recipe.md (8 sections)
2026-12-15 DK10.10 [x] knob turned under an LFO is the new base: host drains page events before Dests.begin, Dests.settle reads back writes; LFO + turn 0.3 → 0.3 + LFO (1e-4), 0.3 after STOP
2026-12-15 DK10.11 [x] tied/slide notes end at a pattern change (off at beat 4) and when the track is muted or re-aimed (next block)
2026-12-15 DK10.12 [x] split rendering's input copy allocated when the engine is added
2026-12-15 DK11.1 [x] GenSeq: 7 modes, 12 scales, seeded by (seed, step, generation), notes in, MOD out; GenCore in the host, Dests.route for sequencer→sequencer notes; 11 Node tests
2026-12-15 DK11.2 [x] FERMENT on the desk: Add → Sequencers → Ferment, mode face, PLAYS, MOD TO, DICE/UNDO, saved and in scenes; 2 UI + 4 audio tests (Kettle sounds, ARP held notes only, RECIPE → ECHO C4 → E♭4, MOD live)
2026-12-15 DK11.3 [x] FERMENT manual docs/manuals/ferment.md (7 sections)
2026-12-15 MAN.1 [x] manuals for Fivefold, Kettle, Skillet, Colander, Whisk + docs/manuals/README.md; bold labels checked against controls.json (tests/python/test_man1_manuals.py, 12 tests)
2026-12-15 DK10.13 [x] DK10 verifier test gaps: NOT NEI (loops 0, 2, 4, 6); track defaults D3/90/2, retrig fade −0.5, vary velocity within ±25, copy/paste page, clear pattern; mute and solo
2026-12-15 MAN.2 [x] the manuals on the site: /manual/?m=<id> (7 manuals, tables, nested lists, anchors), linked from the lander and each desk instrument and sequencer (?); 4 tests
2026-12-16 DK10.9 [x] DK10 verifier: first run FAIL (2 blocking → DK10.10, DK10.11), re-run PASS; non-blocking → DK10.13–DK10.16
2026-12-16 DK10.14 [x] live-recording test: held three steps at 40 BPM → gate 2.5–3.5, micro a whole 24th within ±12
2026-12-16 DK10.15 [x] tie ends when its step is cleared; chain to the same pattern keeps a slide's tie; re-aim tested
2026-12-16 DK10.16 [x] shared-ring knob events between the early drain and the run wait a block instead of being lost
2026-12-16 DK11.6 [x] sequencers run source before target (HostSeq.aims); RECIPE→FERMENT ARP on its step (−1 → 60)
2026-12-16 DK11.7 [x] DK11 non-blocking fixes: arp restarts per chord, CHAIN gaps heard only, ECHO clears on jump, no FERMENT loops, PLAYS/MOD kept, MOD knob back after STOP
2026-12-16 DK11.8 [x] generator input taken at its beat within the block (0.002 beat after a step → next step)
2026-12-16 DK11.5 [x] DK11 verifier: first run FAIL (1 blocking → DK11.6), re-run PASS; non-blocking → DK11.7–DK11.9
2026-12-16 DK11.9 [x] run order as kit/seq/order.ts with Node tests (chains in reversed slots, loops, 2000 random desks)
2026-12-16 DK12 planned (D-189): MIDI DEVICE item, MIDI out and clock out from the host with browser timestamps, LINE UP and MEASURE; tasks DK12.1–DK12.9
2026-12-16 DK12.1 MIDI out from the desk host: DeviceOut/DeviceSender, aim ids per (device, channel), CCs gap 5 ms; desk-midi-out 7/7 (D-190)
2026-12-16 DK12.2 the MIDI DEVICE item: port by name, channel, CC knobs per channel with Learn, a channel per RECIPE track, notes ended on removal; desk-device 4/4 (D-191)
2026-12-16 DK12.3 clock out: ticks on their frames, CONTINUE from the next sixteenth, Send clock per port in the Clock menu; desk-midi-out 10/10, desk-device 5/5 (D-192)
2026-12-16 DK12.4 LINE UP: instruments delayed in the host (exact to the frame), HEARD AFTER per port, MIDI moved by A − L; desk-midi-out 12/12, desk-device 6/6 (D-193)
2026-12-16 DK12.6 program changes per track and pattern at the pattern's start, before its notes; RECIPE's Track tab Program menu; desk-midi-out 13/13, desk-device 7/7 (D-194)
2026-12-16 DK12.5 MEASURE: onset in the host to the frame, five takes, median 37 ms within 3 on the fake gear; desk-midi-out 15/15, desk-device 8/8 (D-195)
2026-12-16 DK12.7 the MIDI device manual (docs/manuals/mididevice.md), pointers from Recipe and Ferment, on the site's list and the item's ?; manual.spec 5/5. DK12.8 ready for the user
2026-12-16 DK12.5 fix: MEASURE in frames from one output-clock reading (WebKit CI read 41 ms for 37 with two readings)
2026-12-16 DK12.5 test: WebKit's fixed source-to-host lag calibrated by a direct burst (lag ≤ 2 quanta), MEASURE expected at 37 ms + lag within 3
2026-12-16 DK12.9 phase DK12 verifier sign-off PASS (re-run of DK12.5 after the WebKit fix; WebKit CI 165/165); follow-ups DK12.10–DK12.12
2026-12-16 DK12.10 MIDI packets in the smallest of five reused buffers (≤ 16 records with the clock on), no CC lost to a full waiting list; desk-midi-out +3 (D-196)
2026-12-16 DK12.11 DK12 test gaps closed: send stamps within 1 ms of heard time, no-Web-MIDI message, setPort silencing, the host's onset on the exact frame (offline); STOP text corrected (D-196)
2026-12-16 DK12.12 a new LINE UP delay crossfades over 10 ms (max step 0.012 vs 1.48 without); song position wrap stated (D-196)
2026-12-16 DK12.5 test: WebKit's clock wobble between readings measured in the test (Chromium 0.03 ms) and allowed on top of the 3 ms (WebKit CI was 4 ms off again)
2026-12-17 DK13.1 done: TIMER's step-order clock in the desk host (kit/seq/timer.ts, timer-core.ts, kind `timer`); SeqSink action and indicator; seq-timer 12 tests × 2 browsers, every frame exact (D-197)
2026-12-17 DK13.2 done: TIMER on the desk (web/src/desk/timer): face, PLAYS (Kettle), step row, Micro/Plays per step, CUSTOM; desk-timer 3 × 2 browsers; desk-timer-audio 2 on a real Kettle (REVERSE steps back each step, RUN held and back at STOP; a RECIPE E picks step 3)
2026-12-17 DK13.3 done: docs/manuals/timer.md on the site, linked from the item and the Kettle manual; manual.spec DK13.3
2026-12-17 DK13.6 done: verifier blocking fixes: one preallocated Dest for TIMER's release (identity test over stops and a target change); own-clock routed notes taken at once (desk at beat 32 picks the next step); seq-timer 14 tests
2026-12-17 DK13.7 done: verifier non-blocking: scene test, seed per slot, PLAYS menu kept across knob turns, pending bound comment; check.py tree hash leaves out REPORT.md and reports/ (test_check)
2026-12-17 DK13.5 PASS: DK13 verifier re-run on 0296cf0 (first run FAIL, two blocking → DK13.6)
2026-12-17 DK13.8 done: waiting notes taken at once on a switch to TIMER's own clock; seq-timer 15 tests
2026-12-18 DK12.13 done: DK12.5 MEASURE test allows WebKit one render quantum more (3 ms + wobble + 2.67 ms); Chromium unchanged (D-198)
2026-12-19 J16 done: ladder LP bass compensation (lp_comp 0.5, faded out past the onset): a 110 Hz saw's RMS within 4 dB of resonance 0 up to the onset (bare: −11.4 dB); Skillet renders −2.5..−4.0 dB (were −7.2..−12.3); full resonance bit-identical; factory banks re-levelled to their old loudness (D-199)
2026-12-19 DK2.6 done: the desk plays only what is wired to the Output (host option unwired "silent"); v2 desks and version 1 scenes wired to the Output once at load, an Output item added where missing; desk specs 199/199 Chromium (D-200)
2026-12-20 C5.6 done: Colander starts with EG on and RHYTHM 1 → SEQ 1 lit [CM p.15]; VOLUME stays 0; factory bank unchanged (D-201)
2026-12-20 DK14.1 PASS the common item hook (web/src/desk/hook.ts): every desk item has `hook`; restoreSound/saveSounds/capture/recipeEnv/timerEnv/noted/keysOf/midied/loopsBack/itemsChanged ask it, no item class tests; TIMER's targets from `steps` (the Kettle table gone); compile gives every programmable control at the engine index, every input cable, program data blocks; desk-hook.spec 4/4, desk specs 203/203 (Chromium)
2026-12-20 DK14.2 PASS host timed changes: SeqSink set/cable/data/mute/cue/tempo/stop, Dests.ops, StepSeq.cue, host mute ramp (5 ms), data write without allocation; desk-song-audio.spec 5/5 (set on its sample, set under a lock is the release value, mute ramp 240 frames, cue on beat 2, tempo 60 and stop)
2026-12-20 DK14.3 PASS SongSeq + SongCore + SongClient: entries, repeats, go-to once/always, STOP, loop, jumps and LIVE launches quantized (beats, section end, none), ramps and tempo ramps, apply while stopped; seq-song.spec 7/7 tests (14 with WebKit), frames exact at 120 and 133 BPM, reproducible
2026-12-20 DK14.4 PASS SUPPER on the desk (web/src/desk/supper/): Add → Sequencers, one a desk; sections with Take, sounds, programs, mutes, RECIPE pattern cues, set/press/ramp any control, program changes, tempo and tempo ramps; SONG entries and LIVE launches; compiled through the hooks, panels reflect what the host applied, RECIPE's face follows a cue, mute marks; kept over a reload and in scenes; desk-supper.spec 4/4, desk-supper-audio.spec 2/2, desk specs 213/213 (Chromium)
2026-12-20 DK14.5 PASS SUPPER scenes and launches: a section may load a stored desk scene first (the desk stops, loads it with SUPPER kept, plays the section again once every item runs, once); notes from C3 and program changes launch sections; Export/Import song.supper.json, broken files refused with the reason; desk-supper-scenes.spec 3/3, desk-supper-audio.spec 3/3 (Chromium)
2026-12-20 DK14.6 PASS docs/manuals/supper.md (9 sections), on /manual/ after Timer, linked from the Supper item and from Recipe's manual; manual.spec 7/7
2026-12-20 DK14.8 PASS phase DK14 verifier sign-off, feature mode, base 3477d49: first run FAIL (SUPPER ran after the other sequencers; fixed in 3e07a27, it runs first), re-run PASS; follow-ups DK14.9–DK14.12
2026-12-20 DK14.9 PASS a song edited while it plays plays on: removing the playing section or entry ends its pass at the old length, then the next entry (LIVE: the first section) plays; the page sends where the song now is (SongPlace); go-tos follow their entries on remove and move (they pointed at old indices before); seq-song 9/9, desk-supper 5/5, desk-supper-audio 4/4
2026-12-20 DK14.10 PASS a muted engine is silent through an audio cable too (the host mutes its output buffer, which cables read): probe → test pedal → Output, 0 at beat 1 + 240 frames, back after; desk-song-audio 6/6
2026-12-20 DK14.11 PASS on one frame, sets and cables reach an engine before notes and actions (EventQueue.select, D-203): a SUPPER set on a knob RECIPE locked comes before RECIPE's note on that frame; seq-queue 2/2 (both browsers)
2026-12-20 DK14.12 PASS the song's set before a sequencer's note, end to end through Dests and the queue (seq-queue); sequencer and desk audio specs 146/146 unchanged
2026-12-20 CU1.1 PASS Curdle's controls.json (24 knobs, 5 sections, wheels; D-204), registered, tables generated; laws checked against map.rs (22) and test_cu1_controls 3/3
2026-12-20 CU1.2 PASS the swarm: 32 coupled phase oscillators a voice, edge at COUPLE ≈ 1× (knob 2.5–3.5) for every spread and pitch; locked pitch within a few cents at any twist and spread; clusters 2 drops H1 by 23 dB under H2
2026-12-20 CU1.3 PASS the engine: 4 voices, BOND tunes a third to 388.6 ¢ and a fifth to 704.1 ¢ (just 386.3/702.0, ET 400/700); renders: flatness 0.016 → 0.0014 and L/R correlation 0.76 → 0.98 as it curdles, A3 at +0.7 ¢; 17× real time native; swarm.rs 12/12, no allocation at 48/96 kHz
2026-12-20 CU1.4 PASS WASM 106 KB, 15× real time (V8); native/WASM parity exact (max diff 0.0, 48k and 96k); page /curdle/ with the dish; instrument-ui (Curdle) all pass; fuzz 500 cases after the phase-step clamp (one NaN case found and fixed)
2026-12-20 CU1.5 PASS Curdle on the desk: a MIDI note sounds on both channels; Add → Instruments → Curdle
2026-12-20 CU1.6 PASS 12 factory programs at −26.0 LUFS median (stereo loudness; Just Chord −24.9, Melt −27.7), peaks ≤ 0.80; listening page /curdle/listen/; manual docs/manuals/curdle.md
2026-12-20 CU1.8 PASS phase CU1 verifier sign-off, feature mode, base 59dab56: first run FAIL (a voice-count change with notes held left them stuck, rms 0.131 after release; fixed in 97cc177, every voice released), re-run PASS; follow-ups CU1.9 CU1.10
2026-12-20 CU1.9 PASS a note-on's early control step counts only the frames that passed: the tide after 40 note-ons in 1 s within one control period of none (was 0.0059 turns off); factory renders bit-identical
2026-12-20 CU1.10 PASS the engine's unused seeded RNG draw removed; all 12 factory renders bit-identical (sha256), parity exact
2026-12-20 CU1.11 PASS Curdle's dish on the desk item behind a DISH header button, kept per item; a held note lights the dish (desk-audio), hidden/shown/reload (desk.spec)
