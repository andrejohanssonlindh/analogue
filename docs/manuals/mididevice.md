# MIDI device: user manual

## 1. What it is

A **MIDI device** item stands for a piece of outside gear on the desk: a groove box, a drum machine or a synth that is connected to the computer over USB or through a MIDI interface. The desk can then:

- play it from a [Recipe](recipe.md) track or from [Ferment](ferment.md), with a MIDI channel per track;
- turn its knobs, by MIDI CC, from the item's own sliders, from Recipe's locks and LFOs, and from Ferment's MOD output;
- switch its pattern or sound with a program change when a Recipe pattern starts;
- send it the desk's clock, so its own sequencer runs with the desk's PLAY and tempo.

The gear's sound comes back into the desk through the **Input** item (a USB audio interface, or the gear's own USB audio). From there you can patch it into the pedals like any instrument.

Gear played over MIDI is always heard a little later than the desk's own instruments: the message has to travel, the gear has to make the sound, and the sound has to come back in. **MEASURE** times that delay for you, and **LINE UP** delays the desk's own instruments and sends the MIDI early, so that everything lands together.

## 2. What you need

- **A browser with Web MIDI.** Chrome and Edge have it. Firefox has it after an extra permission. Safari has none: the item then says the browser gives the page no MIDI.
- **Permission.** The first time you press **Start audio** with a MIDI device on the desk, the browser asks whether the page may use your MIDI devices. Allow it.
- **The gear set to listen.** In the gear's own MIDI settings, check these:
  - it receives notes, CCs and program changes, and on which channels;
  - it receives clock and transport (start and stop), if you want the desk to run its sequencer;
  - its USB audio is on, if its sound comes back over the same cable.

  Groove boxes often have one channel per track, plus an "auto" channel that plays whichever track is selected. Write the channels down: you set the same ones on the desk.

## 3. Quick start

1. Connect the gear by USB. Open `/desk/` and press **Start audio**.
2. **Add → Outside gear → MIDI device.** Give it a name (for example *drum machine*). Pick its **Port** and its **Channel**.
3. **Add → Desk → Input.** Pick the gear's USB audio as the **Input device**, then patch the Input's **OUT** to the desk's Output, or into a pedal.
4. Add a **Recipe**. In **Track 1 plays**, pick your device. A **Track 1 MIDI channel** menu appears next to it: pick the channel of the gear's track you want to play.
5. Put a few trigs in the grid and press **▶**. The gear plays, and you hear it through the Input item.
6. To make it lock in time with the desk's instruments, see §7.

## 4. The face

- **Name**: what the desk calls the item in the Add menu, in Recipe's and Ferment's PLAYS menus, and in lock lanes.
- **Port**: the MIDI output it sends on. The list holds the ports the browser can see. Gear plugged in while the desk is open appears without a reload. Several devices may share a port, for example two channels of one groove box.
- **Channel**: the channel used when nothing else says which one: Ferment plays on it, and the knobs show it first. A Recipe track can pick any channel.
- The status line says where it sends, for example *On USB MIDI, channel 10.*, or what is missing (*Start audio to reach the MIDI ports.*).

### Knobs

A knob is one of the gear's CCs. Add one with **+ Knob**. Each row has:

