// Colander: the subharmonic polyrhythm synth (two VCOs with two sub-oscillators each,
// two 4-step sequencers, four rhythm generators, a ladder filter and a patch bay). Its
// definition for the web kit: control table (generated from spec/colander/controls.json),
// engine module and settings. Factory programs follow with C5.2. Import this module first
// in every Colander page.

import { useInstrument } from "../../kit/instrument";
import { CONTROLS, JACKS, LAYOUT, SECTIONS } from "./controls.generated";
import { ENGINE_SETTINGS, type Settings } from "./settings";

export const COLANDER = useInstrument<Settings>({
  id: "colander",
  name: "Colander",
  controls: CONTROLS,
  sections: SECTIONS,
  jacks: JACKS,
  layout: LAYOUT,
  wasmUrl: () => `${import.meta.env.BASE_URL}wasm/colander.wasm`,
  settings: ENGINE_SETTINGS,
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
