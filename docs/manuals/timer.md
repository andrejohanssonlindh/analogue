# Timer: user manual

## 1. What it is

Timer is a step-order clock for Kettle's sequencer. Kettle's own sequencer plays its eight steps in order, 1 to 8. Timer takes over its clock and plays the same eight steps in other orders: backwards, there and back, shuffled, at random or in an order you record. It can also shorten the loop, swing it, push single steps early or late, and play a step several times before moving on.

Timer keeps Kettle's own sound. Each step's pitch and velocity are still set on Kettle's panel, and Kettle's voice plays them. Timer only decides which step plays when. While it runs it holds Kettle's **RUN** off. On each of its own steps it presses Kettle's **ADVANCE** as many times as it takes to reach the step it wants, then presses **TRIGGER**. It does all of this in the audio engine, on the exact sample. It reads Kettle's step light, so it always knows where Kettle is, and nothing needs aligning.

The idea follows a hardware add-on made for a well-known semi-modular drum synth, which drives that synth's advance input with bursts of pulses.

Timer lives on the desk at `/desk/`: **Add → Sequencers → Timer**. The desk holds four sequencers at most (Recipes, Ferments and Timers together).

## 2. Quick start

1. Open `/desk/`. Add **Kettle** (Add → Instruments), then **Timer** (Add → Sequencers).
2. Press **Start audio** in the top bar.
3. On Kettle, set eight different pitches on its step knobs, so you can hear the order.
4. In Timer, open the **PLAYS** menu and pick **Kettle 1**.
5. Press the desk's **▶** in the top bar. Timer plays Kettle's steps in order, one every sixteenth, and lights the step playing in its row of eight.
6. Turn **Pattern** to **REVERSE**: the same steps run backwards. Try **BOUNCE**, **ODD/EVEN**, **SHUFFLE** and **RANDOM**.
7. Turn **Length** down to 5: only steps 1 to 5 play.

Press **■** to stop. Kettle gets its own **RUN** back: if it was running before, it runs on by itself again.

## 3. The face

### The top row

- **RUN**: Timer plays while this is lit. With the desk clock, it plays while the desk's transport runs. With its own clock, it plays as soon as RUN is lit. Press it to stop Timer without stopping the desk.
- **RESET**: the next step is the pattern's first again.
- **Clock**: **Desk clock** follows the desk's tempo and **▶**/**■**, which may follow MIDI clock. **Own clock** runs at Timer's own **Tempo**, by itself.
- **PLAYS**: the instrument whose sequencer Timer drives. Only instruments that have **ADVANCE**, **TRIGGER**, **RUN** and a step light are listed: Kettle.

### The row of steps

Eight buttons, one per Kettle step. The step Kettle is playing is lit. The steps past **Length** are dimmed. Under a step, a small mark shows its micro timing (for example **+20**) and its plays (for example **×3**) when they are not the default.

Click a step to pick it for editing. While **CUSTOM** is recording, a click also adds the step to the custom order.

### The picked step

- **Micro**: moves this step early (−) or late (+), in 1/180 of a step. The ends, ±60, are a third of a step. Double-click the slider to set it back to 0. It only applies while the **Micro** switch is on.
- **Plays**: how many clock steps this step lasts (×1 to ×8). With ×3 it plays three times in a row before the pattern moves on. It only applies while the **Multi** switch is on.
- **Clear steps**: every step's micro back to 0 and plays back to ×1.

### The knobs and switches

- **Tempo** (Clock): Timer's own clock, 20 to 300 BPM, with four steps to a beat. Only used with **Own clock**.
- **Rate** (Clock): steps per sixteenth: **×1**, **×2**, **×3**, **×4** (faster), **÷2**, **÷3**, **÷4** (slower).
- **Pattern** (Play): the order; see section 4.
- **Length** (Play): how many steps the pattern uses, 1 to 8, always counted from step 1.
- **Swing** (Play): every second step comes a third of a step late.
- **Micro** (Play): each step's own micro timing on or off.
- **Multi** (Play): each step's own plays on or off.

