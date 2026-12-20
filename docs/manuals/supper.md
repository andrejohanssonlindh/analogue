# Supper: user manual

## 1. What it is

Supper is the desk's song arranger. A song is built from **sections**, such as Intro, Verse and Chorus. Each section says what changes on the desk at its first beat:

- an instrument's whole sound, or one of its stored programs;
- an item muted or let sound again;
- a Recipe pattern;
- any control of any item set to a value, a button pressed, or a knob moved slowly (a ramp);
- the tempo, and a tempo it moves to;
- even a whole other desk (a saved scene).

Supper plays the sections one after another as a **song** (SONG), or you launch them by hand while the desk plays (LIVE). Like a meal served course by course, a song is served section by section.

Supper changes items through the desk's engine, on the exact sample of the section's first beat. A note that the beat plays is played with the new sound. The panels show the new values a moment later.

Supper lives on the desk at `/desk/`: **Add → Sequencers → Supper**. A desk has one Supper.

## 2. Quick start

1. Open `/desk/`. Add **Kettle** and a **Recipe** that plays it, or use a desk you already have.
2. Press **Start audio** in the top bar.
3. Add **Supper** (Add → Sequencers). It starts with two sections, **A** and **B**, and a song that plays A, then B.
4. Set Kettle the way the first part of your song should sound. In Supper, press **Take** on section **A**. Every item's sound is now section A's.
5. Change Kettle: other knobs, or another program. Press **Take** on section **B**.
6. Press **▶** on a section while the desk is stopped: you hear it at once. Press it on A, then on B, to compare.
7. Press the desk's **▶** in the top bar. The song plays A for four bars, then B for four bars, then the desk stops. Light **LOOP** to go round again.

## 3. The top row

