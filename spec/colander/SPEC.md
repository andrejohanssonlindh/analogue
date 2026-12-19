# SPEC — Colander (semi-modular polyrhythmic synthesizer: two VCOs, four subharmonic oscillators, two 4-step sequencers, four rhythm generators)

Facts for the emulation, each citing spec/colander/sources.md. Page numbers `[CM p.N]` are
PDF pages of the original's owner's manual (refs/subh/manual.pdf; the printed folio is one
higher from p.7 on). Unknowns are UNVERIFIED and listed in §5 with the value Colander
would use, settled by D-111 or D-112. Panel controls and jacks are in
spec/colander/controls.json (the single source of truth, in the engine form since C1.1).
"The original" is as in docs/instruments/colander/PLAN.md.

Firmware: the manual is version 1. Colander follows it plus the documented changes of
firmware 1.1.0 [CF] (marked "1.1.0" below).

## 1. Voice

Signal path: six sources → mixer → VCF → VCA → VOLUME → line out and the VCA jack [CM p.55].
There is no LFO, no noise source and no external audio input [CS][CB].

- **VCOs.** Two analog VCOs, sawtooth relaxation cores [CD].
  - VCO FREQ: four octaves, fully CCW C4 (262 Hz), fully CW C8 (4186 Hz) [CM p.17][CM p.18]. The taper and the knob's resolution are UNVERIFIED (§5; one review heard the unquantized knob move in steps of 5 Hz or more [CB]).
  - 1 V/oct CV inputs, −5..+5 V, summed with the knob and the sequencer [CM p.30][CM p.32]. The VCO 1 input is normalled to the VCO 2 input [CM p.30][CM p.55].
  - The knob, the sequencer and MIDI notes cannot take the VCO above about 10 kHz; the CV inputs can [CM p.27].
  - Fine tune, global, ±50 cents, kept across power cycles [CM p.40].
  - Outputs VCO 1 and VCO 2: 10 V peak to peak, taken before the mixer [CM p.31][CM p.33][CM p.55].
- **Subharmonic oscillators.** Two per VCO (SUB 1, SUB 2) [CM p.6][CM p.8].
  - Each is its VCO's frequency divided by an integer 1..16: fully CW /1 (unison), fully CCW /16, 16 steps [CM p.17][CM p.18][CM p.19][CM p.14].
  - They follow their VCO's pitch: VCO pitch changes move them, keeping the ratio [CM p.25].
  - Circuit: a voltage-controlled divide-by-N, its pulses waveshaped into a sawtooth or pulse wave [CD]. A sub is therefore phase-locked to its VCO. When a new N takes effect is UNVERIFIED.
  - Above about 10 kHz the subharmonic content is not generated accurately [CM p.27].
  - Outputs: 10 V peak to peak each [CM p.31][CM p.33].
- **WAVE switch** (one per VCO, three positions; acts on the VCO and both its subs) [CM p.18][CM p.19]:
  - up: square from all three;
  - middle: the VCO outputs a pulse whose width is modulated by its SUB 1 sawtooth (a normal, broken by the PWM jack); both subs output sawtooth. This PWM can sound like an extra pitch even with SUB 1 LEVEL at zero [CM p.18];
  - down: sawtooth from all three.
  - The internal PWM depth is fixed; it is not slow enough for chorus-like sweeps except in the bass, and the saw driver leaves audible bumps [CS][CB].
- **PWM inputs.** −5..+5 V gives 1 % (narrow) to 99 % (wide) duty, for the VCO and both its subs, heard only with a square selected [CM p.31][CM p.32].
  - The VCO 2 PWM normal is called "subharmonic oscillator sawtooth 2" on p.32 but VCO 2's SUB 1 sawtooth on p.19. UNVERIFIED (§5).
