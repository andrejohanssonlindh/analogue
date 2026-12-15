# Fivefold: user manual

## 1. What it is

Fivefold is a five-voice analog polysynth. Each voice has two oscillators, a noise source, a resonant low-pass filter and two envelopes. It sounds warm and a little unstable, the way an old analog synth does. It is very good at fat pads, brass, sync leads, basses and bell or clang sounds made with its Poly-Mod section. It is not a machine that plays the same note twice in exactly the same way: tuning drifts a little on purpose (see ANALOG IMPERFECTION in section 4).

The panel follows the original's layout. Its sound is modelled on the original's circuits, but the look is Fivefold's own.

## 2. Quick start

1. Open `/fivefold/` and press **Start audio**. The browser may ask about MIDI access; allow it if you have a MIDI keyboard.
2. Play the computer keys. The home row plays white keys (A S D F G H J K L ;) and the row above plays the black keys (W E T Y U O P). Z and X move the octave down and up. A keyboard strip on the page also plays by mouse or touch.
3. If you hear nothing, check **VOLUME** (**MASTER** section) and that **RELEASE** is set as you want (see section 8).
4. Open the **Program** bar and click a factory program, for example "Brass Section" or "Glass Bell". Play again.
5. Change the sound: turn **FILTER** **CUTOFF** down and up while holding a key, or raise **FILTER ENV** AMOUNT and set **FILTER** **DECAY** to about 4.
6. On the desk (`/desk/`): choose **Add**, then Fivefold. Set its **MIDI** menu to a channel (or "MIDI all"), start the desk audio, and cable its audio OUT to an OUTPUT item. Press a computer key to play it (see section 6).

## 3. The panel

Knobs run 0 to 10 on the panel. Switches are on or off. The panel is split into sections; use the section strip to jump between them.

### MASTER

| Control | What it does |
|---|---|
| **MASTER TUNE** | Fine tuning of the whole instrument, about a semitone either way (-5 to +5 on the dial). Not stored in programs. |
| **VOLUME** | Output level. Not stored in programs. |
| **A-440** | Adds a steady 440 Hz tone to the output, for tuning a real instrument against it. Switch it off for normal playing. |
| **RETUNE** | Button. The original's auto-tune: it re-measures the oscillators' small tuning errors. Voice assignment restarts at voice 1. |

### POLY-MOD

Modulation that is separate for each voice. Two sources go to three destinations.

| Control | What it does |
|---|---|
| **FILTER ENV** | How much the filter envelope modulates the destinations. |
| **OSC B** | How much oscillator B modulates the destinations. Oscillator B must have a waveform switched on, or there is nothing to send. |
| **FREQ A** | Switch: send the Poly-Mod signal to oscillator A's pitch. |
| **PW A** | Switch: send it to oscillator A's pulse width. |
| **FILTER** | Switch: send it to the filter cutoff. |

**OSC B** into **FREQ A** gives FM (bells, clangs, growl). **OSC B** into **FILTER** gives a filter-FM timbre.

### LFO

| Control | What it does |
|---|---|
| **FREQUENCY** | **LFO** speed, about 0.04 Hz to 20 Hz. |
| **SAW**, **TRIANGLE**, **SQUARE** | Switches: **LFO** waveform. You can switch on more than one at once and they combine. Triangle is on at start. |

The **LFO** is heard only through **WHEEL-MOD**, so it needs a **WHEEL-MOD** destination and the **MOD** wheel raised.

### WHEEL-MOD

The **MOD** wheel (or MIDI CC1) sets how much of this section is applied. It is the same for all voices.

| Control | What it does |
|---|---|
| **SOURCE MIX** | Crossfade between the **LFO** (0) and noise (10). |
| **FREQ A**, **FREQ B** | Switches: modulate oscillator A or B pitch (vibrato, trill). |
| **PW A**, **PW B** | Switches: modulate pulse width (chorus-like movement). |
| **FILTER** | Switch: modulate the filter cutoff (wah, growl). |

### OSCILLATOR A

