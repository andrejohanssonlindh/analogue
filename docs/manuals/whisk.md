# Whisk: user manual

## 1. What it is

Whisk is a generative synthesizer. Its sound comes from one sine oscillator (the VCO), one triangle oscillator (the MOD VCO) that can frequency-modulate it, a ring modulator, a noise source and a four-channel mixer. That sound goes through a wavefolder and a filter, side by side or in series, and then to two envelopes and a crossfader. Two small sequencers, SEQ1 and SEQ2, play it. Each holds eight bits. A bit that is on plays a note, and a knob called CORRUPT keeps changing the pattern while it loops. You do not write melodies. You grow them, and you freeze the ones you like.

The panel has knobs, buttons and a patch bay of 32 jacks. Cables in the bay replace the built-in connections. Whisk follows the layout of a well-known hardware synth, with its own look and name. You find it at `/whisk/`, and as an item on the desk at `/desk/`.

Knobs run from 0 to 10. Noon is 5. The page shows a value in a bubble when you point at a knob or turn it.

## 2. Quick start

A fresh Whisk has all sixteen bits off, so it is silent until you give the sequencers something to play. The quickest start is a factory program.

1. Open `/whisk/` and press **Start audio**. Your browser needs this click before it makes sound.
2. In the Programs menu at the top, choose **First Steps**. It loads the knobs, the cables and the two sequences together.
3. Press **RUN**. The bit lights move and you hear a pattern. The red lights are bits that are on. The moving light is the play head.
4. Turn **CORRUPT 1** on SEQ1 up a little, to about 3. Over a few loops the notes change.
5. Turn **CORRUPT 1** back to 0. The loop now stays as it is.
6. Turn **VCW FOLD** up slowly and hear the tone brighten. When you like a pattern, set CORRUPT to 0 and hold **BUFFER** for a second to save it (see section 4).

To start from empty instead: press **TRIGGER** once to hear the envelope on its own. Then with the sequencers stopped, press **BIT FLIP 1** on SEQ1 to turn the current bit on, press **ADVANCE** to move to the next one, and repeat. Set **EG TRIG MIX** to noon so both sequencers trigger. Then press **RUN**.

## 3. The panel

Controls are listed as they are printed on the panel. Pairs such as SEQ1 AMT appear in more than one place. Each belongs to the section it sits in.

### Oscillators

- **VCO FREQUENCY**: pitch of the sine oscillator, about 20 Hz to 5 kHz.
- **VCO EG1 AMT** (under the VCO): how much EG1 bends the VCO pitch. Noon is zero. Above noon the pitch rises with the envelope, below noon it falls.
- **VCO SEQ1 AMT**: how much SEQ1's note CV moves the VCO pitch. Fully clockwise, printed QTZ, the VCO follows the sequence exactly, one volt per octave.
- **MOD→VCO FM AMT**: how much the MOD VCO frequency-modulates the VCO (section 5).
- **MOD VCO FREQ**: pitch of the triangle oscillator. It runs from very slow (printed LO) to about 1.3 kHz, so it works as an LFO or as a second voice.
- **MOD EG1 AMT** (under the MOD VCO): EG1 to MOD VCO pitch, bipolar like the first.
- **MOD SEQ2 AMT**: SEQ2's note CV to MOD VCO pitch. Fully clockwise it follows the sequence exactly.

### Mixer

Each knob is clean at noon. Above noon it overdrives and flattens the wave. Fully left is silence.

- **VCO LEVEL**: the sine.
- **RING MOD LEVEL**: the ring modulator, which makes sum and difference tones of the VCO and MOD VCO.
- **MOD VCO LEVEL**: the triangle.
- **NOISE LEVEL**: the noise.
- **NOISE TONE**: noise colour, dark and rumbly to the left, bright and hissy to the right.

### Wavefolder