- **SUB inputs** (VCO 1 SUB, VCO 2 SUB): −5..+5 V, select the integer 1..16 of both subs of that VCO; centre the SUB FREQ knobs for bipolar control [CM p.30][CM p.32]. They add to both subs' knob settings [CM p.55]. Volts per integer step are UNVERIFIED.
- **Quantizer** (QUANTIZE, shared by both VCOs, not per VCO) [CM p.20][CB]. Off, 12-ET (chromatic, equal), 8-ET (diatonic, equal), 12-JI (chromatic, just), 8-JI (diatonic, just).
  - When on, VCO FREQ and the STEP knobs move in scale steps [CM p.17][CM p.25].
  - The manual's example just major scale: 1/1, 9/8, 5/4, 4/3, 3/2, 5/3, 15/8, 2/1 [CM p.16]. The exact 8-ET degrees, the 12-JI ratios, the root and which voltages are quantized are UNVERIFIED.
  - The SEQ 1 / SEQ 2 jacks follow the quantizer, unless QUANTIZE is held until its LED flashes [CM p.20].
- **Mixer.** Six levels: VCO 1, its SUB 1 and SUB 2, VCO 2, its SUB 1 and SUB 2 [CM p.20][CM p.21]. Sources near maximum push it into a warm distortion; moderate levels are clean [CM p.20][CS]. Level law and saturation curve are UNVERIFIED.
- **Filter.** Four-pole (−24 dB/oct) transistor-ladder low-pass, LP only, self-oscillating [CM p.22][CM p.56][CD].
  - CUTOFF 20 Hz..20 kHz [CM p.22].
  - RESONANCE: at maximum with the cutoff lowered the filter can self-oscillate [CM p.22]; it "chirps" near that point [CM p.15]. One review gives self-oscillation above about 2 o'clock [CS]. Bass drops as resonance rises [CB].
  - CUTOFF input −5..+5 V, ±5 octaves with the knob centred: 1 V/oct [CM p.33]. It sums with the VCF EG after VCF EG AMT [CM p.55].
- **Envelopes.** Two attack-decay generators, VCF EG and VCA EG [CM p.23].
  - Attack 1 ms..10 s; decay 5 ms..10 s, both EGs [CM p.23][CM p.24][CS].
  - An EG in its attack stage does not restart on a new trigger or gate; after the attack it restarts [CM p.23][CS].
  - A trigger runs attack then decay. A gate runs the attack, holds at maximum while the gate lasts, then decays [CM p.23][CM p.24][CS].
  - VCF EG AMT is bipolar, centre none, CW opens, CCW closes [CM p.15][CM p.23]. Its depth is UNVERIFIED.
  - Outputs VCF EG and VCA EG: 0..+8 V [CM p.32][CM p.34].
  - Curves and time definitions are UNVERIFIED.
- **Amplifier.** VCA driven by the VCA EG plus the VCA input (0..+8 V, summed) [CM p.32][CM p.55]. The VCA EG attacks "from zero to the level specified by the VOLUME knob" [CM p.23]. VOLUME follows the VCA and feeds both the line/headphone out and the VCA jack [CM p.55].
  - VCA jack: 10 V peak to peak, "Eurorack level" [CM p.31].
  - VCA law (linear or exponential) is UNVERIFIED.

## 2. Sequencers, rhythm generators, clock and transport

- **Clock.** One base clock drives the four rhythm generators, which drive the sequencers [CM p.24][CM p.6].
  - TEMPO 0.333..50 Hz, 20..3000 BPM at 1 pulse per quarter note [CM p.24][CM p.56].
  - A clock at the CLOCK input overrides TEMPO; a MIDI clock overrides both [CM p.24][CM p.36].
  - With MIDI clock the base clock is 4 pulses per quarter (16th notes), so one pulse per 6 MIDI ticks [CM p.24].
