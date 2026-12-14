// P10.2: main-thread handle on the engine running in an AudioWorklet.
//
// Mode "sab": events go through a SharedArrayBuffer ring (needs crossOriginIsolated).
// Mode "message": events are posted over the MessagePort and queued by the worklet.
// "auto" picks "sab" when the page is isolated. The same API in both modes.

import workletUrl from "../worklet/processor.ts?worker&url";
import { SEED_DEFAULT } from "../ui/seed";
import { instrument, type InstrumentDef } from "../instrument";
import { EventKind, EventRing, ringBytes } from "./ring";
import { DUMMY_PLUG } from "../programs/patch";
import type { IndicatorReport, MeterReport, PortCommand, PortReply, ProcessorOptions } from "../worklet/processor";

export type Mode = "sab" | "message";

export interface SynthOptions<S = unknown> {
  mode?: Mode | "auto";
  /** The engine's instrument: its jack order, settings and module URL. Default: the page's
   * registered instrument. A page with several instruments (the desk) gives each its own. */
  def?: InstrumentDef<S>;
  /** URL of the engine module (default: the instrument's wasmUrl()). */
  wasmUrl?: string;
  /** Module bytes, if already fetched (skips the fetch). */
  wasmBytes?: ArrayBuffer;
  seed?: bigint;
  /** Power-on warm-up, seconds (D-039). */
  settleSeconds?: number;
}

const loadedContexts = new WeakSet<BaseAudioContext>();

/** Load the kit's worklet module into `ctx` once (both processors live in it). */
export async function loadWorklet(ctx: BaseAudioContext): Promise<void> {
  if (loadedContexts.has(ctx)) return;
  await ctx.audioWorklet.addModule(workletUrl);
  loadedContexts.add(ctx);
}

/** The host side of an instrument's engine; `S` is its settings type. */
export class Synth<S = unknown> {
  private readonly index: Map<string, number>;
  private readonly ring?: EventRing;
  private pendingAcks: ((r: PortReply) => void)[] = [];
  /** Latest CPU meter report from the worklet (P10.5). */
  meter?: MeterReport;
  onMeter?: (m: MeterReport) => void;
  /** Latest indicator values (kit::Instrument::INDICATORS order), when the engine has any. */
  indicators: readonly number[] = [];
  private indicatorHandler?: (values: readonly number[]) => void;
  /** Called with each indicator report. A handler attached after the engine reported
   * gets the latest values at once: the engine reports only as they change, so a report
   * that came before the handler (while the page was still awaiting start-up) would be
   * lost (seen in WebKit). */
  get onIndicators(): ((values: readonly number[]) => void) | undefined {
    return this.indicatorHandler;
  }
  set onIndicators(f: ((values: readonly number[]) => void) | undefined) {
    this.indicatorHandler = f;
    if (f && this.indicators.length) f(this.indicators);
  }

  private constructor(
    readonly node: AudioWorkletNode,
    readonly mode: Mode,
    readonly params: readonly string[],
    readonly patchCount: number,
    ring: SharedArrayBuffer | undefined,
    /** The worklet's clock for the CPU meter: "performance" (sub-ms) or "date" (1 ms). */
    readonly timer: string = "performance",
    /** Where commands go: the node's own port, or the engine's port in a shared host (R2b). */
    private readonly port: MessagePort = node.port,
    /** Its slot in a shared host (R2b, DK0.2), which plays it through the host's mix;
     * undefined for an engine with a node of its own. */
    readonly slot?: number,
  ) {
    this.index = new Map(params.map((id, i) => [id, i]));
    if (ring) this.ring = new EventRing(ring);
    port.onmessage = (e: MessageEvent<PortReply | MeterReport | IndicatorReport>) => {
      const r = e.data;
      if (r.type === "meter") {
        this.meter = r;
        this.onMeter?.(r);
        return;
      }
      if (r.type === "indicators") {
        this.indicators = r.values;
        this.onIndicators?.(r.values);
        return;
      }
      if (r.type === "error") console.error(`engine worklet: ${r.message}`);
      this.pendingAcks.shift()?.(r);
    };
  }

