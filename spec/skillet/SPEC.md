# SPEC — Skillet (monophonic semi-modular analog synthesizer with a 32-step sequencer)

Facts for the emulation, each citing spec/skillet/sources.md:
- [SM p.N] is the original's owner's manual, refs/m32/manual.pdf, PDF page N (the printed page number is N−1);
- [SS] is the Sound On Sound review of the original.

Unknowns are UNVERIFIED. Each has a value in §5, settled in D-083 (the voice, S1.2), D-084 (the sequencer, jacks and MIDI, S1.3) or D-087 (the keyboard octave, S1.4).

Panel controls and jacks are in spec/skillet/controls.json, the single source of truth. Since S1.4 it is in the engine form: every control's value law, and every jack's range and normal. "The original" is the 2015 desktop semi-modular synth Skillet follows (docs/instruments/skillet/PLAN.md).

Voltages are the original's: Skillet's engine works in volts, as Kettle's does.

## 1. Voice

Signal path: VCO and noise → MIX → VCF → VCA → VOLUME → output [SM p.11].
- The LFO and the EG are the internal modulation sources [SM p.8].
- One VCO and one white noise source are the sound sources. EXT. AUDIO can replace the noise [SM p.10][SM p.11].

### 1.1 Oscillator
- **One VCO, SAW or PULSE** by the VCO WAVE switch.
  - The selected wave goes to the counter-clockwise side of MIX.
  - Both waves always have their own jacks [SM p.12].
  - Saw and pulse jacks are ±5 V [SM p.50].
- **FREQUENCY**
  - Tunes "slightly more than" ±1 octave around the centre [SM p.12].
  - The exact span is UNVERIFIED (§5).
- **Pitch reference**
  - Centre FREQUENCY, keyboard octave 5, low C: the KB CV is 0 V and the pitch is C4, 261.6 Hz [SM p.63].
  - Octave 7, low C, is +2 V and C6, 1046.5 Hz [SM p.63].
  - So the keyboard is 1 V/oct, and each octave setting is 1 V.
- **1 V/OCT jack**
  - Exponential and summed with FREQUENCY, the KB CV and the VCO modulation [SM p.49].
  - With all internal signals at 0 V, −5..+5 V sweeps 8 Hz–8 kHz (10 octaves) [SM p.49]. The specified range is 8 Hz–8 kHz [SS].
  - The maximum frequency is about 16 kHz [SS]. The lowest frequency is UNVERIFIED.
- **PULSE WIDTH**
  - About 2 % fully counter-clockwise, 50 % (square) at mid, about 98 % fully clockwise [SM p.12].
  - Modulation can reach 0 % or 100 %, which silences the pulse. This is by design [SM p.12][SM p.13].
- **LIN FM jack**
  - Linear FM, −5..+5 V, for audio-rate modulation [SM p.50].
  - The depth, and whether it goes through zero, are UNVERIFIED.

### 1.2 VCO modulation
- **VCO MOD SOURCE**: up = EG / VCO MOD, down = LFO [SM p.13].
  - The VCO MOD jack is normalled to the EG at the up position.
  - A cable in that jack replaces the EG, and VCO MOD AMOUNT then attenuates the jack [SM p.13][SM p.50].
- **VCO MOD AMOUNT**: "low settings" give subtle vibrato on frequency and chorus-like effects on pulse width; "more extreme" settings give octave jumps [SM p.13].
  - The depth and the taper are UNVERIFIED.
- **VCO MOD DEST**: up = PULSE WIDTH, down = FREQUENCY [SM p.13].
- The selected LFO wave feeds both mod source switches [SM p.14].

### 1.3 LFO
- **Waves**
  - TRIANGLE or SQUARE by switch, for the internal routing [SM p.14].
  - Both are on jacks at ±5 V [SM p.51].
  - Both waves exist at the same time; the switch only picks the internal one [SM p.14][SS].
- **Rate**
  - LFO RATE is about 0.1 Hz to about 350 Hz on the knob. It reaches up to about 600 Hz with CV on the LFO RATE jack [SM p.14].
  - The specified range is 0.1–600 Hz [SS].
  - With RATE at centre, −5..+5 V on the jack sweeps about 0.18–190 Hz [SM p.50].
  - The LFO is audio-rate capable [SM p.14].
  - It is analog and does not track 1 V/oct [SS].
- The rate law, and the phase relation between the two waves, are UNVERIFIED.

### 1.4 Noise and mixer
- **Noise**: a white noise source [SM p.11]. The NOISE jack is ±5 V typical [SM p.49].
- **MIX**
  - Blends the selected VCO wave (fully counter-clockwise) with noise or EXT. AUDIO (fully clockwise) [SM p.14].
  - It is voltage controlled and AC coupled into the filter [SM p.14].
  - The crossfade law and the coupling corner are UNVERIFIED.
- **MIX CV**: summed with MIX. With MIX at centre, −5..+5 V crossfades fully [SM p.48].
- **EXT. AUDIO**
  - A unity-gain input for 10 V peak to peak, designed for ±5 V [SM p.48][SM p.14].
  - A cable here replaces the noise [SM p.11][SM p.48].
  - A cable with no source (a "dead patch cable") silences that side of the mixer [SM p.15].

