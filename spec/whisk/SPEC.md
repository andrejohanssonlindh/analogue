# SPEC — Whisk (parallel generative analog synthesizer: two VCOs, wavefolder and filter in parallel, two generative bit sequencers)

Facts for the emulation, each citing spec/whisk/sources.md. [WM p.N] is the original's
owner's manual, N the PDF page (the printed folio is the same number). Unknowns are
UNVERIFIED and listed in §5 with the provisional value Whisk uses; each is settled by a
DECISIONS entry written in phase W1. Panel controls and jacks are in
spec/whisk/controls.json (the single source of truth). "The original" is as in
docs/instruments/whisk/PLAN.md.

## 1. Voice

Signal flow [WM p.10, pp.58–59]: VCO, MOD VCO, their ring modulation and a noise source go
into a saturating MIXER. The mixer output feeds two paths, the wavefolder (VCW) and the
filter (VCF). Each path has its own VCA, both driven by EG2. BLEND crossfades the two VCA
outputs. VOLUME sets the level at the audio output and the VCA jack.

- **VCO (sine).**
  - Sine wave, ~20 Hz to ~5 kHz over the FREQUENCY knob [WM p.25]; scale printed 20Hz / 5kHz [WM p.12]. The knob law between the ends is UNVERIFIED (§5).
  - Pitch sums: FREQUENCY knob, VCO 1V/OCT jack, SEQ1 AMT × SEQ1 CV, EG1 AMT × EG1 [WM p.58]. The 1V/OCT jack is calibrated 1 V/oct, −5..+5 V [WM p.39].
  - EG1 AMT is bipolar, positive above 12 o'clock [WM p.25]. Depth UNVERIFIED.
  - SEQ1 AMT: fully clockwise (printed QTZ) the VCO follows the quantized SEQ1 sequence [WM p.25]. So full travel is unity at 1 V/oct; the law below full is UNVERIFIED.
  - Thru-zero FM from the MOD VCO, MOD→VCO FM AMT. The VCO keeps its tonal centre at any FM depth [WM p.19, p.26]. There is no FM jack. The MOD VCO feeds the FM input internally [WS][WM p.58]. Depth UNVERIFIED.
- **MOD VCO (triangle).**
  - Triangle wave, from low frequencies (printed LO) to ~1.3 kHz [WM p.12, p.26]. Its range is much lower and wider than the VCO's [WM p.17]: from audio down to slow LFO rates [WR]. The low end is UNVERIFIED.
  - Pitch sums: FREQUENCY knob, M VCO 1V/OCT jack (calibrated 1 V/oct, −5..+5 V [WM p.40]), SEQ2 AMT × SEQ2 CV, EG1 AMT × EG1 [WM p.26, p.58].
  - M VCO SYNC resets the MOD VCO while the gate is high. Input 0..+5 V [WM p.39]. The reset phase is UNVERIFIED.
  - M VCO output: −5..+5 V [WM p.40].
- **Ring modulator.**
  - Produces the sum and difference tones of the VCO and MOD VCO [WM p.19, p.27].
  - Feeds the mixer (RING MOD LVL). It is also normalled to U MIX 1 [WM p.42, p.59].
  - The circuit and its level are UNVERIFIED.
- **Noise.**
  - A variable-tone noise generator. NOISE TONE emphasizes low frequencies counterclockwise and high frequencies clockwise [WM p.19, p.28].
  - NOISE output: −5..+5 V [WM p.40].
  - The tone law (spectral slopes at the ends) is UNVERIFIED.
- **Mixer.**
  - Four channels: VCO LVL, RING MOD LVL, MOD VCO LVL, NOISE LVL [WM pp.27–28].
  - Each channel overdrives above 12 o'clock [WM p.19, pp.27–28]. A sine at 12 o'clock stays clean and undistorted [WM p.20]. The mixer clips rather than folds [WM p.29].
  - The knobs sit at unity at 12 o'clock; turning them up adds waveform-flattening saturation [WS].
  - MIXER output: −5..+5 V [WM p.41].
  - The gain at full and the saturation curve are UNVERIFIED. So is where the clipping sits (per channel or at the sum).