- **VCW FOLD**: how much folding. Fully left the signal passes clean.
- **FOLD EG1/CV**: how much EG1 (or a cable in the FOLD jack) moves the fold. Noon is zero. It can go negative.
- **FOLD SEQ1**: how much SEQ1's CV moves the fold.
- **VCW BIAS**: shifts the signal before folding. Noon folds evenly. Off noon it folds unevenly and the tone changes.
- **ORDER**: three positions. VCW→VCF puts the wavefolder first and the filter after it. PARALLEL feeds both from the mixer. VCF→VCW puts the filter first.

### Filter

- **VCF CUTOFF**: where the filter opens, about 20 Hz to 20 kHz. A new Whisk starts fully clockwise (open).
- **CUTOFF EG1/CV**: how much EG1 (or a cable in the CUTOFF jack) moves the cutoff. Noon is zero.
- **CUTOFF SEQ2**: how much SEQ2's CV moves the cutoff.
- **RESONANCE**: a peak at the cutoff. It gets close to whistling but does not self-oscillate.
- **FILTER MODE**: fully left is low-pass (LP), fully right is band-pass (BP), and it blends in between.

### Blend and output

- **BLEND**: balance between the wavefolder path (left, printed VCW) and the filter path (right, printed VCF). Each path has its own volume control, driven by EG2.
- **VOLUME**: output level.
- **U MIX 1 LEVEL**: level of a small extra mixer, the utility mixer. Its input 1 listens to the ring modulator unless you patch something else. Input 2 is always full level.

### Envelopes

Both envelopes only decay. They jump to the top at a trigger and then fall. There is no attack.

- **EG TRIG MIX**: which sequencer fires the envelopes. Fully left, only SEQ1 does. Fully right, only SEQ2. At noon both do, at equal strength.
- **EG1 DECAY**: length of EG1, about 10 ms to 6 s. EG1 moves pitch, fold and cutoff.
- **EG2 (VCA) DECAY**: length of EG2. EG2 opens the volume of both paths, so it sets how long each note sounds.

### Transport and sequencer buttons

- **TRIGGER**: fires both envelopes by hand.
- **RUN**: starts and stops both sequencers. They do not reset. They continue where they stopped.
- **TEMPO**: speed of the internal clock.
- **RESET**: sends both play heads back to bit 1.
- **ADVANCE**: moves both play heads one bit ahead. It works only while stopped.
- **CHAIN SEQ**: joins SEQ1 and SEQ2 into one 16-bit sequence.
- **BUFFER**: hold it for a second to save both sequences. A short press brings them back.
- **LENGTH 1**, **LENGTH 2** (one per sequencer): makes that sequence one bit shorter. After 1 it wraps to 8.
- **BIT SHIFT 1**, **BIT SHIFT 2**: rotates that sequence one bit to the right.
- **BIT FLIP 1**, **BIT FLIP 2**: flips the bit at the write head (section 4).
- **CORRUPT 1**, **CORRUPT 2** (one per sequencer): how much the sequence mutates. Its row of lights sits next to it.
- **SEQ1 CV RANGE** and **SEQ2 CV RANGE**: how wide the notes spread. Fully left, all notes are the same pitch.

### Sequencer functions

On the original these are button combinations. Whisk gives each its own control, in a strip under the panel face.

- **QTZ Mode**: the scale (section 4). It follows the sequencer when something else changes it.
- **MIDI Division**: how many steps per MIDI clock tick, shown as a note value. The default is 1/16.
- **Length Reset 1 / 2**: sets the length back to 8.
- **Rotate Reset 1 / 2**: undoes the rotation from BIT SHIFT.
- **Write Ahead 1 / 2**: puts the write head one bit ahead of the play head.
- **Write Reset 1 / 2**: puts the write head back on the play head.
- **Save Buffer**, **Recall Buffer**, **Clear Sequences**: the same as BUFFER held, BUFFER pressed, and BUFFER with RESET held.

## 4. The generative sequencers