### 1.5 Filter
- **Type**
  - A 4-pole transistor ladder, switchable by VCF MODE [SM p.11][SM p.15][SM p.71]:
    - LOW PASS: 24 dB/oct, resonant;
    - HI PASS: 24 dB/oct, described as "non-resonant".
  - The same ladder topology as Kettle's, but the HP mode behaves differently (§1.5 HP).
- **CUTOFF**
  - 20 Hz–20 kHz [SM p.15].
  - The panel scale is printed 20 Hz, 200 Hz, 2 kHz, 20 kHz [SM p.10] (controls.json).
  - A review measured 17 Hz to over 21.5 kHz [SS].
- **CUTOFF jack**
  - Summed with CUTOFF and the VCF modulation [SM p.49].
  - With CUTOFF at centre and VCF MOD AMOUNT off, −5..+5 V sweeps 20 Hz–20 kHz [SM p.49].
  - The filter does not track 1 V/oct [SS]. The exact volts-per-octave is UNVERIFIED.
- **RESONANCE**
  - Feeds the output back to the input and peaks the response at the cutoff [SM p.11][SM p.15].
  - Above 3 o'clock the filter self-oscillates [SM p.15].
- **RES jack**: summed with RESONANCE. With RESONANCE at centre, −5..+5 V sweeps from minimum to maximum [SM p.49]. Voltage-controlled resonance is confirmed by [SS].
- **LP**
  - "Behaves as expected" with and without resonance [SS].
  - With RESONANCE and MIX at maximum, a dead cable in EXT. AUDIO and KB → CUTOFF, the filter is a sine source played from the keyboard [SM p.15].
- **HP**
  - VCF → EXT. AUDIO with RESONANCE at 0: MIX becomes a resonance control, up to self-oscillation [SM p.13]. Not met by the model (§5 row 46).
  - Turning RESONANCE up at all stops the HP from working fully: it "reintroduces bottom end" [SM p.15].
  - With resonance above zero it sounds like a peaking filter [SS].
  - Without resonance "a lot of mid-frequency signal" passes even at the highest cutoff [SS].
  - At minimum CUTOFF the HP passes the mixer straight through, so the pure VCO is heard [SM p.15].
  - Resonant HP comes from a patch: VCF → EXT. AUDIO, RESONANCE at minimum. MIX is then the HP resonance, up to self-oscillation [SM p.15][SS].
  - How the HP output is taken from the ladder is UNVERIFIED (§5; PLAN §5).
- **VCF output**: level depends on the input and the cutoff; maximum about ±5 V [SM p.49].

### 1.6 Filter modulation
- **VCF MOD SOURCE**: up = EG, down = LFO [SM p.16].
- **VCF MOD AMOUNT**: how far the source moves the cutoff [SM p.16]. The depth is UNVERIFIED.
- **VCF MOD POLARITY**: + or −. With −, the EG attack lowers the cutoff [SM p.16].
  - Use: with +, set CUTOFF to the lowest wanted frequency; with −, to the highest [SM p.16].

### 1.7 Envelope generator (EG)
- **Trigger**: a gate (keyboard, sequencer, MIDI note or the GATE jack) starts the EG. ATTACK, DECAY and SUSTAIN shape it [SM p.16].
- **ATTACK**: time from zero to maximum [SM p.16].
- **DECAY**: time from the current or maximum level to zero [SM p.17].
- **Nominal times**, quoted by the maker to the reviewer and not printed in the manual [SS]:
  - attack 1.25–3000 ms;
  - decay/release 1.25–7000 ms.
- **SUSTAIN switch** [SM p.17]:
  - ON: the EG holds at maximum while the note is held. Overlapping notes do not retrigger (legato).
  - OFF: the attack goes on to the decay when it completes or when the note is released, whichever comes first. Every note retriggers.
  - A review calls these the ASR mode (single-trigger legato) and the AD mode (multi-trigger) [SS].
- Sequencer gate lengths sound as set only with SUSTAIN ON [SM p.26].
- **EG jack**: 0 to +7.5 V [SM p.54].
- Curves, knob tapers and the retrigger start level are UNVERIFIED.

### 1.8 Amplifier and output
- **VCA MODE**
  - ON: the VCA is held at maximum (drones).
  - EG: the EG shapes the VCA [SM p.17][SM p.11].
- **VCA CV jack**: 0 to +8 V in EG mode and ±5 V in ON mode, summed with the ON/EG signal (tremolo) [SM p.48].
- **VOLUME**
  - Attenuates both the VCA jack and the audio/headphone output.
  - Fully counter-clockwise is silent [SM p.17][SM p.11].
- **VCA jack**: after VOLUME, ±5 V typical [SM p.48].
- The VCA law and the volume taper are UNVERIFIED.

### 1.9 Glide
- **GLIDE**: sets the time the VCO takes to move between notes from the keyboard, MIDI or the sequencer [SM p.18].
- Sequencer steps glide only where the step's glide flag is on. The rate is always the panel GLIDE knob's [SM p.27].
- Glide is applied before the KB jack [SM p.54].
- The glide law and range are UNVERIFIED.

