// DK10.1 (D-182): what sequencers in the worklet share: the sink their events go to, the
// block's beat-to-frame mapping, and the pending note-offs. No allocation after `new`.

import type { Dest } from "./model";

/** Where a sequencer's events go (the desk host; a recorder in tests). Frames are within
 * the current block. */
export interface SeqSink {
  note(slot: number, frame: number, note: number, vel: number): void;
  off(slot: number, frame: number, note: number): void;
  /** Hold `d` at `value` for `owner` (a sequencer track) from `frame`. */
  lock(owner: number, d: Dest, frame: number, value: number): void;
  /** Release `owner`'s lock on `d` from `frame`: the control goes back to its own value. */
  unlock(owner: number, d: Dest, frame: number): void;
  /** An LFO's offset on `d` this block, in the control's units (offsets add up). */
  mod(d: Dest, offset: number): void;
  /** A program change to `slot` (DK12.6: outside gear switching patterns with the sequencer). */
  program?(slot: number, frame: number, program: number): void;
  /** Run action control `param` of the engine in `slot` (a button such as ADVANCE) on
   * `frame` (DK13.1). */
  action?(slot: number, frame: number, param: number): void;
  /** Indicator `k` of the engine in `slot` as the last block left it (NaN: none; DK13.1). */
  indicator?(slot: number, k: number): number;
  /** Timed changes for good (DK14.2, a song arranger): parameter `param` of `slot` to
   * `value` on `frame`, as its new base (a lock over it comes back to this value). */
  set?(slot: number, frame: number, param: number, value: number): void;
  /** Patch output jack `out` (−1 none) into input jack `inp` of `slot` on `frame`. */
  cable?(slot: number, frame: number, inp: number, out: number): void;
  /** Data block `k` of `slot`, from the block that holds `frame`. */
  data?(slot: number, frame: number, k: number, values: Float32Array): void;
  /** The output of the engine in `slot` muted or let sound from `frame` (a short ramp). */
  mute?(slot: number, frame: number, on: boolean): void;
  /** The pattern sequencer in `slot` starts pattern `pattern` from its first step on `frame`. */
  cue?(slot: number, frame: number, pattern: number): void;
  /** The desk tempo, from the next block. */
  tempo?(bpm: number): void;
  /** The transport stops after this block. */
  stop?(frame: number): void;
}

/** One block of the transport: beats map to frames. An event at beat t lands on the first
 * frame whose beat is ≥ t, so a block takes the events with t in (lo, hi]. */
export class Block {
  b0 = 0;
  fpb = 1;
  frames = 128;
  lo = 0;
  hi = 0;

  set(b0: number, bpm: number, rate: number, frames: number): void {
    this.b0 = b0;
    this.fpb = (60 * rate) / bpm;
    this.frames = frames;
    this.lo = b0 - 1 / this.fpb;
    this.hi = b0 + (frames - 1) / this.fpb;
  }

  frame(t: number): number {
    const f = Math.ceil((t - this.b0) * this.fpb - 1e-6);
    return f < 0 ? 0 : f >= this.frames ? this.frames - 1 : f;
  }
}

/** Pending note-offs, one per sounding (slot, note). A note-on for a note still sounding
 * ends it first (at its own off time if that came already, else now). */
export class NoteOffs {
  private readonly t: Float64Array;
  private readonly slot: Int16Array;
  private readonly note: Int16Array;
  private n = 0;

  constructor(readonly capacity = 256) {
    this.t = new Float64Array(capacity);
    this.slot = new Int16Array(capacity);
    this.note = new Int16Array(capacity);
  }

  get count(): number {
    return this.n;
  }

  private find(slot: number, note: number): number {
    for (let i = 0; i < this.n; i++) if (this.slot[i] === slot && this.note[i] === note) return i;
    return -1;
  }

  private drop(i: number): void {
    const last = --this.n;
    this.t[i] = this.t[last];
    this.slot[i] = this.slot[last];
    this.note[i] = this.note[last];
  }

  /** Whether (slot, note) sounds with a pending off. */
  has(slot: number, note: number): boolean {
    return this.find(slot, note) >= 0;
  }

  /** A note-on at beat t, its off at `offT` (Infinity: held until `endNow` or `all`). */
  on(sink: SeqSink, b: Block, slot: number, note: number, vel: number, t: number, offT: number): void {
    const i = this.find(slot, note);
    if (i >= 0) {
      sink.off(slot, b.frame(Math.min(this.t[i], t)), note);
      this.drop(i);
    }
    sink.note(slot, b.frame(t), note, vel);
    this.schedule(slot, note, offT);
  }

  schedule(slot: number, note: number, offT: number): void {
    const i = this.find(slot, note);
    if (i >= 0) {
      this.t[i] = offT;
      return;
    }
    if (this.n >= this.capacity) return;
    this.t[this.n] = offT;
    this.slot[this.n] = slot;
    this.note[this.n] = note;
    this.n++;
  }

  /** End (slot, note) at beat t if it still sounds (a held note released). */
  endNow(sink: SeqSink, b: Block, slot: number, note: number, t: number): void {
    const i = this.find(slot, note);
    if (i < 0) return;
    this.drop(i);
    sink.off(slot, b.frame(t), note);
  }

  /** Send the offs due in this block. */
  due(sink: SeqSink, b: Block): void {
    for (let i = 0; i < this.n; ) {
      if (this.t[i] <= b.hi) {
        sink.off(this.slot[i], b.frame(this.t[i]), this.note[i]);
        this.drop(i);
      } else i++;
    }
  }

  /** Every pending off now (the transport stopped). */
  all(sink: SeqSink, frame: number): void {
    for (let i = 0; i < this.n; i++) sink.off(this.slot[i], frame, this.note[i]);
    this.n = 0;
  }
}
