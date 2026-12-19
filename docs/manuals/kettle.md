# Kettle: user manual

## 1. What it is

Kettle is a one-voice analog drum and percussion synth with an 8-step sequencer and a patch bay. The voice has two oscillators, a noise source, a 24 dB filter (low-pass or high-pass) and three decay envelopes: one for pitch, one for the filter, one for loudness. The sequencer plays eight steps, each with its own pitch and velocity. The patch bay has 24 jacks; you connect them with cables to bend the sound and the sequencer in ways the panel alone cannot. It plays one sound at a time, so it makes one drum voice per Kettle, not a whole kit.

Open it at `/kettle/`, or add it to the desk at `/desk/`.

## 2. Quick start

1. Open `/kettle/` and press the start button (browsers need a click before they make sound). Allow MIDI if you want to use it.
2. Pick a program from the program list, for example **Deep Kick**. The panel sets itself.
3. Turn **VOLUME** to a comfortable level. Switch **RUN** on. The step lights over the PITCH knobs start to move and you hear the pattern.
4. Turn **TEMPO** to change the speed. The readout is in BPM (four steps to a beat).
5. Change the sound: turn **VCO DECAY** (how fast the pitch falls) or **VCA DECAY** (how long the hit rings). Try **CUTOFF** too.
6. Change the pattern: turn the **PITCH 1 to 8** knobs to change notes, and turn a **VELOCITY** knob to 0 to make that step silent.

Switch **RUN** off to stop. Now the computer keys play Kettle (see section 6).

## 3. The panel

The panel has six sections. Knobs run 0 to 10 unless noted. Hover or drag a knob to see its real value.

### Oscillators

- **VCO DECAY**: how long the pitch envelope takes to fall. Short is a click or thump; long is a slow "boing" or zap. Range about 1 ms to 6 s.
- **SEQ PITCH** (three positions): where the sequencer's step pitch goes. **VCO 1&2**: both oscillators. **Off**: neither (the step pitch still leaves the PITCH jack). **VCO 2**: only oscillator 2.
- **VCO 1 EG** and **VCO 2 EG**: how far the pitch envelope bends each oscillator. Noon is no bend. Right of noon the pitch starts high and falls. Left of noon it starts low and rises. The ends are about plus or minus 5 octaves.
- **VCO 1 FREQ** and **VCO 2 FREQ**: the pitch of each oscillator. About 10 octaves; noon is middle C.
- **VCO 1 SQUARE** and **VCO 2 SQUARE** (switches, printed WAVE): **Sqr** is a square wave, **Tri** is a triangle. A square is brighter and louder.
- **1→2 FM**: oscillator 1 frequency-modulates oscillator 2. Zero is off. Higher values give metallic, clangorous tones.
- **HARD SYNC** (switch): **On** restarts oscillator 2 every time oscillator 1 cycles. Sweep VCO 2 FREQ for a tearing, harmonic sound. Oscillator 2 can go silent if it is set below oscillator 1.

### Mixer

- **VCO 1**: level of oscillator 1.
- **VCO 2**: level of oscillator 2. It starts at zero.
- **NOISE / EXT**: level of the noise, or of whatever is plugged into the EXT AUDIO jack.
- **PINK NOISE** (switch): **Pink** is a darker, softer noise; **White** is bright and hissy.

High levels push the filter into mild distortion.

### Filter

- **HIGH-PASS** (switch, printed VCF MODE): **HP** is high-pass, **LP** is low-pass. Both are 24 dB per octave.
- **CUTOFF**: the filter frequency, 20 Hz to 20 kHz.
- **RESONANCE**: the peak at the cutoff. In LP, past about 3 o'clock the filter whistles on its own, a pure sine you can tune with CUTOFF. In HP it rings near 1 kHz at maximum.
- **VCF DECAY**: how long the filter envelope takes to fall, about 10 ms to 10 s.
- **VCF EG**: how far the envelope moves the cutoff. Noon is none. Right of noon the filter opens on each hit and closes. Left of noon it closes first. The ends are about plus or minus 8 octaves.
- **NOISE / VCF MOD**: noise wobbles the cutoff. Zero is off. With a cable in the VCF MOD jack, this knob sets how much of that signal gets through.