### 1.10 Accent
- **Routing**: the sequencer's accent goes internally to the VCF and the VCA at a fixed level [SM p.19][SM p.24].
  - It is a "brief volume and brightness emphasis" [SM p.26].
  - It boosts both VCF and VCA [SS].
- **Accent out**:
  - The ASSIGN jack can output accent as a 0..+5 V "filtered pulse" [SM p.53].
  - Setup option "Accent Out CV Only" disables the internal accent while ASSIGN is set to Accent [SM p.61].
- The amount and the shape are UNVERIFIED.

## 2. Sequencer

### 2.1 Patterns and memory
- **Memory**
  - Monophonic, up to 32 steps per pattern [SM p.19][SM p.71].
  - 64 pattern locations in 8 banks of 8 [SM p.19][SM p.10].
  - There is always one active pattern [SM p.33].
- **Per-step data**: note, gate length, accent, rest, glide on/off, ratchet count [SM p.25][SM p.31][SM p.46]. A tie is the maximum gate length [SM p.26].
- **Per-pattern data**:
  - the end step [SM p.31][SM p.45];
  - clock division, swing amount and swing interval [SM p.22][SM p.38].
  - Whether the playback order is stored is UNVERIFIED.
- **Gate length**
  - From 1/8 to 8/8 of the step.
  - 8/8 is a tie: the note is held into the next step [SM p.26].
  - A tie to the same note holds it; a tie to a different note is legato [SM p.26].
- **Ratchet**: 1–4 notes in one step [SM p.20][SM p.28]. Ratchet 2 "divides the step in half" [SM p.36].
- **Glide flag**
  - Per step, on by turning GLIDE clockwise and off by turning it fully counter-clockwise [SM p.27][SM p.44].
  - A slide needs the previous step tied, and the slide's target is the glide step [SM p.27].
- **Pages**: four of 8 steps (1-8, 9-16, 17-24, 25-32), shown by the OCTAVE / LOCATION LEDs [SM p.28].
- **Initialized steps**:
  - Steps past the old end that were never edited, or are in an initialized pattern, get note −1 V and gate length 50 % [SM p.44][SM p.45].
  - Steps that were edited before keep their values [SM p.44].
- **Initialize, restore and save**:
  - Initialize: SHIFT + RESET + PATTERN [SM p.33][SM p.40].
  - Restore from memory: PATTERN + RESET [SM p.32][SM p.40].
  - Manual save: SHIFT + RUN/STOP held for about one second, then a destination, then SHIFT + RUN/STOP; RUN/STOP cancels [SM p.32][SM p.39].
- **Save modes**: Manual, Auto Save (the original stays in a buffer for restore) and Write Protect [SM p.39].

### 2.2 Clock and tempo
- **Internal clock**
  - TEMPO sets 20–300 BPM [SM p.55].
  - A clock division sets the step's note value. There are 24 values: 8 lengths (two whole, whole, half, quarter, eighth, sixteenth, thirty-second, sixty-fourth), each dotted, triplet or straight [SM p.55].
  - Dotted: KB + TEMPO. Triplet: STEP + TEMPO. Straight: KB + STEP + TEMPO on the internal clock, or TEMPO alone on an external clock [SM p.55].
- **Clock priority** [SM p.56]:
  1. internal;
  2. MIDI clock overrides internal;
  3. an analog clock at TEMPO overrides both.
- **MIDI clock**: TEMPO becomes a clock divider. When the clock stops, RUN/STOP restarts the internal clock [SM p.58][SS]. Which knob positions give which value is UNVERIFIED (§5 row 37).
- **Swing amount**: SHIFT + TEMPO, stored per pattern [SM p.20][SM p.29].
  - The two pages that describe it use two scales:
    - p.20: 50 % at 12 o'clock is no swing; above 50 % the on-beat lengthens and the off-beat shortens.
    - p.29: −100..+100 % with 0 at centre; at −100 % only the off-beats play, at +100 % only the on-beats.
  - The mapping between the two is UNVERIFIED.
- **Swing interval**
  - The note value at which on-beat and off-beat alternate, independent of the step length [SM p.21]. There are 24 values as for the clock division.
  - Dotted: KB + GLIDE. Triplet: STEP + GLIDE. Straight: KB + STEP + GLIDE [SM p.22].
  - On-beat plus off-beat always last two swing intervals. The on-beat aligns with the clock [SM p.21].
  - A step that crosses a swing-interval boundary finishes at the other rate [SM p.22].
  - Example drawn in the manual: step 1/8, swing interval 1/8 triplet, swing 66 % [SM p.21].
  - Setting or resetting the clock division also resets the swing interval [SM p.22].
- **Knob catch-up**: after SHIFT is released, TEMPO and GLIDE keep their old values until the knob reaches them ("chases") [SM p.20].

### 2.3 Transport and performance
- **RUN/STOP**
  - Starts and pauses. A second press resumes from the next step [SM p.29].
  - At the end the pattern loops to step 1 [SM p.29].
