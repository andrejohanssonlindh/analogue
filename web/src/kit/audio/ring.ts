// P10.2: single-producer, single-consumer event ring between the UI thread and the
// audio worklet. Fixed-size records of four 32-bit words: [kind, a, b (f32 bits), 0].
// Over a SharedArrayBuffer (cross-origin isolated pages) both sides use it directly,
// with Atomics on the indices. Without isolation the UI posts records over the
// MessagePort and the worklet pushes them into its own ring over a plain ArrayBuffer,
// so `process()` reads events the same way in both modes and never allocates.

export const enum EventKind {
  Set = 1,
  NoteOn = 2,
  NoteOff = 3,
  /** Run action control `a` (a button such as retune). */
  Action = 4,
  /** MIDI real-time byte `a` (clock, start, continue, stop). */
  Realtime = 5,
  /** Patch output jack `b` into input jack `a`; `b` < 0 removes the cable. */
  Cable = 6,
  /** MIDI channel message or song position: status `a`, data `b` = d1 | d2 << 8 (ABI 8). */
  Midi = 7,
}

/** Records the ring holds (a power of two). */
export const RING_RECORDS = 1024;
const WORDS = 4;
const HEADER = 2; // [write index, read index], in records, wrapping mod 2^32

export function ringBytes(records = RING_RECORDS): number {
  return (HEADER + records * WORDS) * 4;
}

export class EventRing {
  private readonly idx: Int32Array;
  private readonly i32: Int32Array;
  private readonly f32: Float32Array;
  private readonly mask: number;

  constructor(
    readonly buffer: SharedArrayBuffer | ArrayBuffer,
    readonly records = RING_RECORDS,
  ) {
    if (records & (records - 1)) throw new Error("ring size must be a power of two");
    this.idx = new Int32Array(buffer, 0, HEADER);
    this.i32 = new Int32Array(buffer, HEADER * 4, records * WORDS);
    this.f32 = new Float32Array(buffer, HEADER * 4, records * WORDS);
    this.mask = records - 1;
  }

  /** Producer: append one record; false if the ring is full (the event is dropped). */
  push(kind: number, a: number, b: number): boolean {
    const w = Atomics.load(this.idx, 0);
    const r = Atomics.load(this.idx, 1);
    if (((w - r) | 0) >= this.records) return false;
    const o = (w & this.mask) * WORDS;
    this.i32[o] = kind;
    this.i32[o + 1] = a | 0;
    this.f32[o + 2] = b;
    Atomics.store(this.idx, 0, (w + 1) | 0);
    return true;
  }

  /** Consumer: hand every pending record to `f`, oldest first. Returns the count. */
  drain(f: (kind: number, a: number, b: number) => void): number {
    const w = Atomics.load(this.idx, 0);
    let r = Atomics.load(this.idx, 1);
    let n = 0;
    while (r !== w) {
      const o = (r & this.mask) * WORDS;
      f(this.i32[o], this.i32[o + 1], this.f32[o + 2]);
      r = (r + 1) | 0;
      n++;
    }
    Atomics.store(this.idx, 1, r);
    return n;
  }

  pending(): number {
    return (Atomics.load(this.idx, 0) - Atomics.load(this.idx, 1)) | 0;
  }
}
