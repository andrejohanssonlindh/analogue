// P10.3: audio context lifecycle around the engine.
//
// - Start only from a user gesture (autoplay policy): `start()` must be called from a
//   click/touch/key handler. It creates the context, unlocks iOS (a one-sample silent
//   buffer played inside the gesture, then resume), loads the worklet and the engine.
// - Resume after the page was hidden or the context was interrupted (iOS calls,
//   Bluetooth changes): on `visibilitychange` to visible, on `pageshow`, and on the
//   next user gesture if the browser refused to resume without one.
// - Any rate the device gives works (44.1, 48 and 96 kHz tested); a rate can be forced
//   for tests. A context keeps the rate it was created with: the engine is initialised
//   at ctx.sampleRate and the browser resamples to the device. If the browser closes
//   the context (state "closed"), `start()` creates a new one at the current rate.

import type { MeterReport } from "../worklet/processor";
import { instrument } from "../instrument";
import { QualityGovernor } from "./fallback";
import { Synth, type Mode } from "./synth";

export type RuntimeState = "idle" | "starting" | "running" | "suspended" | "interrupted" | "closed" | "error";

export interface RuntimeOptions {
  sampleRate?: number;
  mode?: Mode | "auto";
  onState?: (s: RuntimeState, detail?: string) => void;
  onMeter?: (m: MeterReport) => void;
  /** Indicator values from the engine (kit::Instrument::INDICATORS order), on change. */
  onIndicators?: (values: readonly number[]) => void;
  /** Called when the CPU governor lowers the settings (P13.4; InstrumentDef.settings.lower). */
  onFallback?: (m: MeterReport) => void;
  /** The engine's random seed, read when audio starts (W0.6; default the host's). */
  seed?: () => bigint;
}

/** Audio context lifecycle around the page's instrument; `S` is its settings type. */
export class AudioRuntime<S = unknown> {
  ctx?: AudioContext;
  synth?: Synth<S>;
  /** Gain after the engine (also the meter tap for tests). */
  output?: GainNode;
  analyser?: AnalyserNode;
  /** The last meter reports since start, oldest first (diagnostics and tests). */
  readonly meterLog: { load: number; peak: number }[] = [];
  /** Current global settings, as last sent to the engine. */
  settings: S = { ...instrument<S>().settings.defaults };
  private readonly governor = new QualityGovernor<S>(
    () => this.settings,
    (s) => this.setSettings(s),
    { onFallback: (m) => this.opts.onFallback?.(m) },
  );
  private state: RuntimeState = "idle";
  private readonly onVisible = () => {
    if (document.visibilityState === "visible") void this.resume();
  };
  private readonly onGesture = () => void this.resume();

  constructor(private readonly opts: RuntimeOptions = {}) {}

  get current(): RuntimeState {
    return this.state;
  }

  /** Call from a user-gesture handler. Safe to call again (resumes). */
  async start(): Promise<void> {
    if (this.ctx && this.state !== "closed") return this.resume();
    this.set("starting");
    try {
      const ctx = new AudioContext({ latencyHint: "interactive", sampleRate: this.opts.sampleRate });
      this.ctx = ctx;
      // iOS unlock: start a silent one-sample buffer inside the gesture.
      const unlock = ctx.createBufferSource();
      unlock.buffer = ctx.createBuffer(1, 1, ctx.sampleRate);
      unlock.connect(ctx.destination);
      unlock.start();
      const resumed = ctx.resume();
      ctx.onstatechange = () => this.fromContext();
      this.synth = await Synth.create<S>(ctx, { mode: this.opts.mode, seed: this.opts.seed?.() });
      // Settings chosen before audio started (P11.4); the engine starts at the defaults.
      await this.synth.setSettings(this.settings);
      this.synth.onMeter = (m) => {
        this.meterLog.push({ load: m.load, peak: m.peak });
        if (this.meterLog.length > 40) this.meterLog.shift();
        this.governor.observe(m);
        this.opts.onMeter?.(m);
      };
      this.synth.onIndicators = (v) => this.opts.onIndicators?.(v);
      this.output = ctx.createGain();
      this.analyser = ctx.createAnalyser();
      this.analyser.fftSize = 2048;
      this.synth.connect(this.output);
      this.output.connect(ctx.destination);
      this.output.connect(this.analyser);
      await resumed;
      document.addEventListener("visibilitychange", this.onVisible);
      window.addEventListener("pageshow", this.onVisible);
      for (const ev of ["pointerdown", "keydown", "touchend"]) document.addEventListener(ev, this.onGesture, true);
      this.fromContext();
    } catch (err) {
      this.set("error", String(err));
      throw err;
    }
  }

  /** Send global settings to the engine (P9.3). */
  async setSettings(s: S): Promise<void> {
    this.settings = { ...s };
    await this.synth?.setSettings(this.settings);
  }

  async resume(): Promise<void> {
    const ctx = this.ctx;
    if (!ctx || ctx.state === "closed" || ctx.state === "running") return;
    try {
      await ctx.resume();
    } catch {
      // Needs a gesture: the capture listeners retry on the next one.
    }
    this.fromContext();
  }

  async suspend(): Promise<void> {
    await this.ctx?.suspend();
    this.fromContext();
  }

  async close(): Promise<void> {
    document.removeEventListener("visibilitychange", this.onVisible);
    window.removeEventListener("pageshow", this.onVisible);
    for (const ev of ["pointerdown", "keydown", "touchend"]) document.removeEventListener(ev, this.onGesture, true);
    await this.ctx?.close();
    this.set("closed");
  }

  /** RMS of the last analyser frame (for tests and a level meter). */
  level(): number {
    const a = this.analyser;
    if (!a) return 0;
    const buf = new Float32Array(a.fftSize);
    a.getFloatTimeDomainData(buf);
    let s = 0;
    for (const v of buf) s += v * v;
    return Math.sqrt(s / buf.length);
  }

  private fromContext(): void {
    // While starting, the context may run before the engine is loaded: report once ready.
    if (this.state === "starting" && !this.output) return;
    const s = this.ctx?.state as string | undefined;
    if (s === "running" || s === "suspended" || s === "interrupted" || s === "closed") this.set(s);
  }

  private set(s: RuntimeState, detail?: string): void {
    this.state = s;
    this.opts.onState?.(s, detail);
  }
}
