# SPEC — rev 3 five-voice analog polysynth (emulation target)

Hardware facts for the emulation. Every claim cites its source; unknowns are marked
UNVERIFIED and point at the DECISIONS.md entry that settles the value we use.

## 1. Conventions

- **Citations.** `[S2 2-8]` = TM1000D.2 technical manual, manual page 2-8 (S1 and S2 are the
  same scan; PDF page = manual page order, see spec/sources.md). `[SD431]` = schematic sheet
  in that manual (SD431 voice 1 = PDF p.50, SD430 PCB 4 CV/aud out = p.48, SD334 W-MOD and
  master summers rev 3.0 = p.47, SD354 W-MOD and master summers rev 3.2 = p.108, SD333 CV
  DMUX = p.46, SD332 DAC/ADC/tune = p.45). `[S3 2-5]` =
  CM1000D operation manual (rev 3.3), manual page. `[S5 p3]` = CEM3340/3345 datasheet page.
  `[S10 p6]` = V3320 datasheet page (substitute for the missing CEM3320 sheet). `[D-0xx]` =
  DECISIONS.md entry.
- **Scope.** Rev 3.0–3.2 analog voice and computer (S/N 1301 and up) [S2 i]; rev 3.3 only
  adds program memory (40 → 120 programs) [S2 13-1] and does not change the voice. Rev 3.2
  serial interface and remote PITCH/MOD inputs are out of scope (no UI) [S2 8-2].
- **Revision checks.** The rev 3.1/3.2 supplements were checked: theory (section 8), sheets
  (section 10) and parts changes (section 12). The only analog change is the PCB 3 wheel-mod
  and master-summer sheet (SD354 replaces SD334); this spec follows rev 3.2 there
  [S2 8-4; S2 10-1; S2 12-1; D-012]. All other analog sheets are the rev 3.0 ones.
- **Panel scale.** Knobs are marked 0–10 [S3 2-4]. "Knob value" below means that 0–10 scale.
- **Voltages.** "CV" values are the voltages on the schematics; 1 V/octave for oscillators
  and filters [S2 2-8; S2 2-9].

## 2. Voice signal flow and CV routing

### 2.1 Architecture
- Five identical voices; each is a complete synth: OSC A, OSC B, mixer, 4-pole low-pass VCF,
  final VCA, filter and amplifier envelope generators [S2 2-4].
- The panel shows one voice; programmable (black) knobs and switches patch all five voices
  identically [S2 2-4; S3 2-1].
- The computer generates no sound except the A-440 reference [S2 2-4].
- Voice outputs are summed and the overall level is set by the VOLUME VCA, controlled
  directly from the panel (not programmable, silver knob) [S2 2-4; S3 2-2; SD430].

### 2.2 Per-voice audio path
- OSC A: saw and pulse outputs, each switched on/off; both on = summed at full level [S3 2-4;
  SD431].
- OSC B: saw, triangle and pulse outputs, each switched on/off; the triangle is level-shifted
  to be centred on ground [S3 2-5; S2 2-8; SD431].
- Mixer: OSC A amount VCA and OSC B amount VCA (3280 OTAs, one per oscillator per voice) sum
  into the filter input; NOISE is a single level set in one place for all voices and is
  added at the filter input [S2 2-9; SD431; SD430].
- Filter: CEM3320 4-pole low-pass, 24 dB/oct, with resonance up to self-oscillation [S2 2-9;
  S3 2-6; SD431].
- Final VCA: 3280 OTA, gain set directly by the amplifier envelope; there is no amount
  control for the amp envelope [S2 2-9; SD431].
- Per-voice output trim (VOICE VOLUME) then the voice summer, VOLUME VCA and output buffer
  [S2 4-16; SD430].

| Stage | Input | Control | Output to | Source |
|---|---|---|---|---|
| OSC A (CEM3340) | — | A freq sum: OSC A S/H + A SUM CV + P-MOD FREQ A | mixer A, tune mux | [SD431; S2 2-8] |
| OSC B (CEM3340) | — | B freq sum: OSC B S/H + B SUM CV | mixer B, P-MOD source, sync | [SD431; S2 2-8] |
| Mixer A/B VCAs (3280) | switched waveforms | MIX OSC A/B AMT CV (patch) | filter IN A | [SD431; S2 2-9] |
| Noise VCA (3280, common) | white noise | NOISE CV (patch) | all five filters | [SD430; S2 2-9] |
| VCF (CEM3320) | mixer + noise | FILT FREQ SMR: FILT S/H + FILT SUM CV + P-MOD FILT + env amount | final VCA | [SD431; S2 2-9] |
| Final VCA (3280) | VCF output | AMP ENV GEN output | voice summer | [SD431; S2 2-9] |
| VOLUME VCA (3280) | voice summer | VOL CV (panel / AMPLIFIER CV IN jack) | audio out | [SD430; S2 2-10] |

### 2.3 CV classes
- **Common analog CVs** (shared by all voices, built in the master summers on PCB 3): A SUM,
  B SUM, PW A SUM, PW B SUM, FILT SUM CV [S2 2-7; SD354].
- **Patch CVs** (computer outputs, same value on all five voices): envelope times and
  levels, MIX OSC A/B, P-MOD amounts, FILT RES, FILT ENV AMT, etc. [S2 2-7].