- **Rhythm generators.** Four, identical [CM p.29].
  - Each divides the base clock by an integer 1..16 from its RHYTHM knob: fully CW /1, fully CCW /16, 16 discrete steps [CM p.14][CM p.29].
  - Each has a SEQ 1 and a SEQ 2 button: it can drive sequencer 1, 2, both or neither [CM p.29][CS].
  - All divide the same clock, so the combined pattern repeats on a shared downbeat [CM p.10].
  - RHYTHM 1..4 inputs, −5..+5 V, set the integer; centre the knob for the best range [CM p.34][CM p.35]. Volts per step UNVERIFIED.
  - Rhythm logic, set by MIDI CC 113 (0..63 OR, default; 64..127 XOR): OR advances a sequencer on a pulse from one or more of its generators; XOR only when exactly one is true [CM p.43].
- **Sequencers.** Two, four steps each, not chainable [CM p.25][CS].
  - A sequencer moves only when at least one rhythm generator drives it [CM p.25][CB].
  - STEP knobs: centre no change, CW higher, CCW lower [CM p.25][CM p.26].
  - SEQ OCT (shared): a step knob spans ±5, ±2 or ±1 octaves around the VCO FREQ value [CM p.27].
  - SEQ ASSIGN buttons per sequencer: OSC (the step shifts the VCO pitch; the subs follow), SUB 1, SUB 2 (the step shifts that sub's integer), in any combination [CM p.25][CM p.26]. How a step voltage maps to an integer change is UNVERIFIED.
  - Sequencer 1 belongs to VCO 1 and its subs, sequencer 2 to VCO 2 and its subs; other routes go through the bay [CM p.25].
  - SEQ 1 / SEQ 2 outputs: −5..+5 V, the current step's CV, following QUANTIZE and SEQ OCT [CM p.35]. Holding SEQ OCT until its LED flashes makes them ±5 whatever the setting [CM p.27].
  - SEQ 1 CLK / SEQ 2 CLK outputs: 0..+5 V, a clock at that sequencer's rhythm [CM p.35][CM p.36]; in phase with the base clock (1.1.0; before, one pulse late) [CF].
- **Transport** [CM p.27][CM p.28][CM p.29]:
  - PLAY starts and stops the sequencers and rhythm generators and gates the CLOCK output.
  - RESET puts both sequencers on step 1 and the rhythm generators at their start. Playing: they start again on the next clock pulse. Stopped: they wait for PLAY. Held: the sequencers stay on step 1 while the rhythm generators keep triggering the EGs; NEXT moves them on while held. RESET is combined with the RESET input.
  - NEXT advances the sequencers one step at once, running or stopped. It does not retrigger the EGs, except while RESET is held or gated [CM p.28][CS].
  - Start state (D-201): EG lit and RHYTHM 1 → SEQ 1 lit, as the manual's first session plays [CM p.15]; VOLUME at 0 [CM p.7].
  - EG has three states [CM p.28][CM p.29]:
    - off: sequencer steps do not trigger the EGs (a legato sequence [CS]); TRIGGER and the TRIGGER input still do;
    - on: each sequencer step triggers both EGs;
    - held (button held until it blinks): both EGs run their attack and stay at maximum; leaving Held runs their decays.
  - TRIGGER: EG on, it restarts both EGs (not during attack); EG off, it is a gate held while pressed; EG held, no effect [CM p.27][CM p.28]. 1.1.0: in Held, the TRIGGER button and jack are ignored [CF].
- **Trigger merge.** Sequencer 1 and 2 step pulses are ORed; the EG switch passes them; that is ORed with TRIGGER (button and jack) into both EGs [CM p.55].
  - TRIGGER out fires each time the EGs are triggered, by the sequencers or the TRIGGER button [CM p.36]. The signal-flow drawing takes it from the sequencer OR before the EG switch [CM p.55], while p.28 says the manual and external triggers are passed to it with EG off. Which triggers reach it is UNVERIFIED.

## 3. Patch bay

32 points: 17 inputs and 15 outputs, 3.5 mm; inputs printed plain, outputs reversed [CM p.30][CM p.56].
Grid positions are in controls.json `jacks` (8 rows × 4, [CM p.6]). A patched input
breaks its normal. Gate thresholds are UNVERIFIED.

| Jack | Dir | Range | Does | Normal | Source |
|---|---|---|---|---|---|
| VCO 1 | in | −5..+5 V | 1 V/oct, sums with VCO 1 FREQ and sequencer 1 | — | [CM p.30] |
| VCO 1 SUB | in | −5..+5 V | integer of both VCO 1 subs | — | [CM p.30] |
| VCO 1 PWM | in | −5..+5 V | duty 1..99 % of VCO 1 and its subs (square) | VCO 1 SUB 1 saw, WAVE middle only | [CM p.18][CM p.31] |
| VCA | out | 10 Vpp | voice after VOLUME | | [CM p.31][CM p.55] |
| VCO 1 | out | 10 Vpp | VCO 1 wave | | [CM p.31] |
| VCO 1 SUB 1 | out | 10 Vpp | sub wave | | [CM p.31] |
| VCO 1 SUB 2 | out | 10 Vpp | sub wave | | [CM p.31] |
| VCA | in | 0..+8 V | sums with the VCA EG | — | [CM p.32] |
| VCO 2 | in | −5..+5 V | 1 V/oct, sums with VCO 2 FREQ and sequencer 2 | the VCO 1 input's signal | [CM p.30][CM p.32] |
| VCO 2 SUB | in | −5..+5 V | integer of both VCO 2 subs | — | [CM p.32] |
| VCO 2 PWM | in | −5..+5 V | duty 1..99 % of VCO 2 and its subs (square) | VCO 2 sub saw (§5), WAVE middle only | [CM p.19][CM p.32] |
| VCA EG | out | 0..+8 V | VCA envelope | | [CM p.32] |
| VCO 2 | out | 10 Vpp | VCO 2 wave | | [CM p.33] |
| VCO 2 SUB 1 | out | 10 Vpp | sub wave | | [CM p.33] |
| VCO 2 SUB 2 | out | 10 Vpp | sub wave | | [CM p.33] |
| CUTOFF | in | −5..+5 V | ±5 oct (1 V/oct), sums with CUTOFF and the EG | — | [CM p.33] |
| PLAY | in | 0..+10 V | rising edge plays, falling edge stops; the button overrides | — | [CM p.33] |
| RESET | in | 0..+10 V | rising edge resets; held high = hold | — | [CM p.34] |
| TRIGGER | in | 0..+10 V | rising edge triggers both EGs (not in attack) | — | [CM p.34] |
| VCF EG | out | 0..+8 V | VCF envelope | | [CM p.34] |
| RHYTHM 1..4 | in | −5..+5 V | integer of that rhythm generator | — | [CM p.34][CM p.35] |
| SEQ 1 | out | −5..+5 V | step CV (quantize, seq oct) | | [CM p.35] |
| SEQ 1 CLK | out | 0..+5 V | sequencer 1 clock | | [CM p.35] |
| SEQ 2 | out | −5..+5 V | step CV (quantize, seq oct) | | [CM p.35] |
| SEQ 2 CLK | out | 0..+5 V | sequencer 2 clock | | [CM p.36] |
| MIDI IN | in | MIDI (Type A adapter) | clock, notes, CCs; an LED shows MIDI data | — | [CM p.36] |
| CLOCK | in | 0..+10 V | rising edge = clock pulse; overrides TEMPO | internal clock | [CM p.24][CM p.36] |
| CLOCK | out | 0..+10 V | the current clock (internal, external or MIDI), only while playing | | [CM p.36] |
| TRIGGER | out | 0..+5 V, 1 ms pulse | each EG trigger (see §2) | | [CM p.36] |

That is 17 inputs (RHYTHM 1..4 are four jacks) and 15 outputs.

## 4. MIDI, global settings and outside the model

- **MIDI in** over the bay's MIDI IN jack [CM p.36]:
  - clock (overrides the CLOCK input and TEMPO) [CM p.24];
  - notes, as an offset from C4 on both VCOs; with VCO FREQ fully CCW a note sounds at its own pitch [CM p.41]. A MIDI note triggers the EGs like a keyboard gate [CM p.23]. 1.1.0: while the sequencers run, notes transpose the playing sequence; CC 91 picks low, high or last note priority [CF];
  - no pitch bend [CB].
  - Control changes [CM p.41][CM p.42][CM p.43]:
    - VCO 1 / VCO 2 frequency, CC 4/36 and 12/44 (14-bit), ±2.5 octaves added to the knob;
    - the four SUB FREQs, CC 103..106, 8 values per integer (0..7 = /16 … 120..127 = /1);
    - VCF attack 23/55, VCF decay 24/56, VCA attack 28/60, VCA decay 29/61 (14-bit). A CC replaces the knob setting until the knob moves;
    - rhythm logic CC 113 (§2).
  - By SysEx: MIDI channel 1..16 or All (default 1); transport (start/stop) on or off (default on) [CM p.43].
- **Fine tune** ±50 cents, global, kept [CM p.40]. On the original it is a button-hold mode with TEMPO as the dial.
- **No program memory** on the original [CB]; it ships paper overlays [CM p.7].
- **Outside the model:**
  - power, Eurorack mounting, current draw [CM p.39][CM p.56];
  - the rear audio jack's TRS/TS wiring [CM p.7];
  - warm-up drift. Analog tolerances make units differ [CM p.44]; Colander starts at slop 0.
  - the inaccuracy of subs above 10 kHz [CM p.27]: not modelled beyond the band limit.

## 5. UNVERIFIED list

Every unknown, with the value Colander would use. None is stated in the manual [CM]; the
reviews give only what §1–§4 cite. Each row names its DECISIONS entry (C1.2: D-111; C1.3: D-112).

| # | Item | Provisional value | Settled in |
|---|---|---|---|
| 1 | VCO FREQ taper and resolution | linear in octaves (0.4 oct per panel unit), continuous; the [CB] steps not modelled | D-111 |
| 2 | VCO waveforms and levels | saw and pulse ±5 V; square 50 % at 0 V PWM | D-111 |
| 3 | Internal PWM depth (WAVE middle) | as if SUB 1's ±5 V saw were patched into the PWM jack: 1..99 % sweep | D-111 |
| 4 | VCO 2 PWM normal source | VCO 2's SUB 1 saw (p.19, the detailed text) | D-111 |
| 5 | Pitch ceiling of the internal path | knob + sequencer + MIDI + fine tune clamped at 10 kHz before the CV input sums | D-111 |
| 6 | When a new sub divisor takes effect | at the end of the current sub cycle (the divider's reload) | D-111 |
| 7 | SUB input scaling and direction | 1.6 integer steps per volt (16 steps over 10 V, as the CCs' 16 equal bands); positive = smaller divisor (higher), like the knob CW; nearest integer, clamped 1..16 | D-111 |
| 8 | Sequencer step on a SUB | the step voltage (±SEQ OCT volts) added at the SUB input's scaling | D-111 |
| 9 | Quantizer scales | 12-ET semitones; 8-ET major scale 0 2 4 5 7 9 11 12; 8-JI the [CM p.16] ratios; 12-JI 1, 16/15, 9/8, 6/5, 5/4, 4/3, 45/32, 3/2, 8/5, 5/3, 9/5, 15/8; root C | D-111 |
| 10 | What is quantized | knob + step + MIDI transpose, to the nearest degree; not the CV inputs or fine tune; SEQ outputs quantize the step alone (0 V = C) | D-111 |
| 11 | Mixer level law and saturation | linear gain 0..1 per source; tanh limit 9 V of the sum (the Kettle mixer model) | D-112 |
| 12 | CUTOFF taper | exponential, 20 Hz..20 kHz | D-112 |
| 13 | Resonance law and ladder drive | LP self-oscillation from 0.7 of the travel (about 2 o'clock [CS]), clean at full; drive scale 10 V; bass drops with resonance [CB], by (1 + 0.5 k) / (1 + k), −4.4 dB at the onset (UNVERIFIED depth) | D-112, D-199 |
| 14 | VCF EG AMT depth | ±8 octaves at the ends (8 V EG at 1 V/oct) | D-112 |
| 15 | Envelope curves and time definitions | RC segments; attack 0 to peak, decay to 10 % (the existing kit definition); exponential tapers over the stated ranges | D-112 |
| 16 | Attack lockout with a gate | a trigger or gate edge during attack is ignored; a gate that ends during attack starts the decay when the attack ends; a gate that rises during a trigger's attack restarts nothing but holds the peak from the attack's end while it stays high | D-112, D-115 |
| 17 | VCA law, VCA input and VOLUME | linear VCA; gain = VCA EG (0..8 V) + VCA input, clamped 0..8 V = 0..1; VOLUME a linear gain after it | D-112 |
| 18 | Output level | VCA jack ±5 V at full; line out 0.1 full scale per volt, soft limit above 0.9 (the Kettle output stage) | D-112 |
| 19 | TEMPO taper | exponential, 0.333..50 Hz | D-112 |
| 20 | RHYTHM input scaling | as row 7 (1.6 steps per volt, positive = smaller divisor) | D-112 |
| 21 | Rhythm and step phase after RESET or PLAY | every generator fires on the first pulse; that pulse plays step 1 without advancing | D-112 |
| 22 | Coincident pulses under OR; XOR with three or four generators | one advance per base pulse; XOR = exactly one assigned generator fires | D-112 |
| 23 | Clock and SEQ CLK pulse widths | high for half a base-clock period, at most 10 ms | D-112 |
| 24 | Which triggers reach TRIGGER out | every EG trigger (sequencer steps with EG on, TRIGGER button, TRIGGER jack), per [CM p.28][CM p.36] rather than the drawing | D-112 |
| 25 | Gate and trigger input thresholds | rising above 2.5 V, re-armed below 1 V (the kit gate) | D-112 |
| 26 | MIDI START/STOP/CONTINUE | START = RESET + PLAY with the first tick as the downbeat; STOP stops; CONTINUE plays on; ignored when transport is off | D-112 |
| 27 | MIDI notes while stopped | both VCOs, offset from C4, gate the EGs for the note's length; default priority last note; velocity ignored | D-112 |
| 28 | MIDI transpose while running | the note's offset from C4 added to both VCOs, before the quantizer | D-112 |
| 29 | VCO frequency CC centre | 8192 (MSB 64, LSB 0) adds 0; 0 and 16383 add −2.5 and +2.5 octaves (the stated default 0 read as "no offset") | D-112 |
| 30 | Analog tolerances | none at slop 0; drift and per-VCO offsets only behind the kit's slop setting, later | D-111 |
| 31 | STEP knob taper | linear in volts across the SEQ OCT span (centre 0, the ends ±5, ±2 or ±1 V) | D-111 |
| 32 | First base pulse after PLAY | on TEMPO at once (a start plays step 1 then); on the CLOCK input or MIDI clock, at the next edge or 6th tick | D-118 |
| 33 | When MIDI clock counts as present | a tick within the last 0.5 s, or two tick periods of a slower clock | D-118 |
| 34 | RESET held, and NEXT | pulses replay the current step (the EGs keep triggering); NEXT moves both sequencers on and plays the new step; after the release the sequence continues from there | D-118 |
| 35 | CLOCK and SEQ CLK width with an outside clock | half the last interval between base pulses, at most 10 ms (row 23 with the measured period) | D-118 |
| 36 | CC 91 note priority values | three equal bands: 0..42 low, 43..85 high, 86..127 last | D-119 |
| 37 | A running transpose after the key is released | kept until the next note | D-119 |