| Control | What it does |
|---|---|
| **FREQUENCY** | Pitch in semitone steps over four octaves (0 to 48 semitones above the key's note). The default of 5 is mid range. |
| **SYNC** | Switch: oscillator A restarts every cycle of oscillator B (hard sync). Turn A's **FREQUENCY** above B's for the classic sync sweep. |
| **SAW**, **PULSE** | Switches: waveforms. You can use both. |
| **PULSE WIDTH** | Width of the pulse wave, from narrow to wide. Near the extremes the pulse can disappear. |

### OSCILLATOR B

| Control | What it does |
|---|---|
| **FREQUENCY** | Pitch in semitone steps, like oscillator A. |
| **FINE** | Fine detune, up to one semitone up. Use it to thicken the sound against oscillator A. |
| **SAW**, **TRIANGLE**, **PULSE** | Switches: waveforms. You can use several. |
| **PULSE WIDTH** | Width of the pulse wave. |
| **LO FREQ** | Switch: puts oscillator B in a low range (about 0.1 to 40 Hz), where it becomes a per-voice **LFO**. The knob is then continuous, not stepped. |
| **KEYBOARD** | Switch: on, oscillator B follows the keys. Off, it stays at one pitch (use this with **LO FREQ**). |

### MIXER

| Control | What it does |
|---|---|
| **OSC A** | Level of oscillator A. Default 10. |
| **OSC B** | Level of oscillator B. Default 0, so oscillator B is silent until you raise it. Poly-Mod from **OSC B** still works at 0. |
| **NOISE** | Level of white noise. |

### FILTER

A resonant low-pass filter with its own envelope.

| Control | What it does |
|---|---|
| **CUTOFF** | Filter frequency. 10 is fully open. |
| **RESONANCE** | Emphasis at the cutoff. From about 7 the filter sings on its own as a sine tone. |
| **ENV AMOUNT** | How far the filter envelope opens the cutoff, up to 8 octaves. |
| **KEYBOARD** | Switch: the cutoff follows the key you play, so high notes are brighter. |
| **ATTACK**, **DECAY**, **SUSTAIN**, **RELEASE** | The filter envelope. Times run from about 1.5 ms to about 48 s (exponential: small knob moves at the low end). **SUSTAIN** is a level, 0 to 10. |

### AMPLIFIER

The amplifier envelope shapes the loudness of each note.

| Control | What it does |
|---|---|
| **ATTACK**, **DECAY**, **RELEASE** | Times, from about 1.5 ms to about 48 s. |
| **SUSTAIN** | Level held while the key is down (10 = full, **DECAY** then does nothing). |

### GLIDE / UNISON / RELEASE

| Control | What it does |
|---|---|
| **GLIDE** | Time to slide between notes. It works only when **UNISON** is on. 0 is no glide, 10 is slowest (about 5 seconds). |
| **UNISON** | Switch: all five voices play the lowest key you hold (one thick note). |
| **RELEASE** | Switch: on, the two **RELEASE** knobs are used. Off, notes stop at once when you let go. A foot pedal (**RELEASE PEDAL**, CC64) can bring the release back while this switch is off. |

### WHEELS

| Control | What it does |
|---|---|
| **PITCH** | Spring wheel: up to 7 semitones down or up. It has a small dead zone around the middle. |
| **MOD** | Sets how much **WHEEL-MOD** is applied (0 to 1). |
| **RELEASE PEDAL** | On-screen footswitch. |

### ARPEGGIATOR (extended)

Not in the original. It is hidden until you turn on **Extended features** in the settings sheet.

| Control | What it does |
|---|---|
| **ARP ON** | Switch: play the held keys as a pattern instead of together. |
| **PATTERN** | 13 patterns: Up, Down, Up-Down, Up-Down inclusive, Down-Up, As played, Random, Walk, Converge, Diverge, Thumb, Pinky, Chord. |
| **OCTAVES** | 1 to 4 octaves. |
| **TEMPO** | 40 to 240 BPM. |
| **DIVISION** | Step length: 1/4, 1/8, 1/8 triplet, 1/16, 1/16 triplet, 1/32. |
| **GATE** | How much of each step the note sounds, 5 to 100 %. |
| **SWING** | 50 to 75 %. |
| **LATCH** | Switch: the pattern keeps going after you let go of the keys. |

## 4. Playing it

**Keys.** The computer keys, the keyboard strip on the page and MIDI all play the same notes. You can change the computer key layout in the settings sheet (the key map). The lowest key is C0 on the original; MIDI note 36 is C0 (the engine maps note n to (n - 36)/12 volts).

**Voices.** Five notes at once. A sixth note takes over the oldest. With **UNISON** on, all five voices play the lowest key held. Envelopes restart only if no key was held (legato playing does not retrigger).

**Wheels.** **PITCH** bends by up to 7 semitones. **MOD** scales **WHEEL-MOD**. With **MOD** at zero, **WHEEL-MOD** does nothing.

**MIDI** (Chromium-based browsers; others use the computer or on-screen keys):

| Message | Effect |
|---|---|
| Note on / off | Plays notes. Note on with velocity 0 is a note off. |
| Velocity | Ignored unless VELOCITY is switched on in settings (the original has none). |
| Pitch bend | **PITCH** wheel. |
| CC1 | **MOD** wheel. |
| CC64 | **RELEASE PEDAL** (on at 64 or more). |
| CC120, CC123 | All notes off. |
| MIDI clock, start, stop, continue | Used by the arpeggiator when it follows a clock (on the desk, the desk transport). |

Other controls have no MIDI controller number; use the panel.

**The settings sheet.** Open it with the settings button in the top bar. These are global (not part of a program):

| Setting | Meaning |
|---|---|
| VOICES | 1 to 10. Five is the original. Fewer voices use less CPU. |
| ANALOG IMPERFECTION | 0 (ideal) to 2 (worn); 1 is typical. Tolerances, drift and tuning errors. 0 is perfectly stable. |
| **FILTER** QUALITY | High (4x oversampling) or Standard (2x, less CPU). The page lowers it for you if the device cannot keep up, and says so. |
| KNOB MODE | Smooth, or Stepped (knobs snap to the original's stored resolution). |
| TUNING REFERENCE | A4 from 415 to 466 Hz (default 440). |
| MIDI CHANNEL | Omni (all channels) or 1 to 16. |
| VELOCITY | Key velocity sets the note level. Off by default. |
| EXTENDED FEATURES | Shows the arpeggiator. |

## 5. Programs

The **Program** bar at the top of the panel holds the current name; an "edited" mark shows when you have changed the panel since loading.

- **Load:** open the bar and click a name. Use the search box to filter by name. Each entry shows its category (factory) or "user".
- **Save:** type a name and press **Save** (overwrites the current user program), or **Save as** for a new one. Factory programs are read-only: Save and Rename refuse, so use **Save as** or **Duplicate** first.
- **Rename, Duplicate:** buttons in the same bar.
- **Export, Import:** a program is a small JSON file. Export downloads the current one; Import reads one back.
- **Init:** the starting patch is called **Init**: one sawtooth from oscillator A, filter fully open, no envelope movement. Load it to begin a sound from zero.
- **Compare:** there is no compare button. The "edited" mark shows when the panel differs from the stored program. To hear the stored version again, click the program's name in the list. Edits are not stored until you press Save or Save as.

**MASTER TUNE**, **VOLUME**, the wheels and **A-440** are not stored in programs.

Factory programs worth trying: **Brass Section**, **Sync Brass**, **Sync Sweep**, **Warm Drift Pad**, **Pulse Strings**, **Glass Bell**, **Chime Cluster**, **Rubber Bass**, **Squelch**, **Unison Glide Lead**, **Lo Osc Wobble**, **Noise Snare**, **Soft Keys**.

## 6. On the desk

Fivefold is an item on the desk (`/desk/`, Add menu).

- **Audio OUT:** it has an audio output jack and no patch bay. Cable it to OUTPUT or to a pedal, then to OUTPUT.
- **MIDI:** each item has its own MIDI menu: off, all, or channel 1 to 16. Fivefold takes the messages listed in section 4 on that channel. (The settings sheet's MIDI CHANNEL belongs to the page; on the desk use the item's menu.)
- **Computer keys:** they play the item marked **Keys**, which is the instrument you touched last. Z and X change octave. The on-screen **Keyboard** button shows a floating keyboard that plays the same item.
- **Programs and panel:** the same Program bar and panel as on the page.
- **Recipe.** On the desk, add Recipe (Add, then Sequencers, then Recipe) and aim a track at Fivefold to play it from Recipe's steps. Recipe's lock lanes and LFOs can move any of Fivefold's knobs, step by step; see `recipe.md`. Ferment, the desk's algorithmic sequencer (Add, then Sequencers, then Ferment), plays Fivefold the same way: pick Fivefold in its PLAYS menu; see `ferment.md`.

## 7. Five sound recipes

Start each from the **Init** program. Adjust by ear; values are starting points.

**Brass pad**
1. **OSCILLATOR A**: **SAW** on. **OSCILLATOR B**: **SAW** on, **FINE** about 1, and in the **MIXER** set **OSC B** to 10.
2. **FILTER**: **CUTOFF** 3, **RESONANCE** 1, **ENV AMOUNT** 5.
3. **FILTER** ENVELOPE: **ATTACK** 3, **DECAY** 5, **SUSTAIN** 4, **RELEASE** 3.
4. **AMPLIFIER**: **ATTACK** 2, **SUSTAIN** 10, **RELEASE** 4. Switch **RELEASE** (performance section) on.
5. Play chords. More **ATTACK** on both envelopes makes it softer.

**Sync lead**
1. **OSCILLATOR B**: **SAW** on, **KEYBOARD** on. **OSCILLATOR A**: **SAW** on, **SYNC** on.
2. Set **OSCILLATOR A** **FREQUENCY** higher than **OSCILLATOR B** **FREQUENCY** (try A 8, B 5). Turn **OSC A** **FREQUENCY** to sweep the timbre.
3. In **POLY-MOD**, set **FILTER ENV** to 4 and switch **FREQ A** on (a quick pitch dip on each note).
4. **FILTER**: **CUTOFF** 6, **ENV AMOUNT** 3, **DECAY** 3, **SUSTAIN** 6.
5. Switch **UNISON** on and set **GLIDE** to 2 for a mono lead with glide. Use the wheels: **MOD** with **WHEEL-MOD** **FREQ A** switched on gives vibrato (set **LFO** **FREQUENCY** to about 6).

**Poly-mod bell**
1. **OSCILLATOR B**: **TRIANGLE** on only. Raise **OSCILLATOR B** **FREQUENCY** to about 7.
2. **MIXER**: **OSC A** 8, **OSC B** 0.
3. **POLY-MOD**: **OSC B** to 5, **FREQ A** switch on. Try **FILTER ENV** as well.
4. **AMPLIFIER**: **ATTACK** 0, **DECAY** 6, **SUSTAIN** 0, **RELEASE** 6, with the **RELEASE** switch on.
5. Detune **OSCILLATOR B** **FINE** or its **FREQUENCY** a little. Inharmonic (non-matching) pitches sound like metal.

**Bass**
1. **OSCILLATOR A**: **SAW** on. **OSCILLATOR B**: **PULSE** on, **FREQUENCY** 2 notches lower than A, **PULSE WIDTH** 3. **MIXER**: **OSC A** 8, **OSC B** 8.
2. **FILTER**: **CUTOFF** 2, **RESONANCE** 3, **ENV AMOUNT** 6, **DECAY** 2, **SUSTAIN** 0.
3. **AMPLIFIER**: **ATTACK** 0, **DECAY** 4, **SUSTAIN** 6.
4. Play low. Switch **FILTER** **KEYBOARD** on if it dulls at the top of the keyboard.
5. Switch **UNISON** on and **GLIDE** to 3 for a mono bass.

**Effect: wind or a filter sweep**
1. **MIXER**: **OSC A** 0, **NOISE** 8.
2. **FILTER**: **RESONANCE** 5, **CUTOFF** 4, **ENV AMOUNT** 6.
3. **FILTER** ENVELOPE: **ATTACK** 8, **DECAY** 8, **SUSTAIN** 0.
4. **AMPLIFIER**: **ATTACK** 6, **SUSTAIN** 10, **RELEASE** 7 (**RELEASE** switch on).
5. **WHEEL-MOD**: **FILTER** switch on, and move the **MOD** wheel with **LFO** **FREQUENCY** about 2 for a slow swell.

## 8. Troubleshooting

- **No sound at all.** Press **Start audio** (the status line says "running"). On the desk, cable Fivefold's OUT to OUTPUT, and check the item is the one marked Keys or has a MIDI channel set.
- **Silence with your MIDI keyboard.** The channel must match: set the settings sheet's MIDI CHANNEL to Omni, or on the desk the item's MIDI menu to "MIDI all". The browser must be Chromium-based and have allowed MIDI.
- **Notes sound very quiet or silent.** Check **MIXER**: **OSC A** at 0 and **OSC B** at 0 and **NOISE** at 0 is silence. Also check **VOLUME**, **FILTER** **CUTOFF** (very low closes the sound) and **AMPLIFIER** **SUSTAIN** (at 0 with no **DECAY** gives a click).
- **Notes cut off dead when I let go.** **RELEASE** (switch) is off, which removes the release. Switch it on, or hold the **RELEASE PEDAL** (CC64).
- **The mod wheel does nothing.** **WHEEL-MOD** needs a destination switch on, the **MOD** wheel raised, and the **LFO** **FREQUENCY** not too slow to hear. **LFO** and noise only reach the sound through **WHEEL-MOD**.
- **GLIDE does nothing.** Glide works only with **UNISON** on, as in the original.
- **Pitch is a little off or drifts.** That is the analog imperfection. Press **RETUNE** (briefly it takes a few seconds), or set ANALOG IMPERFECTION to 0 in settings. Check TUNING REFERENCE and **MASTER TUNE** too.
- **Crackling or stutter.** The computer is overloaded: set **FILTER** QUALITY to Standard and reduce VOICES.
