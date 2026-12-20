// The instruments the generic UI specs run against (K0.3): every lander entry
// (src/lander/instruments.ts), with its generated control table. A new instrument adds
// one line to TABLES.
import type { ControlDef, SectionDef } from "../../src/kit/instrument";
import { INSTRUMENTS as LANDER, type LanderEntry } from "../../src/lander/instruments";
import * as fivefold from "../../src/instruments/fivefold/controls.generated";
import * as kettle from "../../src/instruments/kettle/controls.generated";
import * as skillet from "../../src/instruments/skillet/controls.generated";
import * as colander from "../../src/instruments/colander/controls.generated";
import * as whisk from "../../src/instruments/whisk/controls.generated";
import * as curdle from "../../src/instruments/curdle/controls.generated";

interface Table {
  CONTROLS: readonly ControlDef[];
  SECTIONS: readonly SectionDef[];
  /** The page shows the on-screen keyboard strip (default true). */
  keyboard?: boolean;
}
const TABLES: Record<string, Table> = {
  fivefold,
  kettle: { ...kettle, keyboard: false },
  skillet: { ...skillet, keyboard: false },
  colander: { ...colander, keyboard: false },
  whisk: { ...whisk, keyboard: false },
  curdle,
};

export interface TestInstrument extends LanderEntry {
  /** Page URL relative to the test baseURL. */
  url: string;
  controls: readonly ControlDef[];
  sections: readonly SectionDef[];
  /** localStorage key of the Extended features toggle. */
  extendedKey: string;
  /** The page shows the on-screen keyboard strip. */
  keyboard: boolean;
}

export const INSTRUMENTS: readonly TestInstrument[] = LANDER.map((e) => {
  const t = TABLES[e.id];
  if (!t) throw new Error(`tests/support/instruments.ts: no control table for lander entry ${e.id}`);
  return {
    ...e,
    url: `./${e.path}`,
    controls: t.CONTROLS,
    sections: t.SECTIONS,
    extendedKey: `${e.id}.extended.v1`,
    keyboard: t.keyboard ?? true,
  };
});