  static async create<S = unknown>(ctx: BaseAudioContext, opts: SynthOptions<S> = {}): Promise<Synth<S>> {
    const { ring, processorOptions } = await Synth.prepare(ctx, opts);
    // One input: an engine with audio in (a pedal) takes it; others ignore it (DK0.5).
    const node = new AudioWorkletNode(ctx, "kit-instrument", {
      numberOfInputs: 1,
      numberOfOutputs: 1,
      outputChannelCount: [2],
      processorOptions,
    });
    const ready = await Promise.race([
      Synth.ready(node.port),
      new Promise<never>((_, reject) => (node.onprocessorerror = () => reject(new Error("worklet failed to start")))),
    ]);
    return new Synth<S>(node, ready.mode, ready.params, ready.patchCount, ring, ready.timer).of(opts);
  }

  /** An engine in a shared host's slot (R2b): its own port; it sounds through the host's
   * mix (EngineHost), not a node of its own. */
  static async createIn<S = unknown>(
    host: { readonly node: AudioWorkletNode; add(slot: number, options: ProcessorOptions, port: MessagePort): Promise<void> },
    slot: number,
    opts: SynthOptions<S> = {},
  ): Promise<Synth<S>> {
    const { ring, processorOptions } = await Synth.prepare(host.node.context, opts);
    const ch = new MessageChannel();
    const ready = Synth.ready(ch.port1);
    await host.add(slot, processorOptions, ch.port2);
    const r = await ready;
    return new Synth<S>(host.node, r.mode, r.params, r.patchCount, ring, r.timer, ch.port1, slot).of(opts);
  }

  /** The instrument given in the options, if any (else the page's, when first needed). */
  private def?: InstrumentDef<S>;
  private of(opts: SynthOptions<S>): this {
    this.def = opts.def;
    return this;
  }
  private get table(): InstrumentDef<S> {
    return this.def ?? instrument<S>();
  }

  /** Connect this engine's output. An engine in a shared host has none of its own: the
   * host's node is the mix. */
  connect(dest: AudioNode): void {
    if (this.slot !== undefined) throw new Error("an engine in a host plays through the host's mix");
    this.node.connect(dest);
  }

  /** Disconnect this engine's output. */
  disconnect(): void {
    if (this.slot !== undefined) throw new Error("an engine in a host plays through the host's mix");
    this.node.disconnect();
  }

  private static ready(port: MessagePort): Promise<Extract<PortReply, { type: "ready" }>> {
    return new Promise((resolve, reject) => {
      port.onmessage = (e: MessageEvent<PortReply | MeterReport | IndicatorReport>) => {
        const r = e.data;
        if (r.type === "meter" || r.type === "indicators") return;
        if (r.type === "ready") resolve(r);
        else reject(new Error(`worklet: ${r.type === "error" ? r.message : r.type}`));
      };
    });
  }

  /** The worklet module loaded in `ctx`, the engine bytes and the processor options. */
  private static async prepare<S>(
    ctx: BaseAudioContext,
    opts: SynthOptions<S>,
  ): Promise<{ mode: Mode; ring?: SharedArrayBuffer; processorOptions: ProcessorOptions }> {
    const want = opts.mode ?? "auto";
    const canShare = globalThis.crossOriginIsolated === true && typeof SharedArrayBuffer === "function";
    if (want === "sab" && !canShare) throw new Error("SAB mode needs a cross-origin isolated page");
    const mode: Mode = want === "auto" ? (canShare ? "sab" : "message") : want;
    const wasm =
      opts.wasmBytes ??
      (await (await fetch(opts.wasmUrl ?? (opts.def ?? instrument()).wasmUrl())).arrayBuffer());
    await loadWorklet(ctx);
    const ring = mode === "sab" ? new SharedArrayBuffer(ringBytes()) : undefined;
    const seed = opts.seed ?? BigInt(`0x${SEED_DEFAULT}`);
    const processorOptions: ProcessorOptions = {
      wasm,
      ring,
      seedLo: Number(seed & 0xffffffffn),
      seedHi: Number((seed >> 32n) & 0xffffffffn),
      settleSeconds: opts.settleSeconds ?? 1.0,
    };
    return { mode, ring, processorOptions };
  }

