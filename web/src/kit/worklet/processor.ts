// P10.2: the AudioWorkletProcessor hosting an instrument's WASM engine (kit::export_wasm!:
// the same exports for every instrument, crates/kit/src/instrument_wasm.rs).
// R2b: "kit-rack" hosts several engines in one worklet, one output each, each with its own
// MessagePort; cables between them carry each output's last value of a block to the input
// for the next block (`inst_jack_out` / `inst_set_jack_external`).
//
// Construction (processorOptions): the module bytes, the event ring buffer (shared in
// SAB mode; absent in message mode), the seed and the warm-up time. Events arrive
// through the ring; in message mode the port handler pushes posted records into a
// private ring, so `process()` is the same in both modes and does not allocate.
// Rare, non-real-time commands (program change, settings) come over the port.

import { EventKind, EventRing, ringBytes } from "../audio/ring";

/// <reference path="./globals.d.ts" />

export interface ProcessorOptions {
  wasm: ArrayBuffer;
  ring?: SharedArrayBuffer;
  seedLo: number;
  seedHi: number;
  settleSeconds: number;
}

export type PortCommand =
  | { type: "events"; records: Float32Array; count: number }
  | { type: "patch"; values: Float32Array }
  /** Global settings in the engine's SETTINGS order (InstrumentDef.settings.encode). */
  | { type: "settings"; values: number[] }
  /** Test aid (P13.4): spin for `ms` in every quantum to simulate a slow device. */
  | { type: "burn"; ms: number }
  /** Debug hook (P11.4/P11.7): read back every control value and the settings. */
  | { type: "debug" }
  /** Data block `k` (J5): replace it, or read it back (a "data" reply). */
  | { type: "set-data"; k: number; values: Float32Array }
  | { type: "get-data"; k: number };

export type PortReply =
  | { type: "ready"; mode: "sab" | "message"; params: string[]; patchCount: number; abi: number; timer: string }
  | { type: "ack"; what: string }
  | { type: "debug"; values: number[]; settings: number[]; cables: number[]; seed: string }
  | { type: "data"; k: number; values: number[] }
  | { type: "error"; message: string };

/** CPU meter (P10.5), posted about twice a second: time spent in `process()` as a
 * fraction of the audio time it produced (mean and worst quantum of the window). */
export interface MeterReport {
  type: "meter";
  load: number;
  peak: number;
  quanta: number;
}

/** Indicator values (kit::Instrument::INDICATORS order), posted when one changes, at
 * most every INDICATOR_SECONDS. */
export interface IndicatorReport {
  type: "indicators";
  values: number[];
}

// `performance` is not in every AudioWorkletGlobalScope; Date.now() is coarse (1 ms)
// but its rounding averages out over a window of many quanta.
const perf = (globalThis as { performance?: { now(): number } }).performance;
const now: () => number = perf ? () => perf.now() : () => Date.now();
const METER_SECONDS = 0.5;
const INDICATOR_SECONDS = 1 / 60;

interface Exports {
  memory: WebAssembly.Memory;
  inst_abi_version(): number;
  inst_init(rate: number, seedLo: number, seedHi: number): number;
  inst_settle(seconds: number): void;
  inst_param_count(): number;
  inst_patch_count(): number;
  inst_param_id_ptr(i: number): number;
  inst_param_id_len(i: number): number;
  inst_set(i: number, v: number): number;
  inst_get(i: number): number;
  inst_patch_in_ptr(): number;
  inst_load_patch(): number;
  inst_note_on(note: number, velocity: number): void;
  inst_note_off(note: number): void;
  inst_midi_realtime(status: number): void;
  inst_midi_message(status: number, data: number): void;
  inst_data_count(): number;
  inst_data_len(k: number): number;
  inst_data_ptr(): number;
  inst_set_data(k: number): number;
  inst_get_data(k: number): number;
  inst_indicator_count(): number;
  inst_indicator(k: number): number;
  inst_jack_in_count(): number;
  inst_jack_out_count(): number;
  inst_set_cable(inp: number, out: number): void;
  inst_cable(inp: number): number;
  inst_jack_out(k: number): number;
  inst_set_jack_external(inp: number, v: number): void;
  inst_clear_jack_external(inp: number): void;
  inst_setting_count(): number;
  inst_settings_in_ptr(): number;
  inst_apply_settings(): void;
  inst_setting(k: number): number;
  inst_out_ptr(): number;
  inst_process(frames: number): number;
}