- **Wavefolder (VCW).** A diode-transistor hybrid voltage-controlled wavefolder [WM p.8, p.28].
  - Most diode folders have hard audible breakpoints where folding begins. This one smooths or removes them, for continuous folding [WM p.28].
  - VCW FOLD runs from a clean signal fully left to maximum folding fully right [WM p.29]. Positive fold CV increases the folding [WM p.41].
  - Fold CV sums: the FOLD knob, EG1/CV AMT × (FOLD jack, normalled to EG1), SEQ1 AMT × SEQ1 CV (after CV RANGE and the quantizer), and BIAS [WM p.30, p.41, p.59].
  - EG1/CV AMT is bipolar. It attenuverts a CV patched into FOLD [WM p.29].
  - VCW BIAS adds a DC offset in the folder, negative below and positive above 12 o'clock. At 12 o'clock the input is centred on 0 V and folds symmetrically. Off centre it folds asymmetrically, which changes the even/odd harmonic balance [WM p.21, p.29, p.30]. The manual's figure shows a sine shifted by ±1 V [WM p.21]; the full BIAS range is UNVERIFIED.
  - Fold gain range, number of folds at maximum and the transfer curve are UNVERIFIED.
- **Filter (VCF).** A 2-pole state-variable filter [WM p.9, p.22, p.30]; 12 dB/oct [WS].
  - VCF CUTOFF runs ~20 Hz to ~20 kHz [WM p.31]; scale printed 20Hz / 20kHz [WM p.12].
  - FILTER MODE crossfades lowpass (fully left) to bandpass (fully right), mixing the two in between [WM p.23, p.31].
  - RESONANCE runs from none to near self-oscillation [WM p.31]. So the filter does not self-oscillate at maximum. One review found the resonance "possibly too restrained" [WS].
  - In LP, raising RESONANCE does not attenuate low frequencies [WM p.22, p.31]. Brightness does not drop as resonance rises [WS].
  - Cutoff CV sums: the CUTOFF knob, EG1/CV AMT × (CUTOFF jack, normalled to EG1), SEQ2 AMT × SEQ2 CV (after CV RANGE and the quantizer) [WM p.31, p.42, p.59]. Positive CV raises the cutoff [WM p.42].
  - The cutoff CV scale, the maximum Q, the band-pass gain and any nonlinearity are UNVERIFIED.
- **ORDER** [WM p.10, p.24, p.33, p.59]:
  - PARALLEL: the VCW and the VCF both take the MIXER.
  - VCW→VCF: the VCW takes the MIXER and the VCF takes the VCW output. BLEND then goes from the folded signal to the folded-and-filtered signal.
  - VCF→VCW: the VCF takes the MIXER and the VCW takes the VCF output. BLEND then goes from the filtered-and-folded signal to the filtered signal.
  - The ORDER switch selects the normals of the VCW IN and VCF IN jacks [WM p.59].
- **VCAs.**
  - One per path. Each is controlled by EG2 through the VCW VCA CV and VCF VCA CV jacks (normalled to EG2), 0..+8 V [WM p.24, p.41, p.42].
  - The response (linear or exponential) and the gain at +8 V are UNVERIFIED.
- **BLEND.** A voltage-controlled crossfader between the VCW VCA output (fully left) and the VCF VCA output (fully right) [WM p.12, p.32]. The BLEND jack sums with the knob, −5..+5 V [WM p.40]. The crossfade law and the CV scale are UNVERIFIED.
- **VOLUME.** Sets the level at the 1/4" audio output and at the VCA jack [WM p.32]. The VCA jack is Eurorack level, −5..+5 V (10 Vpp) [WM p.40].
- **Utility mixer (U MIX).**
  - U MIX 1 (normalled to the ring modulator) is set by U MIX 1 LVL. U MIX 2 is added at unity gain [WM p.32, p.43].
  - Both inputs are DC-coupled, −5..+5 V [WM pp.42–43].
  - The U MIX 1 LVL law and its gain at full are UNVERIFIED.
