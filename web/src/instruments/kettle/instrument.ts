// Kettle: the percussion synthesizer with an 8-step sequencer and a patch bay. Its
// definition for the web kit: control table (generated from spec/kettle/controls.json),
// engine module, settings and factory programs. Import this module first in every Kettle page.

import { useInstrument, type FactoryEntry } from "../../kit/instrument";
import { CONTROLS, JACKS, LAYOUT, SECTIONS } from "./controls.generated";
import { ENGINE_SETTINGS, type Settings } from "./settings";

// The factory bank (K5.2): presets/kettle/index.json and presets/kettle/factory/*.json.
interface IndexEntry {
  file: string;
  name: string;
  category: string;
}
const index = Object.values(
  import.meta.glob("../../../../presets/kettle/index.json", { eager: true, import: "default" }),
)[0] as { presets: IndexEntry[] };
const files = import.meta.glob("../../../../presets/kettle/factory/*.json", { eager: true, import: "default" });

function factory(): FactoryEntry[] {
  return index.presets.map((e) => {
    const data = files[`../../../../presets/kettle/${e.file}`];
    if (!data) throw new Error(`factory preset missing: ${e.file}`);
    return { ...e, data };
  });
}

export const KETTLE = useInstrument<Settings>({
  id: "kettle",
  name: "Kettle",
  controls: CONTROLS,
  sections: SECTIONS,
  jacks: JACKS,
  layout: LAYOUT,
  wasmUrl: () => `${import.meta.env.BASE_URL}wasm/kettle.wasm`,
  settings: ENGINE_SETTINGS,
  factory,
});

/** Engine indicators (crates/kettle `INDICATORS` order). */
export const INDICATOR = { step: 0, running: 1, hits: 2, pitchV: 3, velocity: 4 } as const;
/** Steps in the sequence (crates/kettle `STEPS`). */
export const STEPS = 8;
