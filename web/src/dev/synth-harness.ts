// P10.2 test harness: renders the engine in an OfflineAudioContext through the real
// AudioWorklet and returns level statistics, for the Playwright tests.

import { Synth, type Mode } from "../audio/synth";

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

declare global {
  interface Window {
    fivefold: { render: typeof render; isolated: boolean };
  }
}

window.fivefold = { render, isolated: globalThis.crossOriginIsolated === true };
document.getElementById("status")!.textContent = "Ready.";