const ABI = 9;

/** One engine: its WASM instance, event ring, port and meters (both processors use it). */
class EngineCore {
  readonly x: Exports;
  private readonly ring: EventRing;
  private readonly apply: (kind: number, a: number, b: number) => void;
  private out: Float32Array;
  private meterMs = 0;
  private meterPeak = 0;
  private meterQuanta = 0;
  private burnMs = 0;
  private meterFrames = 0;
  private readonly meter: MeterReport = { type: "meter", load: 0, peak: 0, quanta: 0 };
  private readonly seed: string;
  private readonly indicators: IndicatorReport;
  private indicatorFrames = 0;

  constructor(
    o: ProcessorOptions,
    private readonly port: MessagePort,
  ) {
    const instance = new WebAssembly.Instance(new WebAssembly.Module(o.wasm), {});
    this.x = instance.exports as unknown as Exports;
    const x = this.x;
    if (x.inst_abi_version() !== ABI) throw new Error(`WASM ABI ${x.inst_abi_version()}, expected ${ABI}`);
    if (!x.inst_init(sampleRate, o.seedLo, o.seedHi)) throw new Error(`sample rate ${sampleRate} refused`);
    // The seed the engine was created with, as hex (W0.8: the debug hook reports it).
    const lo = (o.seedLo >>> 0).toString(16);
    this.seed = o.seedHi >>> 0 ? (o.seedHi >>> 0).toString(16) + lo.padStart(8, "0") : lo;
    x.inst_settle(o.settleSeconds);
    this.indicators = { type: "indicators", values: new Array<number>(x.inst_indicator_count()).fill(NaN) };
    this.out = this.view();
    const mode = o.ring ? "sab" : "message";
    this.ring = new EventRing(o.ring ?? new ArrayBuffer(ringBytes()));
    this.apply = (kind, a, b) => {
      switch (kind) {
        case EventKind.Set:
          x.inst_set(a, b);
          break;
        case EventKind.NoteOn:
          x.inst_note_on(a, b);
          break;
        case EventKind.NoteOff:
          x.inst_note_off(a);
          break;
        case EventKind.Action:
          x.inst_set(a, 1);
          break;
        case EventKind.Realtime:
          x.inst_midi_realtime(a);
          break;
        case EventKind.Cable:
          x.inst_set_cable(a, b);
          break;
        case EventKind.Midi:
          x.inst_midi_message(a, b);
          break;
      }
    };
    this.port.onmessage = (e: MessageEvent<PortCommand>) => this.command(e.data);
    // Ids are ASCII (controls.json); TextDecoder is not in every worklet scope.
    const params: string[] = [];
    for (let i = 0; i < x.inst_param_count(); i++) {
      const bytes = new Uint8Array(x.memory.buffer, x.inst_param_id_ptr(i), x.inst_param_id_len(i));
      params.push(String.fromCharCode(...bytes));
    }
    const ready: PortReply = {
      type: "ready",
      mode,
      params,
      patchCount: x.inst_patch_count(),
      abi: ABI,
      timer: perf ? "performance" : "date",
    };
    this.port.postMessage(ready);
  }

  /** The output buffer in linear memory (re-made if memory ever grows). */
  private view(): Float32Array {
    return new Float32Array(this.x.memory.buffer, this.x.inst_out_ptr(), 128);
  }

