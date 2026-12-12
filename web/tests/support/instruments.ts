// The instruments the generic UI specs run against (K0.3): every lander entry
// (src/lander/instruments.ts), with its generated control table. A new instrument adds
// one line to TABLES.
import type { ControlDef, SectionDef } from "../../src/kit/instrument";
import { INSTRUMENTS as LANDER, type LanderEntry } from "../../src/lander/instruments";
import * as fivefold from "../../src/instruments/fivefold/controls.generated";
import * as kettle from "../../src/instruments/kettle/controls.generated";

const TABLES: Record<string, { CONTROLS: readonly ControlDef[]; SECTIONS: readonly SectionDef[] }> = {
  fivefold,
  kettle,
};

export interface TestInstrument extends LanderEntry {
  /** Page URL relative to the test baseURL. */
  url: string;
  controls: readonly ControlDef[];
  sections: readonly SectionDef[];
  /** localStorage key of the Extended features toggle. */
  extendedKey: string;
}

export const INSTRUMENTS: readonly TestInstrument[] = LANDER.map((e) => {
  const t = TABLES[e.id];
  if (!t) throw new Error(`tests/support/instruments.ts: no control table for lander entry ${e.id}`);
  return { ...e, url: `./${e.path}`, controls: t.CONTROLS, sections: t.SECTIONS, extendedKey: `${e.id}.extended.v1` };
});
