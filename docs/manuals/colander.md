# Colander: user manual

## 1. What it is

Colander is a paraphonic synth built around **subharmonics** and **polyrhythms**. It has two oscillators (VCO 1 and VCO 2). Each one has two **sub oscillators** that play the same note divided down: one half, one third, one fourth of the frequency, down to one sixteenth. Two 4-step sequencers change the pitch, and four **rhythm** dividers decide when each sequencer takes a step. Because the dividers count different lengths, the pattern shifts against itself and repeats only after a long time. The sound then goes through a mixer, a low-pass filter and an amplifier with two envelopes.

It is good at undertone chords, slow-evolving riffs, bass lines made of ratios, pings and chirps from the resonant filter, and patches you wire yourself. It has no keyboard of its own and no LFO. You can play it from your computer keys or a MIDI keyboard.

Find it at `/colander/`, or add it to the desk at `/desk/`.

## 2. Quick start

A fresh panel is silent on purpose: VOLUME and the sub levels are down, and nothing is set to move. Do this once:

1. Press **Start audio** (the browser needs a click before it plays sound).
2. Turn **VOLUME** up to about the middle. Turn **VCO 1 LEVEL** to the middle too (it starts there). Press the **EG** button once so it lights. Now each step will open the envelopes.
3. In the POLYRHYTHM section, set **RHYTHM 1** to `/2` and **RHYTHM 2** to `/3`. Light the **SEQ 1** button under each of them. They now both drive sequencer 1.
4. In the MIXER, light **SEQ 1 > OSC 1**, so sequencer 1 changes the pitch of VCO 1. Turn two or three of the four step knobs of sequencer 1 (**SEQ 1 STEP 1** to **SEQ 1 STEP 4**) away from the centre.
5. Press **PLAY**. The step lights run. You hear a pattern that loops in a shifting rhythm.
6. Make a first change: turn **VCO1 SUB1 LVL** up a little to add an undertone, then change **VCO1 SUB1 FREQ** (VCO 1) from `/1` to `/2`. Or turn **RHYTHM 2** to `/5` and hear the pattern change shape.

Short cut: pick a factory program (for example **Pentagon Riff**) from the program list, press PLAY, and turn things from there.

## 3. The panel, section by section

Names are as printed on the panel. A control marked "hold" has a second function: press and hold it, or select it and press Shift+Enter.

### SEQUENCERS

- **STEP 1 to STEP 4** (two rows, one per sequencer): pitch offset of each step. The centre means no change, clockwise is higher, counter-clockwise is lower. A light shows the active step. How far the knob reaches is set by SEQ OCT. Steps follow QUANTIZE if it is on.

### OSCILLATORS

- **VCO 1 WAVE**, **VCO 2 WAVE**: three positions. Top: square from the VCO and both its subs. Middle: the VCO plays a pulse whose width is swept by its own SUB 1 saw, and both subs play saw. Bottom: saw from all three.
- **VCO 1 FREQ**, **VCO 2 FREQ**: pitch, four octaves from C4 (262 Hz, fully counter-clockwise) to C8 (4186 Hz, fully clockwise). With QUANTIZE on it moves in scale steps.
- **VCO1 SUB1 FREQ**, **VCO1 SUB2 FREQ**, **VCO2 SUB1 FREQ**, **VCO2 SUB2 FREQ** (under each VCO): the divider from `/1` (fully clockwise, same pitch as the VCO) to `/16` (fully counter-clockwise). Sixteen steps.
- **SEQ OCTAVE**: one button for both sequencers. Each press cycles the reach of the STEP knobs: plus or minus 5, 2 or 1 octaves (three lights). Hold: the SEQ 1 and SEQ 2 jacks output the full plus or minus 5 whatever the setting (the oscillators keep the chosen range). Hold again to undo.

### FILTER

- **CUTOFF**: low-pass cutoff, 20 Hz to 20 kHz. The filter has four poles (24 dB per octave).
- **RESONANCE**: boosts the cutoff region. Past about two-thirds of the travel it rings by itself, and it "chirps" on the way there. Bass thins as it rises.
- **VCF EG AMOUNT**: how much the filter envelope moves the cutoff. Centre is none, clockwise opens the filter on each trigger, counter-clockwise closes it.

### VOLUME

- **VOLUME**: output level, after the amplifier. It feeds both the audio OUT and the VCA jack. The VCA envelope rises to this level.

### POLYRHYTHM

