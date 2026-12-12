# Skillet sources

"The original" is the 2015 semi-modular mono synth Skillet follows. IDs are cited in
spec/skillet/SPEC.md and spec/skillet/controls.json; "SM p.N" is PDF page N of the manual
(the printed page number is N-1).

| ID | Item | Status | Notes |
|---|---|---|---|
| SM | Owner's manual of the original, refs/m32/manual.pdf (not committed; refs/ is gitignored) | read | panel, controls, jacks, sequencer, setup, MIDI; the pages each fact uses are below |
| SS | Sound On Sound review of the original, January 2016 | read | the maker's nominal EG times, a measured cutoff range, the HP character |

Pages of SM by subject:

| Source | Pages (PDF) | Used for |
|---|---|---|
| Owner's manual of the original, refs/m32/manual.pdf (not committed; refs/ is gitignored) | p.7-8 | panel overview spread: section frames (oscillator, filter, modulation, sequencer, patch bay) |
| same | p.10 | full panel drawing at the manual's default settings: control placement and reading order, knob defaults (pointer positions), switch defaults (circled legends), patch-bay 8 x 4 grid |
| same | p.11 | signal path; noise normalled to EXT. AUDIO |
| same | p.12-17 | VCO, VCO mod, LFO, mixer, VCF, VCF mod, EG, VCA and volume controls: functions, ranges, switch legends |
| same | p.18-22 | glide, keyboard and octave buttons, sequencer buttons, tempo/gate length, swing, VC mix (MIX 1 / MIX 2 normals) |
| same | p.23 | patch-bay overview: 18 inputs, 14 outputs, ASSIGN |
| same | p.24-25, p.29, p.37, p.44 | KB/STEP mode buttons, "default positions on page 9" (= p.10), run/stop and hold behaviour, page/step/SET END buttons as the 13-note keyboard |
| same | p.47-57 | patch-bay jacks: direction (reversed legends = outputs), function, normals (EXT. AUDIO, VCO MOD, MIX 1, MIX 2), clock and gate inputs |
| same (cited [SM p.N] in spec/skillet/SPEC.md and docs/instruments/skillet/PLAN.md) | p.9, p.64, p.71 | power, rack format and current draw, specifications (32 steps, 8 x 8 patterns, 4-pole LP/HP, 18 in / 14 out, MIDI in only) |
| same | p.19-22, p.24-46 | sequencer: steps, gate length and tie, accent, rest, glide flag and slide, ratchet, pages, end step and fill values, swing amount and interval, playback order, pre-arm, KB mode and record, STEP mode, pattern memory, save modes, live functions, transpose |
| same | p.53-58 | ASSIGN sources, EG/KB/GATE jacks, clock divisions and priority, TEMPO jack modes, RUN/STOP, RESET and HOLD inputs, MIDI implementation |
| same | p.59-63 | setup pages and defaults; calibration targets (octave 5 low C = 0 V = C4 261.6 Hz, octave 7 = +2 V) |
| same | p.65-67 | patch sheets (nine named example patches) for the factory bank (PLAN S5.4) |
| [SS] Sound On Sound review of the original (G. Reid, January 2016), https://www.soundonsound.com/reviews/moog-mother-32, read 2026-12-12 | - | nominal EG times quoted by the maker (attack 1.25-3000 ms, decay/release 1.25-7000 ms); measured cutoff 17 Hz to over 21.5 kHz; HP character with and without resonance; filter and LFO do not track 1 V/oct; VCO max about 16 kHz; LFO 0.1-600 Hz spec; AD/ASR modes; no MIDI out or thru |
