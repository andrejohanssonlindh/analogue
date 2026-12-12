// Kettle: the percussion synthesizer with an 8-step sequencer and a patch bay. Its
// definition for the web kit: control table (generated from spec/kettle/controls.json),
// engine module and settings. Import this module first in every Kettle page.

import { useInstrument } from "../../kit/instrument";
import { CONTROLS, JACKS, SECTIONS } from "./controls.generated";
import { ENGINE_SETTINGS, type Settings } from "./settings";

export const KETTLE = useInstrument<Settings>({
  id: "kettle",
  name: "Kettle",
  controls: CONTROLS,
  sections: SECTIONS,
  jacks: JACKS,
  wasmUrl: () => `${import.meta.env.BASE_URL}wasm/kettle.wasm`,
  settings: ENGINE_SETTINGS,
});

/** Engine indicators (crates/kettle `INDICATORS` order). */
export const INDICATOR = { step: 0, running: 1 } as const;
/** Steps in the sequence (crates/kettle `STEPS`). */
export const STEPS = 8;
