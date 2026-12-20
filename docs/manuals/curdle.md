# Curdle: user manual

## 1. What it is

Curdle is a swarm synthesizer. It does not shape a waveform. It shapes a crowd.

Each voice is a crowd of 32 small oscillators. Each oscillator sends out a short pulse on every cycle. Each one also pulls on all the others, and that pull is called coupling. Their pitches are spread a little around the note you play. If the pull is weak, each oscillator keeps its own time. The pulses land at random, and you hear a wide, breathy cloud. If the pull is strong enough, the oscillators fall into step. The pulses then land together, and the cloud *curdles* into a clear, buzzing tone that draws into the middle of the stereo image.

Everything on the panel changes how the crowd behaves. It can split into groups, which moves the note up to a harmonic. It can be heated until it melts, or given weight so the pitches glide. Far below the audio range it becomes a crowd of people clapping, who fall into time with each other. With several notes held, the voices also pull on each other, and a chord can tune itself into pure ratios.

Curdle has four voices and stereo output. You find it at `/curdle/`, and as an item on the desk at `/desk/`. Knobs run from 0 to 10. The page shows a value in a bubble when you point at a knob or turn it. Use headphones if you can: the stereo image is part of the sound.

## 2. Quick start

1. Open `/curdle/` and press **Start audio**. Your browser needs this click before it makes sound.
2. Hold a note, with the on-screen keyboard, the computer keys or a MIDI keyboard. You hear a short breath that settles into a tone. Watch **the dish** above the panel: each voice is a ring and each oscillator is a dot. At first the dots are scattered, then they gather near the top.
3. Keep the note held and turn **COUPLE** slowly down to about 1.5. The dots scatter, the tone dissolves into a cloud, and the sound spreads wide.
4. Turn **COUPLE** back up past 3. The cloud curdles again. The middle third of the knob, around 2.5, is *the edge*: there the crowd cannot decide, and the note flickers.
5. Turn **CLUSTERS** to 2. The crowd splits into two opposite groups. Their fundamentals cancel, and the note jumps up an octave.
6. Play a chord, then turn **BOND** up. Listen to the beating between the notes slow down and stop as the chord settles into pure intervals.
7. Try the factory programs in the Programs list. Each one shows one thing the crowd can do.

## 3. The panel

### Swarm

- **SPREAD**: how far the 32 pitches are spread around the note, from 0 to 400 cents. A small spread gives a slow, gentle cloud. A large spread gives a rough, noisy one that needs more coupling to curdle.
- **COUPLE**: how strongly the oscillators pull on each other. It is measured against *the edge*, the strength at which the crowd starts to fall into step. The edge is at about 2.5 on the knob for any spread and any note. Below it the voice stays a cloud. Above it the voice curdles, faster and brighter the further up you go.
- **CLUSTERS**: 1 to 4. With 1 the crowd gathers into one group. With 2, 3 or 4 it gathers into that many groups, evenly spaced around the cycle. Their lower harmonics cancel, so the note rises to the 2nd, 3rd or 4th harmonic as it curdles. As it melts, it falls back.
- **TWIST**: a delay in the pull, from 0° to 88°. A little twist roughens the lock. Near 80° the crowd can never fully agree: groups form, break and form again. Curdle keeps a locked note in tune at any twist.
- **HEAT**: noise on every oscillator, like temperature. It melts the order. Near the edge a little heat makes the note flicker between cloud and tone by itself.
- **INERTIA**: gives every oscillator's pitch some weight, up to half a second. The pitches glide as they lock, which gives a growl that settles. With inertia the crowd also locks and unlocks at different settings of **COUPLE**, so the sound has some memory.
- **START**: how a note begins. At 0 every oscillator starts at a random point, so the note starts as a cloud. At 10 they all start together, so the note starts as a sharp strike. With **COUPLE** below the edge, a struck note then melts: its upper harmonics dissolve first.
- **SET**: how long the coupling takes to rise after each note starts, up to 8 seconds. Long settings make a note drift as a cloud before it curdles.

### Bond & Tide

- **BOND**: how strongly the voices pull on each other. Curdle finds the nearest simple ratio between two held notes, such as 5:4 for a major third or 3:2 for a fifth. It then locks the two voices to that ratio, which is just intonation. A semitone or a tritone in equal temperament has no ratio near enough, so those notes stay free. Only curdled voices bond well: a cloud has no steady harmonics to lock.
- **TIDE RATE**: the speed of a slow wave that moves the coupling of every voice, from one cycle in 50 seconds to 20 a second.
- **TIDE DEPTH**: how far the tide moves **COUPLE** up and down. With the coupling near the edge, the tide sweeps the crowd between cloud and tone.

### Voice