- **RHYTHM 1 to RHYTHM 4**: each divides the base clock by a whole number, `/1` (fully clockwise, every pulse) to `/16` (fully counter-clockwise).
- **SEQ 1** and **SEQ 2** buttons (two rows under the knobs): light them to let that RHYTHM drive that sequencer. A rhythm can drive one sequencer, both or neither. A sequencer with no rhythm lit never moves.

### TRANSPORT

- **TEMPO**: the base clock, 20 to 3000 BPM (0.33 to 50 pulses a second, one pulse per beat). The middle is about four pulses a second. A clock at the CLOCK jack or a MIDI clock replaces it.
- **PLAY**: lit means the sequencers and rhythms run. It also gates the CLOCK output.
- **RESET**: sets both sequencers back to step 1 and the rhythms to their start. While held, the sequencers stay on step 1 and the envelopes keep firing; NEXT still moves them on.
- **NEXT**: moves the sequencers on one step now, running or stopped. It does not fire the envelopes (except while RESET is held).
- **EG**: three states. Off: sequencer steps do not fire the envelopes (silent unless you use TRIGGER or Held). On: every step fires both envelopes. Held (hold the button until it blinks): both envelopes stay open at maximum, a steady drone. Press again to leave.
- **TRIGGER**: with EG on, fires both envelopes. With EG off, it is a gate: the envelopes stay open while you press it. With EG Held, it does nothing.

### MIXER

- **SEQ 1 > OSC 1**, **SEQ 1 > SUB 1**, **SEQ 1 > SUB 2** and **SEQ 2 > OSC 2**, **SEQ 2 > SUB 1**, **SEQ 2 > SUB 2**: choose what each sequencer changes (the assign buttons). OSC moves the VCO pitch, and its subs follow. SUB 1 or SUB 2 changes that sub's divider number instead. Any combination works.
- **VCO 1 LEVEL**, **VCO 2 LEVEL**, **VCO1 SUB1 LVL**, **VCO1 SUB2 LVL**, **VCO2 SUB1 LVL**, **VCO2 SUB2 LVL**: the six mixer levels (each VCO has its own pair of subs). Near maximum the mixer distorts warmly.
- **QUANTIZE**: one button for both VCOs. Each press cycles Off, 12-ET, 8-ET, 12-JI, 8-JI (four lights). Hold: the SEQ 1 and SEQ 2 jacks stop being quantized (the oscillators stay quantized). See section 4.

### ENVELOPES

- **VCF ATTACK**, **VCF DECAY**: the filter envelope. Attack 1 ms to 10 s, decay 5 ms to 10 s.
- **VCA ATTACK**, **VCA DECAY**: the amplifier envelope, same ranges.
- While an envelope is in its attack, a new trigger is ignored. After the attack it restarts.

## 4. How the subharmonics work

A sub oscillator counts the cycles of its VCO and plays one cycle for every N of them. So its pitch is the VCO's pitch divided by N, and it stays locked to the VCO.

Example with VCO 1 FREQ on A at 440 Hz (the knob reaches C4 and up; lower pitches come from a negative sequencer step):

| SUB setting | Divider | Frequency | Interval below the VCO |
|---|---|---|---|
| `/1` | 1 | 440 Hz | unison |
| `/2` | 2 | 220 Hz | one octave |
| `/3` | 3 | 146.7 Hz | octave and a fifth |
| `/4` | 4 | 110 Hz | two octaves |
| `/5` | 5 | 88 Hz | two octaves and a major third |
| `/6` | 6 | 73.3 Hz | two octaves and a fifth |
| `/8` | 8 | 55 Hz | three octaves |

Use SUB 1 at `/2` and SUB 2 at `/3` and you hear 440, 220 and 146.7 Hz together: an octave and a fifth stacked. The row of subs `/1`, `/2`, `/3`, `/4`, `/5` is the harmonic series turned upside down, an undertone series, so it has a "minor" colour.

The subs follow the VCO. Move the VCO up an octave and every sub moves with it, keeping the ratio. Change a sub's divider number during play and the pitch jumps to the new ratio. A new number takes effect at the end of the current sub cycle.

Above about 10 kHz the subs are not accurate. The knob, sequencer and keys cannot take the VCO higher than that; a cable into the VCO jack can.

**Quantizer.** QUANTIZE snaps pitch to a scale, for both VCOs. The knob, the STEP knobs and incoming MIDI notes are snapped to the nearest scale note, with C as the root.