### Amplifier

- **SLOW ATTACK** (switch, printed VCA EG): **Fast** is a 1 ms attack for hits. **Slow** is 100 ms, which softens the start.
- **VCA DECAY**: how long each hit rings, about 10 ms to 10 s.
- **VOLUME**: the output level. It also sets the level at the VCA jack.

### Sequencer

- **TEMPO**: speed of the steps. A very wide range, up to audio rate.
- **RUN** (light switch): starts and stops from the current step.
- **TRIGGER** (button): plays the current step once, without moving on.
- **ADVANCE** (button): moves to the next step without playing it.
- **CLOCK SCALE** (six positions, printed SCALE): how long a step is when Kettle follows MIDI clock. See section 4.

### Steps

- **PITCH 1 to 8**: the pitch of each step. Noon is the pitch you set with the FREQ knobs. The ends are 5 octaves up or down.
- **VELOCITY 1 to 8**: the strength of each step, from 0 (silent) to 10 (full). Velocity scales all three envelopes and makes decays a little longer when high.

## 4. The 8-step sequencer

**How it runs.** There are always eight steps. When a step starts, it sends its pitch to the oscillators (as **SEQ PITCH** allows) and fires all three envelopes at its velocity. The step lights show where it is. After step 8 it goes back to step 1. You cannot shorten the loop. To get a shorter pattern, silence the later steps with VELOCITY 0, or repeat your notes.

**Run and stop.** **RUN** starts at the current step (it does not rewind) and plays that step first. Stopping leaves the sequencer where it was.

**Step by step.** With RUN off, **ADVANCE** moves forward and loads that step's pitch without a hit. **TRIGGER** plays the current step. Use them together to audition a step or to set up the start point.

**Tempo.** **TEMPO** sets the internal clock. The readout shows BPM with four steps to a beat (16th notes). You can show steps per second instead in Settings. At the top of the range the steps run so fast that the sequencer becomes a tone.

**Clock sources.** Three can drive the steps.
1. **Internal**: the TEMPO knob. This is the default.
2. **MIDI clock**: set **Clock** to MIDI in Settings. TEMPO is ignored. A MIDI Start goes to step 1 and plays it on the first clock tick. Continue resumes from the current step. Stop stops. **CLOCK SCALE** sets how many steps you get per beat: 1/4, 1/8, 1/8 triplet, 1/16, 1/16 triplet, 1/32. The default is 1/16, which is four steps to a beat.
3. **A cable at ADV/CLOCK**: each rising edge moves one step. It replaces both TEMPO and MIDI clock while patched.

**Programming a groove.**
1. Stop the sequencer and set a sound you like.
2. Put every VELOCITY at 10 and every PITCH at noon.
3. Set a pulse: VELOCITY 0 on the steps that should rest. For a basic kick, leave steps 1 and 5 up and zero the rest.
4. Add accents by lowering some velocities to 6 or 7.
5. Add a melody or tuned toms by moving PITCH knobs. With the SEQ PITCH switch on VCO 1&2, each notch is a pitch change.
6. Press RUN, then adjust. The pattern is saved with the program.

## 5. The patch bay

A jack that has a cable replaces its default connection. Drag from an output jack to an input jack to connect; tap a patched input to remove its cable. You can also select a jack with the keyboard, press Enter, then select the target. A list of cables sits with the bay.

**Inputs** (15):

- **TRIGGER**: a gate that fires the three envelopes. Normally the sequencer's step trigger.
- **VELOCITY**: sets envelope strength. Normally the VELOCITY row.
- **VCA CV**: adds to the amplifier level (0 to 8 V).
- **VCA DECAY**, **VCF DECAY**, **VCO DECAY**: bend the matching decay time (plus or minus 5 V).
- **EXT AUDIO**: audio into the mixer, in place of the noise. NOISE / EXT sets its level.
- **NOISE LEVEL**: adds to the NOISE / EXT knob.
- **VCF MOD**: modulates the cutoff. Normally the noise. NOISE / VCF MOD sets the amount.
- **VCO 1 CV**, **VCO 2 CV**: pitch of each oscillator, one volt per octave.
- **1→2 FM AMT**: adds to the 1→2 FM knob.
- **TEMPO**: speeds the internal clock, one volt per octave.
- **RUN/STOP**: a gate that starts the sequencer (without a hit) and stops it.
- **ADV/CLOCK**: a rising edge steps the sequencer one step. It replaces the tempo clock.