- a **name** (shown in Recipe's lock lanes; empty shows *CC 74*);
- the **CC number**, 0 to 127, from the gear's MIDI chart;
- a **slider** that sends the CC as you move it;
- **Learn**: press it, turn a knob on the gear, and the row takes that knob's CC number. This needs the gear to send its knobs to the computer as CCs (the desk listens on every MIDI input);
- **×** removes the knob.

Each knob keeps a value per channel. **Values for** picks the channel the sliders show and move. A Recipe lock or LFO on the knob starts from that channel's value, and the value comes back when the pattern lets go of it.

The desk sends a CC only when its value changes, and at most one every 5 ms per knob, so an LFO does not flood the gear.

## 5. Playing it from the sequencers

### Recipe

- **Track k plays** → your device. The **Track k MIDI channel** menu picks the channel, so four tracks can play four of the gear's tracks on one device item.
- Notes, velocity, gate, retrigs and conditions work as they do on an instrument.
- **Locks and LFOs**: the lane menu lists the device's knobs by name. A lock moves the CC on its step, and an LFO moves it smoothly (at most every 5 ms).
- **Program change**: on a device's track, the **Track** tab has a **Program** menu, one per pattern. When the pattern starts (on PLAY, or when a queued or chained pattern takes over) the desk sends that program on the track's channel, just before the pattern's first notes. Gear that switches pattern on a program change then follows Recipe's patterns. The menu counts from 1 to 128; gear that counts from 0 shows one less.

### Ferment

Ferment's **PLAYS** menu lists the device. It plays on the device's own **Channel**. Its **MOD** output can move one of the device's knobs.

## 6. Clock out

The top bar's **Clock** menu has a group **Send clock to MIDI ports**, with a box per port. With a port ticked, the desk sends it:

- 24 clock ticks per beat at the desk's tempo, each on its exact audio frame;
- START when you press PLAY, and STOP when you press STOP;
- CONTINUE when you press PLAY again after you paused, from the next sixteenth. MIDI can only name the first 1024 bars (in 4/4) as a place to go on from: past that, the gear goes on from an earlier place.

Set the gear to follow outside clock (often called *clock receive* or *sync in*) and to start on transport. The boxes are greyed out while the desk itself follows MIDI clock from outside: the desk then sends no clock of its own.

## 7. Lining up: MEASURE and LINE UP

### HEARD AFTER

Each port row in the Clock menu has a **heard after** box, in ms. It is how much later the gear's sound reaches you than the desk's own sound would, for a note sent at the same moment. A typical USB groove box heard through its own USB audio is somewhere around 10 to 40 ms.

### MEASURE

**Measure** next to a port fills **heard after** for you:

1. Set up the Input item with the gear's audio, and turn its **Gain** up so that a note is clearly loud (it listens after the Gain).
2. Make sure the gear plays a short, sharp sound on the device's **Channel** (a kick or a click is ideal), and that nothing else plays: stop the desk and the gear.
3. Press **Measure**. The desk sends that note five times and times when each one arrives at the Input. It shows the middle value and the spread, for example *23 ms (spread 0.8 ms)*, and puts the result in **heard after**.

If it says:

- *No sound came back within 0.5 s*: the note did not make a sound the Input could hear. Check the port, the channel, the gear's track sound and the Input's device and Gain.
- *The input is not quiet*: something was playing. Stop it and measure again.
- *uneven*: the takes spread by more than 5 ms. The gear or the USB connection is jittery. Measure again, or set **heard after** by ear.

### LINE UP

**LINE UP** in the top bar does the lining up. When it is on:

- the desk's own instruments are delayed by the longest **heard after** of the ports in use, plus 5 ms of margin, less what the computer's audio output already adds. The top bar shows the delay, for example *+28 ms*;
- the MIDI to each port goes out early by the right amount, so the gear's sound lands with the instruments;
- the clock goes out early too, so the gear's sequencer is in time with the desk's.

Only the instruments are delayed. The pedals carry their delay on from there, and the Input item is not delayed. When the delay changes while LINE UP is on (a new **heard after**, or a Measure), the instruments slide to the new delay over 10 ms: a short smear, no click. LINE UP turns itself on the first time a port in use has a **heard after**. After that it stays as you set it. The delay is 150 ms at most.

The cost is that everything on the desk answers you later by that delay: keys you play, knobs you turn. Turn LINE UP off while you play live, and on to record.

## 8. Three things to try

1. **Drums on the gear, bass on the desk.** Recipe track 1 plays the device on the drum channel. Track 2 plays Skillet. Measure the port, then press LINE UP and listen to the kick and the bass lock together.
2. **Pattern switching.** Give Recipe's patterns 1 and 2 programs 1 and 2 on a device track, chain them, and let the gear's own patterns follow.
3. **Filter sweep.** Learn the gear's filter cutoff onto a knob, then put a slow triangle LFO on it in Recipe.

## 9. Troubleshooting

- **No ports in the list.** Press **Start audio**, and allow MIDI when the browser asks. In Chrome, the padlock in the address bar shows the page's MIDI permission. A port that another program holds open may not appear.
- **The gear plays nothing.** Check the gear's receive channel against the track's channel, and that it receives notes at all.
- **Knobs do nothing.** Check the CC numbers against the gear's MIDI chart, and that it receives CCs.
- **The gear's sequencer does not start.** Tick its port in **Send clock to MIDI ports**, and set the gear to follow outside clock and transport.
- **It drifts or flams.** Run **Measure** again after changing cables, the audio interface or the browser's audio device. Then check that LINE UP is on.
- **The sound comes in twice.** If the gear's sound also reaches your speakers directly (a mixer, or the gear's own headphones), turn that path down: the desk's copy is the one in time.