- **SONG / LIVE**: SONG plays the song's entries in turn. LIVE plays one section over and over, until you launch another.
- **Beats a bar**: how many beats make a bar (1–16, 4 by default). Section lengths are counted in these bars.
- **Launch**: when a section you launch (LIVE), or an entry you pick (SONG), starts while the desk plays: at the **Next bar** (counted from the section's start), the **Next beat**, at the playing **Section end**, or **At once**.
- **LOOP** (SONG): after the last entry, the song starts again from the first. Unlit, the desk stops at the song's end.
- **Export** and **Import**: the song as a file (`song.supper.json`), its sections, their changes and the entries. Importing replaces the song. A file that is not a song, or a broken one, is refused with the reason, and the song stays as it was.

Under the top row, a line shows where the song is: the entry, the section, its repeat and the bar.

## 4. Sections

Each section is a row:

- **▶**: while the desk is stopped, the section is put on the desk at once, to hear it. While the desk plays: in LIVE, the section is launched; in SONG, the song goes to the first entry that plays it.
- The **colour** swatch: click it for the next colour. Entries in the song show their section's colour.
- The **name**.
- **bars**: the section's length, 1–64 bars.
- **Take**: every item's sound now becomes this section's (one "sound" change per item, replaced if you take again). Sounds are whole: an instrument's program with its edits, patch cables and sequence; a pedal's knobs; a Recipe's, Ferment's or Timer's whole state.
- **n changes**: opens the section's list of changes.
- **✕**: removes the section, and the song's entries that play it.

**+ Section** adds a section. A song has up to 32 sections.

### Changes

Open a section's changes to see them, remove one (**✕**) or add one. To add one, pick the item, then what changes, then its values, then **Add**:

- **Its sound now**: the item's whole sound as it is now (what **Take** does, for one item).
- **A program**: one of the instrument's stored programs. It is a link, so if you later save a new version of that program, the song plays the new one.
- **Mute** / **Unmute**: the item's sound is cut (in 5 ms, without a click) or comes back. A mute lasts until a section unmutes the item, or Supper leaves the desk. A muted item is dimmed on the desk and marked "muted".
- **A pattern** (a Recipe): Recipe starts that pattern from its first step on the section's first beat. A chain it was playing stops. Recipe's face shows the pattern chosen.
- **Set a control**: any knob, switch or setting of the item, to a value in the control's own units (switches: 0 off, 1 on). It becomes the control's value, as if you had turned it. A sequencer lock on the control still wins while it holds, and lets go to the new value.
- **Press a button**: an action button such as Kettle's **ADVANCE** or **RESET**.
- **Ramp a knob**: the knob moves from one value to another over some bars (0: the section's length), straight (curve 0), slow then fast (curve above 0) or fast then slow (below 0). It moves smoothly, a little every few milliseconds. A ramp runs once from the section's start: on the section's repeats the knob stays at the end value. A section moves 32 knobs at most.
- **Program change (MIDI)**: for an outside MIDI device, a program change on its channel.
- **The desk → Load a desk scene**: a saved scene (Scene → Save as in the top bar) comes first. See section 7.

A section with no changes leaves the desk as it is: the song just counts its bars.

### Tempo

Each section's changes end with its tempo:

- **Tempo**: the desk's tempo at the section's start (0 keeps the tempo as it is).
- **to** and **over bars**: a tempo it moves to, over that many bars (0: the section's length), for a speed-up or a slow-down. With **Tempo** 0 it moves from the tempo the section starts at.

The tempo box in the top bar shows each section's tempo when it starts. Under MIDI clock, the clock's tempo wins.

## 5. The song (SONG)

The song is a list of **entries**. Each entry plays one section, a number of times (**×**, 1–64), and then:

- **then next**: the next entry; after the last one, the song loops (**LOOP**) or the desk stops;
- **then stop**: the desk stops;
- **then go to n**: entry n plays next. With **once** lit, the go-to is taken the first time only, and the second time the song goes on to the next entry. For example, Verse ×2, then go to 1 once, plays the intro and verse twice before the chorus.

An entry that goes to itself plays its section on and on, without starting it again.

The entry's number button chooses where the song starts. While stopped, click it and **▶** starts the song there. While playing, the song goes there at the **Launch** setting. **↑** moves an entry up. **✕** removes it. **+ Entry** adds one.

A section's changes happen when the section starts. Its repeats do not start it again: each repeat just plays on. Ramps run from the section's start, through its repeats.

## 6. Playing live (LIVE)

In LIVE, the desk's **▶** plays the first section, which loops. Launch another section with its **▶**. It starts at the **Launch** setting (the next bar by default), and loops in turn.

Sections can also be launched without the mouse:

- **notes**: set Supper's MIDI channel in its header. Note C3 (MIDI note 48) launches the first section, C♯3 the second, and so on up. The computer keys play Supper the same way when it is the item marked Keys.
- **MIDI program changes** on its channel: program 1 launches the first section, program 2 the second, and so on.

While the desk is stopped, a launch puts the section on the desk at once, as its **▶** does.

## 7. Scenes in a song

A section can load a whole other desk first, for a song that needs other instruments in a later part. Save each desk as a scene (Scene → Save as), then add **The desk → Load a desk scene** to the section that starts it.

When the section starts:

1. The desk stops.
2. The scene loads. Supper stays on the desk, with its song as it is now. A Supper saved in the scene is left out.
3. When every item on the new desk runs, the desk starts again and plays the same section. This time its other changes apply, on the new desk.

This takes a moment and is not seamless: put it where a pause fits, such as between two songs of a set. Changes reach items by their place on the desk (their slot). If the scene has other items, check each section's changes after loading it.

Stopped, the section's **▶** loads the scene and applies the section.

## 8. Saving

Supper's song is kept with the desk: over a reload, and in each saved scene. Its sounds are taken as they were. Editing an instrument afterwards does not change them, but taking again does.

## 9. Good to know

- Supper times everything in the desk's engine, on the sample. When a section starts, the panels show the new values, Recipe shows its pattern and the tempo box shows the tempo, about a block later. A Recipe's, Ferment's or Timer's own state, and a pedal face's own state (such as a looper's), are put back by the page at that moment, a few milliseconds after the beat.
- Removing Supper ends its mutes.
- Removing the section that is playing, while the song plays, silences the song until you press **▶** again.
- Taking sounds copies them into the song. A song with many sections of many instruments is a large part of the desk's saved state. Programs (links) are lighter.
