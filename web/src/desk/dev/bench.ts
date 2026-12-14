// DK3.5: the desk's CPU budget. A full desk through the real engine host (one worklet,
// as the desk runs it), rendered in an OfflineAudioContext as fast as it can: every
// instrument (the plan asks for four of them) playing its first factory program, into all
// five pedals in one chain (SIEVE → BITCRUSH → CHORUS → DELAY → REVERB → the mix).
// Playing: Fivefold five notes held, Kettle and Whisk their sequencers, Colander its
// sequencers (PLAY), Skillet a held note. Best of `runs` after a warm-up run.
//
// web/bench/desk-bench.spec.ts measures each piece alone, the plan's desk (the four
// costliest instruments and the pedals), every instrument with the pedals, and the desk
// with Fivefold on its P10.5 stress patch, each on a fresh page (engine memory is freed with the page).
import { EngineHost } from "../../kit/audio/host";
import { OUTPUT, type AudioCable } from "../../kit/audio/graph";
import type { InstrumentDef } from "../../kit/instrument";
import { fromDict, patchControls } from "../../kit/programs/patch";
import { COLANDER } from "../../instruments/colander/instrument";
import { FIVEFOLD } from "../../instruments/fivefold/instrument";
import { BENCH_NOTES, BENCH_PATCH } from "../../instruments/fivefold/dev/bench-patch";
import { KETTLE } from "../../instruments/kettle/instrument";
import { SKILLET } from "../../instruments/skillet/instrument";
import { WHISK } from "../../instruments/whisk/instrument";
import { pedalById } from "../../pedals";

const RATE = 48_000;

/** The instruments, in slots 0–4. */
const INSTRUMENTS: InstrumentDef[] = [FIVEFOLD, KETTLE, SKILLET, COLANDER, WHISK].map((d) => d as InstrumentDef);
/** The pedal chain, in slots 5–9. */
export const CHAIN = ["sieve", "bitcrush", "chorus", "delay", "reverb"] as const;
const BASE = INSTRUMENTS.length;

export interface Desk {
  /** Indices into INSTRUMENTS. */
  instruments: number[];
  pedals: boolean;
  /** Fivefold on its stress patch instead of its first factory program. */
  stress?: boolean;
  /** Every instrument on its CPU fallback settings (InstrumentDef.settings.lower). */
  lower?: boolean;
}

/** Build `desk` in `ctx`. */
async function build(ctx: OfflineAudioContext, desk: Desk): Promise<void> {
  const host = await EngineHost.create(ctx, 16);
  host.node.connect(ctx.destination);
  for (const i of desk.instruments) {
    const def = INSTRUMENTS[i];
    const s = await host.engine(i, { def, settleSeconds: 0 });
    const lowered = desk.lower ? def.settings.lower?.(def.settings.defaults) : undefined;
    if (lowered !== undefined) await s.setSettings(lowered);
    const entry = def.factory?.()[0];
    if (entry) {
      const p = fromDict(entry.data, def);
      await s.loadPatch(Float32Array.from(patchControls(def).map((c) => Number(p.params[c.id]))));
      for (const [k, b] of (def.data ?? []).entries()) if (p.data[b.id]) await s.setData(k, p.data[b.id]);
    }
    if (def.id === "fivefold") {
      if (desk.stress) for (const [id, v] of BENCH_PATCH) s.set(id, v);
      for (const n of BENCH_NOTES) s.noteOn(n, 100);
    } else if (def.id === "kettle" || def.id === "whisk") {
      s.set("run", true);
    } else if (def.id === "colander") {
      s.set("play", true);
    } else {
      s.noteOn(48, 100);
    }
    await s.flush();
  }
  if (desk.pedals) {
    const fx = await Promise.all(CHAIN.map((id, k) => host.engine(BASE + k, { def: pedalById(id)!.def, settleSeconds: 0 })));
    // Every pedal doing its work: SIEVE driven, the others at their (wet) defaults.
    fx[0].set("drive", 0.3);
    await Promise.all(fx.map((p) => p.flush()));
    const cables: AudioCable[] = desk.instruments.map((i) => ({ from: i, to: BASE, gain: 0.5 }));
    for (let k = 0; k + 1 < CHAIN.length; k++) cables.push({ from: BASE + k, to: BASE + k + 1, gain: 1 });
    cables.push({ from: BASE + CHAIN.length - 1, to: OUTPUT, gain: 1 });
    const refused = await host.setAudio(cables);
    if (refused) throw new Error(`desk bench: ${refused}`);
  }
}

const rmsOf = (y: Float32Array) => Math.sqrt(y.reduce((s, v) => s + v * v, 0) / y.length);

/** Real-time factor of `desk` (best of `runs` renders of `seconds`, after a warm-up). */
async function measure(desk: Desk, seconds: number, runs: number): Promise<{ factor: number; walls: number[]; rms: number }> {
  const walls: number[] = [];
  let rms = 0;
  for (let r = 0; r <= runs; r++) {
    const secs = r === 0 ? 1 : seconds; // the first run warms up the JIT
    const ctx = new OfflineAudioContext(2, Math.round(secs * RATE), RATE);
    await build(ctx, desk);
    const t0 = performance.now();
    const buf = await ctx.startRendering();
    const wall = (performance.now() - t0) / 1000;
    if (r > 0) walls.push(wall);
    rms = rmsOf(buf.getChannelData(0));
  }
  return { factor: seconds / Math.min(...walls), walls, rms };
}

declare global {
  interface Window {
    /** One measurement (load the page afresh for each: engines' memory is freed with
     * the page, not with their contexts). */
    deskMeasure: (desk: Desk, seconds: number, runs: number) => Promise<{ factor: number; walls: number[]; rms: number }>;
    /** The instruments' ids, by index. */
    deskInstruments: string[];
  }
}
window.deskMeasure = measure;
window.deskInstruments = INSTRUMENTS.map((d) => d.id);
document.getElementById("ready")!.textContent = "ready";
