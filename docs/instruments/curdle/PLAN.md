# Curdle — a swarm synthesizer

Curdle is a post-original instrument: it follows no hardware, so every task is a
feature task (CLAUDE.md) and every control cites D-204. It was asked for as "a sound-making
device that sounds like no other" (the user's request, 2026-12-20).

## 1. The idea

Every instrument in the world shapes a waveform. Curdle shapes a *crowd*. Each voice is a
swarm of 32 phase oscillators that pull on each other (the Kuramoto–Sakaguchi model of
synchronisation, with inertia and noise). How the crowd behaves is the sound:

- **Scattered**, the 32 pulse trains land at random times: their upper harmonics smear
  into breath and hiss, the low ones beat slowly, and each oscillator sits somewhere
  else in the stereo field, so the note is wide.
- **Curdled**, the crowd falls into step: the pulses add up coherently, the harmonics
  come out of the noise from the bottom up, and the stereo image draws into the centre
  by itself. A note played with the coupling above the edge *self-organises* from a cloud
  into a tone; how fast depends on how far above the edge it is.
- **Clusters** couple at the m-th harmonic of the phase, so the crowd condenses into m
  evenly spaced groups: their fundamental cancels, and the note rises to its m-th
  harmonic as it curdles. No filter, no oscillator switch: the pitch comes from order.
- **Twist** delays the coupling. The locked pitch shifts, and near 90° the crowd cannot
  agree: restless partial order, groups that form and break.
- **Heat** is temperature: noise on every phase that melts the order. Near the edge, a
  finite crowd flickers between the two states on its own.
- **Inertia** gives each oscillator a frequency with mass: pitches glide into the lock,
  and the transition gains hysteresis (it locks and unlocks at different COUPLE).
- **Start** sets the order a note starts with: scattered (a cloud that curdles) or
  aligned (a strike that melts, when the coupling is below the edge).
- **Range** far down turns each oscillator into a click: 32 people clapping, who fall
  into time with each other like an audience does.
- **Bond** couples the voices to each other at the nearest small-number ratio of their
  pitches (n:m locking). A held equal-tempered chord pulls itself into just intonation:
  the beating slows and stops. A cloud cannot bond (its higher harmonics have no
  order); a curdled voice can, so chords tune themselves as they curdle.
- **Tide** is a slow sine on the coupling of every voice: the crowd breathes between
  states.

## 2. The engine (crates/curdle)

- `swarm.rs`: one swarm — 32 oscillators in structure-of-arrays form: phase (turns),
  frequency, a fixed normal deviate per oscillator (its place in the spread), a pan,
  a seeded noise stream. Per sample: the swarm's mean fields Z_k = ⟨e^{2πikθ}⟩
  (k = the cluster number, and 1..8 when bonding), each oscillator's pull
  K·Im(Z_m e^{-iα} e^{-2πimθ}), the bond pulls, noise, the frequency's inertia, the phase,
  and its pulse: a periodic Gaussian in phase, never narrower than 1.3 samples, so the
  output is band-limited without oversampling (−72 dB at Nyquist).
- `engine.rs`: 4 voices (the `voices` setting, 1–4; kit `Allocator`), each a swarm,
  an ADSR, a stereo pair of `dsp::svf2` filters; the bond ratios between sounding voices
  (best p/q with p, q ≤ 8 inside 25 cents); the tide LFO; a level that compensates
  part of the coherent sum's rise (a curdled voice blooms by a few dB, not by 15);
  DC blocking and `soft_limit` on the stereo out.
- Indicators: each voice's order R and level, and 32 phases per voice relative to the
  voice's mean phase, for the page's swarm view.

## 3. The page

The standard kit page with the keyboard strip, plus **the dish**: one ring per voice
with its 32 oscillators as dots, drawn from the indicators. Scattered dots circle
apart; as the voice curdles they gather into one (or m) clumps.

## 4. Tasks (TASKS.md, phase CU1)

CU1.1 spec and registration, CU1.2 the swarm, CU1.3 the engine, CU1.4 WASM and page with
the dish, CU1.5 the desk item, CU1.6 factory bank, listening page and manual, CU1.7 the
user's listening session [HUMAN], CU1.8 verifier sign-off.

## 5. Acceptance (feature tests)

- Above the edge a voice's order R passes 0.8; below it stays under 0.35 (native test).
- Coherence shows in the sound: spectral flatness falls and L/R correlation rises as
  a voice curdles (render test).
- CLUSTERS 2 moves the energy from the fundamental to the 2nd harmonic (render test).
- BOND pulls an equal-tempered major third (400 ¢) to within 4 ¢ of 5:4 (386 ¢), and a
  fifth to 3:2 (native test on the voices' measured frequencies).
- RANGE −6 with high coupling: the click times of a voice draw together (native test).
- No allocation in `process`; seeded and reproducible; fuzz and native/WASM parity.