  private command(c: PortCommand): void {
    const x = this.x;
    try {
      switch (c.type) {
        case "events":
          for (let i = 0; i < c.count; i++) {
            const o = i * 3;
            this.ring.push(c.records[o], c.records[o + 1], c.records[o + 2]);
          }
          break;
        case "patch": {
          const n = x.inst_patch_count();
          if (c.values.length !== n) throw new Error(`patch has ${c.values.length} values, expected ${n}`);
          new Float32Array(x.memory.buffer, x.inst_patch_in_ptr(), n).set(c.values);
          if (!x.inst_load_patch()) throw new Error("patch refused (non-finite value)");
          break;
        }
        case "settings": {
          const n = x.inst_setting_count();
          if (c.values.length !== n) throw new Error(`settings have ${c.values.length} values, expected ${n}`);
          new Float32Array(x.memory.buffer, x.inst_settings_in_ptr(), n).set(c.values);
          x.inst_apply_settings();
          break;
        }
        case "burn":
          this.burnMs = Math.max(0, c.ms);
          break;
        case "set-data": {
          const n = x.inst_data_len(c.k);
          if (n === 0 || c.values.length !== n) throw new Error(`data block ${c.k}: ${c.values.length} values, expected ${n}`);
          new Float32Array(x.memory.buffer, x.inst_data_ptr(), n).set(c.values);
          if (!x.inst_set_data(c.k)) throw new Error(`data block ${c.k} refused (non-finite or out of range)`);
          break;
        }
        case "get-data": {
          const n = x.inst_get_data(c.k);
          const reply: PortReply = { type: "data", k: c.k, values: Array.from(new Float32Array(x.memory.buffer, x.inst_data_ptr(), n)) };
          this.port.postMessage(reply);
          return;
        }
        case "debug": {
          // Not on the audio path: a port message, answered between quanta.
          const values: number[] = [];
          for (let i = 0; i < x.inst_param_count(); i++) values.push(x.inst_get(i));
          const settings: number[] = [];
          for (let k = 0; k < x.inst_setting_count(); k++) settings.push(x.inst_setting(k));
          const cables: number[] = [];
          for (let i = 0; i < x.inst_jack_in_count(); i++) cables.push(x.inst_cable(i));
          const reply: PortReply = { type: "debug", values, settings, cables, seed: this.seed };
          this.port.postMessage(reply);
          return;
        }
      }
      const ack: PortReply = { type: "ack", what: c.type };
      this.port.postMessage(ack);
    } catch (err) {
      const reply: PortReply = { type: "error", message: String(err) };
      this.port.postMessage(reply);
    }
  }

  /** Render one quantum into `out`'s channels (the same mono signal in each). */
  render(out: Float32Array[] | undefined): void {
    const t0 = now();
    this.ring.drain(this.apply);
    if (!out || out.length === 0) return;
    const frames = out[0].length;
    this.x.inst_process(frames);
    if (this.out.buffer !== this.x.memory.buffer) this.out = this.view();
    // Indexed loops: no iterator objects on the audio thread (P10.7 note).
    for (let c = 0; c < out.length; c++) {
      const ch = out[c];
      for (let i = 0; i < frames; i++) ch[i] = this.out[i];
    }
    if (this.burnMs > 0) while (now() - t0 < this.burnMs) {
      // simulated load (test aid)
    }
    const ms = now() - t0;
    this.meterMs += ms;
    this.meterQuanta++;
    this.meterFrames += frames;
    if (ms > this.meterPeak) this.meterPeak = ms;
    this.indicatorFrames += frames;
    if (this.indicators.values.length > 0 && this.indicatorFrames >= sampleRate * INDICATOR_SECONDS) {
      this.indicatorFrames = 0;
      const v = this.indicators.values;
      let changed = false;
      for (let k = 0; k < v.length; k++) {
        const cur = this.x.inst_indicator(k);
        if (cur !== v[k]) {
          v[k] = cur;
          changed = true;
        }
      }
      if (changed) this.port.postMessage(this.indicators);
    }
    if (this.meterFrames >= sampleRate * METER_SECONDS) {
      const quantumMs = (frames * 1000) / sampleRate;
      this.meter.load = this.meterMs / ((this.meterFrames * 1000) / sampleRate);
      this.meter.peak = this.meterPeak / quantumMs;
      this.meter.quanta = this.meterQuanta;
      this.port.postMessage(this.meter);
      this.meterMs = this.meterPeak = this.meterQuanta = this.meterFrames = 0;
    }
  }
}

