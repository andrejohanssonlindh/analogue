# Ferment: user manual

## 1. What it is

Ferment is the desk's algorithmic sequencer. It does not hold a pattern you write step by step. It makes one up from a few rules, in a scale you pick, and it can change it slowly as it plays. It works in one of two ways:

- **On its own.** It generates notes and sends them to one instrument (DRIFT, WALK, EUCLID, CELLS).
- **From notes you give it.** You play notes into it from the computer keys, a MIDI keyboard or a Recipe track. It answers them: as echoes (ECHO), as a tune in the same style (CHAIN), or as an arpeggio (ARP).

Each mode is a well-known technique with a few knobs, so you can learn one at a time. Everything Ferment does comes from a **seed**, a number. The same seed and the same knobs always play the same notes. **DICE** picks a new seed, and **UNDO** goes back.

Ferment makes no sound of its own. It runs on the desk's clock, in the audio engine, like Recipe. It also has a **MOD** output that moves one knob of any item along with its notes.

It lives on the desk at `/desk/`: **Add → Sequencers → Ferment**. The desk holds four sequencers at most (Recipes, Ferments and Timers together).

## 2. Quick start

1. Open `/desk/`. Add **Kettle** (Add → Instruments), then **Ferment** (Add → Sequencers).
2. Press **Start audio** in the top bar.
3. In Ferment, open the **PLAYS** menu and pick **Kettle 1**.
4. Press **▶** (Ferment's, or the desk's own in the top bar; they are the same transport). Ferment plays a 16-step melody in C minor. The strip under the menu shows each step's note, and the playhead box is the step playing now.
5. Turn **Density** down for fewer notes, or **Change** up so the tune changes faster.
6. Press **DICE** a few times for other tunes. **UNDO** brings the last one back.
7. Try the other mode buttons. Each shows its own knobs.

Press **■** to stop. Every note ends, and a knob that MOD moved goes back to where its own knob is.

## 3. The face

### The top row

- **▶ / ■**: PLAY and STOP for the whole desk.
- **DRIFT, WALK, EUCLID, CELLS, ECHO, CHAIN, ARP**: the mode. Hover a button for a one-line summary; the same line shows under the strip.
- **DICE**: a new seed: new notes, the same settings.
- **UNDO**: the seed before the last DICE (it remembers 32).
- **FORGET**: CHAIN forgets what it learnt.
- In CHAIN and ARP the row ends with a count: intervals learnt, or notes held.

### PLAYS and the strip

- **PLAYS**: the instrument Ferment plays. It lists the items that take notes. A Ferment playing nothing still runs (its MOD output still works).
- **The strip**: one box a step, as many as **Length**. A box shows the note that step played last time round, or is empty for a rest. The lit box is the step playing now.

### The knobs every mode has

**Time**
- **Rate**: how long a step is, from 1/64 to 1/2 (T: triplet, dotted: one and a half). 1/16 is the default.
- **Length**: steps in the loop, 1 to 32.
- **Hold**: freezes everything. The loop stops changing, CHAIN learns nothing new, and ARP keeps the notes it has (a latch: let go of the keys and the arpeggio plays on).

**Notes**
- **Scale**: Major, Minor, Dorian, Phrygian, Lydian, Mixolydian, Harmonic minor, Major pentatonic, Minor pentatonic, Blues, Whole tone, Chromatic. Every generated note is in the scale.
- **Root**: the scale's first note, C to B.
- **Octave**: the lowest octave; octave 3 starts at C3.
- **Range**: how many octaves the notes span, from the root up (1 to 4).
- **Follow**: on, the last note played into Ferment sets the root, so the generated tune follows the key you play in (DRIFT, WALK, EUCLID, CELLS).

**Feel**
- **Density**: the chance a step plays a note. At 100 % every step plays; at 0 % none. In ARP, the chance a step plays; a step left out skips its note of the arpeggio.
- **Change**: the chance a step is rewritten each time it plays. At 0 % the loop repeats exactly; at 10 % it drifts slowly; at 100 % every loop is new.
- **Velocity**: how hard notes play, 1 to 127.
- **Spread**: random variation of velocity around that (up to ±63).
- **Gate**: how long notes last, in steps (0.05 to 4; above 1 notes overlap).
- **Thru**: on, the notes played into Ferment also play its instrument at once. Off, you hear only what Ferment makes of them.

### MOD

- **MOD TO**: an item and one of its knobs (as Recipe's lanes, any item's knob). Then **from**: what moves it:
  - **Pitch**: low notes turn the knob down, high notes up.
  - **Velocity**: soft notes down, loud ones up.
  - **Random**: a new value each step, from the seed.