- 12-ET: all twelve semitones, equal temperament.
- 8-ET: an eight-note major scale in equal temperament.
- 12-JI: twelve notes tuned by simple ratios (just intonation).
- 8-JI: the major scale in just ratios (1/1, 9/8, 5/4, 4/3, 3/2, 5/3, 15/8, 2/1).

Just intonation makes the VCO and its subs agree: fifths and thirds beat much less. Cables into the VCO jacks are not quantized.

## 5. Sequencers and rhythm generators

**The clock.** One base clock ticks at the TEMPO rate. A clock at the CLOCK input replaces it, and a MIDI clock replaces both (six MIDI ticks make one base pulse, which is one sixteenth note).

**The dividers.** Each RHYTHM knob counts base pulses and fires on every Nth one. `/1` fires on every pulse, `/3` on every third.

**Driving the sequencers.** The SEQ 1 and SEQ 2 buttons under each RHYTHM knob connect it to a sequencer. A sequencer takes a step whenever one of its connected rhythms fires. Each sequencer has four steps and then wraps. Two sequencers are separate: they do not chain into eight steps.

By default (OR logic) a sequencer steps on any pulse from any connected rhythm. Example, sequencer 1 with RHYTHM 1 on `/2` and RHYTHM 2 on `/3`: it steps on base pulses 0, 2, 3, 4, 6, 8, 9, 10, 12 and so on, an uneven pattern that repeats every 6 pulses. With XOR logic (set in Settings) a step happens only when exactly one connected rhythm fires, so pulses 0 and 6, where both fire, are skipped.

Rhythms `/2`, `/3`, `/5` and `/7` on one sequencer repeat only after 210 pulses. Rhythms `/3` and `/4` on one sequencer and `/5` on the other give two patterns that realign only every 60 pulses. This is where the polyrhythm comes from.

**What a step does.** A step moves the sequencer to the next of its four STEP knobs. What changes depends on its ASSIGN buttons: the VCO pitch (OSC), SUB 1's divider, SUB 2's divider, or any mix. With EG on, every step of either sequencer also fires both envelopes.

**Transport.**
- **PLAY** starts the clock and the rhythms. On TEMPO the first pulse comes at once and plays step 1. On an outside or MIDI clock the start waits for the next pulse.
- **PLAY off** stops them. The CLOCK output is silent while stopped.
- **RESET** returns the sequencers to step 1. While playing they restart on the next pulse. While stopped they wait for PLAY.
- **NEXT** moves both sequencers on by one step, even when stopped.

## 6. The patch bay

The bay is on the right of the panel, 8 rows by 4 jacks. Drag from one jack to another to make a cable. Inputs and outputs are marked differently. An input with a cable plugged in loses its built-in connection. Voltage inputs use 1 volt per octave unless stated.

**Inputs**

- **VCO 1** (in): pitch CV. Adds to the knob and sequencer 1. It is also the source for VCO 2 (see next).
- **VCO 2** (in): pitch CV for VCO 2. Without a cable, it takes whatever is on the VCO 1 input.
- **VCO 1 SUB**, **VCO 2 SUB** (in): sets the divider number of both subs of that VCO, about 1.6 steps per volt. Add to the knob; set the knob mid-way to go both ways.
- **VCO 1 PWM**, **VCO 2 PWM** (in): pulse width of that VCO and its subs, from narrow to wide over plus or minus 5 V. You hear it only with a square wave. Without a cable it takes the VCO's own SUB 1 saw, with WAVE in the middle.
- **VCA** (in): adds to the VCA envelope; 0 to 8 V is silence to full.
- **CUTOFF** (in): filter cutoff CV, 5 octaves each way. Adds to the knob and the envelope.
- **PLAY** (in): a rising edge starts, a falling edge stops.
- **RESET** (in): a rising edge resets. Held high, it holds the sequencers on step 1.
- **TRIGGER** (in): a rising edge fires both envelopes.
- **RHYTHM 1 to RHYTHM 4** (in): sets that rhythm's divider number, about 1.6 steps per volt.
- **CLOCK** (in): each rising edge is a base pulse. It overrides TEMPO. Without a cable, the clock is the internal one.
- **MIDI IN** (in): shows a light when MIDI arrives. It takes no cable; MIDI comes from the browser.

**Outputs**

