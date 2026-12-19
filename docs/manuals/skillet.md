# Skillet: user manual

## 1. What it is

Skillet is a mono synthesizer with a 32-step sequencer and a patch bay. It has one oscillator, a noise source, a 24 dB/oct filter that is low-pass or high-pass, one LFO, one envelope and an amplifier. The patch bay has 32 jacks. You can run cables between them to change how the parts talk to each other. Without cables it is a normal, ready-to-play synth.

It plays one note at a time. You play it with the computer keys, a MIDI keyboard or the sequencer. It runs on its own page (`/skillet/`) and as an item on the desk (`/desk/`).

Knobs run from 0 to 10. Panel legends are printed in CAPITALS below; this manual uses them as written. Its design follows an original hardware semi-modular synth, which this manual calls "the original".

## 2. Quick start

1. Open `/skillet/` and press **Start audio**. Browsers stay silent until you do.
2. Pick a sound from the program menu at the top, for example **Glide Lead**. Or keep the default panel.
3. Play it. Press the computer keys `A W S E D F T G Y H U J K` (a piano row from C to the next C). Press **Z** and **X** to go an octave down or up. Or play a MIDI keyboard (see section 6).
4. Shape the sound. Turn CUTOFF to open or close the filter. Turn RESONANCE for a sharper edge. Turn DECAY for longer or shorter notes. The values show in a bubble as you turn a knob.
5. Run a sequence. Pick **Step Bass** or **Acid Steps** from the program menu and press **RUN / STOP (REC)**. The step lights run. Press it again to pause.
6. Make your own. Make sure the sequencer is stopped. Press SHIFT and, within a second, tap **RUN / STOP (REC)** (hold SHIFT with the mouse by Alt-clicking it). Play notes: each one is written to the next step. Press **RUN / STOP (REC)** to end, then press it again to hear your pattern. Section 4 has the details.

## 3. The panel

### Row 1: the voice

**OSCILLATOR**
- **FREQUENCY**: tunes the oscillator by a little more than one octave either way. Centre is in tune.
- **VCO WAVE**: PULSE (up) or SAW (down). Sends that wave to the mixer. Both waves are always on their own jacks.
- **PULSE WIDTH**: the width of the pulse wave, from very thin to very wide. Centre is a square wave.

**MIXER**
- **MIX**: all the way left is the oscillator alone. All the way right is noise (or the signal at EXT. AUDIO). In between is a blend.

**FILTER**
- **CUTOFF**: the filter frequency, 20 Hz to 20 kHz.
- **RESONANCE**: emphasis at the cutoff. Above about 3 o'clock the low-pass filter whistles on its own.
- **VCF MODE**: HI PASS (up) or LOW PASS (down). Low-pass is the normal sound. High-pass thins the bass out.

**AMPLIFIER**
- **VCA MODE**: EG (down) lets the envelope shape each note. ON (up) holds the amplifier open, for drones.
- **VOLUME**: the output level.

### Row 2: glide and modulation

- **GLIDE**: how long the pitch takes to slide between notes. Fully left is off. Works for keys, MIDI and the sequencer (a sequencer step glides only if its glide flag is set).

**VCO MOD** moves the oscillator.
- **VCO MOD SOURCE**: EG / VCO MOD (up) or LFO (down). Up uses the envelope, or the cable in the VCO MOD jack if there is one.
- **VCO MOD AMOUNT**: how much of the source. Low settings give vibrato (on frequency) or chorus-like movement (on pulse width). High settings jump octaves.
- **VCO MOD DEST**: PULSE WIDTH (up) or FREQUENCY (down).

**FILTER MOD** moves the cutoff.
- **VCF MOD SOURCE**: EG (up) or LFO (down).
- **VCF MOD AMOUNT**: how far the source moves the cutoff.
- **VCF POLARITY**: + (up) or - (down). With - the envelope closes the filter instead of opening it. With +, set CUTOFF to the lowest wanted frequency; with -, to the highest.

### Row 3: time, LFO, envelope

- **TEMPO / GATE**: the sequencer speed, 20 to 300 BPM. While you edit a step it sets that step's gate length. With SHIFT it sets swing. With KB or STEP held it sets the clock division. See section 4.
- **LFO RATE**: from 0.1 Hz up to audio rate.
- **LFO WAVE**: SQUARE (up) or TRIANGLE (down). This picks the wave the mod switches use. Both waves are always on their own jacks.

