// Fivefold: the 5-voice polysynth (rev3 emulation). Its definition for the web kit:
// control table (generated from spec/controls.json), engine module, settings, presets.
// Import this module first in every Fivefold page: it registers the instrument.

import { useInstrument, type FactoryEntry } from "../../kit/instrument";
import { CONTROLS, SECTIONS } from "./controls.generated";
import { ENGINE_SETTINGS, type Settings } from "./settings";

interface IndexEntry {
  file: string;
  name: string;
  category: string;
}

// The factory bank: presets/index.json and presets/factory/*.json (P12).
const index = Object.values(
  import.meta.glob("../../../../presets/index.json", { eager: true, import: "default" }),
)[0] as { presets: IndexEntry[] };
const files = import.meta.glob("../../../../presets/factory/*.json", { eager: true, import: "default" });

function factory(): FactoryEntry[] {
  return index.presets.map((e) => {
    const data = files[`../../../../presets/${e.file}`];
    if (!data) throw new Error(`factory preset missing: ${e.file}`);
    return { ...e, data };
  });
}

export const FIVEFOLD = useInstrument<Settings>({
  id: "fivefold",
  name: "Fivefold",
  controls: CONTROLS,
  sections: SECTIONS,
  wasmUrl: () => `${import.meta.env.BASE_URL}wasm/fivefold.wasm`,
  settings: ENGINE_SETTINGS,
  factory,
});