**Bits.** Each sequencer has eight bits in a loop. A bit is on or off. Each bit that has been on also holds a random voltage between -5 V and +5 V. That voltage becomes a pitch. When the play head reaches an on bit, that sequencer sends its note and a trigger. When it reaches an off bit, there is no trigger. The SEQ CV output keeps the last note.

**The lights.** Each sequencer has a row of lights beside its CORRUPT knob. A red light is an on bit. A moving light is the play head. When you press LENGTH the lights show the length in green.

**The write head.** The play head reads the bits. A second marker, the write head, is where changes happen. By default it sits on the play head. Write Ahead puts it one bit in front, so changes land on the next pass. Write Reset brings it back.

**BIT FLIP.**
- While stopped, one press flips the current bit at once.
- While running, a press flips the bit at the write head at once.
- While running, hold it and one bit flips on each clock.
- A bit that goes from off to on gets a new random voltage. A bit that goes off and on again gets a new voltage too. Other bits keep theirs.

**CORRUPT.** At the left the loop repeats unchanged. As you turn it up, two things start:
- From the left to noon, on bits sometimes get a new random voltage. The notes change but the rhythm does not. At noon about one pass in four changes a note.
- From noon to the right, bits also flip on and off. At the far right a note or bit is as likely to change as to stay.

**Freezing a pattern.** Turn CORRUPT back to the far left. The loop stops changing. To keep it past a reload, save it as a program. To keep it for later in your session, hold BUFFER for a second and every light flashes green. A short press of BUFFER brings that pattern back. The buffer holds both sequences, the scale, the lengths, the write-head offsets and the chain setting. Clear Sequences empties the sequences, and the saved copy stays.

**LENGTH.** Each press shortens the loop by one bit, down to 1 and then back to 8. A short loop makes a short phrase. Different lengths on the two sequencers drift against each other and make longer patterns.

**BIT SHIFT.** Rotates the pattern one bit to the right, so a pattern starts on a different note. Rotate Reset undoes it.

**Chaining.** CHAIN SEQ joins the sequencers into one loop up to 16 bits long, the two play heads starting apart. Each sequencer still has its own clock input and its own CV RANGE. While chained, BIT SHIFT 1 rotates all 16 bits and BIT SHIFT 2 moves SEQ2's play head, so the two voices play different places of the same pattern.

**CV RANGE.** It scales the stored voltages before they become notes. Fully left, the sequence does nothing to pitch and the VCO stays on its FREQUENCY note. Raise it and the notes spread out both ways around that note. Fully right the spread is very wide, many octaves.

**The quantizer.** One quantizer serves both sequencers. It snaps each note to the nearest note of a scale. The scales, in order, are:

1. Unquantized
2. Chromatic
3. Major (the default)
4. Pentatonic
5. Melodic Minor
6. Harmonic Minor
7. Diminished 6th
8. Whole Tone
9. Hirajoshi Pentatonic
10. 7 Sus 4
11. Major 7th
12. Major 13th
13. Minor 7th
14. Minor 11th
15. Handpan
16. Quads

Pick one with **QTZ Mode**. Pentatonic and the seventh chords are the easiest to make sound good. Notes only follow the scale when SEQ AMT is turned up. At fully clockwise the VCO follows it exactly. At lower settings the steps are smaller.

**Clock.** The internal clock is set by TEMPO and runs only while RUN is on. A cable in CLOCK 1 replaces it for SEQ1. CLOCK 2 follows CLOCK 1 unless you patch it, so the sequencers can run at different speeds. A MIDI clock replaces the internal clock too (section 7).

## 5. The voice

**Through-zero FM.** The MOD VCO modulates the VCO's frequency. Turn up **MOD→VCO FM AMT** and the sine gets brighter and then bell-like or harsh. Through-zero means the sound keeps its pitch centre however hard you push it. At a very slow MOD VCO rate, a little FM is vibrato. At a fast rate it is a new timbre. You can hear the triangle alone with MOD VCO LVL at noon.