**ENVELOPE** (one envelope, used by the amplifier and as a modulation source)
- **ATTACK**: time to rise, 1 ms to 3 s.
- **SUSTAIN**: ON (up) holds the envelope at the top while the key is down. Overlapping notes do not retrigger (legato). OFF (down) makes the envelope fall by itself after the attack, and every note retriggers.
- **DECAY**: time to fall, 1 ms to 7 s. It is also the release time.
- **VC MIX**: a small DC mixer for the patch bay only. It crossfades the MIX 1 and MIX 2 jacks. It is not wired to the voice.

### Row 4: sequencer and keys

These are described in section 4. In short:
- **HOLD / REST**, **RESET / ACCENT**, **PATTERN (BANK)**, **RUN / STOP (REC)** and **(SHIFT)** are the control buttons.
- **(KB)** and **(STEP)** are the arrows: octave down and up, or the mode.
- **PAGE 1-8**, **PAGE 9-16**, **PAGE 17-24**, **PAGE 25-32** and **SET END** are the upper row of the 13 keys. They are also the page buttons.
- **1** to **8** are the lower row of the keys. They are also the eight step buttons.
- Lights show the page, the eight steps and the tempo.

## 4. The 32-step sequencer

### Basics

- A pattern has up to 32 steps. Each step holds a note, a gate length, an accent, a rest, a glide flag and a ratchet count.
- Steps show eight at a time. **PAGE 1-8**, **PAGE 9-16**, **PAGE 17-24** and **PAGE 25-32** are the four pages.
- There are 64 pattern slots: 8 banks of 8.
- A new pattern is empty and one step long until you write to it.
- **RUN / STOP (REC)** starts and pauses. A second press goes on from the next step. The pattern loops at its last step.
- **RESET / ACCENT** goes back to step 1 while running.
- **HOLD / REST** repeats the current step for as long as you hold it.

### Two modes

- **KB mode** (the start mode): the keys play the synth. You can record and edit steps. Choose it with SHIFT + (KB).
- **STEP mode**: the step buttons switch steps on and off. Choose it with SHIFT + (STEP).

### SHIFT

Many things need SHIFT held with another control. With a mouse, press the button with Alt held (Option on a Mac). That keeps it down for your next press. Right-click holds it until you click it again. Esc lets go. On a touch screen, touch SHIFT to lock it, or use two fingers. On the computer keyboard, Shift is SHIFT.

While SHIFT, KB or STEP is held, the TEMPO and GLIDE knobs show their second function. When you let go they show their own value again.

### Recording notes (KB mode)

1. Stop the sequencer.
2. Press SHIFT + **RUN / STOP (REC)** and let go within one second. The tempo light turns solid yellow.
3. Play a note. It goes into step 1. Each following note or rest goes into the next step.
4. Press **HOLD / REST** to write a rest.
5. Hold a key and play the next one to tie them: the first note is held into the next step. A tie to the same note keeps it going. A tie to another note is legato.
6. Press **RUN / STOP (REC)** to stop recording.

Each new step takes the gate length of the step before it. A step you have just written can be changed straight away (next section).

### Editing one step