  /** Index of a controls.json id (or an action such as "retune"); throws if unknown. */
  indexOf(id: string): number {
    const i = this.index.get(id);
    if (i === undefined) throw new Error(`unknown control ${id}`);
    return i;
  }

  set(id: string, value: number | boolean): void {
    this.event(EventKind.Set, this.indexOf(id), typeof value === "boolean" ? Number(value) : value);
  }

  noteOn(note: number, velocity = 100): void {
    this.event(EventKind.NoteOn, note, velocity);
  }

  noteOff(note: number): void {
    this.event(EventKind.NoteOff, note, 0);
  }

  /** A MIDI channel message (channel nibble 0) or song position (ABI 8). */
  midi(status: number, d1: number, d2: number): void {
    this.event(EventKind.Midi, status, (d1 & 0x7f) | ((d2 & 0x7f) << 8));
  }

  /** A MIDI real-time byte (0xF8 clock, 0xFA start, 0xFB continue, 0xFC stop). */
  realtime(status: number): void {
    this.event(EventKind.Realtime, status, 0);
  }

  /** Patch output jack `out` (index) into input jack `inp`, or remove the cable (`out`
   * undefined). Indices are the instrument's jack order (InstrumentDef.jacks). */
  cable(inp: number, out?: number): void {
    this.event(EventKind.Cable, inp, out ?? -1);
  }

  /** Set every input's cable from a {input id: output id} map (InstrumentDef.jacks);
   * inputs not in the map are unpatched. Sends only the inputs that change. */
  setCables(cables: Record<string, string>): void {
    const jacks = this.table.jacks ?? [];
    const outs = jacks.filter((j) => j.direction === "out").map((j) => j.id);
    jacks
      .filter((j) => j.direction === "in")
      .forEach((j, i) => {
        // A dummy plug ("none", S4.3) is the index one past the last output.
        const c = cables[j.id];
        const o = !c ? -1 : c === DUMMY_PLUG ? outs.length : outs.indexOf(c);
        if ((this.sentCables.get(i) ?? -1) === o) return;
        // A full ring drops the event: then leave the cache so the next call retries.
        if (this.event(EventKind.Cable, i, o)) this.sentCables.set(i, o);
      });
  }
  /** Cables sent to the engine (input index -> output index, -1 none). */
  private readonly sentCables = new Map<number, number>();

  /** Run an action control (a button such as "retune"). */
  action(id: string): void {
    this.event(EventKind.Action, this.indexOf(id), 0);
  }

  retune(): void {
    this.action("retune");
  }

  /** Program change: values in controls.json patch order (`params.slice(0, patchCount)`). */
  loadPatch(values: Float32Array): Promise<void> {
    if (values.length !== this.patchCount) throw new Error(`expected ${this.patchCount} values`);
    return this.command({ type: "patch", values });
  }

  /** Program change from a {id: value} map; missing ids keep their current value. */
  loadPatchParams(params: Record<string, number | boolean>, base: Float32Array): Promise<void> {
    const values = base.slice();
    for (const [id, v] of Object.entries(params)) {
      const i = this.indexOf(id);
      if (i >= this.patchCount) throw new Error(`${id} is not a programmable control`);
      values[i] = typeof v === "boolean" ? Number(v) : v;
    }
    return this.loadPatch(values);
  }

  setSettings(s: S): Promise<void> {
    return this.command({ type: "settings", values: this.table.settings.encode(s) });
  }