**Wavefolder.** A wavefolder bends a wave back on itself when it gets too tall. With **VCW FOLD** at the left, the sine passes through. As you turn it up, more folds appear, and the sound gets brighter and richer without the loss of level a filter gives. **VCW BIAS** moves the wave up or down before folding. At noon it folds evenly. Away from noon it folds unevenly, which changes the balance of overtones. Put EG1 on the fold (EG1 / CV AMT above noon) and each note starts bright and softens.

**Filter.** A soft 2-pole filter. FILTER MODE slides from low-pass to band-pass. Raising RESONANCE adds a peak but does not thin the bass. Cutoff can move with EG1 (EG1 / CV AMT) and with SEQ2 (SEQ2 AMT), so the pattern can open and close the filter.

**Paths and ORDER.** The folder and filter each have their own volume control (a VCA) driven by EG2. BLEND crossfades them. In PARALLEL, left is the folded sound and right is the filtered sound. In VCW→VCF, BLEND goes from the folded sound to the folded and filtered sound. In VCF→VCW it goes from the filtered and folded sound to the filtered sound.

**Mixer saturation.** Past noon, each mixer knob overdrives. A clean sine at noon, then a little more, flattens its peaks. That drive is useful before the folder.

## 6. The patch bay

The bay has 32 jacks in 8 rows of 4. Inputs have a built-in connection, shown in brackets below. A cable replaces it. Drag from one jack to another to patch. Cables are saved with programs. The MIDI jack takes no cable.

**Row 1.** **VCO 1V/OCT** (in) is pitch for the VCO, one volt per octave. **M VCO SYNC** (in) resets the MOD VCO while high. **M VCO 1V/OCT** (in) is the same for the MOD VCO. **VCA** (out) is the main audio.

**Row 2.** **BLEND** (in) adds to the BLEND knob. **M VCO** (out) is the triangle. **NOISE** (out). **MIXER** (out) is the sum of the four mixer channels.

**Row 3.** **VCW IN** (in, from the MIXER, or from the filter if ORDER is VCF→VCW). **FOLD** (in, from EG1). **VCW VCA CV** (in, from EG2). **EG1** (out).

**Row 4.** **VCF IN** (in, from the MIXER, or from the folder if ORDER is VCW→VCF). **CUTOFF** (in, from EG1). **VCF VCA CV** (in, from EG2). **EG2** (out).

**Row 5.** **U MIX 1** (in, from the ring modulator). **U MIX 2** (in). **U MIX 1+2** (out). **EG2 TRIG** (in), which fires EG2 alone. Once you patch it, TRIGGER no longer reaches EG2.

**Row 6.** **CLOCK 1** (in, from the internal or MIDI clock). **BIT FLIP 1** (in) flips a SEQ1 bit while high. **SEQ1 CV** (out). **SEQ1 TRIG** (out).

**Row 7.** **CLOCK 2** (in, from CLOCK 1). **BIT FLIP 2** (in). **SEQ2 CV** (out). **SEQ2 TRIG** (out).

**Row 8.** **MIDI** (in, light shows data arriving). **TRIGGER** (in, from the button and EG TRIG MIX). **RESET** (in) resets both play heads. **CLOCK** (out) is the internal or MIDI clock.

Cables carry any signal to any jack, so a few unusual ones work well.

**Patch 1: sequencers that rewrite each other.** SEQ1 TRIG to BIT FLIP 2. Every time SEQ1 plays a note, a bit in SEQ2 flips, so SEQ2 never settles. Add SEQ2 TRIG to BIT FLIP 1 to make it go both ways.

**Patch 2: slow wobble on the fold.** M VCO to FOLD. Set MOD VCO FREQUENCY low, turn **FOLD EG1/CV** (in the wavefolder) above noon, and the folding swells and falls at the triangle's rate. Raise MOD VCO FREQUENCY and it turns into a new timbre.

