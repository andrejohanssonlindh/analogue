// DK10.2 (D-182): what the desk host does with sequencer events. Notes and parameter writes
// go into one queue for the block, each on its frame, for the host to apply part way
// through an engine's block. Locks and LFOs go through a table of destinations, one entry
// per (engine, parameter) in use, which keeps the control's own value (its base): a value
// the engine reports that the table did not write (a knob turned) becomes the base, and
// the base comes back when the lock ends and the LFOs stop. No allocation after `new`.

import { EventKind } from "../audio/ring";
import type { Dest } from "./model";
import type { SeqSink } from "./notes";

/** One block's events, any slot, in the order they were made. */
export class EventQueue {
  readonly slot: Int16Array;
  readonly frame: Int32Array;
  readonly kind: Uint8Array;
  readonly a: Int32Array;
  readonly b: Float32Array;
  n = 0;

  constructor(readonly capacity = 4096) {
    this.slot = new Int16Array(capacity);
    this.frame = new Int32Array(capacity);
    this.kind = new Uint8Array(capacity);
    this.a = new Int32Array(capacity);
    this.b = new Float32Array(capacity);
  }

  push(slot: number, frame: number, kind: number, a: number, b: number): void {
    if (this.n >= this.capacity) return;
    const i = this.n++;
    this.slot[i] = slot;
    this.frame[i] = frame;
    this.kind[i] = kind;
    this.a[i] = a;
    this.b[i] = b;
  }

  /** Slot `slot`'s events into `out` as queue indices, by frame (stable); the count. On one
   * frame, sets and cables come before notes and actions (DK14.11), so a note hears a lock
   * or a song's change on its own frame, whenever in the block that was queued. */
  select(slot: number, out: Int32Array): number {
    let m = 0;
    for (let i = 0; i < this.n && m < out.length; i++) {
      if (this.slot[i] !== slot) continue;
      // Insertion by frame, then sets and cables first, after any of the same.
      const f = this.frame[i];
      const r = this.rank(i);
      let j = m++;
      while (j > 0 && (this.frame[out[j - 1]] > f || (this.frame[out[j - 1]] === f && this.rank(out[j - 1]) > r))) {
        out[j] = out[j - 1];
        j--;
      }
      out[j] = i;
    }
    return m;
  }

  /** 0: a set or a cable (heard by what else is on its frame); 1: the rest. */
  private rank(i: number): number {
    const k = this.kind[i];
    return k === EventKind.Set || k === EventKind.Cable ? 0 : 1;
  }
}

/** The host side: how to read a parameter now (NaN: no engine there). */
export type ParamReader = (slot: number, param: number) => number;

/** What only the host can do of a sequencer's timed changes (DK14.2). */
export interface HostOps {
  data(slot: number, frame: number, k: number, values: Float32Array): void;
  mute(slot: number, frame: number, on: boolean): void;
  cue(slot: number, frame: number, pattern: number): void;
  tempo(bpm: number): void;
  stop(frame: number): void;
}

const NONE = -1;

export class Dests implements SeqSink {
  private readonly cap: number;
  private readonly used: Uint8Array;
  private readonly slot: Int16Array;
  private readonly param: Int32Array;
  private readonly min: Float64Array;
  private readonly max: Float64Array;
  private readonly base: Float64Array;
  /** What the engine reported after our last write (so a quantized control is not taken for a knob move). */
  private readonly seen: Float64Array;
  private readonly wrote: Uint8Array;
  private readonly lockV: Float64Array;
  private readonly lockAt0: Float64Array;
  private readonly owner: Int32Array;
  private readonly mods: Float64Array;
  private readonly lastMod: Float64Array;
  // Lock changes this block, written at end(): entry, frame, value (NaN = released).
  private readonly logE: Int16Array;
  private readonly logF: Int32Array;
  private readonly logV: Float64Array;
  private logN = 0;
  private readonly q: EventQueue;
  /** How the table reads a parameter now (also a debug read for the host). */
  readonly read: ParamReader;