- **VCA** (out): the sound after VOLUME.
- **VCO 1**, **VCO 2** (out): the oscillator by itself, before the mixer.
- **VCO 1 SUB 1**, **VCO 1 SUB 2**, **VCO 2 SUB 1**, **VCO 2 SUB 2** (out): each sub by itself.
- **VCA EG**, **VCF EG** (out): the envelopes, 0 to 8 V.
- **SEQ 1**, **SEQ 2** (out): the current step as a pitch CV, plus or minus 5 V at most, after QUANTIZE and SEQ OCT.
- **SEQ 1 CLOCK**, **SEQ 2 CLOCK** (out): a pulse at each step of that sequencer.
- **CLOCK** (out): the current clock, only while playing.
- **TRIGGER** (out): a short pulse each time the envelopes fire.

**Three useful patches**

1. **Sequencer into the filter.** Cable **SEQ 1** (out) to **CUTOFF** (in). The steps now also open and close the filter. Turn CUTOFF down a bit and VCF EG AMT to the centre to hear it clearly.
2. **Envelope on the pulse width.** Set VCO 1 WAVE to the top (square). Cable **VCF EG** (out) to **VCO 1 PWM** (in). Each step now gives a sweeping pulse width.
3. **One sequencer plays both VCOs, in different ways.** Cable **SEQ 1** (out) to **VCO 2** (in). Both VCOs now follow sequencer 1. Light **SEQ 2 > SUB 1** and sequencer 2 changes VCO 2's sub divider at the same time.

## 7. Playing it

**Notes.** Computer keys (A W S E D F T G Y H U J K ...; Z and X move the octave) and MIDI keyboards play it. A note is an offset from C4 added to both VCOs, so both oscillators and their subs play the note.

- **Stopped:** a note plays both VCOs and fires the envelopes for as long as you hold the key. With the knob fully counter-clockwise, the note sounds at its own pitch. It plays one voice (not polyphonic). Which held note wins is the note priority: last, lowest or highest (a Setting).
- **Running:** a note does not play. It **transposes the running sequence** by its distance from C4. The transposition stays after you let go, until the next note. Quantize applies after the transposition.

Notes do not need EG on. Keys gate the envelopes themselves while stopped.

**MIDI clock and transport.** A MIDI clock overrides TEMPO and the CLOCK jack while it comes. MIDI start plays from the top, stop stops, continue resumes. These can be turned off in Settings (MIDI start and stop).

**MIDI control changes** (on the chosen channel):

| CC | Does |
|---|---|
| 4 and 36 | VCO 1 pitch, fine and coarse pair, plus or minus 2.5 octaves added to the knob |
| 12 and 44 | VCO 2 pitch, the same |
| 103, 104 | VCO 1 SUB 1 and SUB 2 divider (0 to 127 in 16 bands: 0 is `/16`, 127 is `/1`) |
| 105, 106 | VCO 2 SUB 1 and SUB 2 divider |
| 23 and 55 | VCF ATTACK |
| 24 and 56 | VCF DECAY |
| 28 and 60 | VCA ATTACK |
| 29 and 61 | VCA DECAY |
| 113 | Rhythm logic: 0 to 63 OR, 64 to 127 XOR |
| 91 | Note priority: 0 to 42 low, 43 to 85 high, 86 to 127 last |
| 120, 123 | All notes off |

CCs for the envelope times and sub dividers move the panel knob itself. There is no pitch bend.

**Settings** (the Settings button on the page):
- MIDI channel: Omni or 1 to 16 (default 1).
- Fine tune: plus or minus 50 cents, both VCOs.
- Rhythm logic: OR or XOR.
- Note priority: last, lowest, highest.
- MIDI start and stop: on or off.
- Values under the knobs: show numbers, or only in a bubble when you touch a knob.
- Seed: the start phases of the oscillators, so a render repeats exactly.

## 8. On the desk

Add Colander from the Add menu at `/desk/`. Each item has its own panel and bay.