**Patch 3: a different envelope for the filter.** EG2 to CUTOFF. Now the filter follows the note's volume envelope, not EG1. Set **CUTOFF EG1/CV** (filter) above noon and VCF CUTOFF low.

## 7. Playing it

**Notes.** A MIDI note or a computer key does two things.
- It sets the root of the quantizer. Middle C (MIDI note 60) means no change, and every note above or below shifts the whole pattern by that many semitones. The shift stays after you release the key. It also shows up at the SEQ CV outputs. It does nothing when QTZ Mode is Unquantized.
- If the sequencers are stopped, it also triggers the envelopes, so Whisk can be played like a keyboard. When they run, a note only transposes.

Velocity does nothing, and every note is full strength. Whisk plays one note at a time.

**Computer keys.** After you press **Start audio**, the piano-row keys work as a keyboard. The page prints the layout in its help line. You can change it in Settings.

**Controllers.** Whisk does not respond to MIDI CCs, pitch bend, or the mod wheel. Use the panel.

**MIDI clock.** Any MIDI clock tick makes Whisk follow it. Each step takes as many ticks as **MIDI Division** says. The default is 1/16. If no MIDI comes for 5 seconds, Whisk goes back to its own clock. A cable at CLOCK 1 or CLOCK 2 overrides MIDI clock for that sequencer.
- **Start** resets the sequencers and runs them.
- **Stop** stops them.
- **Continue** runs them without a reset.
- **Song Position 0** resets them. Other positions are ignored.

**Settings.** On the Whisk page, open Settings.
- **MIDI channel**: Omni (the default) or 1 to 16.
- **SEQ CV outputs 0 to +5 V**: for modules that want positive CV. The built-in SEQ AMT paths stay bipolar.
- **RESET IN recalls the buffer**: a pulse at RESET also brings back the saved sequences.
- **Values under the knobs**: show numbers on the panel.
- **Random seed**: every random choice comes from this seed. The same seed and the same playing give the same pattern. Change it for a different pattern.
- A key-map editor for the computer keys.

**Programs.** Programs save the knobs, the cables, both sequences and the buffer. The factory bank has twelve: First Steps, Hedge Maze, Bristle Kit, Satellite Chatter, Slow Coil, Violet Eddy, Far Field, Tom Kit, Clockwork Finches, Kick Shadow, Light Feet and Tar Seep. Their notes say what to try. The listening page at `/whisk/listen/` plays all of them without starting the panel.

## 8. On the desk

At `/desk/`, Whisk is an item you add from the Add menu.

- **Audio.** Whisk has an **OUT** jack. Click OUT and then an IN on a pedal or on OUTPUT, or drag between them. With no audio cable it is silent: only what is patched into OUTPUT is heard.
- **MIDI channel.** Each item has its own menu: MIDI off, MIDI all, or MIDI ch 1 to 16. Choose a channel to have Whisk answer notes, clock and start/stop on that channel only. The Settings sheet is not on the desk. An item runs with Omni, bipolar CV and no recall on RESET.
- **Computer keys.** They play the item you touched last, while its sequencer is stopped. Touch a panel to aim them.
- **Desk clock.** Press **⏱ Desk clock** in the item's header and Whisk follows the desk's PLAY / STOP and tempo, as a MIDI clock. While it is on, Whisk ignores outside MIDI clock. Press it again for Whisk's own clock.
- **CV cables.** You can drag from a jack on Whisk's bay to a jack on another item's bay. For example, an output from another item could go into Whisk's FOLD jack.
- **Recipe.** On the desk, add Recipe (Add, then Sequencers, then Recipe) and aim a track at Whisk to play it from Recipe's steps. Recipe's lock lanes and LFOs can move any of Whisk's knobs, step by step; see `recipe.md`. If Whisk follows the desk clock, its own sequencer runs on PLAY and transposes its own pattern with incoming notes instead of playing them. To let Recipe play it, take it off the desk clock (Recipe's ⏱ button on that track does this). Ferment, the desk's algorithmic sequencer (Add, then Sequencers, then Ferment), plays Whisk the same way: pick Whisk in its PLAYS menu; see `ferment.md`.

