// P10.2: the AudioWorkletProcessor hosting the WASM engine (crates/wasm, ABI 3).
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
  | { type: "settings"; voices: number; slop: number; quality: number; stepped: boolean; a4Hz: number; velocity: boolean; midiChannel: number }
  /** Test aid (P13.4): spin for `ms` in every quantum to simulate a slow device. */
  | { type: "burn"; ms: number }
  /** Debug hook (P11.4/P11.7): read back every control value and the settings. */
  | { type: "debug" };

export type PortReply =
  | { type: "ready"; mode: "sab" | "message"; params: string[]; patchCount: number; abi: number; timer: string }
  | { type: "ack"; what: string }
  | { type: "debug"; values: number[]; settings: number[] }
  | { type: "error"; message: string };

/** CPU meter (P10.5), posted about twice a second: time spent in `process()` as a
 * fraction of the audio time it produced (mean and worst quantum of the window). */
export interface MeterReport {
  type: "meter";
  load: number;
  peak: number;
  quanta: number;
}

// `performance` is not in every AudioWorkletGlobalScope; Date.now() is coarse (1 ms)
// but its rounding averages out over a window of many quanta.
const perf = (globalThis as { performance?: { now(): number } }).performance;
const now: () => number = perf ? () => perf.now() : () => Date.now();
const METER_SECONDS = 0.5;

interface Exports {
  memory: WebAssembly.Memory;
  fivefold_abi_version(): number;
  fivefold_init(rate: number, seedLo: number, seedHi: number): number;
  fivefold_settle(seconds: number): void;
  fivefold_param_count(): number;
  fivefold_patch_count(): number;
  fivefold_param_id_ptr(i: number): number;
  fivefold_param_id_len(i: number): number;
  fivefold_set(i: number, v: number): number;
  fivefold_patch_in_ptr(): number;
  fivefold_load_patch(): number;
  fivefold_note_on(note: number, velocity: number): void;
  fivefold_note_off(note: number): void;
  fivefold_retune(): void;
  fivefold_set_settings(v: number, slop: number, q: number, st: number, a4: number, vel: number, ch: number): void;
  fivefold_get(i: number): number;
  fivefold_setting(k: number): number;
  fivefold_out_ptr(): number;
  fivefold_process(frames: number): number;
}

const ABI = 3;

class FivefoldProcessor extends AudioWorkletProcessor {
  private readonly x: Exports;
  private readonly ring: EventRing;
  private readonly apply: (kind: number, a: number, b: number) => void;
  private out: Float32Array;
  private meterMs = 0;
  private meterPeak = 0;
  private meterQuanta = 0;
  private burnMs = 0;
  private meterFrames = 0;
  private readonly meter: MeterReport = { type: "meter", load: 0, peak: 0, quanta: 0 };

  constructor(options: AudioWorkletNodeOptions) {
    super(options);
    const o = options.processorOptions as ProcessorOptions;
    const instance = new WebAssembly.Instance(new WebAssembly.Module(o.wasm), {});
    this.x = instance.exports as unknown as Exports;
    const x = this.x;
    if (x.fivefold_abi_version() !== ABI) throw new Error(`WASM ABI ${x.fivefold_abi_version()}, expected ${ABI}`);
    if (!x.fivefold_init(sampleRate, o.seedLo, o.seedHi)) throw new Error(`sample rate ${sampleRate} refused`);
    x.fivefold_settle(o.settleSeconds);
    this.out = this.view();
    const mode = o.ring ? "sab" : "message";
    this.ring = new EventRing(o.ring ?? new ArrayBuffer(ringBytes()));
    this.apply = (kind, a, b) => {
      switch (kind) {
        case EventKind.Set:
          x.fivefold_set(a, b);
          break;
        case EventKind.NoteOn:
          x.fivefold_note_on(a, b);
          break;
        case EventKind.NoteOff:
          x.fivefold_note_off(a);
          break;
        case EventKind.Retune:
          x.fivefold_retune();
          break;
      }
    };
    this.port.onmessage = (e: MessageEvent<PortCommand>) => this.command(e.data);
    // Ids are ASCII (controls.json); TextDecoder is not in every worklet scope.
    const params: string[] = [];
    for (let i = 0; i < x.fivefold_param_count(); i++) {
      const bytes = new Uint8Array(x.memory.buffer, x.fivefold_param_id_ptr(i), x.fivefold_param_id_len(i));
      params.push(String.fromCharCode(...bytes));
    }
    const ready: PortReply = {
      type: "ready",
      mode,
      params,
      patchCount: x.fivefold_patch_count(),
      abi: ABI,
      timer: perf ? "performance" : "date",
    };
    this.port.postMessage(ready);
  }

  /** The output buffer in linear memory (re-made if memory ever grows). */
  private view(): Float32Array {
    return new Float32Array(this.x.memory.buffer, this.x.fivefold_out_ptr(), 128);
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
          const n = x.fivefold_patch_count();
          if (c.values.length !== n) throw new Error(`patch has ${c.values.length} values, expected ${n}`);
          new Float32Array(x.memory.buffer, x.fivefold_patch_in_ptr(), n).set(c.values);
          if (!x.fivefold_load_patch()) throw new Error("patch refused (non-finite value)");
          break;
        }
        case "settings":
          x.fivefold_set_settings(c.voices, c.slop, c.quality, c.stepped ? 1 : 0, c.a4Hz, c.velocity ? 1 : 0, c.midiChannel);
          break;
        case "burn":
          this.burnMs = Math.max(0, c.ms);
          break;
        case "debug": {
          // Not on the audio path: a port message, answered between quanta.
          const values: number[] = [];
          for (let i = 0; i < x.fivefold_param_count(); i++) values.push(x.fivefold_get(i));
          const settings: number[] = [];
          for (let k = 0; k < 7; k++) settings.push(x.fivefold_setting(k));
          const reply: PortReply = { type: "debug", values, settings };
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

  process(_inputs: Float32Array[][], outputs: Float32Array[][]): boolean {
    const t0 = now();
    this.ring.drain(this.apply);
    const out = outputs[0];
    if (!out || out.length === 0) return true;
    const frames = out[0].length;
    this.x.fivefold_process(frames);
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
    if (this.meterFrames >= sampleRate * METER_SECONDS) {
      const quantumMs = (frames * 1000) / sampleRate;
      this.meter.load = this.meterMs / ((this.meterFrames * 1000) / sampleRate);
      this.meter.peak = this.meterPeak / quantumMs;
      this.meter.quanta = this.meterQuanta;
      this.port.postMessage(this.meter);
      this.meterMs = this.meterPeak = this.meterQuanta = this.meterFrames = 0;
    }
    return true;
  }
}

registerProcessor("fivefold", FivefoldProcessor);
