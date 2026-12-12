// The modules a rack slot can hold (D-075): playable instruments (with an engine) and
// panel-only previews of instruments still to be built (tools/instruments.py PREVIEWS).
// A preview's controls turn and its patch bay takes cables, but nothing sounds yet.

import type { ControlDef, JackDef, PanelLayout, SectionDef } from "../kit/instrument";
import * as skillet from "../instruments/skillet/controls.generated";
import * as colander from "../instruments/colander/controls.generated";
import * as whisk from "../instruments/whisk/controls.generated";

export interface ModuleInfo {
  id: string;
  name: string;
  /** One line for the slot's picker. */
  kind: string;
  /** Has an engine (else panel only). */
  playable: boolean;
  /** At most one of it in the rack (its programs view uses page-unique ids). */
  single?: boolean;
  def?: {
    sections: readonly SectionDef[];
    controls: readonly ControlDef[];
    jacks: readonly JackDef[];
    layout?: PanelLayout;
  };
}

const table = (t: {
  SECTIONS: readonly SectionDef[];
  CONTROLS: readonly ControlDef[];
  JACKS: readonly JackDef[];
  LAYOUT?: PanelLayout;
}) => ({
  sections: t.SECTIONS,
  controls: t.CONTROLS,
  jacks: t.JACKS,
  layout: t.LAYOUT,
});

export const MODULES: readonly ModuleInfo[] = [
  { id: "kettle", name: "Kettle", kind: "percussion synth, 8-step sequencer", playable: true, single: true },
  { id: "skillet", name: "Skillet", kind: "mono synth, 32-step sequencer (panel only)", playable: false, def: table(skillet) },
  { id: "colander", name: "Colander", kind: "subharmonic polyrhythm synth (panel only)", playable: false, def: table(colander) },
  { id: "whisk", name: "Whisk", kind: "generative dual-sequence synth (panel only)", playable: false, def: table(whisk) },
];

export const byId = (id: string) => MODULES.find((m) => m.id === id);