## 9. Patch recipes

Start from the default panel unless it says otherwise. Positions are on the 0 to 10 scale, where 5 is noon. Load First Steps if you need bits to play with.

**A. Bells.**
1. VCO FREQUENCY about 5, MOD VCO FREQUENCY about 8.
2. MOD→VCO FM AMT about 4.
3. VCO SEQ1 AMT at 10 (QTZ), SEQ1 CV RANGE about 5.
4. QTZ Mode: Pentatonic.
5. EG2 (VCA) DECAY about 6, VCF CUTOFF fully right.
6. Set EG TRIG MIX to 0 and run. Raise FM AMT for more clang.

**B. Wobbling bass.**
1. VCO FREQUENCY about 2.
2. VCW FOLD about 4, EG1 / CV AMT (fold) about 7.
3. EG1 DECAY about 3, EG2 DECAY about 3.
4. SEQ1 CV RANGE about 2, QTZ Mode: Minor 7th.
5. BLEND fully left.

**C. Resonant sweeps.**
1. VCO LVL 5 and NOISE LVL about 4. Lower either if it is harsh.
2. ORDER at VCF→VCW if you want the folder to bite the filtered sound, else PARALLEL.
3. VCF CUTOFF about 3, RESONANCE about 7, FILTER MODE about 5.
4. Cutoff SEQ2 AMT about 8, SEQ2 CV RANGE about 5.
5. BLEND fully right.

**D. Self-playing percussion.**
1. NOISE LVL 5, VCO LVL 0, NOISE TONE about 7.
2. VCF CUTOFF about 4, EG1 / CV AMT (cutoff) about 8, EG1 DECAY about 2.
3. EG2 DECAY about 2, BLEND fully right.
4. CORRUPT on both sequencers about 7. LENGTH 5 on one and 8 on the other.
5. EG TRIG MIX at noon. Patch SEQ1 TRIG to BIT FLIP 2.

**E. Drone.**
1. ORDER PARALLEL. TEMPO slow, EG DECAYs at 10.
2. MOD VCO FREQUENCY low, MOD→VCO FM AMT about 6.
3. VCW FOLD about 5, VCW BIAS slightly off noon.
4. QTZ Mode: Unquantized. CORRUPT low. Play a MIDI note and the pitch moves.
5. RESONANCE about 8 and sweep CUTOFF by hand.

## 10. Troubleshooting

**No sound.** Press **Start audio** first. Then check bits: a fresh Whisk has all bits off. Load First Steps, or flip bits on with BIT FLIP. Make sure RUN is on and that EG TRIG MIX is not fully on a sequencer with no bits. Press TRIGGER to hear one note on its own. Check VOLUME and BLEND too.

**Only a click.** EG2 DECAY is very short. Raise it, or press TRIGGER and listen.

**The notes do not change pitch.** Turn **VCO SEQ1 AMT** up (to 10 for exact notes) and **SEQ1 CV RANGE** off the left stop. With CV RANGE fully left, the sequence has no effect on pitch.

**The pattern keeps changing.** CORRUPT is above 0. Turn it fully left to freeze the loop.

**A MIDI note does not play.** While RUN is on, notes only transpose the scale. Stop the sequencers to trigger notes. Check that MIDI channel matches (Settings, or the item's menu on the desk). In QTZ Mode Unquantized, transpose has no effect. The browser must support Web MIDI; if it does not, the page says so under the title and the computer keys still work.

**It does not follow my MIDI clock.** Check the MIDI channel, and that a cable is not in CLOCK 1. On the desk, turn off ⏱ Desk clock, or send the clock through the desk transport. Whisk ignores outside clock while it follows the desk.
