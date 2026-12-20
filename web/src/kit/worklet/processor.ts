// P10.2: the AudioWorkletProcessor hosting an instrument's WASM engine (kit::export_wasm!:
// the same exports for every instrument, crates/kit/src/instrument_wasm.rs).
// R2b, DK0.2: "kit-host" hosts several engines in one worklet, each with its own
// MessagePort, with audio cables between them in render order and one stereo mix out;
// CV cables carry each output's last value of a block to the input for the next block
// (`inst_jack_out` / `inst_set_jack_external`).
// DK0.1 (ABI 10): an engine may take stereo audio in (`inst_audio_in_ptr`) and give
// stereo out; "kit-instrument" feeds it from its node's input. A mono engine's output is
// the same on both sides.
//
// Construction (processorOptions): the module bytes, the event ring buffer (shared in
// SAB mode; absent in message mode), the seed and the warm-up time. Events arrive
// through the ring; in message mode the port handler pushes posted records into a
// private ring, so `process()` is the same in both modes and does not allocate.
// Rare, non-real-time commands (program change, settings) come over the port.

import { EventKind, EventRing, ringBytes } from "../audio/ring";
import { audioOrder, INPUT, OUTPUT, portOf, type AudioCable } from "../audio/graph";
import { OutputStage } from "../audio/output";
import { ClockOut, ClockTicks, DeskClock, type ClockSource, type TransportState } from "../audio/transport";
import { SeqCore, type HostSeq, type SeqKind } from "../seq/core";
import { GenCore } from "../seq/gen-core";
import { TimerCore } from "../seq/timer-core";
import { SongCore } from "../seq/song-core";
import { orderSeqs } from "../seq/order";
import { Dests, EventQueue } from "../seq/dests";
import { CLOCK_DEVICE, DeviceOut, isDeviceAim } from "../seq/devices";
import { LineDelay } from "../audio/lineup";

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
  | { type: "get-data"; k: number }
  /** Sample slot `k` (DK4.2, ABI 11): put a sample in (written straight into the
   * engine's storage between quanta), or read the slot back (a "sample" reply). */
  | { type: "set-sample"; k: number; l: Float32Array; r: Float32Array; rate: number }
  | { type: "get-sample"; k: number; from?: number; count?: number };

export type PortReply =
  | { type: "ready"; mode: "sab" | "message"; params: string[]; patchCount: number; abi: number; timer: string; audioIn: number; audioOut: number }
  | { type: "ack"; what: string }
  | { type: "debug"; values: number[]; settings: number[]; cables: number[]; seed: string }
  | { type: "data"; k: number; values: number[] }
  | { type: "sample"; k: number; l: Float32Array; r: Float32Array; rate: number; frames: number }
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
  inst_sample_count(): number;
  inst_sample_room(k: number, frames: number, ch: number): number;
  inst_sample_loaded(k: number, frames: number, rate: number): number;
  inst_sample_frames(k: number): number;
  inst_sample_rate(k: number): number;
  inst_sample_ptr(k: number, ch: number): number;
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
  inst_audio_in_channels(): number;
  inst_audio_out_channels(): number;
  inst_audio_in_ptr(): number;
  inst_transport(bpm: number, beat: number, running: number): void;
}

const ABI = 11;
/** Frames per channel in the engine's audio buffers (kit MAX_FRAMES): the right channel
 * starts this many floats after the left. */
const BLOCK = 128;

