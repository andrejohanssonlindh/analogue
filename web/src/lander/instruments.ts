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
];
