// P10.2 test harness: renders the engine in an OfflineAudioContext through the real
// AudioWorklet and returns level statistics, for the Playwright tests.

import "../instrument"; // registers Fivefold: first
import { Synth, type Mode } from "../../../kit/audio/synth";
import { BENCH_NOTES, BENCH_PATCH } from "./bench-patch";

export interface RenderResult {
  mode: Mode;
  sampleRate: number;
  rms: number;
  peak: number;
  finite: boolean;
  /** Mean of channel 0 over the rendered frames. */
  samples?: number[];
}

export interface RenderRequest {
  mode: Mode | "auto";
  sampleRate?: number;
  seconds?: number;
  note?: number;
  /** Return channel 0 as numbers (for parity tests). */
  keepSamples?: boolean;
  params?: Record<string, number | boolean>;
  settleSeconds?: number;
}

async function render(req: RenderRequest): Promise<RenderResult> {
  const rate = req.sampleRate ?? 48_000;
  const frames = Math.round((req.seconds ?? 0.5) * rate);
  const ctx = new OfflineAudioContext(2, frames, rate);
  const synth = await Synth.create(ctx, { mode: req.mode, settleSeconds: req.settleSeconds ?? 0.2 });
  synth.node.connect(ctx.destination);
  for (const [id, v] of Object.entries(req.params ?? {})) synth.set(id, v);
  synth.noteOn(req.note ?? 57, 100);
  await synth.flush();
  const buf = await ctx.startRendering();
  const y = buf.getChannelData(0);
  let sum = 0;
  let peak = 0;
  let finite = true;
  for (const v of y) {
    if (!Number.isFinite(v)) finite = false;
    sum += v * v;
    peak = Math.max(peak, Math.abs(v));
  }
  return {
    mode: synth.mode,
    sampleRate: rate,
    rms: Math.sqrt(sum / y.length),
    peak,
    finite,
    samples: req.keepSamples ? Array.from(y) : undefined,
  };
}

export interface BenchResult {
  seconds: number;
  wallSeconds: number[];
  realtimeFactor: number;
  rms: number;
}

/** P10.5: the native benchmark's work (5 voices, 4x, full modulation) through the real
 * worklet in an OfflineAudioContext, which renders as fast as it can. Best of `runs`. */
async function bench(seconds = 5, runs = 3): Promise<BenchResult> {
  const rate = 48_000;
  const wasm = await (await fetch(`${import.meta.env.BASE_URL}wasm/fivefold.wasm`)).arrayBuffer();
  const walls: number[] = [];
  let rms = 0;
  for (let r = 0; r <= runs; r++) {
    const secs = r === 0 ? 1 : seconds; // first run warms up the JIT
    const ctx = new OfflineAudioContext(1, Math.round(secs * rate), rate);
    const synth = await Synth.create(ctx, { mode: "auto", wasmBytes: wasm, settleSeconds: 0.2 });
    synth.node.connect(ctx.destination);
    for (const [id, v] of BENCH_PATCH) synth.set(id, v);
    for (const n of BENCH_NOTES) synth.noteOn(n, 100);
    await synth.flush();
    const t0 = performance.now();
    const buf = await ctx.startRendering();
    const wall = (performance.now() - t0) / 1000;
    if (r > 0) walls.push(wall);
    const y = buf.getChannelData(0);
    let s = 0;
    for (const v of y) s += v * v;
    rms = Math.sqrt(s / y.length);
  }
  return { seconds, wallSeconds: walls, realtimeFactor: seconds / Math.min(...walls), rms };
}

declare global {
  interface Window {
    fivefold: { render: typeof render; bench: typeof bench; isolated: boolean };
  }
}

window.fivefold = { render, bench, isolated: globalThis.crossOriginIsolated === true };
document.getElementById("status")!.textContent = "Ready.";