/** One engine: its WASM instance, event ring, port and meters (both processors use it). */
class EngineCore {
  readonly x: Exports;
  private readonly ring: EventRing;
  private readonly apply: (kind: number, a: number, b: number) => void;
  /** Left output then right output, BLOCK frames each (a view into linear memory). */
  out: Float32Array;
  /** Each port's left input then its right one (empty for an engine without audio in). */
  private inBuf: Float32Array;
  /** Audio input channels: 0, or 2 per port (DK7.1). */
  readonly audioIn: number;
  private inSilent = true;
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
    this.audioIn = x.inst_audio_in_channels();
    // Made here, not in process(): split rendering's copy of the input (DK10.12).
    this.inSave = new Float32Array(this.audioIn * BLOCK);
    this.out = this.view();
    this.inBuf = this.inView();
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
      audioIn: this.audioIn,
      audioOut: x.inst_audio_out_channels(),
    };
    this.port.postMessage(ready);
  }

  /** The output buffer in linear memory (re-made if memory ever grows). */
  private view(): Float32Array {
    return new Float32Array(this.x.memory.buffer, this.x.inst_out_ptr(), 2 * BLOCK);
  }

  private inView(): Float32Array {
    return this.audioIn > 0 ? new Float32Array(this.x.memory.buffer, this.x.inst_audio_in_ptr(), this.audioIn * BLOCK) : new Float32Array(0);
  }

  /** The engine's input buffer, to fill before `render` (left at 0, right at BLOCK);
   * empty for an engine without audio in. */
  input(): Float32Array {
    if (this.audioIn > 0 && this.inBuf.buffer !== this.x.memory.buffer) this.inBuf = this.inView();
    return this.inBuf;
  }

  /** Copy a node input's channels (one or two; none = silence) into the engine. */
  private feed(inp: Float32Array[] | undefined, frames: number): void {
    const b = this.input();
    if (b.length === 0) return;
    if (!inp || inp.length === 0) {
      if (this.inSilent) return;
      b.fill(0);
      this.inSilent = true;
      return;
    }
    const l = inp[0];
    const r = inp.length > 1 ? inp[1] : inp[0];
    for (let i = 0; i < frames; i++) {
      b[i] = l[i];
      b[BLOCK + i] = r[i];
    }
    this.inSilent = false;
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
        case "set-sample": {
          const n = c.l.length;
          if (c.r.length !== n) throw new Error(`sample ${c.k}: ${n} and ${c.r.length} frames`);
          for (const [ch, v] of [c.l, c.r].entries()) {
            const p = x.inst_sample_room(c.k, n, ch);
            if (!p) throw new Error(`sample slot ${c.k}: no room for ${n} frames`);
            new Float32Array(x.memory.buffer, p, n).set(v);
          }
          if (!x.inst_sample_loaded(c.k, n, c.rate)) throw new Error(`sample ${c.k} refused (non-finite value or rate)`);
          break;
        }
        case "get-sample": {
          // The whole slot, or frames from..from+count of it (a recorder's new frames).
          const all = x.inst_sample_frames(c.k);
          const from = Math.min(all, Math.max(0, Math.floor(c.from ?? 0)));
          const n = Math.min(all - from, Math.max(0, Math.floor(c.count ?? all)));
          const ch = (i: number) => (n ? new Float32Array(x.memory.buffer, x.inst_sample_ptr(c.k, i) + from * 4, n).slice() : new Float32Array(0));
          const [l, r] = [ch(0), ch(1)];
          const reply: PortReply = { type: "sample", k: c.k, l, r, rate: all ? x.inst_sample_rate(c.k) : 0, frames: all };
          this.port.postMessage(reply, [l.buffer, r.buffer]);
          return;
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

  /** Render one quantum into `out`'s channels (left, right; a mono engine's signal is
   * the same in both). `inp` is the node input for an engine with audio in. */
  render(out: Float32Array[] | undefined, inp?: Float32Array[]): void {
    if (!out || out.length === 0) {
      this.ring.drain(this.apply);
      return;
    }
    const frames = out[0].length;
    this.run(frames, inp);
    // Indexed loops: no iterator objects on the audio thread (P10.7 note).
    for (let c = 0; c < out.length; c++) {
      const ch = out[c];
      const o = c === 0 ? 0 : BLOCK;
      for (let i = 0; i < frames; i++) ch[i] = this.out[o + i];
    }
  }

  /** Scratch for split rendering (DK10.2): the block's input and output, made once. */
  private readonly inSave: Float32Array;
  private readonly outSave = new Float32Array(2 * BLOCK);

  /** The engine's block in pieces, split at the frames of sequencer events (D-182): each
   * event lands on its own sample. Events at frame 0 apply before the first piece. The
   * input of each piece is moved to the buffer's start and each piece's output copied
   * into place; `out` holds the whole block after. */
  private split(frames: number, q: EventQueue, idx: Int32Array, n: number): void {
    const x = this.x;
    const inb = this.input();
    if (inb.length > 0) this.inSave.set(inb);
    if (this.out.buffer !== x.memory.buffer) this.out = this.view();
    let out = this.out;
    let pos = 0;
    let j = 0;
    while (pos < frames) {
      while (j < n && q.frame[idx[j]] <= pos) {
        const e = idx[j++];
        this.apply(q.kind[e], q.a[e], q.b[e]);
      }
      const end = j < n ? Math.min(frames, q.frame[idx[j]]) : frames;
      const len = end - pos;
      if (pos > 0 && inb.length > 0) {
        const cur = this.input();
        const save = this.inSave;
        for (let c = 0; c < this.audioIn; c++) {
          const o = c * BLOCK;
          for (let f = 0; f < len; f++) cur[o + f] = save[o + pos + f];
        }
      }
      x.inst_process(len);
      if (out.buffer !== x.memory.buffer) out = this.out = this.view();
      for (let f = 0; f < len; f++) {
        this.outSave[pos + f] = out[f];
        this.outSave[BLOCK + pos + f] = out[BLOCK + f];
      }
      pos = end;
    }
    // Events past the block's end (none should be) apply now.
    while (j < n) {
      const e = idx[j++];
      this.apply(q.kind[e], q.a[e], q.b[e]);
    }
    for (let f = 0; f < frames; f++) {
      out[f] = this.outSave[f];
      out[BLOCK + f] = this.outSave[BLOCK + f];
    }
  }

  /** Take the page's events now (the desk host, before its sequencers read the knobs). The
   * block's run then takes none: a knob event arriving in between (a shared ring) waits for
   * the next block, so the table sees it there (DK10.16). */
  /** Data block `k` from a sequencer (a song section, DK14.2), between quanta: no object
   * made (a view on the engine's memory is kept until the memory grows). */
  writeData(k: number, values: Float32Array): boolean {
    const x = this.x;
    const n = x.inst_data_len(k);
    if (n === 0 || values.length !== n) return false;
    if (this.mem.buffer !== x.memory.buffer) this.mem = new Float32Array(x.memory.buffer);
    const at = x.inst_data_ptr() >> 2;
    for (let i = 0; i < n; i++) this.mem[at + i] = values[i];
    return !!x.inst_set_data(k);
  }
  private mem = new Float32Array(0);

  drain(): void {
    this.ring.drain(this.apply);
    this.drained = true;
  }
  private drained = false;

  /** Run one quantum of `frames`: events, then the engine. The result stays in `out`
   * (left at 0, right at BLOCK). `inp` feeds an engine with audio in from a node input;
   * `null` keeps what a host already wrote into `input()`. */
  run(frames: number, inp: Float32Array[] | undefined | null, q?: EventQueue, idx?: Int32Array, n = 0): void {
    const t0 = now();
    if (this.drained) this.drained = false;
    else this.ring.drain(this.apply);
    if (inp !== null) this.feed(inp, frames);
    if (q && idx && n > 0) this.split(frames, q, idx, n);
    else this.x.inst_process(frames);
    if (this.out.buffer !== this.x.memory.buffer) this.out = this.view();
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

  process(inputs: Float32Array[][], outputs: Float32Array[][]): boolean {
    this.core.render(outputs[0], inputs[0]);
    return true;
  }
}

registerProcessor("kit-instrument", InstrumentProcessor);

/** Commands to the engine host's own port (R2b, DK0.2). */
export type HostCommand =
  /** Start an engine in `slot`; it talks over `port` as a "kit-instrument" would. */
  | { type: "add"; slot: number; options: ProcessorOptions; port: MessagePort }
  | { type: "remove"; slot: number }
  /** CV cables between engines: [from slot, output jack, to slot, input jack] per cable. */
  | { type: "cables"; cables: number[] }
  /** Audio cables (graph.ts): [from slot, to slot or OUTPUT, gain, port] per cable. */
  | { type: "audio"; cables: number[] }
  /** The transport (DK0.3): any of source, internal tempo, a MIDI real-time byte (clock,
   * start, continue, stop) and a song position in sixteenths, applied in that order at
   * the next block. */
  | { type: "transport"; source?: ClockSource; bpm?: number; realtime?: number; songPosition?: number }
  /** Read the transport back (a "transport" reply). */
  | { type: "transport-state" }
  /** Read the audio cables the host plays back (an "audio" reply, DK2.2). */
  | { type: "audio-state" }
  /** The output stage (DK2.3): the mix's level (linear) and whether the limiter is on. */
  | { type: "output"; level?: number; limit?: boolean }
  /** The engines that get the transport as MIDI clock (DK8.14); one that joins while it
   * runs gets CONTINUE. */
  | { type: "clock-follow"; slots: number[] }
  /** A sequencer in `slot` (DK10.2; a slot of its own, not an engine's): it talks over
   * `port` (kit/seq/core.ts) and plays the engines and sequencers its program names. */
  | { type: "seq-add"; slot: number; kind: SeqKind; port: MessagePort }
  | { type: "seq-remove"; slot: number }
  /** Debug read (DK10.2): the destination table's base for (slot, param), and how many
   * entries are in use (a "dests" reply). */
  | { type: "dests-state"; slot: number; param: number }
  /** DK12.1: an outside device's CC `cc` on aim id `slot` (devices.ts) is at `value`
   * (0..127; NaN forgets): with `send`, a knob moved, sent at the next block unless a lock
   * holds it; without, the value as loaded. */
  | { type: "device-set"; slot: number; cc: number; value: number; send: boolean }
  /** Forget device `device`'s values (removed, or its port changed). */
  | { type: "device-drop"; device: number }
  /** DK12.3: send the desk's clock to outside gear (as device CLOCK_DEVICE, devices.ts):
   * each tick, START, STOP and a song position with CONTINUE, on its frame. */
  | { type: "clock-out"; on: boolean }
  /** DK12.4: LINE UP. The engines in `slots` have their outputs delayed by `frames` (at most
   * LINE_MAX_S); the others none. */
  | { type: "line-up"; frames: number; slots: number[] }
  /** DK12.5: report the first frame from `from` to `until` (absolute) at which the node's
   * input passes `threshold` (an "onset" message; frame −1 if none); one at a time. */
  | { type: "onset"; threshold: number; from: number; until: number };

export type HostReply =
  | { type: "added"; slot: number }
  | { type: "ack"; what: string }
  | { type: "refused"; message: string }
  | { type: "transport"; state: TransportState }
  /** The audio cables in play: [from, to, gain, port] per cable, as last taken. */
  | { type: "audio"; cables: number[] }
  | { type: "dests"; base: number; active: number; value: number }
  /** DK12.5: the input's onset asked for by "onset", or −1. */
  | { type: "onset"; frame: number }
  /** DK12.1: MIDI for outside devices, `n` records of [frame, device, status, data1,
   * data2], frames absolute (the context's), posted after a block that made any. */
  | { type: "midi"; n: number; data: Float64Array }
  | { type: "error"; message: string };

/** The longest LINE UP delay (DK12.4), seconds. */
export const LINE_MAX_S = 0.15;

/** The desk host's options: how many engines, and what becomes of an engine with no audio
 * cable out: "mix" plays it straight into OUTPUT, "silent" leaves it unheard (DK2.6). */
export interface HostOptions {
  slots?: number;
  unwired?: "mix" | "silent";
}

/** Sequencer ids the host takes: 0..SEQ_IDS-1. */
const SEQ_IDS = 64;

/** The desk host (R2b, DK0.2, DK0.3): several engines in one worklet with one stereo output.
 * Each block the engines render in the order of the audio cables between them (graph.ts),
 * so audio passes along a chain of engines in the same block; an audio input sums every
 * cable into it, each at its gain. OUTPUT, the node's output, sums the cables into it and,
 * with `unwired` "mix" (the default), every engine that has no audio cable out; with
 * "silent" (the desk, DK2.6) such an engine is not heard. CV cables carry a jack's value at the end of a
 * block to the next block (D-085). One transport (DeskClock) for all engines. */
class HostProcessor extends AudioWorkletProcessor {
  private readonly cores: (EngineCore | undefined)[];
  /** CV cables as quadruples (from, out, to, in); set off the audio path. */
  private cables = new Int32Array(0);
  /** Audio, built off the audio path from the cables: the render order; for each slot
   * its incoming cables (inStart[k]..inStart[k + 1] into inFrom / inGain / inPort); the cables
   * into OUTPUT; and whether a slot plays straight into OUTPUT (no audio cable out). */
  private order: Int32Array;
  /** The audio cables in play, as taken (for "audio-state"). */
  private audioTaken: number[] = [];
  private inStart: Int32Array;
  private inFrom = new Int32Array(0);
  private inGain = new Float32Array(0);
  /** Each incoming cable's offset in its engine's input buffer (2 × port × BLOCK). */
  private inAt = new Int32Array(0);
  private outFrom = new Int32Array(0);
  private outGain = new Float32Array(0);
  private direct: Uint8Array;
  /** Whether an engine with no audio cable out plays straight into OUTPUT (DK2.6). */
  private readonly mixUnwired: boolean;
  private readonly clock = new DeskClock(sampleRate);
  /** The transport as MIDI clock (DK8.14), for the slots in `follow`. */
  private readonly clockOut = new ClockOut();
  private follow = new Int32Array(0);
  private readonly emitClock = (status: number): void => {
    for (let i = 0; i < this.follow.length; i++) this.cores[this.follow[i]]?.x.inst_midi_realtime(status);
  };
  private readonly stage = new OutputStage(sampleRate);
  /** The node's own input this block (DK6.1), left then right (`BLOCK` each): the source
   * of cables from INPUT. A mono input feeds both sides; none, silence. */
  private readonly hostIn = new Float32Array(2 * BLOCK);
  /** Sequencers (DK10.2, D-182), by their own slots; their events this block; the table of
   * locked and modulated parameters; scratch for one engine's events. */
  private readonly seqs: (HostSeq | undefined)[];
  /** This block's start (beats) and beats a frame: notes routed between sequencers. */
  private blkBeat = 0;
  private blkBpf = 0;
  /** The sequencers' run order this block, and scratch for working it out (DK11.6). */
  private readonly seqOrder = new Int32Array(SEQ_IDS);
  private readonly seqLive = new Int32Array(SEQ_IDS);
  private readonly seqPlaced = new Uint8Array(SEQ_IDS);
  private readonly queue = new EventQueue(4096);
  private readonly dests: Dests;
  private readonly evIdx = new Int32Array(1024);
  /** MIDI out to outside devices (DK12.1). */
  private readonly devices = new DeviceOut(sampleRate);
  private readonly devCurrent = (slot: number, cc: number): number => this.dests.current(slot, cc);
  /** The desk's clock for outside gear (DK12.3): followed always, sent while `clockTo`. */
  private readonly ticks = new ClockTicks();
  private clockTo = false;
  private blkStart = 0;
  /** LINE UP (DK12.4): each engine slot's delay line, made when first asked, and whether
   * it is on. */
  private readonly lines: (LineDelay | undefined)[];
  private readonly lineOn: Uint8Array;
  /** MEASURE (DK12.5): the input onset being looked for. */
  private onsetThr = 0;
  private onsetFrom = 0;
  private onsetUntil = -1;
  private readonly onsetMsg = { type: "onset" as const, frame: -1 };
  /** Each engine's output gain (DK14.2: a song mutes it): now, its target, and the frame
   * this block where the ramp starts. */
  private readonly muteG: Float32Array;
  private readonly muteT: Float32Array;
  private readonly muteFrom: Int32Array;
  private readonly muteStep = 1 / (0.005 * sampleRate);
  /** A tempo and a STOP a sequencer asked for, taken after the block. */
  private askBpm = 0;
  private askStop = false;
  private readonly emitTick = (f: number, st: number, d1: number, d2: number): void => {
    if (this.clockTo) this.devices.raw(this.blkStart + f, CLOCK_DEVICE, st, d1, d2);
  };

  constructor(options: AudioWorkletNodeOptions) {
    super(options);
    const po = options.processorOptions as HostOptions | undefined;
    const slots = po?.slots ?? 16;
    this.mixUnwired = (po?.unwired ?? "mix") === "mix";
    this.cores = new Array<EngineCore | undefined>(slots).fill(undefined);
    this.order = Int32Array.from(this.cores.keys());
    this.inStart = new Int32Array(slots + 1);
    this.direct = new Uint8Array(slots).fill(this.mixUnwired ? 1 : 0);
    this.lines = new Array<LineDelay | undefined>(slots).fill(undefined);
    this.lineOn = new Uint8Array(slots);
    this.muteG = new Float32Array(slots).fill(1);
    this.muteT = new Float32Array(slots).fill(1);
    this.muteFrom = new Int32Array(slots);
    // Sequencer ids are their own (a page may number its sequencers after its engines).
    this.seqs = new Array<HostSeq | undefined>(SEQ_IDS).fill(undefined);
    this.dests = new Dests(this.queue, (slot, param) => {
      if (isDeviceAim(slot)) return this.devices.read(slot, param);
      const core = slot >= 0 && slot < this.cores.length ? this.cores[slot] : undefined;
      return core && param >= 0 && param < core.x.inst_param_count() ? core.x.inst_get(param) : NaN;
    });
    // A step-order clock reads where its target's sequencer is (DK13.1).
    this.dests.indicatorReader = (slot, k) => {
      const core = slot >= 0 && slot < this.cores.length ? this.cores[slot] : undefined;
      return core && k >= 0 && k < core.x.inst_indicator_count() ? core.x.inst_indicator(k) : NaN;
    };
    // A sequencer aimed at another (a step sequencer into a generator, DK11.2): its notes go there, on
    // their beat. A slot that is neither an engine nor a sequencer drops them.
    this.dests.route = (slot, frame, note, vel) => {
      // An outside device's notes stay in the queue, for the MIDI out (DK12.1).
      if (isDeviceAim(slot)) return false;
      if (slot >= 0 && slot < this.cores.length && this.cores[slot]) return false;
      const s = slot >= 0 && slot < this.seqs.length ? this.seqs[slot] : undefined;
      s?.input(note, vel, this.blkBeat + frame * this.blkBpf);
      return slot >= this.cores.length || !!s;
    };
    this.dests.ops = {
      data: (slot, _frame, k, values) => {
        const core = slot >= 0 && slot < this.cores.length ? this.cores[slot] : undefined;
        core?.writeData(k, values);
      },
      mute: (slot, frame, on) => {
        if (slot < 0 || slot >= this.cores.length) return;
        this.muteT[slot] = on ? 0 : 1;
        this.muteFrom[slot] = frame;
      },
      cue: (slot, frame, pattern) => {
        const s = slot >= 0 && slot < this.seqs.length ? this.seqs[slot] : undefined;
        s?.cue?.(pattern, this.blkBeat + frame * this.blkBpf);
      },
      tempo: (bpm) => {
        this.askBpm = bpm;
      },
      stop: () => {
        this.askStop = true;
      },
    };
    this.port.onmessage = (e: MessageEvent<HostCommand>) => this.command(e.data);
  }

  private command(c: HostCommand): void {
    try {
      switch (c.type) {
        case "add":
          if (c.slot < 0 || c.slot >= this.cores.length) throw new Error(`no slot ${c.slot}`);
          this.unplug(c.slot);
          this.dests.dropSlot(c.slot);
          this.cores[c.slot] = new EngineCore(c.options, c.port);
          this.muteG[c.slot] = this.muteT[c.slot] = 1;
          this.port.postMessage({ type: "added", slot: c.slot } satisfies HostReply);
          return;
        case "remove":
          this.unplug(c.slot);
          this.dests.dropSlot(c.slot);
          this.cores[c.slot] = undefined;
          this.muteG[c.slot] = this.muteT[c.slot] = 1;
          break;
        case "seq-add":
          if (c.slot < 0 || c.slot >= this.seqs.length) throw new Error(`no slot ${c.slot}`);
          this.seqs[c.slot]?.dispose(this.dests);
          // Lock owners: 16 ids a sequencer (its tracks).
          this.seqs[c.slot] =
            c.kind === "gen"
              ? new GenCore(c.port, sampleRate)
              : c.kind === "timer"
                ? new TimerCore(c.port, sampleRate, c.slot * 16)
                : c.kind === "song"
                  ? new SongCore(c.port, sampleRate)
                  : new SeqCore(c.kind, c.port, sampleRate, c.slot * 16);
          break;
        case "seq-remove":
          // A song's mutes end with it (DK14.4).
          if (this.seqs[c.slot] instanceof SongCore) this.muteT.fill(1);
          this.seqs[c.slot]?.dispose(this.dests);
          this.seqs[c.slot] = undefined;
          break;
        case "device-set":
          this.devices.set(c.slot, c.cc, c.value, c.send);
          break;
        case "device-drop":
          this.devices.drop(c.device);
          break;
        case "line-up": {
          const max = Math.round(LINE_MAX_S * sampleRate);
          const d = Math.max(0, Math.min(max, Math.round(c.frames)));
          const on = new Set(d > 0 ? c.slots.filter((k) => k >= 0 && k < this.cores.length) : []);
          for (let k = 0; k < this.cores.length; k++) {
            if (on.has(k)) {
              // A change while on crossfades over 10 ms (DK12.12).
              const line = (this.lines[k] ??= new LineDelay(max, Math.round(0.01 * sampleRate)));
              if (!this.lineOn[k]) {
                line.clear();
                line.frames = d;
              } else line.setDelay(d);
              this.lineOn[k] = 1;
            } else this.lineOn[k] = 0;
          }
          break;
        }
        case "onset":
          this.onsetThr = c.threshold;
          this.onsetFrom = c.from;
          this.onsetUntil = c.until;
          break;
        case "clock-out":
          // Switched on while running: the gear joins with a song position and CONTINUE.
          if (c.on && !this.clockTo) this.ticks.resync();
          this.clockTo = c.on;
          break;
        case "dests-state":
          this.port.postMessage({ type: "dests", base: this.dests.baseOf(c.slot, c.param), active: this.dests.active, value: this.dests.read(c.slot, c.param) } satisfies HostReply);
          return;
        case "clock-follow": {
          const next = Int32Array.from(new Set(c.slots.filter((k) => Number.isInteger(k) && k >= 0 && k < this.cores.length)));
          if (this.clockOut.running)
            for (const k of next) if (!this.follow.includes(k)) this.cores[k]?.x.inst_midi_realtime(0xfb);
          this.follow = next;
          break;
        }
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
        case "audio": {
          const cables: AudioCable[] = [];
          for (let i = 0; i + 3 < c.cables.length; i += 4) cables.push({ from: c.cables[i], to: c.cables[i + 1], gain: c.cables[i + 2], port: c.cables[i + 3] });
          // Only the worklet knows which engines take audio in (DK0.5), and on how many
          // ports (DK7.1).
          const deaf = cables.find((x) => x.to !== OUTPUT && this.cores[x.to]?.audioIn === 0);
          const r0 = audioOrder(this.cores.length, cables);
          const portless = cables.find((x) => {
            const core = x.to === OUTPUT ? undefined : this.cores[x.to];
            return !!core && portOf(x) >= core.audioIn / 2;
          });
          const r: ReturnType<typeof audioOrder> = deaf
            ? { refused: `engine ${deaf.to} has no audio in` }
            : "refused" in r0
              ? r0
              : portless
                ? { refused: `engine ${portless.to} has no audio port ${portOf(portless)}` }
                : r0;
          if ("refused" in r) {
            // The old cables stay.
            this.port.postMessage({ type: "refused", message: r.refused } satisfies HostReply);
            return;
          }
          this.route(r.order, cables);
          this.audioTaken = c.cables.slice(0, cables.length * 4);
          break;
        }
        case "transport":
          if (c.source) this.clock.setSource(c.source);
          if (c.bpm !== undefined) this.clock.setBpm(c.bpm);
          if (c.realtime !== undefined) this.clock.realtime(c.realtime);
          if (c.songPosition !== undefined) this.clock.songPosition(c.songPosition);
          break;
        case "transport-state":
          this.port.postMessage({ type: "transport", state: this.clock.state() } satisfies HostReply);
          return;
        case "audio-state":
          this.port.postMessage({ type: "audio", cables: this.audioTaken } satisfies HostReply);
          return;
        case "output":
          if (c.level !== undefined) {
            if (!Number.isFinite(c.level) || c.level < 0 || c.level > 4) throw new Error(`output level ${c.level} outside 0..4`);
            this.stage.level = c.level;
          }
          if (c.limit !== undefined) this.stage.limit = c.limit;
          break;
      }
      this.port.postMessage({ type: "ack", what: c.type } satisfies HostReply);
    } catch (err) {
      this.port.postMessage({ type: "error", message: String(err) } satisfies HostReply);
    }
  }

  /** Build the audio tables (new arrays, swapped in whole between blocks). */
  private route(order: number[], cables: AudioCable[]): void {
    const n = this.cores.length;
    const inStart = new Int32Array(n + 1);
    const into = cables.filter((c) => c.to !== OUTPUT);
    for (const c of into) inStart[c.to + 1]++;
    for (let k = 0; k < n; k++) inStart[k + 1] += inStart[k];
    const fill = inStart.slice(0, n);
    const inFrom = new Int32Array(into.length);
    const inGain = new Float32Array(into.length);
    const inAt = new Int32Array(into.length);
    for (const c of into) {
      const j = fill[c.to]++;
      inFrom[j] = c.from;
      inGain[j] = c.gain;
      inAt[j] = 2 * portOf(c) * BLOCK;
    }
    const toOut = cables.filter((c) => c.to === OUTPUT);
    const direct = new Uint8Array(n).fill(this.mixUnwired ? 1 : 0);
    for (const c of cables) if (c.from !== INPUT) direct[c.from] = 0;
    this.order = Int32Array.from(order);
    this.inStart = inStart;
    this.inFrom = inFrom;
    this.inGain = inGain;
    this.inAt = inAt;
    this.outFrom = Int32Array.from(toOut.map((c) => c.from));
    this.outGain = Float32Array.from(toOut.map((c) => c.gain));
    this.direct = direct;
  }

  /** Drop the CV cables into and out of `slot`'s engine (it is being replaced or
   * removed). Audio cables stay: they are the page's (a cable to an empty slot carries
   * nothing), so one patched before its engine arrives works (DK0.5). */
  /** Engine `k`'s output at its mute gain, moving toward the target from its frame. */
  private muted(k: number, out: Float32Array, frames: number): void {
    let g = this.muteG[k];
    const t = this.muteT[k];
    const from = this.muteFrom[k];
    const step = this.muteStep;
    for (let f = 0; f < frames; f++) {
      if (f >= from && g !== t) g = g < t ? Math.min(t, g + step) : Math.max(t, g - step);
      out[f] *= g;
      out[BLOCK + f] *= g;
    }
    this.muteG[k] = g;
    this.muteFrom[k] = 0;
  }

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

  /** The source buffer of an audio cable (left then right): an engine's output, or the
   * node's input; undefined for an empty slot. */
  private source(from: number): Float32Array | undefined {
    return from === INPUT ? this.hostIn : this.cores[from]?.out;
  }

  /** MEASURE (DK12.5): the first input frame past the threshold, or −1 once `until` passes. */
  private onset(frames: number): void {
    const hi = this.hostIn;
    const t = this.onsetThr;
    for (let f = Math.max(0, this.onsetFrom - currentFrame); f < frames; f++) {
      const at = currentFrame + f;
      if (at > this.onsetUntil) break;
      if (Math.abs(hi[f]) > t || Math.abs(hi[BLOCK + f]) > t) {
        this.onsetUntil = -1;
        this.onsetMsg.frame = at;
        this.port.postMessage(this.onsetMsg);
        return;
      }
    }
    if (currentFrame + frames > this.onsetUntil) {
      this.onsetUntil = -1;
      this.onsetMsg.frame = -1;
      this.port.postMessage(this.onsetMsg);
    }
  }

  process(inputs: Float32Array[][], outputs: Float32Array[][]): boolean {
    const out = outputs[0];
    if (!out || out.length === 0) return true;
    const l = out[0];
    const r = out.length > 1 ? out[1] : out[0];
    const frames = l.length;
    l.fill(0);
    r.fill(0);
    // The node's input (DK6.1): its first two channels, a mono one on both sides.
    const inp = inputs[0];
    const hi = this.hostIn;
    if (inp && inp.length > 0) {
      hi.set(inp[0].subarray(0, frames), 0);
      hi.set((inp.length > 1 ? inp[1] : inp[0]).subarray(0, frames), BLOCK);
    } else hi.fill(0);
    if (this.onsetUntil >= 0) this.onset(frames);
    const order = this.order;
    // Every engine gets the transport at the start of the block (DK0.3).
    const bpm = this.clock.bpmNow;
    const beat = this.clock.beatNow;
    const running = this.clock.runningNow ? 1 : 0;
    // The engines that follow the desk clock get it as MIDI clock first (DK8.14).
    this.clockOut.step(running === 1, beat, this.clock.startsNow, this.emitClock);
    // Sequencers first (DK10.2): their notes and writes for this block, each on its frame.
    const q = this.queue;
    q.n = 0;
    // The page's events first, so a knob turned this block is the table's base (DK10.10).
    for (let k = 0; k < this.cores.length; k++) this.cores[k]?.drain();
    this.dests.begin();
    this.blkBeat = beat;
    this.blkBpf = bpm / (60 * sampleRate);
    const seqs = this.seqs;
    const n = orderSeqs(seqs, this.seqOrder, this.seqLive, this.seqPlaced);
    for (let j = 0; j < n; j++) seqs[this.seqOrder[j]]!.block(beat, bpm, frames, running === 1, this.clock.startsNow, this.dests);
    this.dests.end();
    // The outside devices' share of the queue as MIDI, stamped with absolute frames (DK12.1).
    this.devices.collect(q, currentFrame, frames, this.devCurrent);
    this.blkStart = currentFrame;
    this.ticks.step(running === 1, beat, bpm, frames, sampleRate, this.clock.startsNow, this.emitTick);
    if (this.devices.batch.n > 0) this.port.postMessage(this.devices.packet());
    for (let j = 0; j < order.length; j++) {
      const k = order[j];
      const core = this.cores[k];
      if (!core) continue;
      core.x.inst_transport(bpm, beat, running);
      if (core.audioIn > 0) {
        // The engine's input: every cable into it, each at its gain. Its sources have
        // rendered already this block (the order).
        const b = core.input();
        b.fill(0);
        for (let i = this.inStart[k]; i < this.inStart[k + 1]; i++) {
          const so = this.source(this.inFrom[i]);
          if (!so) continue;
          const g = this.inGain[i];
          const at = this.inAt[i];
          // A port past this engine's input (a later engine in the slot with fewer) is
          // skipped; setAudio refuses such cables.
          if (at + BLOCK + frames > b.length) continue;
          for (let f = 0; f < frames; f++) {
            b[at + f] += g * so[f];
            b[at + BLOCK + f] += g * so[BLOCK + f];
          }
        }
      }
      core.run(frames, null, q, this.evIdx, q.n > 0 ? q.select(k, this.evIdx) : 0);
      // Muted or coming back (a song, DK14.2): a 5 ms ramp from its frame.
      if (this.muteG[k] !== 1 || this.muteT[k] !== 1) this.muted(k, core.out, frames);
      // LINE UP: this engine is heard later, and so is what it feeds (DK12.4).
      if (this.lineOn[k]) this.lines[k]!.run(core.out, BLOCK, frames);
      if (this.direct[k]) {
        const so = core.out;
        for (let f = 0; f < frames; f++) {
          l[f] += so[f];
          r[f] += so[BLOCK + f];
        }
      }
    }
    for (let i = 0; i < this.outFrom.length; i++) {
      const so = this.source(this.outFrom[i]);
      if (!so) continue;
      const g = this.outGain[i];
      for (let f = 0; f < frames; f++) {
        l[f] += g * so[f];
        r[f] += g * so[BLOCK + f];
      }
    }
    // What the sequencers wrote, as the engines hold it now (DK10.10).
    this.dests.settle();
    this.stage.process(l, r, frames);
    this.clock.advance(frames);
    if (this.askBpm > 0) {
      this.clock.setBpm(this.askBpm);
      this.askBpm = 0;
    }
    if (this.askStop) {
      this.clock.realtime(0xfc);
      this.askStop = false;
    }
    // Each CV cable carries its output's value at the end of this block to the input for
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

registerProcessor("kit-host", HostProcessor);