- **Depth** (in the Mod section): how far, either way. +100 % uses the knob's whole range; a negative depth turns it the other way.

The knob moves around where you left it, and you can still turn it while Ferment plays: the movement follows your knob. At STOP the knob goes back to its own value.

## 4. The modes

### DRIFT: a looping melody

Each step of the loop gets a note from the seed, in the scale and range. **Density** decides which steps play and **Change** how often a step gets a new note. With **Change** at 0 and the same seed you get the same tune every time, so DRIFT doubles as a tune generator: DICE until you like one, then leave it.

### WALK: up and down the scale

Each note is a step or a few away from the last one, never further than **Step** degrees (1 to 7), and it stays in the range: at the top or bottom it turns back. Small steps sound like a bass line or a melody; large ones jump around more.

### EUCLID: two even rhythms

Two rhythms over the loop, each with hits spread as evenly as they can be:
- **Hits A** and **Rotate A**: rhythm A plays the root and the fifth, in turn: a bass.
- **Hits B** and **Rotate B**: rhythm B plays a melody from the seed.

Three hits in eight steps give the familiar "x..x..x." figure; five in eight give "x.x.xx.x". **Rotate** moves a rhythm along the loop. When both rhythms hit the same step, both notes play.

### CELLS: a cellular automaton

A row of cells, one per step, is each alive or dead. Each loop a new generation is worked out from the old one by **Rule** (0 to 255: each cell looks at itself and its two neighbours). Live cells play; a cell's place in the row sets its pitch. **One cell** starts from a single live cell in the middle; off, the first row comes from the seed.

Good rules to start with: 90 (a growing triangle), 30 (looks random), 110 and 184.

### ECHO: notes come back changed

Play notes in (keys, MIDI or a Recipe track). Each one comes back **Delay** steps later, **Repeats** times, each repeat **Interval** scale degrees higher (or lower, with a negative interval). **Invert** mirrors every other repeat about the root. With **Thru** on you hear the note you played as well.

A Recipe track aimed at a Ferment in ECHO turns a simple pattern into a canon: Recipe plays C, and the repeats come back as E♭, G and so on in C minor.

### CHAIN: plays on in your style

Play a tune in. Ferment notes each interval (how far the next note went) and each gap (how many steps until it came), and which ones followed which. Then it plays on by itself, with only the intervals and gaps it heard, in the same proportions. The more you play in, the richer it gets. **FORGET** clears what it learnt; **Hold** stops it learning.

Until it has learnt something CHAIN plays nothing.

### ARP: an arpeggiator

Hold notes (keys, MIDI or a Recipe track with a chord); Ferment plays them one at a time on its steps.
- **Order**: Up, Down, Up-down, Random, Converge (outside in), As played.
- **Octaves**: plays the notes again 1 to 4 octaves up.
- **Ratchet**: the chance a step plays twice, fast.
- **Hold** latches: let go and the arpeggio plays on. The next chord you play replaces it.

The arpeggio plays only the notes you hold, so **Scale** and **Root** do not apply in ARP.

## 5. Playing notes in

Ferment takes notes from three places:

- **The computer keys and the on-screen keyboard.** Click Ferment (it gets the **Keys** badge), then play.
- **MIDI**: pick a channel in Ferment's **MIDI** menu in its header.
- **A Recipe track**: in Recipe, pick Ferment in a track's menu. Recipe's notes go into Ferment on their exact step.

Ferment's own notes go to the instrument in **PLAYS**. So Recipe → Ferment → instrument chains work, all in time.

## 6. On the desk

- Ferment's settings are its sound: they are kept when the desk reloads and stored in scenes, like any instrument's.
- An instrument with its own sequencer (Kettle, Skillet, Colander, Whisk) may ignore notes while that sequencer runs on the desk clock. Stop it or take it off the desk clock (its ⏱ button) if Ferment seems silent.
- Two Ferments, or a Ferment and a Recipe, can play the same instrument.
- Ferment can play outside gear too, on the device's channel, and MOD can turn one of its knobs. See the [MIDI device manual](mididevice.md).

## 7. Three things to try

1. **A slow-changing bass.** Ferment in WALK, PLAYS Kettle, Octave 2, Range 1, Step 2, Rate 1/8, Density 70 %, Change 5 %. MOD TO Kettle's filter cutoff from Pitch, Depth +30 %.
2. **A canon.** A Recipe track with four quarter notes, into Ferment in ECHO: Delay 3, Repeats 3, Interval +2, Thru on. Ferment plays a pad instrument.
3. **An answering machine.** Ferment in CHAIN playing a lead instrument. Play a short phrase on the keys for half a minute, then listen to it play on. Turn on Hold when you like what it does.