- **Individual CVs** (computer outputs, one per VCO or VCF): ten OSC S/H CVs and five FILT
  S/H CVs; these carry the polyphonic keyboard pitch, INIT FREQ (common per OSC A/B row) and
  per-oscillator tuning biases [S2 2-7; S2 2-8].
- 23 S/Hs on PCB 3 supply common analog and patch CVs; 15 S/Hs on PCB 4 supply the
  individual CVs [S2 2-8].
- Non-processed (analog, not via the computer) controls: MASTER TUNE, PITCH wheel, MOD wheel
  and VOLUME [S2 2-4; S2 2-7].

### 2.4 Pitch and filter CV sums
- OSC A frequency CV = OSC S/H (keyboard + OSC A FREQ knob + tune bias) + A SUM CV (master
  tune, pitch wheel, wheel-mod, unison/glide keyboard CV) + P-MOD FREQ A [S2 2-7; S2 2-8;
  SD431; SD354].
- OSC B frequency CV = OSC S/H (keyboard if OSC B KBD on + OSC B FREQ + FINE + tune bias) +
  B SUM CV (master tune, pitch wheel, wheel-mod, LO FREQ offset, unison KBD if OSC B KBD on)
  [S2 2-7; S2 2-8; SD354].
- Filter cutoff CV = FILT S/H (keyboard, when FILT KBD on) + FILT SUM CV (CUTOFF knob,
  wheel-mod, FILTER CV IN jack, unison KBD if FILT KBD on) + P-MOD FILT + FILT ENV AMT × filter
  envelope [S2 2-7; S2 2-9; SD431; SD354].
- Master summer inputs use matched 100 kΩ resistors (1 V in = 1 V out) [SD354].

### 2.5 Modulation routing
- **WHEEL-MOD:** sources LFO and pink noise, crossfaded by SOURCE MIX (0 = all LFO, 10 = all
  noise) with one CV driving the two VCAs in opposite directions [S3 2-9; S2 2-7; SD354].
- Source mix circuit: the LFO and the wheel noise (R3119 20 kΩ into R3120 330 Ω) each
  drive a 3280 with Id off (U378). The W MOD SRC MIX CV sets the noise OTA's current
  through PNP Q307 (base grounded, R3116 8.2 kΩ from the CV: 0 below 0.6 V, 1.15 mA at
  10 V), and the LFO OTA's through PNP Q308 (base at the CV, emitter from R3128 10 kΩ /
  R3130 20 kΩ: 1.41 mA at 0 V, 0 from 9.4 V). The currents sum into R3113 10 kΩ, then
  R3172 75 kΩ into R3173 330 Ω at the wheel VCA [SD354; D-037].
- The noise level at its OTA input relative to the LFO is UNVERIFIED (5837 output level
  not in the scans) [D-037].
- The mixed WHEEL-MOD signal is scaled by a VCA (3280, U381) whose control current follows
  the MOD wheel (pot from +15 V, summed by U374, Q310), then buffered; rev 3.0 used a passive
  pot instead [SD354; SD334; S2 8-4; D-012].
- WHEEL-MOD destinations (switches, any combination): FREQ A, FREQ B, PW A, PW B, FILTER;
  applied identically to all voices through the master summers [S3 2-9; S2 2-7; SD354].
- WHEEL-MOD summing resistors: FREQ A 182 kΩ, FREQ B 182 kΩ, FILT 13.3 kΩ, PW A 15 kΩ,
  PW B 15 kΩ (against 100 kΩ unity inputs; PW then scaled 0.523 by the 100 kΩ / 52.3 kΩ
  PW stage); the source level at full wheel is UNVERIFIED;
  depths follow from spec/routing.json [SD354; D-008].
- **POLY-MOD (per voice):** sources filter envelope (FILT ENV amount VCA) and OSC B (OSC B
  amount VCA), summed into a P-MOD buffer [S3 2-9; S2 2-8; SD431].
- POLY-MOD destinations (switches): FREQ A, PW A, FILTER [S3 2-9; S2 2-8].
- P-MOD summing resistors: FREQ A 301 kΩ (vs 100 kΩ pitch inputs → 0.332 oct/V), PW A
  30.1 kΩ into the PW summer, FILT 54.9 kΩ into the filter summer (vs 100 kΩ → 1.82 oct/V);
  maximum source levels are UNVERIFIED; depths follow from spec/routing.json (filter path
  5.48 × the FREQ A path) [SD431; D-008].
- The OSC B poly-mod source mixes the waveforms switched on at OSC B (saw 150 kΩ, pulse
  200 kΩ, triangle via level shifter 150 kΩ), so with no OSC B waveform on there is no OSC B
  modulation [SD431; S3 2-5].
- P-MOD FILT is described as a redundant path for the filter envelope; it exists so OSC B
  can modulate the filter [S2 2-9].
- P-MOD circuit: OSC B saw (R4243 150 kΩ), pulse (R4251 200 kΩ) and shifted triangle
  (R4280 150 kΩ) all enter the + input of the OSC B P-MOD OTA U428 (Id off) into R4105
  330 Ω, so the pulse is not inverted and saw and pulse modulate one way only. The filter
  envelope enters its P-MOD OTA (U422, Id active through R446 120 kΩ) through R445 22 kΩ;
  that OTA limits once the input current reaches Id. Both OTAs drive the bus load R4108
  30 kΩ and the LM348 buffer U431 [SD431; D-038].