  constructor(q: EventQueue, read: ParamReader, capacity = 256) {
    this.q = q;
    this.read = read;
    this.cap = capacity;
    this.used = new Uint8Array(capacity);
    this.slot = new Int16Array(capacity).fill(NONE);
    this.param = new Int32Array(capacity);
    this.min = new Float64Array(capacity);
    this.max = new Float64Array(capacity);
    this.base = new Float64Array(capacity);
    this.seen = new Float64Array(capacity);
    this.wrote = new Uint8Array(capacity);
    this.lockV = new Float64Array(capacity).fill(NaN);
    this.lockAt0 = new Float64Array(capacity).fill(NaN);
    this.owner = new Int32Array(capacity).fill(NONE);
    this.mods = new Float64Array(capacity);
    this.lastMod = new Float64Array(capacity);
    this.logE = new Int16Array(1024);
    this.logF = new Int32Array(1024);
    this.logV = new Float64Array(1024);
  }

  /** Entries in use (a test aid). */
  get active(): number {
    let n = 0;
    for (let i = 0; i < this.cap; i++) n += this.used[i];
    return n;
  }

  /** What the table holds for (slot, param) now (its lock or base, plus the LFOs), or NaN
   * when it is not in the table (DK12.1: a knob moved on a device is sent unless held). */
  current(slot: number, param: number): number {
    const e = this.find(slot, param);
    return e < 0 ? NaN : this.value(e, this.lockV[e]);
  }

  /** The base the table holds for (slot, param), or NaN (a test aid). */
  baseOf(slot: number, param: number): number {
    const e = this.find(slot, param);
    return e < 0 ? NaN : this.base[e];
  }

  private find(slot: number, param: number): number {
    for (let i = 0; i < this.cap; i++) if (this.used[i] && this.slot[i] === slot && this.param[i] === param) return i;
    return -1;
  }

  private entry(d: Dest): number {
    const e = this.find(d.slot, d.param);
    if (e >= 0) {
      this.min[e] = d.min;
      this.max[e] = d.max;
      return e;
    }
    const v = this.read(d.slot, d.param);
    if (v !== v) return -1;
    for (let i = 0; i < this.cap; i++) {
      if (this.used[i]) continue;
      this.used[i] = 1;
      this.slot[i] = d.slot;
      this.param[i] = d.param;
      this.min[i] = d.min;
      this.max[i] = d.max;
      this.base[i] = this.seen[i] = v;
      this.wrote[i] = 0;
      this.lockV[i] = this.lockAt0[i] = NaN;
      this.owner[i] = NONE;
      this.mods[i] = this.lastMod[i] = 0;
      return i;
    }
    return -1;
  }

  /** Start of a block, before the sequencers and after the engines took the page's events
   * (their knobs): what an engine holds that differs from what the table last saw there is
   * a knob move, the control's new base (DK10.10). */
  begin(): void {
    for (let i = 0; i < this.cap; i++) {
      if (!this.used[i]) continue;
      const v = this.read(this.slot[i], this.param[i]);
      if (v !== v) {
        // Its engine went away.
        this.used[i] = 0;
        continue;
      }
      if (v !== this.seen[i]) {
        this.base[i] = v;
        this.seen[i] = v;
      }
      this.lockAt0[i] = this.lockV[i];
      this.mods[i] = 0;
    }
  }

  /** Notes for a slot that is not an engine (another sequencer, DK11.2): true when taken. */
  route: ((slot: number, frame: number, note: number, vel: number) => boolean) | undefined;

  note(slot: number, frame: number, note: number, vel: number): void {
    if (this.route?.(slot, frame, note, vel)) return;
    this.q.push(slot, frame, EventKind.NoteOn, note, vel);
  }

  /** How the host reads an engine's indicator (DK13.1; unset: none). */
  indicatorReader: ((slot: number, k: number) => number) | undefined;

  action(slot: number, frame: number, param: number): void {
    this.q.push(slot, frame, EventKind.Action, param, 1);
  }

  indicator(slot: number, k: number): number {
    return this.indicatorReader ? this.indicatorReader(slot, k) : NaN;
  }

  off(slot: number, frame: number, note: number): void {
    if (this.route?.(slot, frame, note, 0)) return;
    this.q.push(slot, frame, EventKind.NoteOff, note, 0);
  }

  /** The host's own part of the timed changes (DK14.2): the processor sets it. */
  ops: HostOps | undefined;

