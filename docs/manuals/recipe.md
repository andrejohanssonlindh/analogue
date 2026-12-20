# Recipe: user manual

## 1. What it is

Recipe is the desk's step sequencer. It has eight tracks, and each one plays an instrument on the desk. Every step can hold notes or a chord, its own velocity and length, a little early or late timing, a condition that decides whether it plays, ratchets (retrigs), a slide, and **locks**: values for any knob of any item on the desk, held for that one step. Each track also has two LFOs that move a knob while the pattern runs. Recipe holds sixteen patterns. You can switch between them while it plays, or chain them into a song.

Recipe makes no sound of its own. It runs on the desk's clock, in the audio engine, so its notes and locks land exactly on time.

It lives on the desk at `/desk/`: **Add → Sequencers → Recipe**.

## 2. Quick start

1. Open `/desk/`. Add an instrument, for example **Kettle** (Add → Instruments), then add **Recipe** (Add → Sequencers).
2. Press **Start audio** in the top bar.
3. In Recipe, open track 1's menu (it says "— none —") and pick **Kettle 1**.
4. Click steps 1, 5, 9 and 13 on track 1. They light up.
5. Press **▶** in Recipe (or the desk's own ▶ in the top bar; they are the same transport). The playhead runs across the grid and Kettle plays four on the floor.
6. Change the tempo in the top bar's BPM box.
7. **Ctrl-click** a step to edit it underneath. Try a different note (type `G3`), a lower velocity, or a condition such as `50 %`.

Press **■** to stop. Every knob Recipe moved goes back to where its own knob is.

## 3. The face

### The top bar

- **▶ / ■**: PLAY and STOP for the whole desk. Every sequencer, and every instrument set to follow the desk clock, starts and stops together.
- **1 to 16**: the patterns. A bright number has steps in it; the number you are editing is lit; an orange bar under a number means it is playing. Click a number while stopped and it is chosen at once. While playing, it waits for the end of the playing pattern and then takes over; the number blinks until then. **Shift-click** a number to copy the pattern you are editing onto it.
- **CHAIN**: pattern numbers played in turn, each to its end, for example `1 1 2 3`. Leave it empty to repeat the chosen pattern.
- **FILL**: hold it down to play the **FILL** steps (see Conditions). Double-click it, or press Enter or Space on it, to latch it on; do the same again to let go.
- **● REC**: recording (section 5).
- **1–16, 17–32, …**: step pages. A track can be up to 64 steps long; the grid shows sixteen at a time.

### The grid

Each row is one track:

- **The number**: selects the track. The editor underneath shows the selected track.
- **The menu**: what the track plays. It lists the desk items that take notes.
- **M** mutes the track. **S** solos it (with any track soloed, only soloed tracks play).
- **Sixteen steps**, in groups of four. A white step plays a note; a blue step is a **lock trig** (it sets locks but plays no note). The playing step has an orange ring. A small mark at a step's foot shows that it plays early or late. The text inside a step lists what else it has: ◆ locks, a condition, ×3 retrigs, ⌒ slide, 3♪ a chord.
- **The length** at the end: the track's length in steps.
- **⏱** (shown only when needed): the instrument this track plays is following the desk clock, so its own sequencer runs on PLAY and it ignores Recipe's notes. Click ⏱ to take it off the desk clock.

**Mouse and keys on the grid:**

| Do this | And this happens |
| --- | --- |
| Click a step | It turns on (a note) or off. |
| Alt-click a step | A lock trig: locks without a note. Alt-click it again to clear it. |
| Ctrl-click (⌘-click) a step | It is selected for editing and nothing else changes. |
| Arrow keys on a step | Move around the grid. |

A line under the grid tells you what to do next.

### The editor

The editor has four tabs: **Step**, **Track**, **Locks** and **LFOs**.

## 4. Editing

### Step

The selected step (Ctrl-click one, or click one on):

- **Trig**: **Note**, or **Lock only** (a lock trig).
- **Notes**: up to four, for a chord. Type names (`C4 E4 G4`, `F#3`, `Bb2`) or MIDI numbers (`60`). C4 is middle C. Empty means the track's note.
- **Velocity**: 1 to 127.
- **Gate**: how long the note holds, in steps: from 1/8 of a step to 16 steps. **TIE** holds it until the track's next note. "Track" uses the track's gate.
- **Micro**: plays the step early or late, in 24ths of a step (−23 to +23).
- **Condition**: whether the step plays this time round. See Conditions below.
- **Retrig**: plays the note 2, 3, 4, 6 or 8 times within the step (ratchets).
- **Retrig fade**: each retrig louder (+) or softer (−) than the last.
- **Slide**: the note holds into the next note and glides there if the instrument has glide. A slide onto the same note is a tie.
- **Locks on this step**: one slider for each of the track's lock lanes. Move one to lock that control on this step; **×** clears it.

### Conditions

| Condition | Plays |
| --- | --- |
| Always | every time |
| 1 % to 99 % | with that chance each time (Recipe's dice are seeded, so a pattern plays the same way each time you start it) |
| 1:2, 2:4, 3:8 … | on the first number's pass of every cycle of the second: 1:2 plays every other time, 3:4 on the third of every four |
| FILL / NOT FILL | only while FILL is held or latched / only while it is not |
| PRE / NOT PRE | if the last step with a condition on this track played / did not |
| NEI / NOT NEI | if the track above's last conditional step played / did not |
| 1ST / NOT 1ST | only on the first time round after PLAY / every time but that |

### Track

For the selected track, in the pattern you are editing:

- **Length**: 1 to 64 steps. Tracks of different lengths drift against each other (polymeter).
- **Speed**: 1/8× to 2×. At 1× a step is a sixteenth note; 2× plays thirty-second notes, 1/2× eighth notes. 3/4× plays eighth-note triplets and 3/2× sixteenth-note triplets, three steps where the others play four or two.
- **Note**, **Velocity**, **Gate**: what a step uses when it has no value of its own.
- **Transpose**: semitones, for this track in every pattern.
- **Swing** (the whole pattern): 50 % is straight. Higher values push every second sixteenth later.
- **Pattern length**: when the next pattern (or the chain's next) starts. "Longest track" waits for the longest track to finish; a fixed length lets short tracks loop inside it.

**Tools:**

- **Hits / Rotate / Euclid fill**: spreads that many hits as evenly as possible over the track (a Euclidean rhythm). Steps that were already on keep their settings.
- **◀ Shift / Shift ▶**: moves the whole track a step.
- **Reverse**: plays it backwards.
- **Vary velocity**: gives each step a velocity near the track's.
- **Copy track / Paste track**, **Copy page / Paste page**: copy within Recipe (to another track, pattern or page).
- **Clear track / Clear pattern**.

### Locks

A **lane** is one control on one item, such as Kettle's CUTOFF or the CRUMB pedal's FILTER. Each track can have up to sixteen lanes, and they can point at any item on the desk, not only the one the track plays. This is how Recipe "plays" the other instruments' settings.

- **+ Lane** adds a lane. Pick the item ("Track's item" follows whatever the track plays) and the control.
- Under each lane is a row of boxes, one per step. **Drag up and down** in a box to set the value there. A step with no note becomes a lock trig. **Double-click** a box to clear it.
- **×** removes the lane.

A lock holds from its step until the track's next trig. Then the control goes back to where its knob is. If you turn the knob while a lock holds, the knob's new place is what the control goes back to. When you press STOP, everything goes back.

### LFOs

Each track has two LFOs. Tick **LFO 1** to switch it on, then choose:

- **Item** and **control**: what it moves (knobs and wheels).
- **Wave**: sine, triangle, ramp up, ramp down, square, random (a new value each cycle, held) or smooth random.
- **Cycle**: its length in steps, from 1 to 256.
- **Depth**: how far it moves, as a share of the control's whole range; negative turns it upside down.
- **Mode**: **Free** runs from the pattern's start. **Trig** restarts at every note. **Hold** takes one value at each note and keeps it. **One shot** runs once from each note, then stops.
- **Phase**: where in its cycle it starts.

The LFO moves the control around where its knob (or a lock) puts it.

## 5. Recording

Turn on **● REC**.

**While playing (live):**

- Play notes on the computer keys (click Recipe first so the keys play it), on the on-screen keyboard, or on a MIDI keyboard (set Recipe's MIDI menu in its title bar). Each note goes into the selected track on the nearest step; the rest becomes micro timing, and the time you hold it becomes its gate. Notes played together go in as a chord.
- Turn a knob on any item. The movement becomes a lock on the selected track's playing step, and a lane is made for it if it has none.

**While stopped (step recording):**

- Select a step (Ctrl-click). Play a note: it goes into that step, and the selection moves to the next step when you let go. Hold several keys for a chord.

Whatever you play is also heard on the selected track's instrument, with REC on or off.

## 6. On the desk

- **Saving**: Recipe's patterns are part of the desk. They are kept over a reload and inside desk **scenes**, so loading a scene brings back its sequences too.
- **Instruments with their own sequencer**: Kettle, Skillet, Colander and Whisk each have one. If an instrument follows the desk clock (its **⏱ Desk clock** button in its title bar, or the top bar's **Clock** menu), its own sequencer runs when you press PLAY. Recipe's notes still reach it, and each instrument handles them in its own way:
  - Kettle ignores notes while its sequencer runs.
  - Colander and Whisk transpose their own pattern.
  - Skillet records the notes into its own sequencer when it is in record mode.
  To let Recipe play the instrument, take it off the desk clock; the ⏱ button in Recipe's grid does it in one click. Both can run together too: for example, Kettle can run its own pattern on the desk clock while Recipe only locks its knobs.
- **Effects**: lock lanes and LFOs can reach the pedals as well, for example a delay's TIME on one step, or a filter sweep from an LFO.
- **Several Recipes**: you can add more than one. They all run on the same clock.
- **Songs**: Supper can switch Recipe's pattern when a section of a song starts, along with the instruments' sounds. See the Supper manual: [the Supper manual](supper.md).
- **Outside gear**: a track can play a groove box or synth over MIDI, on a channel per track, with locks on its CCs and a program change when a pattern starts. See the [MIDI device manual](mididevice.md).

## 7. Three things to try

1. **A hi-hat with life**: give a Kettle track all sixteen steps. Set every other step's condition to `75 %`, put a ×3 retrig with fade −50 on step 16, and draw a lane on Kettle's VCA DECAY rising across the bar.
2. **Bass and drums**: track 1 plays Kettle (Euclid 5 hits), track 2 plays Skillet with a 12-step bass line. Twelve against sixteen keeps it moving. Add an LFO on Skillet's cutoff, 64 steps, sine.
3. **A song**: make patterns 1 to 4 (copy with Shift-click, then change them), type `1 1 2 1 3 3 4` in CHAIN, and put a `FILL` drum roll in pattern 4 for when you hold FILL.

## 8. Troubleshooting

- **Nothing plays.** Is audio started (top bar)? Is the track aimed at an instrument? Is the track muted, or is another track soloed?
- **The playhead moves but the instrument is silent.** The instrument may be following the desk clock (look for ⏱ on the track); its own sequencer then takes over. Also check the instrument's own VOLUME and its audio cable.
- **A knob jumps back when I stop.** That is a lock or an LFO letting go. The knob's own place wins at STOP.
- **A track goes "— none —" by itself.** The item it played was removed from the desk.
- **Step recording does nothing.** REC must be on, the track needs an instrument, and the computer keys must be aimed at Recipe (click on Recipe first).