- The envelope peak voltage (D-031) decides where the P-MOD envelope path limits; the bus
  swing limit (±13 V) is UNVERIFIED [D-038].
- **Pitch wheel:** adds to A SUM and B SUM (all voices), range about ±a fifth, centre detent;
  disabled during TUNE [S3 1-3; S2 2-7; S2 4-5].
- **Pitch wheel deadband:** two antiparallel 1N914 diodes in series with the wheel wiper
  (labelled PW DEADBAND), then 100 kΩ into a 24.9 kΩ summer (gain 0.249); the wheel's
  voltage swing and so the deadband width are UNVERIFIED [SD354; D-008; D-012].
- **MASTER TUNE:** front-panel pot (0–5 V) through 1 MΩ into the 24.9 kΩ summer = 0.1245 V
  span (1.49 semitone); during TUNE the pot is switched out and +5 V enters via 2.21 MΩ
  (equivalent wiper 2.26 V), so the knob spans −0.68 … +0.82 semitone around the tuned pitch
  [S2 2-7; SD354; D-012].
- **Glide:** acts on the UNISON CV only, so glide works only in UNISON mode [S2 2-7; S3 2-9].
- **External inputs** (back panel): FILTER CV IN adds to filter cutoff (to +10 V); AMPLIFIER
  CV IN (to +10 V) replaces the voltage feeding the top of the VOLUME pot, which still
  scales it [S3 3-1; S2 2-10; SD354]. Both are out of scope (no UI).

### 2.6 Unison routing
- In UNISON the keyboard CV is removed from the OSC S/Hs and the UNISON CV (lowest held key)
  drives all voices through the glide circuit and the master summers [S2 2-6; S2 2-17;
  S2 2-8].
- In UNISON the OSC B KBD and FILT KBD switches act in the master summers [S2 2-7; SD354].

## 3. Oscillators

### 3.1 Chip and configuration
- Ten voice oscillators and the LFO are CEM3340 VCOs [S2 2-8].
- Timing capacitor 1000 pF polystyrene per voice oscillator (C4119 OSC A, C481 OSC B)
  [SD431].
- Exponential reference current from +15 V through 2.21 MΩ 1 % (≈ 6.8 µA) on pin 13
  [SD431; S5 p3].
- Frequency = 3·I_EG / (2·Vcc·C_F) with Vcc = 15 V [S5 p3].
- Frequency summing node (pin 15): 100 kΩ 1 % matched inputs for S/H and SUM CVs, 357 kΩ to
  +15 V offset, 470 Ω + 0.01 µF compensation [SD431].
- Frequency modulation is exponential: P-MOD FREQ A (301 kΩ) and the A/B SUM CVs that carry
  wheel-mod FREQ enter this same summing node ahead of the exponential converter; there
  is no linear-FM input in use [SD431; SD354; S5 p3].
- Scale 1 V/octave (1/12 V = 83.3 mV per semitone) [S2 2-8].
- Each VCO has a SCALE trimmer (5 kΩ) in the temperature-compensation network; the TUNE
  system corrects residual scale error [S2 4-12; SD431].

### 3.2 Waveforms (chip outputs)
- Saw 0 to +10 V, triangle 0 to +5 V, pulse to about 1.5 V below the +15 V supply
  [S5 p2].
- Pulse width: 0 V at PWM input = 0 %, +5 V = 100 % [S5 p2].
- Panel PULSE WIDTH range approximately 1 % to 99 %; at the extremes the pulse thins out and
  can vanish (DC, no output) [S3 2-4; S2 4-3].
- PW summer per oscillator: PW SUM CV (knob + wheel-mod) via 100 kΩ, P-MOD PW A via 30.1 kΩ,
  feedback 52.3 kΩ [SD431].
- OSC B triangle is level-shifted to be symmetric about ground for modulation use
  [S2 2-8; S3 2-5].
- The pulse output only sources current [S5 p2]; on the voice board it is loaded by a
  10 kΩ resistor to ground, so its low level is 0 V [SD431].
- Saw-to-pulse mixer currents are equal: 10 V / 150 kΩ ≈ 13.5 V / 200 kΩ [SD431; S5 p2].
- Phase of the triangle against the saw, the pulse comparator polarity and the saw reset
  time are UNVERIFIED [D-014].

### 3.3 Frequency range and controls
- Voice oscillator range 9 octaves: keyboard 0–5 V plus OSC FREQ knob 0–4 V [S2 2-8].
- Absolute reference: 0 V total CV = C0 = 16.352 Hz (A4 = 440 Hz equal temperament), so
  0–9 V covers C0–C9 [D-005].
- OSC A FREQ and OSC B FREQ: semitone steps over 4 octaves [S3 2-4; S2 4-3].
- OSC B FINE: continuous over one semitone, upward from the FREQ setting [S3 2-5; S2 4-4].
- OSC S/H CVs use the full 14-bit DAC (651 µV steps) so tuning to 1/128 semitone is possible
  [S2 2-8].
- OSC B KEYBOARD off: OSC B ignores the keyboard (drone or LFO) [S3 2-5].
- OSC B LO FREQ: adds −7.5 V to B SUM and doubles the INIT FREQ knob range to 9 V
  [S2 2-8].
- OSC B LO FREQ range: about 0.4–30 Hz [S3 2-5]; service manual gives 0.1–40 Hz fixed
  frequency and 2–40 Hz under keyboard control (highest keys) [S2 4-4].