  /** Debug hook (P11.4/P11.7): the engine's current control values by id (actions
   * omitted) and its settings after clamping. */
  debug(): Promise<{ values: Record<string, number>; settings: S; cables: Record<string, string>; seed: string }> {
    return new Promise((resolve, reject) => {
      this.pendingAcks.push((r) => {
        if (r.type !== "debug") return reject(new Error(r.type === "error" ? r.message : `unexpected ${r.type}`));
        const values: Record<string, number> = {};
        r.values.forEach((v, i) => {
          if (!Number.isNaN(v)) values[this.params[i]] = v;
        });
        // Cables by jack id (input -> output), as a patch file writes them.
        const jacks = this.table.jacks ?? [];
        const ins = jacks.filter((j) => j.direction === "in");
        const outs = jacks.filter((j) => j.direction === "out");
        const cables: Record<string, string> = {};
        r.cables.forEach((o, i) => {
          if (o >= 0 && ins[i] && outs[o]) cables[ins[i].id] = outs[o].id;
          else if (o === outs.length && ins[i]) cables[ins[i].id] = DUMMY_PLUG;
        });
        resolve({ values, settings: this.table.settings.decode(r.settings), cables, seed: r.seed });
      });
      this.port.postMessage({ type: "debug" } satisfies PortCommand);
    });
  }

  /** Replace data block `k` (format v3, J5; the instrument's `data` order). */
  setData(k: number, values: ArrayLike<number>): Promise<void> {
    return this.command({ type: "set-data", k, values: Float32Array.from(values) });
  }

  /** Put a sample into slot `k` (DK4.2; the instrument's `samples` order): copied into
   * the engine's own storage between quanta. Rejects when the slot has no room for it. */
  setSample(k: number, s: { l: Float32Array; r: Float32Array; rate: number }): Promise<void> {
    return this.command({ type: "set-sample", k, l: s.l, r: s.r, rate: s.rate });
  }

  /** Sample slot `k` as the engine holds it now (empty: no frames, rate 0), or `count`
   * frames of it from frame `from` (a recorder's new frames, DK4.3); `frames` is the
   * slot's whole length. */
  getSample(k: number, from?: number, count?: number): Promise<{ l: Float32Array; r: Float32Array; rate: number; frames: number }> {
    return new Promise((resolve, reject) => {
      this.pendingAcks.push((r) => {
        if (r.type !== "sample") return reject(new Error(r.type === "error" ? r.message : `unexpected ${r.type}`));
        resolve({ l: r.l, r: r.r, rate: r.rate, frames: r.frames });
      });
      this.port.postMessage({ type: "get-sample", k, from, count } satisfies PortCommand);
    });
  }

  /** Data block `k` as the engine holds it now (sequencer memory, engine state). */
  getData(k: number): Promise<number[]> {
    return new Promise((resolve, reject) => {
      this.pendingAcks.push((r) => {
        if (r.type !== "data") return reject(new Error(r.type === "error" ? r.message : `unexpected ${r.type}`));
        resolve(r.values);
      });
      this.port.postMessage({ type: "get-data", k } satisfies PortCommand);
    });
  }

  /** Test aid (P13.4): make every quantum take at least `ms` (simulated slow device). */
  burn(ms: number): Promise<void> {
    return this.command({ type: "burn", ms });
  }

  /** Resolves when the worklet has taken every event sent so far (message mode), or at
   * once (SAB mode: events are in shared memory already). */
  flush(): Promise<void> {
    return this.mode === "sab" ? Promise.resolve() : this.command({ type: "events", records: new Float32Array(0), count: 0 });
  }

  /** Send one event; false if the ring was full and it was dropped. */
  private event(kind: EventKind, a: number, b: number): boolean {
    if (this.ring) {
      if (this.ring.push(kind, a, b)) return true;
      console.warn("kit: event ring full, event dropped");
      return false;
    }
    const records = new Float32Array([kind, a, b]);
    void this.command({ type: "events", records, count: 1 });
    return true;
  }

  private command(c: PortCommand): Promise<void> {
    return new Promise((resolve, reject) => {
      this.pendingAcks.push((r) => (r.type === "error" ? reject(new Error(r.message)) : resolve()));
      this.port.postMessage(c);
    });
  }
}