**Outputs** (9):

- **VCA**: the final audio, after VOLUME.
- **VCA EG**, **VCF EG**, **VCO EG**: the three envelopes, 0 to 8 V.
- **VCO 1**, **VCO 2**: the raw oscillator signals.
- **TRIGGER**: a short pulse for each step.
- **VELOCITY**: the current step's velocity.
- **PITCH**: the current step's pitch. It is live whatever SEQ PITCH is set to.

**Three useful patches.**

1. **Pitch envelope on the filter.** Cable VCO EG to VCF MOD. Turn NOISE / VCF MOD up: the VCO envelope now sweeps the cutoff. Set VCO DECAY short for a snappy filter chirp.
2. **Loudness bends the pitch.** Cable VCA EG to VCO 2 CV. Each hit bends oscillator 2 along its own loudness shape. Add HARD SYNC for a zap that follows the amplitude.
3. **Sequencer pitch speeds the sequencer.** Cable PITCH (out) to TEMPO (in). Higher steps now run faster, so the pattern speeds up and slows down with the notes. Raise TEMPO for audio-rate steps.

## 6. Playing it

**Notes.** With the sequencer stopped, a MIDI note or a computer key plays Kettle as a single hit. The note sets the pitch (middle C is the pitch your FREQ knobs are set to; each semitone above or below moves it) and the note velocity sets the strength. Pitch goes to the oscillators as SEQ PITCH routes it. **While RUN is on, notes are ignored**: the sequencer owns the pitch. Notes go through the same voice, so a note is monophonic.

The computer keys (and the octave keys) are shown on the page and can be changed in Settings. There is no on-screen keyboard on the Kettle page.

**MIDI clock.** Set **Clock** to MIDI clock in Settings and the sequencer follows incoming MIDI clock, start, stop and continue. CLOCK SCALE sets the step length.

**Settings** (the settings button):
- **MIDI channel**: Omni (all channels) or 1 to 16.
- **Clock**: **Internal (Tempo knob)** or **MIDI clock**.
- **MIDI out**: while the sequencer runs, each hit is sent as a MIDI note (step pitch and velocity) on the MIDI channel, channel 1 if Omni. Choose the output port below it.
- **Values under the knobs**: show values all the time, not just on hover.
- **Tempo in BPM**: BPM at four steps a beat, or steps per second.
- The computer-key map is edited here too.

Programs and cables are saved in the browser. The factory list has twelve programs: Deep Kick, Click Kick, Snare Crack, Pink Snare, Low Toms, Ringing Toms, Closed Hat, Metal Hat, Rubber Bass, Sync Bass, FM Clang and Filter Melody. The `/kettle/listen/` page plays them all.

## 7. On the desk

Add Kettle with the **Add** menu on `/desk/`. It has the same panel, step lights, patch bay and programs as the page.

- **Audio OUT.** Kettle's audio out jack sits in the item's header. Drag a cable from it to a pedal or to the OUTPUT item. With no cable, Kettle is silent: only what is patched into OUTPUT is heard. Cables carry a send level (0 to 200 %).
- **MIDI channel.** Each item has its own MIDI selector in its header: off, all, or channel 1 to 16. Kettle only hears notes on its channel.
- **Computer keys** play the item you touched last (it is marked Keys). Touch Kettle, then play.
- **Desk clock.** The top bar has PLAY / STOP and a tempo. Tick Kettle in the **Clock** menu (or its clock toggle, shown as a clock) to make it follow them: Kettle then runs from the desk clock as MIDI clock, at its own CLOCK SCALE, and its Clock setting is MIDI while ticked. Untick it and it uses its own TEMPO again.
- **CV cables.** Drag a cable from a jack on Kettle's bay to a jack on another item's bay (for example another instrument's output into Kettle's VCO 1 CV). Cables between items work block by block, so keep them to slow control signals rather than audio.
- **Recipe.** On the desk, add Recipe (Add, then Sequencers, then Recipe) and aim a track at Kettle to play it from Recipe's steps. Recipe's lock lanes and LFOs can move any of Kettle's knobs, step by step; see `recipe.md`. If Kettle follows the desk clock, its own sequencer runs on PLAY and Kettle then ignores incoming notes. To let Recipe play it, take it off the desk clock (Recipe's ⏱ button on that track does this). Ferment, the desk's algorithmic sequencer (Add, then Sequencers, then Ferment), plays Kettle the same way: pick Kettle in its PLAYS menu; see `ferment.md`.
- **Timer.** Timer (Add, then Sequencers, then Timer) plays Kettle's own sequencer in other orders: backwards, shuffled, at random or in your own order, with swing, micro timing and repeats. It holds Kettle's RUN off and steps it with ADVANCE and TRIGGER; see [the Timer manual](timer.md).