- **RESET**: back to step 1 [SM p.29][SM p.42].
- **HOLD**: repeats the current step at the tempo while held [SM p.20][SM p.29].
- **Live functions while running** [SM p.30][SM p.42]. None of them is stored:
  - SHIFT + ACCENT accents every step;
  - SHIFT + REST mutes the output while the sequencer advances;
  - SHIFT + GLIDE sets live ratchets 1–4 on every step.
- **Live transpose**
  - With the sequencer running, the octave buttons and the 13 keys transpose the pattern. When it takes effect and how long it lasts are UNVERIFIED (§5 row 39).
  - The default octave is 4 and the reference is low C [SM p.30].
  - It takes effect when a key is pressed [SM p.43].
- **Playback order**: KB + STEP + step 1/2/3/4 selects FORWARD (default), REVERSE, PENDULUM or RANDOM [SM p.41].
- **Pre-arm**: in Single Clock Advance or Analog Clock mode, KB + STEP + RUN/STOP arms the sequencer to start on the next clock at TEMPO [SM p.41].
- **Pattern change**
  - Delay Pattern Change (default on) finishes the current pattern before the new one; off changes at once [SM p.38].
  - Load Saved Timing (default on) restores division and swing with the pattern [SM p.38][SM p.62].

### 2.4 Keyboard and modes
- **Keyboard**
  - 13 keys over one octave, with KB (left) and STEP (right) arrow buttons for 8 octaves [SM p.18].
  - The keys are the sequencer's step and page buttons [SM p.18][SM p.43].
  - Step 5 is G [SM p.35]: the lower row is the white keys C..C on steps 1–8, and the upper row is the 5 black keys on the page and SET END buttons.
  - Power-up mode is KB [SM p.18].
- **KB mode** [SM p.24][SM p.43]:
  - With the sequencer off, the keys play the voice live.
  - With it running, the keys transpose.
  - SHIFT + REC starts the record function ("step-write"): each note or rest is written and advances to the next step.
  - While a step blinks, gate length (TEMPO knob), accent, rest, tie, glide flag (GLIDE knob) and ratchet (SHIFT + GLIDE) can be set [SM p.25–28].
  - A new note takes the previous step's gate length [SM p.27].
  - Holding the current note while playing the next makes a tie [SM p.26].
  - RUN/STOP exits recording [SM p.28].
  - SHIFT + step selects any step to edit. With the sequencer stopped, the step's note sounds [SM p.31][SM p.44].
  - SHIFT + page selects the page. SHIFT + SET END, then page, then step, sets the end step [SM p.31][SM p.44].
- **STEP mode** [SM p.37][SM p.45][SM p.46]:
  - The step buttons toggle steps on and off. An off step is a rest.
  - Page buttons select the page, and pressing the same page again resumes the LED chasing.
  - SET END, then a step, sets the end.
  - KB and STEP rotate the whole pattern left or right by one step.
  - SHIFT + step edits a step while running or stopped: note from the keys, gate, accent, rest, glide, ratchet.
  - There is no record function in STEP mode [SM p.37].
- **Initialized pattern**:
  - In the STEP-mode tutorial, an initialized pattern plays one repeating note on step 1, and SET END + step 8 then lights eight steps [SM p.33][SM p.34].
  - The initial end step is UNVERIFIED (§5).
- **Indicators**: 8 OCTAVE / LOCATION LEDs (red, green, yellow), 8 step LEDs, a tempo LED (red internal, green external, yellow record/setup), a MIDI LED [SM p.18][SM p.25][SM p.55][SM p.59].

### 2.5 Setup (global, kept at power-off) [SM p.59–62]
| Page | Setting | Values | Default |
|---|---|---|---|
| 1 | ASSIGN jack source | 16 sources (§3) | Sequencer clock |
| 2 | MIDI channel | 1–16 | 1 |
| 3 | TEMPO jack mode | CV, Single Clock Advance, Analog Clock, Step Address CV | Single Clock Advance |
| 4 | Clock input PPQN | 1–14, 24, 48 | 4 (sixteenth) |
| 5 | Clock output PPQN | 1–14, 24, 48 | 4 (sixteenth) |
| 6 | Save mode | Manual, Auto Save, Write Protect | (not listed; Manual is described as the normal mode [SM p.39]) |
| 8.1 | Follow MIDI clock | on/off | on |
| 8.2 | Follow MIDI start/stop | on/off | on |
| 8.3 | Clock output swing | on/off | on |
| 8.4 | Accent out CV only | on/off | off |
| 8.5 | TEMPO jack range 0..+5 V | on (0..5 V) / off (±5 V) | off |
| 8.6 | Delay pattern change | on/off | on [SM p.38] |
| 8.7 | Load saved timing | on/off | on |

## 3. Patch bay

- **Layout**
  - 32 jacks: 18 inputs and 14 outputs [SM p.8][SM p.23][SM p.71].
  - Outputs have reversed legends and gate inputs are circled [SM p.47].
  - The grid is 8 × 4 [SM p.10] (controls.json `pos`).
- **Cables**: an output can feed several inputs; only one output should go into one input [SM p.47].
- **Gates**: 0 V off, +5 V on [SM p.47].