- **Envelopes.**
  - EG1 and EG2 are decay-only, with no attack. Decay runs from around 10 ms to more than 5 s [WM p.34][WS].
  - EG1 goes to the bipolar amounts at VCO, MOD VCO, VCW FOLD and VCF CUTOFF. EG2 drives both VCAs [WM p.34].
  - Outputs: 0..+8 V [WM pp.41–42].
  - The curve, the end values of the knob and the retrigger behaviour are UNVERIFIED.
- **Triggers into the envelopes** [WM p.18, p.34, p.45, p.58]:
  - EG TRIG MIX blends the SEQ1 and SEQ2 trigger streams. Fully counterclockwise, SEQ1 triggers at 100 % velocity and SEQ2 is suppressed; fully clockwise, the reverse. At 12 o'clock both streams have equal velocity.
  - Between the ends, one stream triggers at a higher velocity than the other [WM p.18][WR]. A review reports both at 50 % in the middle, with simultaneous triggers giving a full-height envelope [WS]. The exact law is UNVERIFIED.
  - The TRIGGER button sums with the trigger mix. The result is normalled to the TRIGGER jack, which feeds EG1 and, through the EG2 TRIG normal, EG2 [WM p.58].
  - Whether a cable into TRIGGER replaces the normalled sum (the drawing) or adds to it (as the p.50 patch sheet's EG2 → TRIGGER needs) is UNVERIFIED (§5 row 46, D-143).
  - A rising edge at TRIGGER triggers both envelopes. If EG2 TRIG is patched, TRIGGER triggers EG1 only [WM p.45]. A rising edge at EG2 TRIG triggers EG2 [WM p.43].
  - How velocity scales an envelope (peak only, or the decay too), and the velocity of a jack trigger, are UNVERIFIED.

## 2. Sequencers

- **Structure** [WM p.11, p.60]:
  - Two 8-step generative digital sequencers, SEQ1 and SEQ2. Each step is a bit, on (red LED) or off.
  - A bit flipped on gets a new random voltage between −5 V and +5 V, stored at that bit [WM p.11, p.15, p.36].
  - The play head (green LED) runs through the bits and loops. A trigger is output when the current bit is on [WM p.11].
- **Signal flow per sequencer** [WM p.58]:
  - The new bit written is the last bit XOR (BIT FLIP button OR BIT FLIP jack OR CORRUPT's random flip).
  - A random number generator feeds CORRUPT.
  - The stored values go through CV RANGE, then the quantizer, to SEQn CV.
- **Write head.**
  - It travels with the play head and is shown by a red LED flashing with the clock [WM p.11]. By default it is at the play head [WM p.11].
  - BIT SHIFT + ADVANCE moves it one bit ahead of the play head; BIT SHIFT + ADVANCE + RESET returns it [WM p.37].
- **BIT FLIP.**
  - Flips the bit at the write head [WM p.35]. Pressed while stopped, it flips the current bit at once [WM p.13].
  - Holding it while running flips every bit it passes, off to on (each with a new voltage) and on to off [WM p.15]. Flipping a bit off and on again gives it a new voltage; the other bits keep theirs [WM p.15].
  - The BIT FLIP 1/2 jacks flip the bit at the write head while the input is high, 0..+10 V [WM pp.43–44]. When a high input is sampled (per clock or continuously) is UNVERIFIED.
- **LENGTH.** Each press shortens the sequence by one bit; after 1 it returns to 8. The LEDs show the length in green [WM p.15, p.35]. LENGTH + RESET sets it to 8 [WM p.15, p.37].
- **BIT SHIFT.**
  - Rotates the sequence one bit to the right, bit 8 (or the last bit within LENGTH) wrapping to bit 1. Only the bits inside LENGTH move [WM p.15, p.35].
  - BIT SHIFT + RESET rotates the bits back to their original positions [WM p.15, p.37].
- **CORRUPT** [WM p.11, p.16, p.36]:
  - CORRUPT acts at the write head as it passes. Fully counterclockwise nothing changes and the sequence loops.
  - From counterclockwise to 12 o'clock, the probability that the voltage of an on bit changes to a new random value rises from ~0 to ~25 %. No bits flip.
  - From 12 o'clock to fully clockwise, the voltage-change probability rises from ~25 % to ~50 %. The bit-flip probability rises from 0 to ~50 %. At maximum, a note and its bit are as likely to change as to stay.
  - Reviews confirm the shape [WS][WR]. The curve between these points is UNVERIFIED.
- **Transport.**
  - RUN/STOP starts and stops both sequencers. They do not reset when stopped or started [WM p.34].
  - RESET sends both play heads to bit 1 and keeps the write-head offset [WM p.36]. The RESET jack does the same on a rising edge, 0..+10 V [WM p.45].
  - ADVANCE moves the play and write heads of both sequencers one bit ahead. It is disabled while running [WM p.36].
  - TRIGGER fires EG1 and EG2 [WM p.34].
- **Clock.**
  - TEMPO sets the internal clock for both sequencers [WM p.35]. Its range is not stated (UNVERIFIED).
  - CLOCK 1 is normalled to the internal clock, or to the MIDI clock when present. CLOCK 2 is normalled to the CLOCK 1 jack. Both are 0..+10 V [WM pp.43–44].
  - So each sequencer can run on its own clock [WM p.18][WS].
  - The CLOCK output carries the internal clock, or the MIDI clock if present, 0..+5 V [WM p.45]. Its pulse width is UNVERIFIED.
- **Outputs.**
  - SEQn CV is the voltage stored at the play-head bit, scaled by SEQn CV RANGE and quantized, −5..+5 V [WM p.44].
  - SEQn TRIG gives a trigger when the play head moves to an on bit, 0..+5 V [WM pp.44–45].
  - The trigger width is UNVERIFIED. So is the CV on an off bit (held from the last on bit, or the stored value).
- **CV RANGE.**
  - Attenuates the stored values before the quantizer [WM p.11, p.36].
  - Fully counterclockwise, the sequence has no effect on pitch [WM p.14]. Use this to tune the root with the VCO FREQUENCY; raising CV RANGE spreads the notes both ways around that root [WM p.15].
  - About 9 o'clock gives an octave or so; fully clockwise the full 10 octaves [WM p.14]. That makes the taper non-linear. The law is UNVERIFIED.
- **Quantizer.**
  - 16 modes: 1 Unquantized, 2 Chromatic, 3 Major, 4 Pentatonic, 5 Melodic Minor, 6 Harmonic Minor, 7 Diminished 6th, 8 Whole Tone, 9 Hirajoshi Pentatonic, 10 7 Sus 4 (1 4 5 b7), 11 Major 7th (1 3 5 7), 12 Major 13th (1 3 5 6 7 9), 13 Minor 7th (1 b3 5 b7), 14 Minor 11th (1 b3 4 5 b7 9), 15 Hang Drum Tuning, 16 Quads Tuning (minor 3rds) [WM p.38].
  - Each value maps to the closest note of the scale [WM p.16]. A new unit ships in mode 3, Major [WM p.16].
  - One quantizer serves both sequencers. BIT SHIFT 1 + BIT FLIP 1 steps the mode up, BIT SHIFT 1 + LENGTH 1 steps it down. The 16 LEDs light green and a red LED shows the mode [WM p.16, p.37].
  - The note sets of modes 7, 9, 15 and 16, and the tie-breaking, are UNVERIFIED.
- **Chain.**
  - CHAIN SEQ links SEQ1 and SEQ2 into one sequence of up to 16 steps. The two play heads start in phase over the 16 steps [WM p.18, p.35].
  - Each sequencer keeps its own clock input and CV RANGE. That makes two 16-step sequencers sharing steps [WM p.18].
  - While chained, BIT SHIFT 1 rotates all 16 bits, and BIT SHIFT 2 moves the SEQ2 play head (an offset). BIT SHIFT 2 + RESET snaps SEQ2's play head to SEQ1's [WM p.35, p.37].
  - The chained length when LENGTH is below 8 is UNVERIFIED.
- **BUFFER** (one memory, both sequencers) [WM p.17, p.35, p.37]:
  - Hold 1 s to save the bit states, quantization mode, write-head offsets, lengths and CHAIN SEQ status. All LEDs flash green.
  - A short press reloads the saved sequence.
  - BUFFER + RESET held 1 s clears the bit states, quantization mode and write-head offsets [WM p.13, p.37].
  - Whether the stored voltages are saved too is UNVERIFIED. The text implies it: a reload "instantly" restores the pattern [WM p.17]. So is the mode after a clear.
  - The original ships with its sequencers pre-populated [WM p.13]. The content is unknown; Whisk's factory programs define their own.
- **Randomness.**
  - The original is driven by chance operations; reproducing a pattern from one unit to the next is impossible [WM p.12].
  - Whisk draws every random value from seeded streams, so a render is reproducible from its seed and events (PLAN §2 browser translations). The distribution of the random voltages (uniform? DAC resolution?) is UNVERIFIED.
- **Global settings** (boot combos; red = default) [WM p.37, p.46]:
  - RESET IN behaviour: reset to bit 1 (default), or reset and recall the buffer.
  - CV out polarity: bipolar ±5 V (default), or unipolar 0..+5 V. The unipolar mapping is UNVERIFIED.
  - MIDI channel: OMNI (default) or 1–16.
- **MIDI** [WM p.11, p.45, p.47]:
  - In through a 3.5 mm MIDI jack in the patch bay. It responds to clock, Note On, Start, Stop, Continue and Song Position 0.
  - **Clock.** 24 PPQN, through a MIDI clock division set to 1–16 by BIT SHIFT 2 + LENGTH 2 / BIT FLIP 2 [WM p.37, p.47]. Any MIDI clock switches the master clock to MIDI. With no MIDI message for 5 s it reverts to the internal clock. External clocks at CLOCK 1/2 override the MIDI clock [WM p.45, p.47]. The division table (steps per tick for 1–16) and the default are UNVERIFIED.
  - **Start** resets the sequencers and starts them if they are not running. **Stop** stops them if running. **Continue** starts them without reset. **Song Position** 0 resets; all other positions are ignored [WM p.47].
  - **Note On.** With the quantizer in any scale (not Unquantized), a note transposes the root of the SEQ1 and SEQ2 quantized CVs [WM p.47]. If the sequencers are not running, it also generates a trigger, so the synth plays like a keyboard [WM p.47]. The reference note (no transpose) and whether the transpose also applies to SEQ CV out are UNVERIFIED.
  - A review adds that incoming notes reach both oscillators through the sequencer when the SEQ AMT knobs are at QTZ [WS].

## 3. Patch bay

32 points: 20 inputs (white on black) and 12 outputs (black on white), 3.5 mm,
Eurorack-level [WM p.9, p.39, p.60]. The grid is 8 rows × 4 columns
(controls.json `pos`) [WM p.12]. A patched input replaces its normal [WM pp.41–43]. Inputs
without a normal sum with their panel control or have no effect unpatched.

| Jack | Dir | Range | Function | Normal | Source |
|---|---|---|---|---|---|
| VCO 1V/OCT | in | −5..+5 V | VCO pitch, calibrated 1 V/oct, sums with FREQUENCY | — | [WM p.39] |
| M VCO SYNC | in | 0..+5 V | resets the MOD VCO while high | — | [WM p.39] |
| M VCO 1V/OCT | in | −5..+5 V | MOD VCO pitch, calibrated 1 V/oct, sums with FREQUENCY | — | [WM p.40] |
| VCA | out | −5..+5 V (10 Vpp); per frame the band-limited peaks reach ±7.7 V (D-135, D-138) | the audio output at Eurorack level, after VOLUME | — | [WM p.40, p.32] |
| BLEND | in | −5..+5 V | sums with the BLEND knob | — | [WM p.40] |
| M VCO | out | −5..+5 V; band-limited sync edges overshoot to ±7.5 V in the model (D-135) | MOD VCO triangle | — | [WM p.40] |
| NOISE | out | −5..+5 V; 2.5 V RMS, peaks bent towards ±10 V in the model (D-137) | variable-tone noise | — | [WM p.40] |
| MIXER | out | −5..+5 V | mixer output | — | [WM p.41] |
| VCW IN | in | −5..+5 V | wavefolder audio input | MIXER (ORDER PARALLEL or VCW→VCF); VCF output (ORDER VCF→VCW) | [WM p.41, p.33, p.59] |
| FOLD | in | −5..+5 V | fold CV, through EG1/CV AMT, sums with VCW FOLD; positive folds more | EG1 | [WM p.41] |
| VCW VCA CV | in | 0..+8 V | VCW path VCA level | EG2 | [WM p.41] |
| EG1 | out | 0..+8 V | envelope 1 | — | [WM p.41] |
| VCF IN | in | −5..+5 V | filter audio input | MIXER (ORDER PARALLEL or VCF→VCW); VCW output (ORDER VCW→VCF) | [WM p.42, p.33, p.59] |
| CUTOFF | in | −5..+5 V | cutoff CV, through EG1/CV AMT, sums with VCF CUTOFF; positive raises | EG1 | [WM p.42] |
| VCF VCA CV | in | 0..+8 V | VCF path VCA level | EG2 | [WM p.42] |
| EG2 | out | 0..+8 V | envelope 2 | — | [WM p.42] |
| U MIX 1 (RING) | in | −5..+5 V, DC-coupled | utility mixer channel 1, level U MIX 1 LVL | ring modulator | [WM p.42] |
| U MIX 2 | in | −5..+5 V, DC-coupled | utility mixer channel 2, unity gain | — | [WM p.43] |
| U MIX 1+2 | out | −5..+5 V | U MIX 1 × level + U MIX 2 | — | [WM p.43] |
| EG2 TRIG | in | 0..+10 V | rising edge triggers EG2; patched, TRIGGER no longer reaches EG2 | the TRIGGER line | [WM p.43, p.45, p.58] |
| CLOCK 1 | in | 0..+10 V | SEQ1 clock | internal clock (TEMPO), or MIDI clock when present | [WM p.43] |
| BIT FLIP 1 | in | 0..+10 V | flips the SEQ1 bit at the write head while high | — | [WM p.43] |
| SEQ1 CV | out | −5..+5 V (0..+5 V unipolar setting) | SEQ1 play-head value after CV RANGE and quantizer | — | [WM p.44, p.46] |
| SEQ1 TRIG | out | 0..+5 V | trigger when the SEQ1 play head reaches an on bit | — | [WM p.44] |
| CLOCK 2 | in | 0..+10 V | SEQ2 clock | the CLOCK 1 jack | [WM p.44] |
| BIT FLIP 2 | in | 0..+10 V | flips the SEQ2 bit at the write head while high | — | [WM p.44] |
| SEQ2 CV | out | −5..+5 V (0..+5 V unipolar setting) | SEQ2 play-head value after CV RANGE and quantizer | — | [WM p.44, p.46] |
| SEQ2 TRIG | out | 0..+5 V | trigger when the SEQ2 play head reaches an on bit | — | [WM p.45] |
| MIDI | in | MIDI data | clock, Note On, Start/Stop/Continue, Song Position 0 | — | [WM p.45] |
| TRIGGER | in | 0..+10 V | rising edge triggers EG1 and EG2 (EG1 only when EG2 TRIG is patched) | TRIGGER button + EG TRIG MIX | [WM p.45, p.58] |
| RESET | in | 0..+10 V | rising edge resets the play heads to bit 1 (global option: and recalls the buffer) | — (sums with the RESET button) | [WM p.45, p.46, p.58] |
| CLOCK | out | 0..+5 V | the internal clock, or the MIDI clock if present | — | [WM p.45] |

The MIDI jack carries data, not a voltage. In Whisk it is drawn in the bay and takes no
cable; Web MIDI and the render events feed it (PLAN §2). Gate thresholds for the 0..+10 V
inputs are not stated (UNVERIFIED).

## 4. Outside the model

- Audio output: a 1/4" jack for an instrument cable or headphones, mono [WM p.6, p.60]. Its level in volts is not stated. Whisk's output scale is set in W1 (§5).
- Power (12 VDC, 1200 mA adapter; 290 mA from +12 V in a Eurorack case), size (60 HP, 18 mm depth) and weight [WM p.60]: not modelled.
- Warm-up drift: the oscillators need a few minutes to stabilize [WM p.6]. Whisk keeps the kit's slop setting off by default.
- The button combos and LED colours are a hardware interface [WM p.37]. Whisk shows them as explicit controls (PLAN §2).

## 5. UNVERIFIED list

Every unknown, with the value Whisk will use. None is stated in the manual [WM] or the
reviews [WS][WR]. Each row is settled, provisionally, by a DECISIONS entry: D-116 (voice,
W1.1) and D-117 (sequencer, clock and MIDI, W1.2).

| # | Item | Provisional value | Settled in |
|---|---|---|---|
| 1 | VCO FREQUENCY law | exponential, 20 Hz–5 kHz (7.97 oct), ~316 Hz at noon | D-116 |
| 2 | MOD VCO FREQUENCY low end and law | exponential, 0.05 Hz–1.3 kHz (14.7 oct) | D-116 |
| 3 | M VCO SYNC reset phase | triangle held at 0 V, rising, while the gate is high (threshold 2.5 V) | D-116 |
| 4 | EG1 AMT depths (VCO, MOD VCO) | ±1 V/V (±8 octaves at full EG1), linear attenuverter, 0 at noon | D-116 |
| 5 | SEQ AMT law below QTZ | linear 0..1 V/V; exactly 1 at full travel | D-116 |
| 6 | Thru-zero FM depth | thru-zero; peak deviation 0..5 × the carrier at full, linear knob | D-116 |
| 7 | Ring modulator | ideal product (a·b)/5 V, soft limit (knee 4.8 V, limit 5 V) | D-116 |
| 8 | Noise tone law | tilt from −6 dB/oct (CCW) through white (noon) to +3 dB/oct (CW), 2.5 V RMS | D-116 |
| 9 | Mixer gain and saturation | per-channel gain 0 / 1 / 4 at CCW / noon / CW (square law, 4·(k/10)²); soft limit per channel (knee 5 V, limit 6 V) and at the sum (knee 4.8 V, limit 5 V) | D-116 |
| 10 | Wavefolder transfer and fold range | sine folder A·sin(g·(x + bias)/A), A = 12 V, gain g = 32^(fold/10), a 5 V input reaching 13.3 rad at full; clean at FOLD 0; output soft-limited at 4.8 V towards 5 V | D-116, D-127 |
| 11 | BIAS range | ±2.5 V into the folder at the knob ends | D-116 |
| 12 | Fold CV scale (FOLD jack, EG1/CV AMT, SEQ1 AMT) | 1 V = 1 knob unit; attenuverter ±1 V/V | D-116 |
| 13 | VCF CUTOFF law and CV scale | exponential 20 Hz–20 kHz; CV 1 V/oct; EG1/CV AMT ±1 V/V | D-116 |
| 14 | VCF topology, maximum Q, nonlinearity | linear TPT state-variable, Q 0.5..12 (exponential knob), tanh on the integrator inputs at 5 V; no self-oscillation | D-116 |
| 15 | Band-pass gain and morph | BP normalized to unity peak; FILTER MODE a linear LP/BP crossfade | D-116 |
| 16 | VCA response | linear; 8 V = unity; 0 V = off | D-116 |
| 17 | BLEND law and CV scale | linear crossfade; ±5 V = full travel each way | D-116 |
| 18 | U MIX 1 LVL law | linear 0..1 | D-116 |
| 19 | Envelope curve, ends and retrigger | RC decay, zero attack, 10 ms–6 s (peak to 10 %) exponential knob; a trigger jumps to the peak from any level | D-116 |
| 20 | EG TRIG MIX law and velocity | linear crossfade v1 = 1−m, v2 = m, summed and limited to 1 [WS]; velocity scales the peak only; a jack/button trigger has velocity 1 | D-116 |
| 21 | Output level of the audio jack | 0.1 full scale per volt (as Kettle), DC-blocked at 5 Hz, soft limit above 0.9 | D-116 |
| 22 | Gate thresholds of the 0..+10 V inputs | high at ≥ 2.5 V, low at ≤ 1.0 V (Kettle's scheme) | D-117 |
| 23 | TEMPO range and law | exponential 0.5–40 steps/s (30–2400 steps/min) | D-117 |
| 24 | CLOCK and TRIG output widths | 5 ms pulses at +5 V, half a period above 100 Hz | D-117 |
| 25 | Random voltage distribution and resolution | uniform −5..+5 V, continuous (f32) | D-117 |
| 26 | CORRUPT law between the stated points | value-change p = 0.05·k below noon, 0.25 + 0.05·(k−5) above; flip p = 0 below noon, 0.1·(k−5) above (k = 0..10) | D-117 |
| 27 | Order of play-head read and write-head mutation within a clock | play head advances and reads first; the write head then flips/corrupts (heard on the next pass when the heads coincide) | D-117 |
| 28 | BIT FLIP sampling | a press flips at once; while the button is held or the jack is high, one flip per clock at the write head | D-117 |
| 29 | SEQ CV on an off bit | held at the last on bit's value | D-117 |
| 30 | CV RANGE law | gain t^1.5 (t = knob/10): 0 at CCW, ~0.09 (±0.45 V, ~1 octave) at 9 o'clock, 1 at CW | D-117 |
| 31 | Note sets of modes 7, 9, 15, 16; tie-breaking | Diminished 6th 0 2 4 5 7 8 9 11; Hirajoshi 0 2 3 7 8; Hang Drum 0 2 3 5 7 8 10 over a 5th-below root; Quads 0 3 6 9; ties round down | D-117 |
| 32 | Unipolar CV out mapping | v_out = (v + 5 V)/2 | D-117 |
| 33 | Chained length with LENGTH below 8 | chained sequence = SEQ1's length + SEQ2's length | D-117 |
| 34 | BUFFER contents and clear state | saves the voltages too; clear sets mode 1 (Unquantized), all bits off, offsets 0 | D-117 |
| 35 | MIDI clock division table and default | 16 entries of MIDI ticks per step: 96, 72, 48, 36, 32, 24, 18, 16, 12, 9, 8, 6, 4, 3, 2, 1; default 6 (16ths) | D-117 |
| 36 | MIDI Note On transpose reference | note 60 = no transpose; semitone shift added to the root before quantizing; SEQ CV outs carry it; ignored in mode 1 | D-117 |
| 37 | Internal clock while stopped; RUN's first step | the TEMPO clock and CLOCK out run only with RUN; the first clock comes with RUN | D-130 |
| 38 | Unipolar setting's scope | the SEQ CV jacks only; the SEQ AMT sums stay bipolar | D-130 |
| 39 | TRIGGER button with a TRIGGER cable | the button is part of the jack's normal, so a cable replaces it [WM p.58] | D-130 |
| 40 | BUFFER before the first save; play heads on recall | empty (a recall does nothing); a recall keeps the play heads | D-132 |
| 41 | What BUFFER + RESET clears | the playing sequence (bits, offsets, mode); the buffer's memory stays | D-132 |
| 42 | MIDI START before the first tick; transpose while stopped | START makes MIDI the master at once, the first tick the downbeat; a note's transpose is kept whether running or not | D-133 |
| 43 | U MIX 1+2 output saturation | soft limit as the mixer's sum: identity to 4.8 V, bent towards 5 V | D-135 |
| 44 | Noise source swing | soft limit: identity to 9 V, bent towards 10 V (inside ±12 V rails) | D-137 |
| 45 | VCF output stage swing | soft limit: identity to 4.8 V, bent towards 5 V (as the VCW stage) | D-138 |
| 46 | Cable into TRIGGER against the trigger mix and button | replaces them (the jack's normal, as drawn on the signal flow [WM p.58]); a patch sheet [WM p.50] patches EG2 → TRIGGER, which only starts if a cable adds to them | D-143 |
