// Skillet: the mono synth with a 32-step sequencer and a patch bay. Its definition for the
// web kit: control table (generated from spec/skillet/controls.json), engine module and
// settings. No factory bank yet (S5.4). Import this module first in every Skillet page.

import { useInstrument } from "../../kit/instrument";
import { CONTROLS, DATA, JACKS, LAYOUT, SECTIONS } from "./controls.generated";
import { ENGINE_SETTINGS, type Settings } from "./settings";

export const SKILLET = useInstrument<Settings>({
  id: "skillet",
  name: "Skillet",
  controls: CONTROLS,
  sections: SECTIONS,
  jacks: JACKS,
  data: DATA,
  layout: LAYOUT,
  wasmUrl: () => `${import.meta.env.BASE_URL}wasm/skillet.wasm`,
  settings: ENGINE_SETTINGS,
  factory: () => [],
});

/** Engine indicators (crates/skillet `INDICATORS` order). */
export const INDICATOR = {
  gate: 0,
  kbV: 1,
  egV: 2,
  editing: 3,
  midi: 4,
  step: 5,
  running: 6,
  location: 7,
  steps: 8,
  tempo: 9,
  /** Saves so far: the page stores the pattern banks when it changes (S5.2). */
  memory: 10,
} as const;

/** The 13 keys from the low C: white keys are the step buttons 1–8, black keys the page
 * buttons and SET END (crates/skillet editor WHITE_KEYS / BLACK_KEYS) [SM p.17]. */
export const KEY_BUTTONS: readonly string[] = [
  "step_1", "page_1_8", "step_2", "page_9_16", "step_3", "step_4", "page_17_24",
  "step_5", "page_25_32", "step_6", "set_end", "step_7", "step_8",
];
