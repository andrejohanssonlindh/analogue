# SPEC — Kettle (monophonic analog percussion synthesizer with an 8-step sequencer)

Facts for the emulation, each citing spec/kettle/sources.md. Unknowns are UNVERIFIED and
point at the DECISIONS.md entry with the value we use (D-058). Panel controls and jacks,
with ranges, are in spec/kettle/controls.json (the single source of truth). "The
original" and "the clone" are as in docs/instruments/kettle/PLAN.md.

## 1. Voice

- **Oscillators.** Two VCOs.
  - Triangle or square each, by switch [KV][KS][KT].
  - About 10 octaves of FREQUENCY [KV][KS]; a ten-octave range whose centre equals the centre of the PITCH knobs [KM p.13]. The end frequencies are UNVERIFIED (D-058; the manual does not state them).
  - 1 V/oct CV inputs, −5..+5 V [KV].
  - Square sounds louder than triangle at the same level [KV].
- **FM and sync.**
  - Linear FM from VCO 1 into VCO 2, with a knob and a 0..+8 V CV input that sum [KV].
  - Hard sync of VCO 2 to VCO 1 [KV][KS]. VCO 2 can go silent when set below VCO 1, especially on square [KV].
  - FM depth is UNVERIFIED (D-058).
- **Pitch envelope.** One VCO EG, a decay from audio rate to several seconds [KV] (end values UNVERIFIED, D-058; the manual describes the knob by position only [KM p.15]). Attack 1 ms, as the VCF EG's [KM p.20]. Each VCO has a bipolar EG AMOUNT, noon = 0 [KV], with no physical detent [KS].
- **Sequencer pitch routing.** SEQ PITCH MOD sends the step pitch to VCO 1 & 2, to neither, or to VCO 2 only. The PITCH output is live in every position [KV].
- **Noise.** A white noise source [KS][KT][KV]. The clone adds pink, by switch [KG][KB][KA] (D-059).
- **Mixer.** VCO 1 LEVEL, VCO 2 LEVEL, NOISE / EXT LEVEL. EXT AUDIO replaces the noise when patched [KV]. Levels at maximum mildly saturate the filter [KS].
- **Filter.** 4-pole transistor ladder, low-pass or high-pass by switch, 24 dB/oct, cutoff 20 Hz–20 kHz [KV][KT].
  - LP self-oscillates to a sine past about 3 o'clock resonance [KV]; it self-oscillates at high resonance [KS].
  - HP self-oscillates near 1 kHz at maximum resonance [KV]. The HP mode is "more like a basic EQ" than a smooth sweep [KS].
  - How HP is derived from the ladder is UNVERIFIED (PLAN §5; decided in K2.1, §5 below).
  - NOISE / VCF MOD: noise modulates the cutoff, or the knob attenuates the VCF MOD jack when patched [KV].
- **Filter envelope.** A decay of about 10 ms–10 s [KV]; bipolar VCF EG AMOUNT [KV].
- **Amplifier.**
  - VCA EG attack FAST 1 ms or SLOW 100 ms [KV][KS][KM p.20]; VCA DECAY (range UNVERIFIED, D-058; not in the manual).
  - VOLUME sets the audio out and the VCA jack [KV].
- **Velocity.** Sets the amplitude of all three envelopes and slightly their decay times, higher velocity giving slightly longer decays [KV][KM p.22]. Velocity 0 silences the step [KV]. The size of the decay effect is UNVERIFIED (D-060).
- **Envelope curves.** Not stated, in the manual either; UNVERIFIED (RC exponentials, D-060). The VCO and VCF EGs attack in 1 ms [KM p.20].

## 2. Sequencer

- 8 steps, with a PITCH row (about ±5 V) and a VELOCITY row (0..5 V) [KV][KS]. 8 is fixed; there is no length or reset input [KS].
- **Tempo.** TEMPO is about 0.7–700 Hz per step, roughly 10–10,000 BPM at 16ths, so the sequencer reaches audio rate [KV][KS]. The TEMPO jack is 1 V/oct [KV].
- **Transport.**
  - RUN/STOP starts and stops from the current step [KV]. Starting with the button also triggers the envelopes; a gate at the RUN/STOP jack starts the sequencer without triggering them [KS].
  - ADVANCE steps without triggering the envelopes [KV][KS].
  - TRIGGER fires all three envelopes at the current step without advancing [KV].
- **External clock.** A rising edge on ADV/CLOCK advances one step, and TEMPO is ignored while that jack is patched [KV][KS].
- **The clone's additions** (D-059):
  - MIDI clock in over DIN and USB [KG][KB][KA];
  - SCALE: double, half, quarter and triplet clocks [KB], quarter notes to 32nd triplets [KG];
  - a MIDI channel [KG].
  - Chromatic play while the sequencer is stopped is stated in [KB]. Kettle implements it as its own design (PLAN K3.3), not to a clone measurement.

## 3. Patch bay

24 points: 15 inputs and 9 outputs [KV][KT]. Names, ranges and normals are in
controls.json `jacks`. A patched input replaces its normal connection [KV]. Normals named by the sources:
- TRIGGER in ← the sequencer clock;
- VELOCITY in ← the velocity row;
- EXT AUDIO in ← the noise source;
- VCF MOD in ← the noise source (NOISE / VCF MOD then attenuates the jack) [KV][KS].

The rest are summing CV inputs with nothing normalled. The original's manual describes all 24 jacks and names these four normals only [KM pp.24–29] (K1.1a).

## 4. Outside the model

- Output level in volts: not stated. The VCA jack is ±5 V [KV]. Kettle's audio output is 0.1 full scale per volt (D-063).
- Power, format and connectors (60 HP Eurorack [KV][KT], +12 V only [KV][KS]): not modelled.
- MIDI out of step pitch/velocity: optional (PLAN K5.4).

## 5. UNVERIFIED list

Every unknown, with the value Kettle uses and where it is settled. Each row was checked
against the original's manual [KM] in K1.1a; none of them is stated there.

| Item | Value used | Settled in |
|---|---|---|
| VCO frequency end points | C-1..C9, C4 at noon | D-058 |
| VCO decay range | 1 ms–6 s | D-058 |
| VCO and VCF EG amount depths | ±5 and ±8 octaves | D-058 |
| 1→2 FM depth; FM not through-zero | index 4 at C4 at depth 10 | D-058, D-061 |
| Resonance law | LP self-oscillation from 0.8 of the travel, k 4.4 at full; LP bass loss (1 + 0.5 k) / (1 + k), −4.4 dB at the onset, none past it at full (UNVERIFIED: the sources state the bass-lightening, not its depth) | D-058, D-062, D-199 |
| Noise / VCF mod depth | 2 octaves per unit RMS of noise at 10, rate-independent | D-058, D-063 |
| Noise level | 2.5 V RMS in band at full level | D-063 |
| Ladder drive | tanh scale 10 V | D-062 |
| VCA decay range | 10 ms–10 s | D-058 |
| HP derivation from the ladder; HP resonance window | binomial tap mix; onset only near 1 kHz | D-062 |
| Envelope curves, retrigger | RC, from the current level | D-060 |
| Velocity effect on decay | × (0.8 + 0.2 v) | D-060 |
| Mixer saturation | 9 V tanh limit | D-061 |
| Pot tapers | exponential for frequency, time and tempo; linear otherwise | D-058 |
| Output level and coupling | 0.1 full scale per volt; AC-coupled at 5 Hz | D-063 |

