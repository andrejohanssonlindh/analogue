# SPEC — Kettle (monophonic analog percussion synthesizer with an 8-step sequencer)

Facts for the emulation, each citing spec/kettle/sources.md. Unknowns are UNVERIFIED and
point at the DECISIONS.md entry with the value we use (D-058). Panel controls and jacks,
with ranges, are in spec/kettle/controls.json (the single source of truth). "The
original" and "the clone" are as in docs/instruments/kettle/PLAN.md.

## 1. Voice

- **Oscillators.** Two VCOs.
  - Triangle or square each, by switch [KV][KS][KT].
  - About 10 octaves of FREQUENCY [KV][KS]; the end frequencies are UNVERIFIED (D-058).
  - 1 V/oct CV inputs, −5..+5 V [KV].
  - Square sounds louder than triangle at the same level [KV].
- **FM and sync.**
  - Linear FM from VCO 1 into VCO 2, with a knob and a 0..+8 V CV input that sum [KV].
  - Hard sync of VCO 2 to VCO 1 [KV][KS]. VCO 2 can go silent when set below VCO 1, especially on square [KV].
  - FM depth is UNVERIFIED (D-058).
- **Pitch envelope.** One VCO EG, a decay from audio rate to several seconds [KV] (end values UNVERIFIED, D-058). Each VCO has a bipolar EG AMOUNT, noon = 0 [KV], with no physical detent [KS].
- **Sequencer pitch routing.** SEQ PITCH MOD sends the step pitch to VCO 1 & 2, to neither, or to VCO 2 only. The PITCH output is live in every position [KV][KS].
- **Noise.** A white noise source [KS][KT][KV]. The clone adds pink, by switch [KG][KB][KA] (D-059).
- **Mixer.** VCO 1 LEVEL, VCO 2 LEVEL, NOISE / EXT LEVEL. EXT AUDIO replaces the noise when patched [KV]. Levels at maximum mildly saturate the filter [KS].
- **Filter.** 4-pole transistor ladder, low-pass or high-pass by switch, 24 dB/oct, cutoff 20 Hz–20 kHz [KV][KT].
  - LP self-oscillates to a sine past about 3 o'clock resonance [KV][KS].
  - HP self-oscillates near 1 kHz at maximum resonance [KV]. The HP mode is "more like a basic EQ" than a smooth sweep [KS].
  - How HP is derived from the ladder is UNVERIFIED (PLAN §5; decided in K2.1).
  - NOISE / VCF MOD: noise modulates the cutoff, or the knob attenuates the VCF MOD jack when patched [KV].
- **Filter envelope.** A decay of about 10 ms–10 s [KV]; bipolar VCF EG AMOUNT [KV].
- **Amplifier.**
  - VCA EG attack FAST 1 ms or SLOW 100 ms [KV][KS]; VCA DECAY (range UNVERIFIED, D-058).
  - VOLUME sets the audio out and the VCA jack [KV].
- **Velocity.** Sets the amplitude of all three envelopes and slightly their decay times [KV]. Velocity 0 silences the step [KV]. The size of the decay effect is UNVERIFIED (decided in K2.3).
- **Envelope curves.** Not stated; UNVERIFIED (RC exponentials provisionally, K2.3).

## 2. Sequencer

- 8 steps, with a PITCH row (about ±5 V) and a VELOCITY row (0..5 V) [KV][KS]. 8 is fixed; there is no length or reset input [KS].
- **Tempo.** TEMPO is about 0.7–700 Hz per step, roughly 10–10,000 BPM at 16ths, so the sequencer reaches audio rate [KV][KS]. The TEMPO jack is 1 V/oct [KV].
- **Transport.**
  - RUN/STOP starts and stops from the current step [KV].
  - ADVANCE steps without triggering the envelopes [KV][KS].
  - TRIGGER fires all three envelopes at the current step without advancing [KV].
- **External clock.** A rising edge on ADV/CLOCK advances one step, and TEMPO is ignored while that jack is patched [KV][KS].
- **The clone's additions** (D-059):
  - MIDI clock in over DIN and USB [KG][KB][KA];
  - SCALE: double, half, quarter and triplet clocks [KB], quarter notes to 32nd triplets [KG];
  - a MIDI channel [KG].
  - Chromatic play while stopped is mentioned only in a summary of [KB]. Kettle adopts it as its own design (PLAN K3.3).

## 3. Patch bay

24 points: 15 inputs and 9 outputs [KV][KT]. Names, ranges and normals are in
controls.json `jacks`. A patched input replaces its normal connection [KV]. Normals named by the sources:
- TRIGGER in ← the sequencer clock;
- VELOCITY in ← the velocity row;
- EXT AUDIO in ← the noise source.

The rest are summing CV inputs with nothing normalled. That is inferred from their descriptions in [KV] and is UNVERIFIED; it is checked in K4.1.

## 4. Outside the model

- Output level in volts: not stated. The VCA jack is ±5 V [KV]; audio is calibrated to Fivefold's level in K2.4.
- Power, format and connectors (60 HP Eurorack, +12 V only [KV][KT]): not modelled.
- MIDI out of step pitch/velocity: optional (PLAN K5.4).
