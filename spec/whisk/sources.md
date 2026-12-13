# Whisk sources

Whisk follows the panel of "the original", a 2024 semi-modular parallel generative
analog synth. spec/whisk/controls.json is in the engine form (W1.3): value laws from
D-116 and D-117, cited by row.

| ID | Item | Pages used | Used for |
|---|---|---|---|
| WM | Owner's manual of the original (PDF, 62 pages), refs/laby/manual.pdf (text dump refs/laby/manual.txt; gitignored) | p.8–9 | panel overview drawing: section frames, knob sizes, ORDER switch placement, bay frame |
| | | p.12 | initialized panel drawing: every knob/switch position used as a default, legends, (-)/(+) and end-scale legends, the 8×4 bay grid with in/out legends (outputs printed inverted) |
| | | p.10–11, 13–24 | walkthrough: ORDER routes, init settings confirmed in text (VCO LVL at noon p.20, SEQ1 CV RANGE fully CCW p.14, ORDER on PARALLEL p.22), CORRUPT probabilities p.16, BUFFER p.17, CHAIN SEQ / EG TRIG MIX p.18 |
| | | p.25–26 | oscillator controls and ranges |
| | | p.27–28 | mixer controls |
| | | p.28–30 | wavefolder controls |
| | | p.30–31 | filter controls and ranges |
| | | p.32–33 | BLEND, VOLUME, U MIX 1 LVL, ORDER positions |
| | | p.34–36 | envelopes, TRIGGER, RUN/STOP, sequencer transport and sequencer knobs |
| | | p.37–38 | button combos (QTZ SCALE legend, SEQ1 = top button row), quantizer scales |
| | | p.39–45 | every patch-bay jack: direction, function, normalled connections |
| | | p.6–7, p.10–11 | output jack, warm-up drift; voice overview, sequencer overview (bits, play and write heads, CORRUPT) for spec/whisk/SPEC.md |
| | | p.46–47 | global settings (RESET IN behaviour, CV out polarity), MIDI operations (clock division, 5 s timeout, Start/Stop/Continue, Song Position, Note On transpose and trigger) |
| | | p.48–53 | patch ideas (preset drawings and notes): starting points for Whisk's factory programs, renamed |
| | | p.58–59 | signal-flow diagram: XOR bit-write logic, trigger and clock normals, ORDER-dependent VCW IN / VCF IN normals, summing points |
| | | p.60 | specifications: sources, processors, 2 decay-only EGs, 2 × 8-step sequencers, 32 jacks (20 in, 12 out), power, size |
| WS | Sound On Sound review of the original (R. Vincent, August 2024), https://www.soundonsound.com/reviews/moog-labyrinth | read 2026-12-12 | mixer unity at noon, FM source normalled, 2-pole filter character (resonance restrained, no loss of brightness), envelopes ~10 ms–5 s, EG TRIG MIX 50 % in the middle with full height on coincident triggers, CORRUPT shape |
| WR | MusicRadar review of the original (S. Truss, 11 July 2024), https://www.musicradar.com/reviews/moog-labyrinth-review | read 2026-12-12 | MOD VCO down to LFO rates, mixer overdrive, CORRUPT shape, EG TRIG MIX accents |
