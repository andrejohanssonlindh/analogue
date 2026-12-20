// The instruments the lander offers. One entry per instrument page (web/<id>/index.html,
// listed in vite.config.ts). Adding an instrument: docs/kit/README.md, step "Page".

export interface LanderEntry {
  id: string;
  name: string;
  /** One line: what kind of instrument it is. */
  kind: string;
  /** Two or three sentences for the card. */
  blurb: string;
  /** Path under the site base, ending in "/". */
  path: string;
  /** Extra links (listening page, guides), relative to the site base. */
  links?: { label: string; path: string }[];
}

export const INSTRUMENTS: readonly LanderEntry[] = [
  {
    id: "fivefold",
    name: "Fivefold",
    kind: "5-voice analog polysynth",
    blurb:
      "Two oscillators per voice, a 4-pole ladder-style low-pass, poly-mod and two envelopes, " +
      "modelled on a classic late-1970s polysynth. Programs, MIDI in and an arpeggiator.",
    path: "fivefold/",
    links: [{ label: "Listening page", path: "audition/" }],
  },
  {
    id: "kettle",
    name: "Kettle",
    kind: "Percussion synthesizer with an 8-step sequencer",
    blurb:
      "Two oscillators with linear FM and sync, white or pink noise, a transistor-ladder " +
      "low-pass/high-pass and three decay envelopes, driven by an 8-step pitch and " +
      "velocity sequencer. Follows MIDI clock; keys play it while the sequencer is stopped.",
    path: "kettle/",
    links: [{ label: "Listening page", path: "kettle/listen/" }],
  },
  {
    id: "skillet",
    name: "Skillet",
    kind: "Semi-modular mono synth with a 32-step sequencer",
    blurb:
      "One oscillator with saw and variable pulse, noise, a transistor-ladder low-pass/high-pass, " +
      "an attack-decay envelope and a 32-step sequencer with 64 pattern memories, all behind " +
      "a 32-point patch bay. Follows MIDI clock and notes.",
    path: "skillet/",
    links: [{ label: "Listening page", path: "skillet/listen/" }],
  },
  {
    id: "colander",
    name: "Colander",
    kind: "Subharmonic polyrhythm synth",
    blurb:
      "Two oscillators, each with two sub-oscillators at integer divisions, a ladder low-pass " +
      "and two attack-decay envelopes, played by two 4-step sequencers that four rhythm " +
      "generators clock in polyrhythms. Follows MIDI clock and notes; a 32-point patch bay.",
    path: "colander/",
    links: [{ label: "Listening page", path: "colander/listen/" }],
  },
  {
    id: "whisk",
    name: "Whisk",
    kind: "Generative dual-sequence synth",
    blurb:
      "A sine oscillator with through-zero FM, a modulation oscillator, a wavefolder and a " +
      "state-variable filter in three orders, played by two 8-bit sequencers that CORRUPT " +
      "rewrites as they run, through a quantizer. Follows MIDI clock and notes; a 32-point patch bay.",
    path: "whisk/",
    links: [{ label: "Listening page", path: "whisk/listen/" }],
  },
  {
    id: "curdle",
    name: "Curdle",
    kind: "Swarm synthesizer",
    blurb:
      "Each voice is a crowd of 32 oscillators that pull on each other. Turn up the coupling " +
      "and the crowd falls into step: breath curdles into tone, the stereo image draws in, " +
      "clusters lift the note to a harmonic, and held chords tune themselves to pure ratios.",
    path: "curdle/",
    links: [{ label: "Listening page", path: "curdle/listen/" }],
  },
];
