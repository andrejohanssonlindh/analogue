# Colander sources

Panel facts in spec/colander/controls.json come from one source: the owner's manual of the
original (the 2020 semi-modular polyrhythmic synth with subharmonic oscillators), kept in
`refs/subh/manual.pdf` (58 pages, text dump `refs/subh/manual.txt`; refs/ is not committed).

Page numbers (`p.N`) are PDF page indices, as rendered by the page tool. The printed folio is
one higher from PDF p.7 on (PDF p.17 = printed page 18); PDF p.6 is the printed 6-7 spread.

| Pages (PDF) | Used for |
|---|---|
| p.6 | Panel overview drawing: section frames, control placement and reading order, knob sizes, printed legends, wave-switch glyphs, the 8 x 4 patch bay (inputs plain text, outputs reversed) |
| p.7 | Setup: VOLUME starts fully down |
| p.11 | Basic-settings panel drawing (the tour's start state): knob and lever defaults, ±5 SEQ OCT LED lit, QUANTIZE LEDs off; tour text: VCO 1 LEVEL at centre |
| p.12-p.15 | Tour: SUB FREQ fully CW = unison, SEQ ASSIGN / rhythm SEQ buttons, SEQ OCT, RESET, NEXT, EG held, PLAY, RHYTHM 16 steps, VCF EG AMT bidirectional |
| p.17-p.19 | Oscillators: VCO FREQ range (C4 262 Hz to C8 4186 Hz), SUB FREQ /1 to /16, WAVE switch positions and the Sub 1 saw PWM normal |
| p.20-p.21 | QUANTIZE (states, hold function), mixer level knobs |
| p.22 | CUTOFF, RESONANCE, VOLUME |
| p.23-p.24 | Envelope knobs and ranges, VCF EG AMT; TEMPO range and clock overrides |
| p.25-p.27 | Sequencer STEP knobs (centre = no change), SEQ 1 / SEQ 2 ASSIGN buttons, SEQ OCT, PLAY, TRIGGER |
| p.28-p.29 | TRIGGER, RESET, NEXT, EG (off / on / held); RHYTHM knobs and their SEQ 1 / SEQ 2 buttons |
| p.30-p.36 | Patch bay, row by row: jack names, directions, normals (VCO 2 input from VCO 1 input, PWM inputs, CLOCK input over the internal clock) |
| p.40 | Fine-tune mode (OSC 1 + OSC 2 held, TEMPO knob, QUANTIZE exits) |
| p.56 | Specifications: 17 inputs, 15 outputs, 32 jacks |
| p.10 | Polyrhythm text: every rhythm generator divides the same clock, so the pattern re-syncs on a shared downbeat |
| p.16 | Tuning systems: the just major-scale ratios used as the 8-JI example |
| p.23-p.24 | Envelope behaviour: attack lockout, trigger vs gate, VCA EG peak set by VOLUME; internal 1 PPQ, MIDI clock 4 PPQ |
| p.27 | 10 kHz ceiling of the sequencer/knob pitch path; SEQ outputs at ±5 when SEQ OCT is held |
| p.39 | Eurorack use (outside the model) |
| p.41-p.43 | MIDI: notes as an offset from C4 on both VCOs; CC table (VCO frequency 14-bit ±2.5 oct, SUB FREQ bands, EG times, rhythm logic CC 113 OR/XOR); SysEx channel and transport |
| p.44 | Units differ by component tolerance |
| p.55 | Signal-flow drawing: trigger ORs and the EG switch, SUB input summing into both subs, VCO 1 CV normalled to VCO 2, VOLUME after the VCA feeding the line out and the VCA jack |

## Citation IDs (spec/colander/SPEC.md, docs/instruments/colander/PLAN.md)

`[CM p.N]` is the manual above, PDF page N. Public pages read on 2026-12-12 (web reading
only, nothing downloaded):

| ID | Item | Status | Notes |
|---|---|---|---|
| CM | the original's owner's manual, version 1 (PDF, 58 pages), refs/subh/manual.pdf | read (text dump in full; p.41 and p.55 rendered) | primary source |
| CS | Sound On Sound review of the original (G. Reid, June 2020), https://www.soundonsound.com/reviews/moog-subharmonicon | read | self-oscillation above about 2 o'clock; EG single-triggered in attack; internal PWM character; legato with EG off; quantizer modes; no LFO |
| CB | bonedo review of the original (G. Dellmann, 22.07.2020), https://www.bonedo.de/?p=614342 | read | quantizer shared by both VCOs; unquantized tuning heard in steps of 5 Hz or more; bass loss with resonance; no pitch bend; no program memory; no external audio input |
| CD | CDM first look with the lead designer's interview (P. Kirn, 12 May 2020), https://cdm.link/2020/05/moog-subharmonicon-first-look-plus-interview/ | read | subs are a voltage-controlled divide-by-N waveshaped to saw/pulse; VCOs are sawtooth relaxation oscillators; an MCU added for MIDI and the sequencer |
| CF | Synthtopia on firmware 1.1.0 (8 March 2022), https://www.synthtopia.com/content/2022/03/08/free-subharmonicon-update-adds-new-midi-features-more/ | read | SEQ CLK in phase with the clock; MIDI notes transpose a running sequence; CC 91 note priority; TRIGGER ignored while the EG is held |
| — | third-party spec sheet (the page Kettle's [KV] came from) | not found (HTTP 404 for this instrument) | |
