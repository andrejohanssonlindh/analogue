// Curdle: the swarm synthesizer (docs/instruments/curdle/PLAN.md). Its definition for the
// web kit: control table (generated from spec/curdle/controls.json), engine module,
// settings and the factory bank. Import this module first in every Curdle page.

import { useInstrument, type FactoryEntry } from "../../kit/instrument";
import { CONTROLS, SECTIONS } from "./controls.generated";
import { ENGINE_SETTINGS, type Settings } from "./settings";

// The factory bank (CU1.6): presets/curdle/index.json and presets/curdle/factory/*.json.
interface IndexEntry {
  file: string;
  name: string;
  category: string;
}
const index = Object.values(
  import.meta.glob("../../../../presets/curdle/index.json", { eager: true, import: "default" }),
)[0] as { presets: IndexEntry[] };
const files = import.meta.glob("../../../../presets/curdle/factory/*.json", { eager: true, import: "default" });

function factory(): FactoryEntry[] {
  return index.presets.map((e) => {
    const data = files[`../../../../presets/curdle/${e.file}`];
    if (!data) throw new Error(`factory preset missing: ${e.file}`);
    return { ...e, data };
  });
}

export const CURDLE = useInstrument<Settings>({
  id: "curdle",
  name: "Curdle",
  controls: CONTROLS,
  sections: SECTIONS,
  wasmUrl: () => `${import.meta.env.BASE_URL}wasm/curdle.wasm`,
  settings: ENGINE_SETTINGS,
  factory,
});

/** Engine indicators (crates/curdle/src/indicators.rs): each voice's order R and level,
 * then 32 relative phases a voice (turns, −0.5..0.5). */
export const INDICATOR = {
  order: 0,
  level: 4,
  phase: 8,
} as const;
export const OSCILLATORS = 32;