- **RANGE**: the octave, from 7 octaves down to 2 up. 0 plays the note you press. Far down, each oscillator is a click a few times a second, and the voice is a crowd of clappers (section 5).
- **GRAIN**: the width of each oscillator's pulse. At 0 the pulses are round and the tone is soft. At 10 they are as narrow as the sample rate allows, and the tone is bright and buzzy. In a cloud, bright pulses give more hiss.
- **WIDTH**: how widely the oscillators are spread across the stereo field. A cloud is wide. A curdled voice draws into the middle by itself, because its oscillators play the same pulse at the same moment on both sides.
- **CUTOFF**, **RESONANCE**, **LP-BP**: a two-pole filter on each voice. **LP-BP** fades from low-pass at 0 to band-pass at 10.
- **KEY TRACK**: how far the cutoff follows the note. At 10 it moves one octave per octave.
- **ENV AMT**: how far the envelope opens the cutoff, up to 6 octaves.

### Envelope

- **ATTACK**, **DECAY**, **SUSTAIN**, **RELEASE**: the level envelope of each voice.
- **VOLUME**: the output level.

### Wheels

- **PITCH**: bends every voice up to 2 semitones up or down.
- **MOD**: adds coupling to every voice, up to 3 times the edge. With **COUPLE** set just below the edge, the wheel curdles the sound while you push it.

## 4. The dish

The dish above the panel draws every swarm as it plays. Each voice has a ring, and each of its 32 oscillators is a dot on that ring. A dot's place is its oscillator's point in the cycle, measured against the voice's average. So a voice whose oscillators agree shows a tight clump at the top. With **CLUSTERS** above 1, it shows that many clumps, evenly spaced. A scattered voice shows dots all around its ring. The line from the centre is as long as the voice's order, and the bars beside the dish give the order from 0 to 100 %. A voice that is not playing is left empty.

## 5. Playing it

- **Curdle on purpose.** Set **COUPLE** just below the edge, at about 2, and use the **MOD** wheel to curdle the notes you lean on.
- **Rising chords.** Set **CLUSTERS** to 2 or 3 and **SET** to two or three seconds. Each chord starts at its written pitch as a cloud and rises to its harmonic as it curdles.
- **Self-tuning chords.** Set **BOND** high and **COUPLE** well above the edge. Hold a major triad: in a few seconds the beating stops. Release one note and play another to hear the chord tune itself again.
- **Struck and melting.** Set **START** to 10, **COUPLE** below the edge and **SPREAD** low. Each note is a bright strike that slowly dissolves into shimmer.
- **A clapping crowd.** Set **RANGE** to −6, **COUPLE** high and **SET** to a few seconds, and hold a low note. At first the claps are scattered. Over a few seconds the crowd falls into time with itself. Higher notes clap faster. **CLUSTERS** 2 gives two groups that clap in turn.
- **On the edge.** Set **COUPLE** to about 2.5 and **HEAT** to about 4. A crowd of 32 cannot settle at the edge, so the note keeps changing by itself.

## 6. On the desk

Add Curdle from the desk's Add menu. The desk item has the same panel and programs as the page. The **◉ Dish** button in the item's header shows the dish below the panel, or hides it again. The desk remembers which. The page's Settings (voices, MIDI channel, seed) do not apply on the desk: a desk item always has four voices. Curdle has no patch bay. Its stereo audio output goes to the desk's Output, or by an audio cable into a pedal. Recipe, Ferment and Supper can play it and move its knobs like any other instrument. A Recipe lane on **COUPLE** or **CLUSTERS** makes a rhythm of curdling and melting.

## 7. Settings

- **Voices**: 1 to 4. Each voice is 32 oscillators, so fewer voices use less of the computer. If the computer cannot keep up, the page drops one voice at a time and tells you.
- **MIDI channel**: Omni, or one channel.
- **Seed**: the random seed. It sets where each oscillator sits in the spread and in the stereo field, and where the oscillators start each note. With the same seed, Curdle plays the same sound every time.

## 8. Troubleshooting

- **No sound.** Press **Start audio** first. Check **VOLUME** and **SUSTAIN**. If **RANGE** is far down, each oscillator plays only a few clicks a second: hold the note longer.
- **The note never settles.** **COUPLE** is near or below the edge, or **HEAT** or **TWIST** is high. Turn **COUPLE** up, or turn the other two down.
- **The note is an octave or a fifth too high.** **CLUSTERS** is above 1. That is the clustering: set it to 1.
- **A chord does not tune itself.** **BOND** works between curdled voices at simple ratios. Turn **COUPLE** up so the voices curdle. Some intervals, such as a semitone or a tritone, have no near simple ratio, so Curdle leaves them alone.
- **The sound clicks or stutters.** The computer is too slow for four voices. Choose fewer voices in Settings.
