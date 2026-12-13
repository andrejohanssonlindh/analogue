// Whisk: the generative dual-sequence synth (a sine VCO with thru-zero FM, a MOD VCO, a
// wavefolder and a state-variable filter in three ORDERs, two bit sequencers with CORRUPT
// and a quantizer, a 32-point patch bay). Its definition for the web kit: control table
// (generated from spec/whisk/controls.json, with the sequencer and buffer data blocks),
// engine module, settings and the factory bank. Import this module first in every Whisk page.

import { useInstrument, type FactoryEntry } from "../../kit/instrument";
import { defaultData, type Data } from "../../kit/programs/patch";
import { CONTROLS, DATA, JACKS, LAYOUT, SECTIONS } from "./controls.generated";
import { ENGINE_SETTINGS, type Settings } from "./settings";

// The factory bank (W5.3): presets/whisk/index.json and presets/whisk/factory/*.json.
interface IndexEntry {
  file: string;
  name: string;
  category: string;
}
const index = Object.values(
  import.meta.glob("../../../../presets/whisk/index.json", { eager: true, import: "default" }),
)[0] as { presets: IndexEntry[] };
const files = import.meta.glob("../../../../presets/whisk/factory/*.json", { eager: true, import: "default" });

function factory(): FactoryEntry[] {
  return index.presets.map((e) => {
    const data = files[`../../../../presets/whisk/${e.file}`];
    if (!data) throw new Error(`factory preset missing: ${e.file}`);
    return { ...e, data };
  });
}

export const WHISK = useInstrument<Settings>({
  id: "whisk",
  name: "Whisk",
  controls: CONTROLS,
  sections: SECTIONS,
  jacks: JACKS,
  layout: LAYOUT,
  data: DATA,
  wasmUrl: () => `${import.meta.env.BASE_URL}wasm/whisk.wasm`,
  settings: ENGINE_SETTINGS,
  factory,
});

/** Engine indicators (crates/whisk `INDICATORS` order). */
export const INDICATOR = {
  eg1V: 0,
  eg2V: 1,
  seq1Lights: 2,
  seq2Lights: 3,
  seq1Length: 4,
  seq2Length: 5,
  qtzMode: 6,
  midiDivision: 7,
  running: 8,
  transpose: 9,
} as const;

/** How long a control the user just set ignores the engine's indicators: one that was
 * sent before the engine applied the change would set it back (W5.5a). */
export const FOLLOW_HOLD_MS = 300;

/** Controls that follow the engine (D-140): RUN (MIDI Start / Stop), and the strip's
 * selectors (the panel's combos and programs change them). `held(id)` is true while
 * the user's own change to `id` may not have reached the indicators yet. */
export function follow(
  v: ArrayLike<number>,
  panel: { get(id: string): unknown; set(id: string, v: number | boolean): void },
  held: (id: string) => boolean = () => false,
): void {
  const running = v[INDICATOR.running] === 1;
  if (!held("run") && panel.get("run") !== running) panel.set("run", running);
  const qtz = v[INDICATOR.qtzMode] - 1;
  if (!held("qtz_select") && qtz >= 0 && panel.get("qtz_select") !== qtz) panel.set("qtz_select", qtz);
  const div = v[INDICATOR.midiDivision] - 1;
  if (!held("midi_division") && div >= 0 && panel.get("midi_division") !== div) panel.set("midi_division", div);
}

/** `follow` with the hold: remembers when each control was last set by the user and
 * applies the latest indicators again once a hold ends (the engine sends indicators
 * only as they change, so one that arrived during the hold would otherwise be lost). */
export class Follower {
  private readonly at = new Map<string, number>();
  private last?: ArrayLike<number>;
  private timer = 0;
  constructor(private readonly panel: Parameters<typeof follow>[1]) {}

  touch(id: string): void {
    this.at.set(id, performance.now());
    window.clearTimeout(this.timer);
    this.timer = window.setTimeout(() => this.last && this.update(this.last), FOLLOW_HOLD_MS + 20);
  }

  update(v: ArrayLike<number>): void {
    this.last = Array.from(v);
    follow(v, this.panel, this.held);
  }

  private readonly held = (id: string): boolean => performance.now() - (this.at.get(id) ?? -Infinity) < FOLLOW_HOLD_MS;
}

interface DataEngine {
  getData(k: number): Promise<number[]>;
  setData(k: number, values: number[]): Promise<void>;
}

/** The program's sequencer state and buffer (data blocks 0 and 1, D-134), kept in step
 * with the engine, which changes them as it plays: `poll` reads them back. A read that
 * overlaps a load (a program sent to the engine, or set here) is dropped, so it cannot
 * put the state from before the load back (W5.5a). */
export class EngineData {
  private data: Data = defaultData(WHISK);
  private gen = 0;
  private sending = 0;

  get(): Data {
    return this.data;
  }

  set(d: Data): void {
    this.data = d;
    this.gen++;
  }

  async send(s: DataEngine, d: Data): Promise<void> {
    this.set(d);
    this.sending++;
    try {
      for (const [k, block] of (WHISK.data ?? []).entries()) if (d[block.id]) await s.setData(k, d[block.id]);
    } finally {
      this.sending--;
      this.gen++;
    }
  }

  /** Reads the engine's blocks; true if they changed (the program is now edited). */
  async poll(s: DataEngine): Promise<boolean> {
    const g = this.gen;
    const read: number[][] = [];
    for (const k of (WHISK.data ?? []).keys()) read.push((await s.getData(k)).map((x) => Math.round(x * 1e4) / 1e4));
    if (g !== this.gen || this.sending) return false;
    const next: Data = { ...this.data };
    let changed = false;
    for (const [k, block] of (WHISK.data ?? []).entries()) {
      const now = read[k];
      const was = this.data[block.id];
      if (!was || now.length !== was.length || now.some((x, i) => Math.abs(x - was[i]) > 1e-4)) {
        next[block.id] = now;
        changed = true;
      }
    }
    if (changed) this.data = next;
    return changed;
  }
}

/** Bits per sequencer. */
export const BITS = 8;