- **Audio:** only what is patched into the **Output** item is heard: an instrument with no audio cable is silent. To route it, click its **OUT**, then an **IN** on the Output or another item (an effect pedal, say, itself patched into the Output), or drag between them.
- **MIDI channel:** each item has its own MIDI channel selector (off, all, or 1 to 16). Set Colander to a channel and a MIDI keyboard or the desk's sequencer on that channel plays it.
- **Computer keys:** they play the item marked **Keys**, which is the last one you touched. The floating Keyboard button shows the same keys on screen.
- **Desk clock:** click **⏱ Desk clock** on the item and its clock follows the desk transport. PLAY and STOP on the desk run the sequencers, and the desk tempo sets the pulse rate (as MIDI clock, 24 per beat, six ticks per Colander pulse). Click it again to run on its own TEMPO. The top bar's **Clock** menu switches several at once.
- **CV cables:** you can drag a cable from a jack of Colander's bay to a jack of another item's bay: for example Colander's **SEQ 1** to another instrument's pitch input. A cable you make this way replaces that input's own cable.
- **Recipe.** On the desk, add Recipe (Add, then Sequencers, then Recipe) and aim a track at Colander to play it from Recipe's steps. Recipe's lock lanes and LFOs can move any of Colander's knobs, step by step; see `recipe.md`. If Colander follows the desk clock, its own sequencer runs on PLAY and transposes its own pattern with incoming notes instead of playing them. To let Recipe play it, take it off the desk clock (Recipe's ⏱ button on that track does this). Ferment, the desk's algorithmic sequencer (Add, then Sequencers, then Ferment), plays Colander the same way: pick Colander in its PLAYS menu; see `ferment.md`.

## 9. Patch recipes

All start from the init panel: VOLUME at the middle, EG on, PLAY lit.

1. **Undertone chord drone.** EG on, then hold it until it blinks (Held). Set VCO 1 FREQ to C4 area, **VCO1 SUB1 LVL** and **VCO1 SUB2 LVL** to the middle, **VCO1 SUB1 FREQ** `/2`, **VCO1 SUB2 FREQ** `/3`. Lower CUTOFF a little. Do not press PLAY. You hear the VCO, an octave below and an octave plus a fifth below.
2. **Polyrhythm riff.** RHYTHM 1 `/2`, RHYTHM 2 `/3` (both SEQ 1), RHYTHM 3 `/5` (SEQ 2 lit). OSC 1 and OSC 2 lit in the ASSIGN groups. Set SEQ OCT to plus or minus 1 octave and turn QUANTIZE to 12-ET. Spread the steps. Raise **VCO 2 LEVEL**. PLAY.
3. **Sub bass line.** Turn **VCO 1 LEVEL** down to zero. Raise **VCO1 SUB1 LVL**. Light **SEQ 1 > SUB 1**. Rhythm 1 `/2` on SEQ 1. The steps now change SUB 1's divider only, so the bass moves in undertones of a fixed VCO.
4. **Filter ping kick.** VCO 1 WAVE top (square). RESONANCE about 0.7 of the way, CUTOFF low, VCF EG AMT high, VCF DECAY short, VCA DECAY short, SUB 1 FREQ `/16` with its level up. RHYTHM 1 `/4` on SEQ 1. PLAY.
5. **Chirps.** RESONANCE just under the self-oscillation point, CUTOFF at the middle, VCF EG AMT at about three o'clock, VCF DECAY short. RHYTHM 1 `/1`, RHYTHM 2 `/3`, RHYTHM 3 `/4` all on SEQ 1. Each step makes the filter chirp.

Factory programs to start from: **Undertone Organ**, **Pentagon Riff**, **Ping Kick**, **Slow Beating Drone**, **PWM Pad**, **Just Fifths**, **Eight-Step Walk**, **Sub Bass Steps**, **Glass Undertones**, **Hocket**, **Resonant Chirp**, **Ratio Swell**.

## 10. Troubleshooting

- **No sound.** Press Start audio. Raise VOLUME (it starts at zero) and VCO 1 LEVEL. With EG off the amplifier stays closed: turn EG on, hold TRIGGER, or put EG in Held.
- **PLAY is lit but the pitch never changes.** Check three things. At least one RHYTHM's SEQ 1 or SEQ 2 button must be lit. The ASSIGN buttons (OSC, SUB 1, SUB 2) must be lit. The STEP knobs must be away from the centre.
- **A sequencer is stuck.** If no RHYTHM is lit for it, it never moves. If RESET is held (or the RESET jack is high), it stays on step 1.
- **Keys do nothing while PLAY is lit.** While running, keys only transpose. Stop the sequencers to play notes. On the desk, check that Colander is marked Keys and that the MIDI channel matches.
- **It runs at the wrong speed or will not follow the desk.** A cable at the CLOCK input or a MIDI clock overrides TEMPO. Remove the cable, or turn off the **⏱ Desk clock** toggle.
- **It sounds out of tune.** QUANTIZE moves notes to the nearest scale degree. Turn it off to play freely, or choose a just-intonation mode for pure ratios. Check Fine tune in Settings.