| Jack | Dir | Range | Normal / function | Source |
|---|---|---|---|---|
| EXT. AUDIO | in | 10 V p-p, unity gain | normal: NOISE (MIX's clockwise side); a cable replaces it | [SM p.48][SM p.11] |
| MIX CV | in | −5..+5 V | summed with MIX; ±5 V at centre spans the crossfade | [SM p.48] |
| VCA CV | in | 0..+8 V (EG mode), ±5 V (ON mode) | summed with the ON/EG signal | [SM p.48] |
| VCA | out | ±5 V typical | after VOLUME | [SM p.48] |
| NOISE | out | ±5 V typical | white noise | [SM p.49] |
| VCF CUTOFF | in | −5..+5 V | summed with CUTOFF and VCF mod; ±5 V at centre spans 20 Hz–20 kHz | [SM p.49] |
| VCF RES | in | −5..+5 V | summed with RESONANCE; ±5 V at centre spans min–max | [SM p.49] |
| VCF | out | about ±5 V max | ladder output through an output stage that bends above 4.5 V toward 5.5 V (§5 row 44) | [SM p.49] |
| VCO 1V/OCT | in | −5..+5 V | exponential, summed with FREQUENCY, KB CV and VCO mod; 8 Hz–8 kHz | [SM p.49] |
| VCO LIN FM | in | −5..+5 V | linear FM | [SM p.50] |
| VCO SAW | out | ±5 V | | [SM p.50] |
| VCO PULSE | out | ±5 V | | [SM p.50] |
| VCO MOD | in | (not stated) | normal: EG, at the up position of VCO MOD SOURCE; a cable replaces it | [SM p.50][SM p.13] |
| LFO RATE | in | −5..+5 V | summed with RATE; ±5 V at centre spans about 0.18–190 Hz; max about 600 Hz | [SM p.50] |
| LFO TRI | out | ±5 V | | [SM p.51] |
| LFO SQ | out | ±5 V | | [SM p.51] |
| MIX 1 | in | −5..+5 V, DC | normal: 0 V; VC MIX counter-clockwise side | [SM p.51][SM p.22] |
| MIX 2 | in | −5..+5 V, DC | normal: +5 V nominal; VC MIX clockwise side | [SM p.51][SM p.22] |
| VC MIX CTRL | in | −5..+5 V | summed with VC MIX; ±5 V at centre crossfades fully | [SM p.51] |
| VC MIX | out | ±5 V | DC-coupled blend; unpatched it is a 0..+5 V source set by the knob; not wired to the voice | [SM p.52][SM p.22] |
| MULT | in | (not stated) | buffered; a splitter, not a mixer | [SM p.52] |
| MULT 1 | out | = MULT in | | [SM p.52] |
| MULT 2 | out | = MULT in | | [SM p.52] |
| ASSIGN | out | 0..+5 V (clocks, triggers, accent) or ±5 V (CVs) | source from setup page 1 (below); default clock | [SM p.53][SM p.23] |
| GATE | in | 0..+5 V, 10 V tolerant | triggers the EG | [SM p.54] |
| EG | out | 0..+7.5 V | | [SM p.54] |
| KB | out | −5..+5 V | keyboard/sequencer/MIDI pitch, after glide and pitch bend; also drives the VCO internally | [SM p.54] |
| GATE | out | +5 V | keyboard/sequencer/MIDI gate; also drives the EG internally | [SM p.54] |
| TEMPO | in | −5..+5 V (or 0..+5 V by setup) | four modes (§3.1) | [SM p.56] |
| RUN/STOP | in | gate, min about +3.2 V, safe to +15 V | high runs from the current location, low stops; the last action of button or jack wins; a clock here steps like repeated RUN/STOP presses, internal clock not synchronised | [SM p.57] |
| RESET | in | gate, min about +3.2 V | high: back to step 1 and repeat it; on the fall, advance from step 1 | [SM p.57] |
| HOLD | in | gate, min about +3.2 V | high while running: repeat the current step at the tempo | [SM p.57] |

The manual names four normals: EXT. AUDIO ← noise, VCO MOD ← EG, MIX 1 ← 0 V and MIX 2 ← +5 V [SM p.11][SM p.50][SM p.51]. The other inputs are summing CV inputs or gates with nothing normalled.

### 3.1 TEMPO jack modes [SM p.56]
1. **Tempo CV**: summed with TEMPO; ±5 V at centre spans 20–300 BPM.
2. **Single Clock Advance** (default)
   - Each rising edge advances one step and suppresses the internal clock. The tempo LED turns green.
   - An edge must rise faster than 1 V/ms.
   - Ratchets follow a steady clock.
   - TEMPO is ignored. When the pulses stop, RUN/STOP or turning TEMPO restarts the internal clock.
3. **Analog Clock**
   - Follows a clock at the setup page 4 PPQN.
   - Overrides internal and MIDI clocks until it stops or is unplugged.
4. **Step Address CV**
   - The input range is divided evenly over the pattern's steps.
   - Crossing a boundary plays the new step.
   - A changing voltage overrides playback. RUN/STOP restores normal playback until the voltage changes again.
- Details the manual leaves open (thresholds, the 0..+5 V mapping, when a clock has stopped) are UNVERIFIED (§5 row 38).

### 3.2 ASSIGN sources [SM p.53][SM p.60]
1. **Accent**: 0..+5 V filtered pulse on accented steps.
2. **Clock** (default): 0..+5 V, one pulse per step at the internal tempo.
3. **Clock/2**.
4. **Clock/4**.
5. **Step ramp**: −5..+5 V, rising over the pattern's steps, reset at step 1.
6. **Step saw**: falling, reset to maximum at step 1.
7. **Step triangle**: alternately rising and falling, one pattern run each.
8. **Step random**: a random voltage −5..+5 V per step while running.
9. **Step 1 trigger**: 0..+5 V pulse on step 1.
10. **MIDI velocity** (−5..+5 V for 0–127).
11. **MIDI channel pressure**.
12. **MIDI pitch bend**.
13. **MIDI CC 1**.
14. **MIDI CC 2**.
15. **MIDI CC 4**.
16. **MIDI CC 7**.

MIDI-derived CVs are ±5 V [SS]. Pulse widths, the clock's relation to the clock output PPQN setting, and the accent pulse's shape are UNVERIFIED.

## 4. MIDI, and what is outside the model

### 4.1 MIDI in [SM p.22][SM p.57][SM p.58]
- **Port**: 5-pin DIN input only. There is no MIDI out or thru [SS].
- **Channel**: 1–16, default 1.
- **Notes**
  - Note on/off on the channel becomes the KB CV (1 V/oct) and a gate for the note's duration.
  - Note 0 = −5 V, note 120 = +5 V. Notes 121–127 give the same as 109–115.
  - With the sequencer running, notes transpose the pattern (KB and STEP modes).
  - While recording or step-editing, notes enter the edited step's note. Velocity ≥ 96 sets accent, < 96 clears it.
- **Velocity**: goes to ASSIGN (setup), not to the voice.
- **Pitch bend**
  - Added to the KB CV, default ±1 octave.
  - The depth is set by RPN 0 (CC101 0, CC100 0, CC6 0–12 semitones).
- **CC**:
  - 5 portamento time;
  - 65 portamento on/off;
  - 64 sustain;
  - 1, 2, 4 and 7 go to ASSIGN.
- **Program change**: 1–64 selects the pattern location; 71–86 selects the ASSIGN mode.
- **Channel aftertouch**: to ASSIGN.
- **Real time**
  - Clock: TEMPO becomes a divider.
  - START runs the pattern from step 1.
  - STOP stops on the last active step.
  - CONTINUE starts on the next active step.

What CC 64 does to the voice and how CC 5 maps to a glide time are UNVERIFIED.

### 4.2 Outside the model
- **Hardware**: power (12 V DC; 230 mA from +12 V in a rack), the 60 HP case and the rear-panel jack format [SM p.9][SM p.64][SM p.71].
- **Calibration**: the trimmers are not modelled. Skillet is calibrated as the manual's targets [SM p.62][SM p.63].
- **Audio output**:
  - The original's output is a ¼" jack carrying the VCA signal [SM p.9][SM p.48]. Its level in volts is that of the VCA jack (±5 V typical).
  - Skillet's full-scale mapping is UNVERIFIED (§5).
- **Firmware updates over MIDI** [SM p.22]: not modelled.
- **MIDI out**: none on the original [SS]. Skillet may add one as an extended feature (PLAN S5.6).

## 5. UNVERIFIED list

Every unknown, with the value Skillet will use and where it is settled. Each row was checked against the manual [SM] and the review [SS]; none is stated there as a number or a law. Rows 1–20 are settled in D-083 (S1.2) and rows 21–34 in D-084 (S1.3); the values are ours until a measurement replaces them.

| # | Item | Provisional value | Settled in |
|---|---|---|---|
| 1 | FREQUENCY span ("slightly more than ±1 octave") | ±1.1 octave, linear in volts | D-083 |
| 2 | VCO lowest frequency; saw direction | floor 1 Hz; ceiling 16 kHz (the maximum of [SS]); rising ramp | D-083 |
| 3 | LIN FM depth; through-zero or not | Δf = f0 × v / 5 V (100 % at +5 V); not through-zero, frequency clamped at 0 | D-083 |
| 4 | VCO MOD AMOUNT depth and taper, to frequency | full = 1 oct/V of the source (LFO ±5 oct, EG up to +7.5 oct); squared taper for fine vibrato low on the knob | D-083 |
| 5 | VCO MOD AMOUNT depth to pulse width; PULSE WIDTH law | full = ±50 % duty per 5 V (reaches 0 %/100 %); knob linear 2–98 % | D-083 |
| 6 | LFO rate law | exponential: knob 0.1–350 Hz (centre 5.9 Hz), jack 1 oct/V (±5 V at centre gives 0.18–190 Hz, which matches [SM p.50]), hard ceiling 600 Hz | D-083 |
| 7 | LFO wave phase relation | square high while the triangle rises; free running, no reset | D-083 |
| 8 | Noise level | 1.7 V RMS (±5 V peaks at about 3σ) | D-083 |
| 9 | MIX crossfade law; AC coupling corner | linear crossfade of the two levels; 5 Hz one-pole high-pass | D-083 |
| 10 | CUTOFF knob law; cutoff jack volts per octave | exponential 20 Hz–20 kHz; 1.0 oct/V at the jack ([SM p.49] spans 10 octaves over 10 V; [SS] says it does not track exactly) | D-083 |
| 11 | Resonance law; RES jack depth | Kettle's ladder law: LP self-oscillation from 0.8 of the travel (3 o'clock), k 4.4 at full; jack 0.1 of the travel per volt; LP bass loss (1 + 0.5 k) / (1 + k), −4.4 dB at the onset (UNVERIFIED) | D-083, D-199 |
| 12 | HP output of the ladder; HP with resonance | 4-pole binomial tap mix taken against the input before the feedback subtraction: u − 4y1 + 6y2 − 4y3 + y4. At k = 0 it is a true 24 dB/oct HP; with k > 0 the bass returns as k/(1+k) and a peak forms at the cutoff (the peaking response of [SS]); same feedback law as LP | D-083, confirmed in S2.1 |
| 13 | Ladder drive and filter-input saturation | tanh scale 10 V (Kettle's ladder); the mixer's ±5 V full scale | D-083 |
| 14 | VCF MOD AMOUNT depth | full = 1 oct/V of the source (EG +7.5 oct, LFO ±5 oct), linear knob | D-083 |
| 15 | EG knob tapers | exponential between the nominal ends of [SS]: attack 1.25 ms–3 s, decay 1.25 ms–7 s | D-083 |
| 16 | EG curves, time definitions, retrigger | RC: attack toward 1.3 × peak, cut at peak (7.5 V); decay toward 0, time to −40 dB; a retrigger starts from the current level | D-083 |
| 17 | VCA law and control scaling | linear in volts; gain 1 at +7.5 V (EG peak; ON mode is an internal +7.5 V); VCA CV adds 1/7.5 per volt; clamp 0..1.1 | D-083 |
| 18 | VOLUME taper; output level in full scale | audio taper (−40 dB at 10 % travel); 0.08 full scale per volt at the VCA jack (D-103; D-091 had 0.06, D-083 Kettle's 0.1), soft limit above 0.9 | D-083, D-091, D-103 |
| 19 | Glide law and range | RC lag on the KB CV, constant time; knob exponential 1 ms–3 s, 0 = off | D-083 |
| 20 | Accent amount and shape | +1 V on the cutoff (1 octave) and VCA gain × 1.4 (+3 dB), as a 0..1 pulse over the step's gate through a 2 ms one-pole | D-083 |
| 21 | VC MIX law; MIX 2 normal | linear DC crossfade; jack 0.1 of the travel per volt; MIX 2 normal exactly +5.0 V | D-084 |
| 22 | GATE input threshold; how it combines with the internal gate | rising 2.5 V, falling 1.5 V; OR with the keyboard/sequencer/MIDI gate | D-084 |
| 23 | TEMPO jack threshold in the clock modes | 3.2 V (as RUN/STOP, RESET, HOLD [SM p.57]) plus the 1 V/ms slope rule | D-084 |
| 24 | TEMPO knob law; what a BPM counts | exponential 20–300 BPM; BPM counts quarter notes, the step lasts the clock division | D-084 |
| 25 | Clock division of an initialized pattern | 1/16 straight | D-084 |
| 26 | Swing scale (p.20's 50 % centre vs p.29's ±100 %) | on-beat share = 0.5 + 0.5 a, a ∈ [−1, 1] shown as −100..+100 %; p.21's "66 %" is a = +0.32 | D-084 |
| 27 | End step of an initialized pattern; does recording extend it | 1 step (p.33–34 reading); step-write past the end moves the end to the written step | D-084 |
| 28 | Gate of ratchet sub-notes | each sub-note gets the step's gate fraction of its sub-step; a tie applies to the last sub-note only | D-084 |
| 29 | Playback order: stored per pattern or global; pendulum end points; random | global (not stored); pendulum does not repeat the end steps; random picks uniformly from the steps up to the end, seeded | D-084 |
| 30 | ASSIGN clock and trigger pulses; relation to clock output PPQN | CLOCK pulses at the clock-output PPQN (default 4 per quarter); /2, /4 divide it; pulses 5 ms at +5 V (at most half the pulse period), the first with the first step; with clock output swing on, pulses on step boundaries come with the swung steps, off they run straight; accent pulse as row 20 scaled to 5 V, from accented pattern steps only (not the live accent) | D-084, D-104 |
| 31 | Step random distribution | uniform −5..+5 V, seeded | D-084 |
| 32 | MIDI transpose reference note | note 48 (−1 V, octave 4 low C, [SM p.30]) is no transposition | D-084 |
| 33 | Live-play note priority and release | last-note priority; on release, return to the latest still-held note (legato per SUSTAIN) | D-084 |
| 34 | CC 64 and CC 5 | CC 64 ≥ 64 holds the gate (sustain pedal); CC 5 sets the glide time on the knob's law until GLIDE moves | D-084 |
| 35 | Keyboard octave numbering and power-up octave | octaves 1–8, low C of octave n = (n − 5) V; power-up octave 4 | D-087 |
| 36 | Ranges of the jacks the manual gives none for (VCO MOD in, MULT) | VCO MOD in −5..+8 V (it carries the EG's 0..+7.5 V when normalled); MULT passes its input unchanged, shown as ±10 V | D-090 |
| 37 | TEMPO as a divider on an external clock: which knob positions give which straight value; following MIDI clock between ticks | knob 0–10 over the 8 straight values, 2/1 at the left to 1/64 at the right (clockwise is faster, as for TEMPO); between ticks the step clock runs at the measured tick period and waits at the next tick's place; START plays step 1 on the next tick, CONTINUE the next step on the next tick | D-094 |
| 38 | TEMPO jack details the manual leaves open | falling threshold 2.2 V (rising 3.2 V); the 0..+5 V range spans what ±5 V spans (CV: 2.5 V is the knob's own tempo); an analog clock has stopped after 0.5 s or two periods without a pulse, then the other clocks take over; the first pulse while running moves to the next step, and until the second pulse gives a period the step's gate and ratchets wait for the next pulse; a step address's first level only sets the reference, a new address plays its step (gate and ratchets at TEMPO) and waits; MIDI clock does not take over from a jack clock whose pulses still come | D-095 |
| 39 | Transport details the manual leaves open | a key's transposition applies from the next step (the sounding step keeps its note) and stays after release until another key; RESET while stopped makes the next start play step 1; live mute silences steps as rests do (a tie ends); a delayed pattern change waits for one pass of the playback order (the pendulum's pass goes up and back; random counts the pattern's length); without delay the new pattern starts at its first step at once; a change still waiting when the sequencer stops takes effect then (S3.12) | D-096 |
| 40 | KB-mode editing details | a step written by step-write is new (no accent, rest, glide, ratchet 1) and takes the previous step's gate length as set before a legato tie; the upper row's black keys from the left are pages 1–8, 9–16, 17–24, 25–32 and SET END (C#, D#, F#, G#, A#); a lone arrow moves the octave on release (so KB + STEP combinations do not); a selected step's note sounds while SHIFT + step is held; SHIFT + REC enters recording on a release within one second (D-099) | D-097 |
| 41 | STEP-mode details | KB rotates left (step 2 becomes step 1), STEP right, over the playing steps; while a step is edited the step and page buttons are the 13 keys and the arrows the octave (as in the tutorial [SM p.34]), otherwise steps toggle, pages select and the arrows rotate; the shown page follows the step playing until a page is selected; changing mode ends editing | D-098 |
| 42 | Pattern memory panel details | SHIFT + RUN/STOP released within a second records (KB mode), held a second opens the save function (recording ends; a running sequencer keeps running); pattern and bank arrows stop at 1 and 8; in the save function the step buttons need SHIFT (pattern) or BANK (bank); auto save writes the active pattern to its location when another is selected; write protect saves nothing; restore and initialize also reset the timing controls to the pattern's | D-099 |
| 43 | MIDI details the manual leaves open | CC 65 < 64 turns glide off (keys and glide steps) whatever the knob, ≥ 64 on (default on); notes from the host count as MIDI (velocity sets an edited step's accent; panel keys never do); program changes 65–70 and 87–128 do nothing; ASSIGN's MIDI values are 0..127 → −5..+5 V (pitch bend ±5 V), −5 V before the first message; the MIDI LED lights 30 ms per message | D-100 |
| 44 | How the VCF output reaches its "approximately ±5 V" maximum [SM p.49] | UNVERIFIED shape: linear to 4.5 V, then a tanh bend toward 5.5 V, before the VCF jack and the VCA; the input-tapped HP (10–14 V in the ladder) is held there, the LP (≤ 4.4 V) passes unchanged | D-103 |
| 45 | ASSIGN step sources and the ASSIGN mode's owner | UNVERIFIED: step ramp −5 V at step 1 to +5 V at the end step by step number (rests count), saw the reverse, triangle alternate runs ramp then saw; a step-1 trigger is a 5 ms pulse; program changes 71–86 set the mode until the setup sheet's ASSIGN value itself changes; Accent Out CV Only turns the voice's accent off only while ASSIGN is on Accent | D-104 |
| 46 | Loop gain of VCF → EXT. AUDIO in HP mode (the self-oscillating recipe of [SM p.13]) | UNVERIFIED: the model's unity EXT. AUDIO path and 24 dB/oct binomial HP give a loop gain ≤ 1, so the recipe neither resonates nor self-oscillates (VCF rms falls 0.80 → 0.25 V from MIX 0 to 9, 0.0002 V at 10). The hardware needs about 4× loop gain through an inverting path, or a HP that is not a clean 4-pole, and no source says which | D-106 |
| 47 | The lights' details the manual leaves open | UNVERIFIED: KB mode shows the octave as one red OCTAVE / LOCATION light, STEP mode and step editing the page in green with lights 5–8 for the edited step's glide, ratchet > 1, accent and rest; gate length (red), ratchet (yellow) and clock division (green) show as bars for 1 s after a change; step lights: while editing, the page's steps up to the end lit and the edited one blinking; STEP mode, steps that are on lit and the playing one blinking; otherwise the playing step while running, none when stopped; tempo light lit 50 ms from each step, red internal, green external, solid yellow while recording or editing, off when stopped | D-107 |
