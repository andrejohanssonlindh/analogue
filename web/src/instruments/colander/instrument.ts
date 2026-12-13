// Colander: the subharmonic polyrhythm synth (two VCOs with two sub-oscillators each,
// two 4-step sequencers, four rhythm generators, a ladder filter and a patch bay). Its
// definition for the web kit: control table (generated from spec/colander/controls.json),
// engine module and settings. The factory bank is presets/colander (C5.2). Import this
// module first in every Colander page.

import { useInstrument, type FactoryEntry } from "../../kit/instrument";
import { CONTROLS, JACKS, LAYOUT, SECTIONS } from "./controls.generated";
import { ENGINE_SETTINGS, type Settings } from "./settings";

// The factory bank (C5.2): presets/colander/index.json and presets/colander/factory/*.json.
interface IndexEntry {
  file: string;
  name: string;
  category: string;
}
const index = Object.values(
  import.meta.glob("../../../../presets/colander/index.json", { eager: true, import: "default" }),
)[0] as { presets: IndexEntry[] };
const files = import.meta.glob("../../../../presets/colander/factory/*.json", { eager: true, import: "default" });

function factory(): FactoryEntry[] {
  return index.presets.map((e) => {
    const data = files[`../../../../presets/colander/${e.file}`];
    if (!data) throw new Error(`factory preset missing: ${e.file}`);
    return { ...e, data };
  });
}

export const COLANDER = useInstrument<Settings>({
  id: "colander",
  name: "Colander",
  controls: CONTROLS,
  sections: SECTIONS,
  jacks: JACKS,
  layout: LAYOUT,
  wasmUrl: () => `${import.meta.env.BASE_URL}wasm/colander.wasm`,
  settings: ENGINE_SETTINGS,
  factory,
});

/** Engine indicators (crates/colander `INDICATORS` order). */
export const INDICATOR = {
  vcfEg: 0,
  vcaEg: 1,
  gate: 2,
  seq1Step: 3,
  seq2Step: 4,
  clock: 5,
  playing: 6,
  midi: 7,
} as const;

/** Steps per sequencer. */
export const STEPS = 4;