- With the −7.5 V offset and 0–9 V knob, D-005 gives 0.09–46 Hz, consistent with the
  service manual range [S2 2-8; S2 4-4; D-005].
- With LO FREQ on, the knob maps its stored code linearly over 0–9 V (no semitone steps);
  OSC B KEYBOARD off removes the keyboard CV (OSC S/H and unison B SUM) so the knob alone
  sets the pitch from C0. Step size and the keyboard-off reference are UNVERIFIED [D-017].

### 3.4 Sync
- OSC A SYNC: hard-syncs OSC A to OSC B; OSC A then tunes to harmonics of OSC B; works
  regardless of which OSC B waveforms are on [S3 2-4; S2 2-8].
- Circuit: OSC B saw (pin 8) through switch SYNC S and a 200 pF differentiator drives PNP
  Q401 at OSC A's sync pins; the CEM3340 hard-sync pin 6 is unconnected [SD431].
- Reset edge and reset target are UNVERIFIED; model: OSC A phase reset on each OSC B saw
  reset [D-011].
- With a wide pulse on OSC A and OSC B much higher, OSC A's pulse can degenerate to DC
  [S3 2-4].

### 3.5 LFO
- CEM3340, timing capacitor 0.1 µF mylar 5 % [SD354].
- Frequency range about 0.04 Hz to 20 Hz [S3 2-9].
- LFO FREQ CV enters through 110 kΩ (≈ 0.91 oct/V), so 0–10 V spans ≈ 9.1 octaves,
  matching 0.04–20 Hz (9.0 octaves) [SD354; S3 2-9].
- Shapes: saw, triangle, square, each switched; square is fixed at 50 % [S3 2-9; S2 2-8].
- Shapes are summed through resistors when several are on: saw (pin 8) 160 kΩ, square
  (pin 4) 200 kΩ, triangle (pin 10) through a gain-2 level shifter (U380, reference about
  4.97 V) then 160 kΩ, all into 330 Ω at the W-MOD source-mix OTA input [SD354; D-035].
- So the triangle swings about ±5 V before its resistor and is centred, while saw (0–10 V)
  and square (0–13.5 V) are unipolar and modulate one way only. Relative levels at the
  node: triangle ±1, saw 0…2, square 0…2.16 (triangle-peak units) [SD354; D-035].
- Square is 50 %: the PW MOD input is held at 15 V · 2 kΩ / 12 kΩ = 2.5 V [SD354; S5 p2].
- The LFO is not keyboard-controlled and free-runs (not retriggered by keys) [S2 2-8].

### 3.6 Tracking and tuning
- TUNE measures each VCO at C3–C9 by counting 2.5 MHz CPU clocks per period, using
  successive approximation on the 14-bit CV; C0–C2 biases are extrapolated [S2 2-19;
  S2 2-20].
- Per-oscillator bias table: 10 octave points × 2 bytes; biases are interpolated per
  semitone while playing [S2 2-19].
- Tuning resolution 1/128 semitone [S2 2-8].
- TUNE takes 2–10 s; during TUNE the pitch wheel, master tune and unison CV are disconnected
  [S2 2-19; S3 1-4].
- Each VCO has its own CV, so the computer fine-tunes each one individually [S2 2-4].
- VCOs need warm-up (about 20 minutes) and drift with temperature; TUNE corrects initial
  frequency and scale [S3 1-4; S2 2-19].
- CEM3340 oscillator drift: ±50 typ, ±200 max, in ppm (multiplier output grounded)
  [S5 p2]; the temperature basis and the instrument's total drift are UNVERIFIED. Modelled
  as an independent slow random walk per oscillator, 1.5 cents RMS × slop, correlation
  time 60 s, zeroed by TUNE; free-running oscillators start at a seeded random phase
  [D-018].
- Exponential scale error of the CEM3340: 0.05 % typical, 0.3 % maximum after trimming,
  over generator currents 50 nA–100 µA; most of it occurs at the range extremes [S5 p2].
- Generator current per Hz is 2·Vcc·C_F/3 = 10 nA/Hz with 1000 pF, so C0 ≈ 0.16 µA and
  C9 ≈ 84 µA [S5 p3; SD431].
- High-frequency tracking error comes from the bulk emitter resistance (significant above
  100 µA) and comparator switching delay (significant above 5 kHz); both make the top
  octaves go flat [S5 p4].