class InstrumentProcessor extends AudioWorkletProcessor {
  private readonly core: EngineCore;

  constructor(options: AudioWorkletNodeOptions) {
    super(options);
    this.core = new EngineCore(options.processorOptions as ProcessorOptions, this.port);
  }

  process(_inputs: Float32Array[][], outputs: Float32Array[][]): boolean {
    this.core.render(outputs[0]);
    return true;
  }
}

registerProcessor("kit-instrument", InstrumentProcessor);

/** Commands to the rack host's own port (R2b). */
export type RackCommand =
  /** Start an engine on output `slot`; it talks over `port` as a "kit-instrument" would. */
  | { type: "add"; slot: number; options: ProcessorOptions; port: MessagePort }
  | { type: "remove"; slot: number }
  /** Cables between engines: [from slot, output jack, to slot, input jack] per cable. */
  | { type: "cables"; cables: number[] };

export type RackReply = { type: "added"; slot: number } | { type: "ack"; what: string } | { type: "error"; message: string };

class RackProcessor extends AudioWorkletProcessor {
  private readonly cores: (EngineCore | undefined)[];
  /** Cables as quadruples (from, out, to, in); set off the audio path. */
  private cables = new Int32Array(0);

  constructor(options: AudioWorkletNodeOptions) {
    super(options);
    this.cores = new Array<EngineCore | undefined>(options.numberOfOutputs ?? 1).fill(undefined);
    this.port.onmessage = (e: MessageEvent<RackCommand>) => this.command(e.data);
  }

  private command(c: RackCommand): void {
    try {
      switch (c.type) {
        case "add":
          if (c.slot < 0 || c.slot >= this.cores.length) throw new Error(`no output ${c.slot}`);
          this.unplug(c.slot);
          this.cores[c.slot] = new EngineCore(c.options, c.port);
          this.port.postMessage({ type: "added", slot: c.slot } satisfies RackReply);
          return;
        case "remove":
          this.unplug(c.slot);
          this.cores[c.slot] = undefined;
          break;
        case "cables": {
          const next = Int32Array.from(c.cables);
          // Inputs no longer driven go back to their own cable or normal.
          for (let i = 0; i + 3 < this.cables.length; i += 4) {
            const [to, inp] = [this.cables[i + 2], this.cables[i + 3]];
            let kept = false;
            for (let k = 0; k + 3 < next.length; k += 4) if (next[k + 2] === to && next[k + 3] === inp) kept = true;
            if (!kept) this.cores[to]?.x.inst_clear_jack_external(inp);
          }
          this.cables = next;
          break;
        }
      }
      this.port.postMessage({ type: "ack", what: c.type } satisfies RackReply);
    } catch (err) {
      this.port.postMessage({ type: "error", message: String(err) } satisfies RackReply);
    }
  }

  /** Drop the cables into and out of `slot`'s engine (it is being replaced or removed). */
  private unplug(slot: number): void {
    const keep: number[] = [];
    for (let i = 0; i + 3 < this.cables.length; i += 4) {
      const c = this.cables.subarray(i, i + 4);
      if (c[0] === slot || c[2] === slot) {
        if (c[2] !== slot) this.cores[c[2]]?.x.inst_clear_jack_external(c[3]);
      } else keep.push(...c);
    }
    this.cables = Int32Array.from(keep);
  }

  process(_inputs: Float32Array[][], outputs: Float32Array[][]): boolean {
    for (let k = 0; k < this.cores.length; k++) this.cores[k]?.render(outputs[k]);
    // Each cable carries its output's value at the end of this block to the input for
    // the next one (CV between instruments at the block rate, D-085).
    const c = this.cables;
    for (let i = 0; i + 3 < c.length; i += 4) {
      const from = this.cores[c[i]];
      const to = this.cores[c[i + 2]];
      if (!from || !to) continue;
      const v = from.x.inst_jack_out(c[i + 1]);
      if (Number.isFinite(v)) to.x.inst_set_jack_external(c[i + 3], v);
    }
    return true;
  }
}

registerProcessor("kit-rack", RackProcessor);