- Press SHIFT + a step button (1 to 8) to pick that step on the current page. SHIFT + a page button changes the page. Press the same combination again to stop editing. While the sequencer is stopped, the step's note sounds.
- While a step is picked (or just written during recording):
  - play a key (or MIDI note) to change its note;
  - **RESET / ACCENT** toggles its accent;
  - **HOLD / REST** toggles a rest;
  - turn **TEMPO / GATE** for the gate length, 1/8 to 8/8 of the step (8/8 is a tie);
  - turn **GLIDE** above zero to make the step glide, and fully left to turn it off (the time is the panel's GLIDE; the glide needs the step before it to be tied);
  - hold SHIFT and turn **GLIDE** for the ratchet, 1 to 4 notes in the step.
- Sequencer gates sound as set only with SUSTAIN ON.
- **End of the pattern:** press SHIFT + SET END, then SHIFT + the page button, then SHIFT + the step button. Recording past the end also moves it.

### STEP mode

- A step button switches that step on or off. An off step is a rest.
- Page buttons change the page. Press the same page again to let the lights follow the playing step.
- **SET END**, then a step button, sets the end.
- (KB) and (STEP) rotate the whole pattern one step left or right.
- SHIFT + a step button edits a step as in KB mode. While it is picked, the step and page buttons are the 13 keys again, and the arrows are the octave.

### While it runs

None of these are stored.
- Press a key: the pattern transposes from the next step. The low C of octave 4 means no transposition. It stays until you press another key.
- SHIFT + **RESET / ACCENT**: accents every step.
- SHIFT + **HOLD / REST**: mutes the output while the steps still advance.
- SHIFT + **GLIDE** (turn the knob): repeats every note 1 to 4 times.
- Hold (KB) and (STEP) together and press step **1**, **2**, **3** or **4**: plays the pattern forward, in reverse, as a pendulum or randomly. This is not stored with the pattern.

### Accent, swing and clock

- **Accent** gives a step a short boost in loudness and brightness.
- **Swing:** hold SHIFT and turn **TEMPO / GATE**. Centre is none. Right delays the off-beats, left pulls them in.
- **Swing interval:** hold (KB) or (STEP) and turn **GLIDE**. This is the note value where the swing alternates.
- **Clock division:** hold (KB) or (STEP) and turn **TEMPO / GATE**. It sets how long a step is, from 2/1 to 1/64, each straight, dotted or triplet (24 values). A new pattern is 1/16. Setting the division also resets the swing interval.
- A BPM counts quarter notes.
- Tempo, division, swing amount and swing interval are saved with the pattern.

### Pattern memory

- **Pick a pattern:** hold **PATTERN (BANK)** and press a step button (1 to 8). Hold SHIFT as well to pick the bank. The arrows move one pattern at a time too. A new pattern waits for the current one to finish (setting *Delay pattern change*).
- **Save:** hold SHIFT + **RUN / STOP (REC)** for about one second. The save function begins with the current slot as the destination. Pick the destination with SHIFT + a step button (or the arrows; with **PATTERN (BANK)** held, the bank). Press SHIFT + **RUN / STOP (REC)** to save, or **RUN / STOP (REC)** alone to cancel.
- **Restore** the saved pattern: **PATTERN (BANK)** + **RESET / ACCENT**.
- **Clear** the active pattern: SHIFT + **RESET / ACCENT** + **PATTERN (BANK)**.
- *Save mode* (Settings): Manual (the default), Auto save (a pattern is saved when you change to another) or Write protect.
- Slots are kept in your browser. In Settings, *Export memory* writes all 64 to a file and *Import memory* reads one back. A program also stores the active pattern with its sound.

### Extended step view

In Settings, turn on *Extended*. A grid of all 32 steps appears under the panel. You can edit each step's note, gate, accent, rest, glide and ratchet directly. The original has no such view.

### Tempo, clock and MIDI clock

- It runs on its own clock (TEMPO knob) unless something else drives it.
- It follows incoming **MIDI clock** and MIDI start, stop and continue (both can be switched off in Settings). TEMPO then becomes a divider: clockwise is faster steps. When the clock stops, **RUN / STOP (REC)** starts the internal clock again.
- A cable in the **TEMPO** jack can clock it, and takes priority over MIDI and the internal clock. Setting *TEMPO jack* chooses what the cable does: tempo CV, a step per pulse (the default), a clock at a set PPQN, or a voltage that picks the step.

## 5. The patch bay

32 jacks sit in a grid at the right: 18 inputs and 14 outputs. Outputs are printed in inverted legends. Gate inputs are circled.

**To patch:** drag from an output jack to an input jack. Or click one jack, then the other. To remove a cable, tap its input and press Delete, or use the cable list's Remove button. An input holds one cable. An output can feed many inputs. A cable into an input replaces what was normally there. The **Dummy plug** is a plug with no cable: the input it goes in reads 0 V.

Voltages are ±5 V for audio and CV, and 0 to +5 V for gates. One volt per octave is used for pitch.

| Row | Jack 1 | Jack 2 | Jack 3 | Jack 4 |
|---|---|---|---|---|
| 1 | EXT. AUDIO in | MIX CV in | VCA CV in | VCA out |
| 2 | NOISE out | VCF CUTOFF in | VCF RES in | VCF out |
| 3 | VCO 1V/OCT in | VCO LIN FM in | VCO SAW out | VCO PULSE out |
| 4 | VCO MOD in | LFO RATE in | LFO TRI out | LFO SQ out |
| 5 | MIX 1 in | MIX 2 in | VC MIX CTRL in | VC MIX out |
| 6 | MULT in | MULT 1 out | MULT 2 out | ASSIGN out |
| 7 | GATE in | EG out | KB out | GATE out |
| 8 | TEMPO in | RUN/STOP in | RESET in | HOLD in |

What each one does:

- **EXT AUDIO** (in): audio into the right side of MIX. Normally it is the noise. A cable replaces the noise. A plug with no source silences that side.
- **MIX CV** (in): adds to the MIX knob. About 5 V at centre sweeps the whole blend.
- **VCA CV** (in): adds to the amplifier level. Use 0 to +8 V in EG mode, or an LFO in ON mode for tremolo.
- **VCA** (out): the sound after VOLUME.
- **NOISE** (out): white noise.
- **VCF CUTOFF** (in): adds to the cutoff, one octave per volt.
- **VCF RES** (in): adds to the resonance.
- **VCF** (out): the filter output.
- **VCO 1V/OCT** (in): oscillator pitch, one volt per octave. It adds to FREQUENCY, the keys and the mod.
- **VCO LIN FM** (in): linear FM, for bell and metal tones at audio rate.
- **VCO SAW**, **VCO PULSE** (out): the raw oscillator waves.
- **VCO MOD** (in): replaces the envelope as the up position of VCO MOD SOURCE. VCO MOD AMOUNT scales it.
- **LFO RATE** (in): adds to LFO RATE, one octave per volt.
- **LFO TRI**, **LFO SQ** (out): the two LFO waves.
- **MIX 1**, **MIX 2** (in): the two DC inputs of VC MIX. MIX 1 is 0 V and MIX 2 is +5 V when nothing is plugged in.
- **VC MIX CTRL** (in): adds to the VC MIX knob.
- **VC MIX** (out): the blend of MIX 1 and MIX 2. With nothing plugged in it is a 0 to +5 V level set by the knob, a handy manual control voltage.
- **MULT** (in), **MULT 1**, **MULT 2** (out): a splitter. One signal in, two copies out.
- **ASSIGN** (out): a chosen source. The default is the sequencer clock. Settings lists 16: accent, clocks (full, half, quarter), step ramp, saw and triangle, random per step, a pulse on step 1, and MIDI velocity, pressure, pitch bend and CC 1, 2, 4 and 7.
- **GATE** (in): a gate from another source plays the envelope. It is combined with the keys' own gate.
- **EG** (out): the envelope, 0 to 7.5 V.
- **KB** (out): the pitch (after glide and bend), 1 V per octave.
- **GATE** (out): the key or sequencer gate.
- **TEMPO** (in), **RUN/STOP** (in), **RESET** (in), **HOLD** (in): clock and transport from outside. Gates need about 3 V to count as high.

### Three useful patches

1. **The filter follows the keys.** Patch KB out to VCF CUTOFF in. High notes get brighter and low notes darker. Set VCF MOD AMOUNT low so the envelope does not fight it. (This is how Step Bass works.)
2. **Tremolo.** Set VCA MODE to ON. Patch LFO TRI out to VCA CV in. Turn LFO RATE to about 6. The sound gets a deep, even tremolo. Try LFO SQ for a chopped one.
3. **Saw and pulse together.** Set VCO WAVE to SAW. Patch VCO PULSE out to EXT. AUDIO in. Turn MIX to about 5. You get a fat sound from both waves, with PULSE WIDTH to vary the pulse.

## 6. Playing it

### Computer keys

On the `/skillet/` page the 13 keys of the panel are your computer keys: `A W S E D F T G Y H U J K` from C up to the next C. **Z** is the octave-down arrow (KB) and **X** the octave-up arrow (STEP). **Shift** is SHIFT. They press the panel's own buttons, so in recording and step editing they write notes. You can change the key layout in Settings.

### MIDI keyboard

Press **Start audio**. The page also starts MIDI (a browser with Web MIDI is needed, for example Chrome or Edge). The status line lists your inputs.

- **Notes.** With the sequencer stopped, notes play the voice. Only one note plays at a time (the last one you pressed). Let go and the earlier held note returns.
- **Legato.** With SUSTAIN ON, overlapping notes do not retrigger the envelope. With SUSTAIN OFF every note retriggers.
- **Glide.** The GLIDE time applies to every note change from keys and MIDI.
- **Accent.** Velocity does not change the loudness of the voice. A velocity of 96 or more sets the accent on the step you are recording or editing. Lower velocity clears it.
- **While the sequencer runs**, notes transpose the pattern (C below middle C is no change).
- **While recording or editing a step**, notes write the pattern.
- **Pitch bend:** plus or minus one octave by default. To set it, send RPN 0 (CC 101 = 0, CC 100 = 0, then CC 6 = 0 to 12 semitones).
- **CC 5:** glide time, until you touch the GLIDE knob again. **CC 65:** glide on (64 or more) or off. **CC 64:** sustain pedal. **CC 120 / 123:** all notes off.
- **CC 1, 2, 4, 7** and **channel pressure** go only to the ASSIGN jack, when ASSIGN is set to one of them.
- **Program change 1 to 64:** picks that pattern slot. **71 to 86** picks the ASSIGN source.
- **MIDI clock, start, stop, continue:** drive the sequencer (section 4).

### Settings

The Settings button opens a sheet:
- ASSIGN output, MIDI channel (Omni or 1 to 16; the default is 1);
- TEMPO jack mode, clock in and out PPQN, TEMPO jack 0 to +5 V;
- save mode, delay pattern change, load saved timing;
- follow MIDI clock, follow MIDI start/stop, clock output swing, accent out CV only;
- values under the knobs (otherwise the value shows in a bubble);
- MIDI out and its port (an extra: while the sequencer runs, its notes go out as MIDI);
- computer key layout, Extended view, memory export and import.

Settings apply to every program and are kept in your browser.

## 7. On the desk

Add Skillet from the **Add** menu on `/desk/`. It shows the same panel with its bay, program menu and step lights.

- **Audio.** Skillet has an audio **OUT** jack. Click it, then an IN (or drag between them), to run it to an effect or the **Output** item. With no audio cable it is silent: only what is patched into the Output is heard.
- **MIDI channel.** Each desk item has its own MIDI menu. It starts on *MIDI off*. Choose *MIDI all* or a channel from 1 to 16. Two items on different channels can play different parts from one keyboard.
- **Computer keys.** They play the item marked **Keys**, the last one you touched, while its sequencer is stopped. On the desk they play notes directly (they do not press panel buttons). The **Keyboard** button in the top bar shows a clickable keyboard for the same item.
- **Pattern memory.** It is the same 64 slots as on the Skillet page. A save on the desk is kept for both.
- **Desk clock.** Each clocked item has an **⏱ Desk clock** button (also in the top bar's Clock menu). When it is on, Skillet follows the desk's PLAY / STOP and tempo, as MIDI clock. It runs at its own clock division. Outside MIDI clock then does not reach it directly. When off, it runs on its own TEMPO.
- **CV cables.** You can drag from a jack on Skillet's bay to a jack on another item's bay. For example, patch one Skillet's KB and GATE out to another instrument's pitch and gate inputs. A desk cable replaces any cable the input already had.
- **Recipe.** On the desk, add Recipe (Add, then Sequencers, then Recipe) and aim a track at Skillet to play it from Recipe's steps. Recipe's lock lanes and LFOs can move any of Skillet's knobs, step by step; see `recipe.md`. If Skillet follows the desk clock, its own sequencer runs on PLAY, and in record mode it records incoming notes into its sequencer. To let Recipe play it, take it off the desk clock (Recipe's ⏱ button on that track does this). Ferment, the desk's algorithmic sequencer (Add, then Sequencers, then Ferment), plays Skillet the same way: pick Skillet in its PLAYS menu; see `ferment.md`.

## 8. Five sound recipes

Start each from the default panel. Choose the program menu's first entry or press the defaults. Lever positions: up or down as in section 3. Knobs are 0 to 10.

### Acid bass
- VCO WAVE: SAW. MIX 0. FREQUENCY 5.
- CUTOFF 2.5, RESONANCE 7.5, VCF MODE: LOW PASS.
- VCF MOD SOURCE: EG. VCF MOD AMOUNT 6. VCF MOD POLARITY: +.
- ATTACK 0. SUSTAIN: OFF. DECAY 3.5. VCA MODE: EG.
- GLIDE 2.
- Press **Z** twice for a low octave. Record a pattern with a few accents (**RESET / ACCENT** while recording) and a glide flag or two (turn GLIDE above zero on a step).
- Run it and turn CUTOFF while it plays. Resonance above 8 starts to whistle.

### Pluck
- VCO WAVE: PULSE. PULSE WIDTH 3. MIX 0.
- CUTOFF 3, RESONANCE 2.
- VCF MOD SOURCE: EG. VCF MOD AMOUNT 5. VCF MOD POLARITY: +.
- VCO MOD SOURCE: EG. VCO MOD DEST: PULSE WIDTH. VCO MOD AMOUNT 3.
- ATTACK 0. SUSTAIN: OFF. DECAY 3. VCA MODE: EG. GLIDE 0.
- Each note opens the filter and the pulse width, then they fall back. Shorten DECAY for a tighter pluck.

### Lead with glide
- VCO WAVE: SAW. MIX 0. CUTOFF 6, RESONANCE 2.
- VCF MOD SOURCE: EG. VCF MOD AMOUNT 2.
- ATTACK 1. SUSTAIN: ON. DECAY 4. VCA MODE: EG.
- GLIDE 4.
- VCO MOD SOURCE: LFO. VCO MOD DEST: FREQUENCY. VCO MOD AMOUNT 1.5. LFO RATE 5. LFO WAVE: TRIANGLE (vibrato).
- Play with overlapping keys: the pitch slides and the envelope does not retrigger. The **Glide Lead** program is a good starting point.

### Drone
- VCA MODE: ON (the amplifier stays open).
- VCO WAVE: PULSE. PULSE WIDTH 5. MIX 3 (a little noise). VOLUME 4.
- CUTOFF 4, RESONANCE 5.
- VCF MOD SOURCE: LFO. VCF MOD AMOUNT 3. LFO RATE 1.5. LFO WAVE: TRIANGLE.
- Play a low note once. The pitch stays on the last note you played. Use FREQUENCY and GLIDE to move it. The filter sweeps slowly by itself. Try **Slow Sweep** for a similar idea.

### Percussive blip
- VCO WAVE: PULSE. PULSE WIDTH 5. FREQUENCY 7. MIX 0.
- CUTOFF 6, RESONANCE 3.
- VCO MOD SOURCE: EG. VCO MOD DEST: FREQUENCY. VCO MOD AMOUNT 3.
- ATTACK 0. SUSTAIN: OFF. DECAY 2.5. VCA MODE: EG. GLIDE 0.
- Each note starts high and drops fast, like a tom or a zap. Raise MIX to add noise for a snare-like hit. Record a short pattern with rests and run it with a small ratchet (SHIFT + GLIDE while running).

## 9. Factory programs

Bouncing Octaves, Noise Burst, Tin Snare, Step Bass, High-Pass Ring, Chip Hits, Tom Run, Brass Stab, Thump Kick, Acid Steps, Slow Sweep, Glide Lead. Most carry a pattern, so press **RUN / STOP (REC)** to hear them. Programs also store the cables.

## 10. Troubleshooting

- **No sound.** Press **Start audio**. Check VOLUME. If VCA MODE is EG, a note must be held or the sequencer running, since the amplifier is closed between notes. Check CUTOFF is not at the far left and MIX is not at an empty EXT. AUDIO.
- **Keys do nothing, or they change the pattern.** If the sequencer runs, keys transpose it. If recording or editing a step, keys write notes. Press **RUN / STOP (REC)** to end recording, or SHIFT + the step again to leave a step. On the desk, click Skillet so it is the item marked **Keys**.
- **The pattern is only one step long.** A new pattern ends at step 1. Record more steps, or set the end (SHIFT + SET END, SHIFT + page, SHIFT + step).
- **MIDI does nothing.** Use Chrome or Edge, press **Start audio**, check the status line for your device and the channel setting (on the desk, the item's MIDI menu starts on *MIDI off*). A pattern slot message (program change 1 to 64) changes the pattern.
- **It will not follow my tempo knob.** Something else is the clock: MIDI clock in, a cable in the TEMPO jack (default mode: one step per pulse), or the desk clock toggle. Stop the external clock or switch the toggle off.
- **High-Pass Ring does not ring.** The original's high-pass feedback patch (VCF out to EXT. AUDIO) rings; here the loop cannot self-oscillate yet. The sound is still usable, but it is a known difference.