  set(slot: number, frame: number, param: number, value: number): void {
    const e = this.find(slot, param);
    if (e < 0) {
      this.q.push(slot, frame, EventKind.Set, param, value);
      return;
    }
    // In the table (locked or moved by an LFO): the new base, heard now unless locked.
    this.base[e] = value;
    if (this.lockV[e] !== this.lockV[e]) this.log(e, frame, NaN);
  }

  cable(slot: number, frame: number, inp: number, out: number): void {
    this.q.push(slot, frame, EventKind.Cable, inp, out);
  }

  data(slot: number, frame: number, k: number, values: Float32Array): void {
    this.ops?.data(slot, frame, k, values);
  }

  mute(slot: number, frame: number, on: boolean): void {
    this.ops?.mute(slot, frame, on);
  }

  cue(slot: number, frame: number, pattern: number): void {
    this.ops?.cue(slot, frame, pattern);
  }

  tempo(bpm: number): void {
    this.ops?.tempo(bpm);
  }

  stop(frame: number): void {
    this.ops?.stop(frame);
  }

  program(slot: number, frame: number, program: number): void {
    this.q.push(slot, frame, EventKind.Midi, 0xc0, program & 127);
  }

  lock(owner: number, d: Dest, frame: number, value: number): void {
    const e = this.entry(d);
    if (e < 0) return;
    this.lockV[e] = value;
    this.owner[e] = owner;
    this.log(e, frame, value);
  }

  unlock(owner: number, d: Dest, frame: number): void {
    const e = this.find(d.slot, d.param);
    if (e < 0 || this.owner[e] !== owner) return;
    this.lockV[e] = NaN;
    this.owner[e] = NONE;
    this.log(e, frame, NaN);
  }

  mod(d: Dest, offset: number): void {
    const e = this.entry(d);
    if (e >= 0) this.mods[e] += offset;
  }

  private log(e: number, frame: number, v: number): void {
    if (this.logN >= this.logE.length) return;
    this.logE[this.logN] = e;
    this.logF[this.logN] = frame;
    this.logV[this.logN] = v;
    this.logN++;
  }

  private value(e: number, lock: number): number {
    const v = (lock === lock ? lock : this.base[e]) + this.mods[e];
    const lo = Math.min(this.min[e], this.max[e]);
    const hi = Math.max(this.min[e], this.max[e]);
    return v < lo ? lo : v > hi ? hi : v;
  }

  private write(e: number, frame: number, v: number): void {
    this.q.push(this.slot[e], frame, EventKind.Set, this.param[e], v);
    this.wrote[e] = 1;
  }

  /** End of the sequencers' part of the block: the writes, each on its frame; entries with
   * no lock and no LFO left are freed once their base is back. */
  end(): void {
    for (let i = 0; i < this.cap; i++) {
      if (!this.used[i]) continue;
      if (this.mods[i] !== this.lastMod[i]) this.write(i, 0, this.value(i, this.lockAt0[i]));
    }
    for (let j = 0; j < this.logN; j++) {
      const e = this.logE[j];
      if (this.used[e]) this.write(e, this.logF[j], this.value(e, this.logV[j]));
    }
    this.logN = 0;
    for (let i = 0; i < this.cap; i++) {
      if (!this.used[i]) continue;
      this.lastMod[i] = this.mods[i];
      if (this.lockV[i] !== this.lockV[i] && this.mods[i] === 0 && !this.wrote[i]) this.used[i] = 0;
    }
  }

  /** After the engines ran: read back what the table wrote (as the engine holds it, a
   * stepped control quantized), so only other changes count as knob moves. */
  settle(): void {
    for (let i = 0; i < this.cap; i++) {
      if (!this.used[i] || !this.wrote[i]) continue;
      const v = this.read(this.slot[i], this.param[i]);
      if (v === v) this.seen[i] = v;
      this.wrote[i] = 0;
    }
  }

  /** An engine left or was replaced: forget its entries (its new engine has its own values). */
  dropSlot(slot: number): void {
    for (let i = 0; i < this.cap; i++) if (this.used[i] && this.slot[i] === slot) this.used[i] = 0;
  }
}