- Pin 7 (HI FREQ, the chip's high-frequency tracking compensation output) is grounded on
  the voice board, so that compensation is not used; only TUNE corrects the top octaves
  [SD431; S5 p4].
- Magnitudes of offset, scale, bulk-resistance and leakage errors per oscillator are
  UNVERIFIED; provisional values scale with slop [D-013].

## 4. Filter

### 4.1 Chip and configuration
- CEM3320 4-pole low-pass per voice; panel says 24 dB/oct [S2 2-9; S3 2-6].
- Four cascaded sections; each section has 100 kΩ feedback (OUT→IN) and 150 pF 5 %
  polystyrene pole capacitor [SD431].
- Interstage coupling 91 kΩ, each IN B–IN D biased to −15 V through 240 kΩ [SD431].
- Section model (V3320 equivalent): f_p = A_IO·e^(−Vc/V_T) / (2π·R_eq·C_p), R_eq = R_F ∥ 1 MΩ
  [S10 p6].
- Frequency control scale 18 mV/octave (60 mV/decade) at the chip [S10 p6].
- FILT FREQ SMR (LM348): FILT S/H via 100 kΩ, FILT SUM CV via 100 kΩ, P-MOD FILT via 54.9 kΩ,
  filter envelope amount VCA output; feedback 162 kΩ + 50 kΩ SCALE trim; output divider
  187 kΩ / 1.82 kΩ to Fc CNTL [SD431].
- The summer and divider give ≈ 18 mV at the chip per volt of CV, so the filter is
  1 V/octave like the VCOs [SD431; S10 p6; S2 2-9].
- Mixer output and noise (100 kΩ) both enter IN A [SD431].

### 4.2 Cutoff range and tuning
- Calibration: with UNISON, FILT KBD on, CUTOFF CV 2.000 V and key A3 held, the
  self-oscillating filter is trimmed to 440 Hz; A4 to 880 Hz [S2 4-14].
- A3 is 3.75 V of keyboard CV (C0 = 0 V, 1 V per octave), so f_c = 440 Hz·2^(V − 5.75)
  with V = total filter CV [S2 4-14; S2 4-11; D-005].
- CUTOFF knob gives 0–10 V (10.000 V at knob 10) [S2 4-11].
- With FILT KBD off and no modulation, CUTOFF 0–10 maps to ≈ 8.2 Hz – 8.4 kHz; keyboard
  tracking adds up to 5 octaves; envelope and modulation add more [S2 4-14; D-005].
- The filter is not computer-tuned and has no temperature compensation; it drifts and can
  degrade within five minutes of trimming [S2 4-14].
- Filters are supplied as gain-matched sets (set code such as 3.60–3.64) [S2 4-14].

### 4.3 Resonance
- RESONANCE knob CV (0–10 V) enters Q CNTL through 200 kΩ (0–50 µA control current)
  [SD431].
- Resonance feedback: OUT D → 2.2 µF → TL082 non-inverting stage, gain 1 + 240k/100k = 3.4;
  its output feeds Q IN through 5.1 kΩ with 3 kΩ + 10 µF to ground on Q IN [SD431].
- The same TL082 output drives the final VCA, so the VCA sees the post-gain filter output
  [SD431].
- Resonance VCA: OTA type, "modified linear" control scale, internally connected to the
  first stage input [S10 p6].
- Self-oscillation begins at about 7 on the knob [S3 2-7]; service test: all filters
  oscillate between 7 and 9.5 and within 1.5 marks of each other [S2 4-6].
- Self-oscillation is a sine wave whose pitch follows cutoff [S3 2-7; S2 4-6].
- Pass-band level loss with rising resonance ("frequencies lower than cutoff become
  decreasingly audible") [S3 2-7].
- Service filter test patch: RESONANCE 10 [S2 4-5, Figure 4-5]; the filter tuning trim is done
  with the filter self-oscillating [S2 4-14, Waveform 4-0].
- V3320 output noise −86 dB typ (−76 dB max) re maximum output, 20 kHz band; output swing
  at clipping 12 V pp typ [S10 p4].
- Knob-to-loop-gain law (linear, k = 4 at a nominal 8, inside the service window), self-
  oscillation level, internal noise level in voice units: UNVERIFIED [D-022, D-026].
- Per-voice filter tolerances (cutoff offset, CV scale, resonance scale) and their spreads:
  UNVERIFIED [D-026].

- V3320 distortion: pass band 0.1 % typ / 0.3 % max at 3 dB below clipping, predominantly
  second harmonic; band reject 0.3 % / 1 % at 6 dB below clipping; self-oscillation sine
  0.5 % / 1.5 % [S10 p4]. Section buffers source up to 10 mA but sink about 500 µA
  [S10 p6].
- Nonlinearity model (tanh per section input and in the resonance feedback) and its
  scales are UNVERIFIED [D-020]. The asymmetry per section, which produces the
  second-harmonic character, is UNVERIFIED [D-023].

### 4.4 Keyboard tracking and envelope amount
- FILT KBD is an on/off switch (no half setting); on = the keyboard CV is applied exactly as
  to OSC A (100 %, 1 V/oct) [S3 2-7; S2 2-9].
- ENVELOPE AMOUNT: a VCA (3280, U422 half) scaling the filter envelope into the filter
  summer; positive only (no inversion) [S3 2-7; S2 2-9; SD431].
- Maximum envelope depth (octaves at amount 10, sustain at peak) is UNVERIFIED [D-008].
- Implemented control law and the scope of its audio-rate FM test: [D-024, D-025, D-030].
- The model smooths the cutoff (two 10 kHz poles, in Hz, at the filter rate) to bound
  alias from audio-rate poly-mod with corners; this is a model choice, the CEM3320's
  control bandwidth is UNVERIFIED [D-038].

## 5. Envelopes, VCAs, mixer, noise and output

### 5.1 Envelope generators
- Two CEM3310 per voice (filter, amplifier); timing Rx 24.3 kΩ 1 %, Cx 0.039 µF 5 %, COMP
  0.02 µF mylar [SD431].
- Gate drives G; trigger T receives the gate through 0.01 µF (edge-triggered) [SD431].
- ADSR, each envelope with its own four knobs [S3 2-7; S3 2-8].
- ATTACK, DECAY, RELEASE: about 1 ms to 30 s, exponential response; setting 5 gives about
  0.5 s [S3 2-8].
- Service test: ATTACK 6 ≈ 1 s, DECAY 6 ≈ 1 s, RELEASE 6 ≈ 1 s, RELEASE 10 > 20 s
  (filter and amplifier) [S2 4-6].
- Time law used: t(k) = 10^(−2.82 + 0.45·k) s for knob k (1.5 ms – 47 s); the anchors
  disagree by up to ×2 [D-006].
- Timing CVs: computer outputs 0–10 V, inverted in software (10 V = minimum time), then a
  24.3 kΩ / 13 kΩ / 806 Ω network per input divides and level-shifts them [S2 2-9; S2 2-18;
  SD430].
- SUSTAIN: 0–10 V divided by 2 (4.75 kΩ / 4.75 kΩ) to 0–5 V [S2 2-9; SD430].
- Segment shapes: decay and release exponential (RC); attack an exponential rise toward a
  target above the peak, cut off at the peak; target ratio UNVERIFIED [D-006].
- RELEASE switch off: both envelopes' release is set to minimum (no release, no click)
  [S3 2-9].
- RELEASE footswitch: works only when the RELEASE switch is off; pressed = programmed
  release, released = minimum [S3 1-4].
- If SUSTAIN is 10, DECAY has no effect; release from the level reached at key-up [S3 2-8].
- Retrigger in poly mode: each new note on a voice gives a new gate edge [S2 2-4; SD431].
- Retrigger from the current level (no reset to zero) is UNVERIFIED [D-006].
- In UNISON the five gates are simultaneous and envelopes retrigger only if no keys were
  held (legato) [S2 2-7].

### 5.2 VCAs (3280 OTAs)
- All VCAs are RCA CA3280 dual OTAs; control currents come from 2N4250 voltage-to-current
  converters [S2 2-9].
- Mixer VCAs and the P-MOD OSC B VCA run with Id off (input impedance ≈ 100 kΩ) [S2 2-9].
- Final VCA, P-MOD env VCA and FILT ENV AMT VCA run with Id active (linearising diodes,
  input impedance ≈ 600 Ω) [S2 2-9].
- BALANCE trimmers null OTA offsets so there is no output without input; mis-trim gives
  thumps [S2 2-9; S2 4-6].
- Final VCA input: filter output via 20 kΩ with 20 kΩ to ground; Iabc from the amp envelope
  via 3.3 kΩ/2N4250 (gain linear in envelope voltage) [SD431].
- Filter output coupling: OUT D (U469 pin 10) through C4164 2.2 µF tantalum into the
  TL082 + input, R4460 68 kΩ to ground: a 1.06 Hz high-pass before the TL082 (gain 3.4)
  and the final VCA. It removes the DC-coupled saw mean (§5.3) and the filter's DC before
  the VCA, so gating does not step a DC level [SD431; D-039].
- Final VCA details [SD431]: input from the TL082 (gain 3.4) through R4548 20 kΩ to the
  + input, − input to ground through R4547 20 kΩ with BALANCE through 200 kΩ; Id from
  +15 V through R4546 68 kΩ; Q410 (2N4250) has its base grounded, the AMP ENV GEN output
  into its emitter through R4496 3.3 kΩ and its collector into Iabc through R4533 3.3 kΩ,
  so no control current flows until the envelope exceeds Q410's emitter-base voltage;
  output loaded by the VOICE VOLUME trimmer R4529 25 kΩ.
- The CA3280 data sheet (S2's Section 7 appendix) is not in either scan, so the
  envelope peak voltage, the headroom in voice units, the knee shape and the closed-VCA
  bleed are UNVERIFIED [D-031].

### 5.3 Mixer
- Knobs OSC A, OSC B, NOISE set levels into the filter; also used to balance program
  volume [S3 2-6].
- Mixer VCA gain is linear in the knob CV (7-bit) [S2 2-9; S2 2-16].
- Mixer input network: saw 150 kΩ, pulse 200 kΩ, triangle (shifted) 150 kΩ into 330 Ω to
  ground at the OTA input [SD431].
- OSC B triangle level shifter U451: out = 2·tri − V_ref (R4254 / R4255 100 kΩ, "5-V TRI
  REF"), so the 0–5 V triangle becomes about ±5 V centred on ground; the same shifted
  triangle feeds the P-MOD OTA through R4280 150 kΩ [SD431; D-034].
- Resulting OTA input levels: saw 10 V → 22 mV p-p, pulse ≈ 13.5 V → 22 mV p-p, triangle
  (shifted, 10 V p-p) → 22 mV p-p, so all three are about equal [SD431; S5 p2; D-034].
- Polarity: OSC A and OSC B saw into the OTA's + input; pulse (and OSC B triangle) into the
  − input, so pulse is mixed inverted against the saw [SD431].
- Each mixer OTA is a CA3280 with the linearising diodes off (Id to −15 V): output =
  Iabc·tanh(v_d / 2V_T). At ±11 mV the compression is ≈ 1.5 %; the saw is unipolar
  (0–22 mV), so it compresses most at its top end [SD431; S2 2-9].
- The OTA output currents and the noise (R4367 100 kΩ) sum into the filter input DC-coupled,
  so the saw's mean level reaches the filter [SD431; D-034].
- Mixer output scale (11 mV small-signal = 1 voice unit at full knob) and the noise level in
  voice units are UNVERIFIED [D-034].

### 5.4 Noise
- Audio noise: a "5837" digital noise IC (U427), AC-coupled through 200 kΩ into the common
  NOISE VCA, then buffered and sent to all five filters [SD430].
- Coupling: C458 0.1 µF (revision block: "C458 .1 WAS 2.2") into R4131 200 kΩ + R4152
  10 kΩ: one-pole high-pass at 7.58 Hz; NOISE VCA (Id off) loaded by R4129 10 kΩ,
  buffer U474, to each voice's filter input through 100 kΩ [SD430].
- The same noise signal reaches all five voices (fully correlated) [SD430; S2 2-9].
- Noise is described as white [S3 2-6; SD430].
- Wheel-mod noise: a second "5837" (U375) through a one-pole low-pass (47 kΩ in, 100 kΩ ∥
  0.01 µF feedback → corner 159 Hz), labelled pink [SD354]. The stage is inverting
  (gain 100/47) and DC-coupled; R394 300 kΩ from +15 V into its summing node offsets the
  chip's DC output level [SD354].
- The noise IC's sequence length and clock are UNVERIFIED; model as seeded white noise
  [D-008].

### 5.5 Output stage
- Voice outputs (each through its VOICE VOLUME trimmer, 25 kΩ) sum via 39 kΩ resistors into
  the voice summer [SD430; SD431].
- VOLUME VCA (3280) controlled by the VOLUME pot (fed by +5 V or AMPLIFIER CV IN); non-polar coupling; NE5534
  output buffer with 560 Ω series resistor [SD430; S2 2-10].
- A-440 reference: 2.5 MHz / 5682 = 439.99 Hz square wave summed into the output stage
  [S2 2-20; SD430]. Its level is not in the scans: UNVERIFIED [D-039].
- Output stage details [SD430]: VOLUME VCA U479 with Id active (R4561 68 kΩ from
  +15 V) and 15 kΩ inputs; its Iabc comes from the VOLUME CV through Q411 (2N4250) with
  4.7 kΩ on each side (the final VCA's converter, so a dead zone below V_EB); the OTA
  output develops across R4562 20 kΩ, then C4189 2.2 µF non-polar into R4543 100 kΩ:
  high-pass at 0.603 Hz; NE5534 follower U481, R4545 560 Ω to the jack, R4544 1 kΩ to
  ground at its output.
- Absolute output level, VOLUME pot taper, the VOLUME VCA's headroom and any hiss level
  are UNVERIFIED; the digital calibration and hiss placeholder are in [D-033].

## 6. Digital side

### 6.1 Computer
- Z-80 CPU, 2.5 MHz clock [S2 2-11; S2 2-14].
- Main loop every 6 ms (166 Hz); any status change (key or control) stretches it to about
  11 ms [S2 2-10; S2 9-4].
- Worst-case 11 ms from key press to sound [S2 9-4].

### 6.2 Knob reading (ADC)
- 24 programmable pots are read through a 4051 multiplexer; the DAC acts as a tracking ADC:
  each loop the stored value is stepped up or down until it matches the pot [S2 2-16;
  S2 2-17].
- Pot range 0–5 V compared against Vdac/2; a step is 83.3 mV of DAC = 41.7 mV of pot
  [S2 2-16; S2 2-17].
- Hardware hysteresis 34 mV; software hysteresis: a pot must move two steps in the same
  direction to count as a change [S2 2-17].
- Stored knob resolution 7 bits per pot (0–127 in the program byte) [S2 2-21; S2 9-4].
- Most CVs are limited to 10 V, so knob codes run 0–120 (121 levels); codes 121–127 are not
  produced by the panel [S2 2-16; S2 4-11; D-007].

### 6.3 CV outputs (DAC and S/H)
- DAC-71 16-bit DAC used at 14 bits, full scale 10.67 V [S2 2-16].
- OSC CVs: 14 bits (651 µV steps); all other computer CVs: top 7 bits (83.3 mV steps)
  [S2 2-8; S2 2-16].
- Each loop the DAC outputs 62 values: 24 pot comparisons then 38 CVs [S2 2-16].
- 38 S/H outputs (4051 demultiplexers, low-leakage capacitor + TL082 follower); each S/H is
  refreshed once per loop for a few microseconds [S2 2-18; SD333; SD430].
- S/H droop up to 0.5 mV over 7 ms [S2 2-18].
- Consequence: every computer CV (knobs, keyboard pitch, envelope times) updates in steps at
  the loop rate (6–11 ms), and 7-bit CVs step in 83.3 mV units [S2 2-10; S2 2-16].
- Cutoff knob steps are therefore 1 semitone of cutoff; filter keyboard tracking is also in
  semitone steps [S2 2-9; S2 2-16].
- Not stepped: wheel-mod (LFO, noise, wheel), pitch wheel, master tune, glide output and
  envelope outputs, which are analog [S2 2-7; SD354].

### 6.4 Switches, keyboard and gates
- Switches and keys share a scanned matrix with n-key rollover [S2 2-15].
- Keyboard: 61 keys, C0–C5, key numbers 1–61 [S2 2-15; S2 4-11].
- Keyboard CV: C0 = 0 V (+ trim offset), C5 = +5.000 V above C0, 1 V/octave [S2 4-11].
- No velocity or aftertouch: a key bit is only on or off [S2 2-15].
- Five GATE latch bits, one per voice [S2 2-11; SD333].

### 6.5 Voice assignment
- First key → voice 1, second → voice 2, etc.; after five, the earliest-used voice is
  reassigned to each new note [S2 2-4; S3 1-4].
- Repeated notes key the same voice [S2 2-4; S3 1-4].
- With five keys held, a sixth steals the oldest note's voice; the stolen pitch stops even if
  its key is held [S2 2-4; S3 1-4].
- After TUNE, the first voice assigned is voice 1 [S2 4-1].
- Details beyond these (released-voice order, steal while releasing) follow [D-009].

### 6.6 Unison
- UNISON: all five voices play the lowest held key (low-note priority) [S2 2-7; S3 1-4;
  S3 2-9].
- The keyboard CV goes through the glide circuit; gates are simultaneous; envelopes
  retrigger only if no keys were held [S2 2-7].
- With the monophonic sequencer interface in use, unison has four voices (out of scope)
  [S3 2-9].

### 6.7 Glide
- Glide is an OTA slew limiter (3280 + 0.1 µF mylar) on the UNISON CV; the input is
  clamped by diodes, so large steps slew at a constant rate (linear in volts = constant
  octaves per second) and small steps approach exponentially [S2 2-9; SD354].
- GLIDE knob CV (0–10 V) → 100 kΩ / 2.7 kΩ divider → exponential current source, so the
  rate spans about 4.4 decades over the knob [SD354].
- GLIDE 0: the keyboard CV steps instantly; service test: GLIDE 6 medium, GLIDE 10 slowest
  (about 5 s, interval illegible) [S3 2-9; S2 4-5].
- Rate law used: [D-010]; integration as the OTA's tanh slew law [D-036].
- Pitch-wheel dead-zone knee half-width 0.05 of half travel is UNVERIFIED [D-036].

### 6.8 Programs and other digital features
- A program is 24 bytes: 7-bit pot value plus 1 switch bit per byte [S2 2-21; S2 9-4].
- Program contents: 24 pots (FILT ADSR, AMP ADSR, CUTOFF, ENV AMT, MIX OSC B, OSC B PW,
  MIX OSC A, OSC A PW, MIX NOISE, RESONANCE, GLIDE, LFO FREQ, W-MOD SOURCE MIX, P-MOD OSC B,
  P-MOD FILT ENV, OSC A FREQ, OSC B FREQ, OSC B FINE) and 22 switches (OSC A PULSE, SAW,
  SYNC; OSC B SAW, TRI, PULSE, KBD, LO FREQ; UNISON; P-MOD FREQ A, PW A, FILT; LFO SAW, TRI,
  SQUARE; FILT KBD; RELEASE; W-MOD FREQ A, FREQ B, PW A, PW B, FILT) [S2 9-5].
- Not stored: MASTER TUNE, VOLUME, wheels, A-440, TUNE [S3 2-2].
- Not emulated as hardware: cassette interface, NV RAM banks/files, RECORD, voice defeat,
  sequencer interfaces; replaced by the programs list and settings (PLAN §8) [S2 2-21;
  S3 1-4; S3 3-1].
- Autotune is emulated as a Retune action that re-measures the modelled oscillator offsets
  (see §3.6) [S2 2-19; D-005].

## 7. UNVERIFIED register

| Item | Section | Resolved by |
|---|---|---|
| Absolute pitch reference (0 V = C0) | 3.3 | [D-005] |
| Envelope time law, attack target, retrigger level | 5.1 | [D-006] |
| Knob code range and semitone/fine mappings | 6.2 | [D-007] |
| Wheel-mod and poly-mod source levels (depths in spec/routing.json), filter env depth, pitch wheel range and deadband, noise IC details | 2.5, 4.4, 5.4 | [D-008] |
| Which revision of the wheel-mod and master-summer circuit | 1, 2.5 | [D-012] |
| Oscillator tracking-error magnitudes (offset, scale, bulk resistance, leakage) | 3.6 | [D-013] |
| Oscillator core: reset time, triangle phase, pulse polarity | 3.2 | [D-014] |
| OSC B LO FREQ knob step size; keyboard-off reference | 3.3 | [D-017] |
| Oscillator drift magnitude and time scale | 3.6 | [D-018] |
| Filter nonlinearity structure and saturation scales | 4.3 | [D-020, D-022] |
| Resonance knob law, self-oscillation level, internal noise level | 4.3 | [D-022] |
| Filter section asymmetry (second-harmonic character) | 4.3 | [D-023] |
| Per-voice filter tolerance spreads; nominal self-oscillation threshold | 4.3 | [D-026] |
| Final VCA: envelope peak voltage, headroom in voice units, limit knee, bleed | 5.2 | [D-031] |
| Mixer output scale in voice units, noise level | 5.3 | [D-034] |
| Wheel-mod noise input level | 2.5 | [D-037] |
| P-MOD bus swing limit (±13 V) and envelope-path limit | 2.5 | [D-038] |
| CEM3320 control-input bandwidth (cutoff smoother) | 4.4 | [D-038] |
| Pitch-wheel dead-zone knee | 6.7 | [D-036] |
| A-440 reference level | 5.5 | [D-039] |
| Output calibration, VOLUME taper and headroom, hiss level | 5.5 | [D-033] |
| Voice assignment details | 6.5 | [D-009] |
| Glide rate law | 6.7 | [D-010] |
| Sync reset edge | 3.4 | [D-011] |