## 8. Five sound recipes

Start from a program, or set the panel as follows. Every recipe gives a base. Fine-tune by ear.

**Kick.**
1. Set VCO 1 triangle, **VCO 1** level 7, **VCO 2** and **NOISE / EXT** at 0.
2. **VCO 1 FREQ** a little below noon.
3. **VCO 1 EG** at about 9 (a deep falling bend). **VCO DECAY** short to medium, about 3.
4. **VCA DECAY** about 5. **CUTOFF** about 7, **RESONANCE** low. **SLOW ATTACK** Fast.

**Snare-ish noise hit.**
1. **NOISE / EXT** at 8, **PINK NOISE** to White. Keep **VCO 1** at 3 with Tri for a body.
2. **HIGH-PASS** to HP, **CUTOFF** around 6. **RESONANCE** about 2.
3. **VCF EG** about 8 and **VCF DECAY** about 3, so the noise opens and snaps shut.
4. **VCA DECAY** about 3.

**Tom.**
1. Two triangles: **VCO 1** and **VCO 2** at 6. Set **VCO 2 FREQ** close to oscillator 1, a fifth higher.
2. **VCO 1 EG** and **VCO 2 EG** at about 7. **VCO DECAY** about 3 to 4.
3. **VCA DECAY** about 5. **CUTOFF** at 7, LP.
4. Use the PITCH knobs for a falling fill: step 1 high, step 4 low.

**Zap.**
1. **VCO 1** on Sqr at 7, **VCO 2** on Sqr at 5. **HARD SYNC** On.
2. **1→2 FM** at about 4.
3. **VCO 2 EG** at 10 (a big bend) with **VCO DECAY** about 5.
4. **RESONANCE** about 5, **VCF EG** about 8, **VCF DECAY** about 4. **VCA DECAY** about 5.

**Metallic percussion.**
1. Both oscillators on Sqr, **VCO 1** at 5 and **VCO 2** at 5. Set the frequencies far apart and not in a simple ratio.
2. **1→2 FM** at 7 to 9.
3. **HIGH-PASS** to HP, **CUTOFF** at 7, **RESONANCE** about 4.
4. **VCO DECAY** short (about 1), **VCA DECAY** short for a closed hat, longer (about 5) for a cymbal-like ring.
5. Add a little **NOISE / EXT** (about 2) for a hat.

## 9. Troubleshooting

- **No sound.** Press the start button first. Check VOLUME. Check that at least one mixer level (VCO 1, VCO 2, NOISE / EXT) is up. On the desk, check the audio cable to OUTPUT.
- **The sequencer runs but is silent.** The VELOCITY knobs may be at 0 (they silence the step). Also check VCA DECAY and the mixer levels.
- **Keys or MIDI notes do nothing.** RUN is on (notes are ignored while the sequencer runs). Switch RUN off. On the desk, make sure Kettle is the item you touched last and that its MIDI channel matches.
- **The sequencer will not follow my clock.** Set **Clock** to MIDI clock in Settings, or tick Kettle in the desk Clock menu. A cable at ADV/CLOCK overrides MIDI clock; remove it. A MIDI Start is needed to run it from the clock.
- **The sequencer runs by itself on the desk.** Kettle is ticked to follow the desk clock. Untick it, or press STOP in the top bar.
- **The sound is a continuous whistle.** LP resonance is past 3 o'clock, so the filter is self-oscillating. Lower RESONANCE, or use it on purpose as a tuned sine.