The Micro and Multi switches let you set up step timings and repeats while they are off, then bring them in together.

## 4. The patterns

With Length 8 (Length 5 in brackets):

- **NORMAL**: 1 2 3 4 5 6 7 8 (1 2 3 4 5).
- **REVERSE**: 8 7 6 5 4 3 2 1 (5 4 3 2 1).
- **BOUNCE**: forwards, then back, without repeating the end steps: 1 2 3 4 5 6 7 8 7 6 5 4 3 2 (1 2 3 4 5 4 3 2).
- **ODD/EVEN**: the odd steps, then the even ones: 1 3 5 7 2 4 6 8 (1 3 5 2 4).
- **SHUFFLE**: the steps in a shuffled order, then the same order again and again. Each time you turn the knob to SHUFFLE you get a new order.
- **RANDOM**: any step within the length, each time. The order is seeded: after **■** and **▶** it starts the same way again.
- **CUSTOM**: your own order of up to 16 steps. Steps can repeat. With CUSTOM picked, a **Custom** row appears: press **RECORD**, then click the steps in the order you want. Recording stops by itself at 16 steps; press RECORD again to stop sooner. **Clear** empties it. With no custom steps yet, CUSTOM plays like NORMAL. Length does not apply to CUSTOM: its length is the number of steps you recorded.

## 5. Notes in

Timer takes notes from its MIDI channel (the menu in its header), from the computer keys when it is the item marked Keys, and from a Recipe track aimed at it. The note's letter picks a step, in any octave:

| Note | C | D | E | F | G | A | B♭ | B |
|---|---|---|---|---|---|---|---|---|
| Step | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |

- **While Timer runs**, a note picks the step that the next clock step plays. After it, the pattern goes on from where it was. A note on another key (C♯, D♯, F♯ or G♯) does nothing.
- **While Timer is stopped**, a note plays its step at once. Another key plays the pattern's next step at once, so you can step through the pattern by hand.

So a Recipe track aimed at Timer can steer Kettle's sequencer: an E on the first step of each bar makes every bar start on Kettle's step 3.

## 6. On the desk

- **Kettle's own clock.** If Kettle follows the desk clock, the desk would start Kettle's own sequencer at **▶**. When you pick such a Kettle in **PLAYS**, Timer takes it off the desk clock and says so. Kettle's own **RUN**, **TEMPO** and **ADVANCE** still work while Timer is stopped.
- **Kettle's ADVANCE and step knobs.** While Timer runs you can still turn Kettle's step knobs. Pressing Kettle's **ADVANCE** by hand does no harm: Timer reads where Kettle is before each step.
- **Saved.** Timer's settings, each step's micro and plays, the custom order and its target are kept over a reload and in scenes.
- **Other sequencers.** Recipe tracks and Ferment can aim at Timer to pick steps (section 5). Timer itself sends no notes.

## 7. Three things to try

1. **A broken beat.** Make Kettle a kick on step 1 and a snare-like hit on step 5 (high pitch, short decay). Pick **SHUFFLE** and turn it away and back until you like the groove. Turn **Swing** on.
2. **A drum roll.** Pattern **NORMAL**, Length 8. Pick step 8, set **Plays** to ×4 and turn **Multi** on: the end of each bar rolls. Then set **Rate** to ×2 for a faster roll.
3. **Played from Recipe.** Add **Recipe**, aim track 1 at **Timer 1**, and put a C on step 1 and an A on step 9. Every half bar starts on Kettle's step 1 or 6, while Timer's pattern runs in between.

## 8. What it does not do

The hardware add-on has jacks: clock and cycle outputs, a trigger input for an outside clock and a reset input. On the desk, the desk's clock (or MIDI clock, through the desk) and **RESET** do those jobs. It also takes MIDI control changes for its length, pattern and clock factor, and has screen settings. Timer has none of these. It also needs no alignment step, because it reads where Kettle is.
