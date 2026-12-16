// DK12.1 (D-189): MIDI out from the desk host to outside gear. A device is a Web MIDI
// output the page holds; sequencers aim at it like at an engine, through an aim id per
// (device, channel), DEVICE_BASE + device · 16 + channel. Its parameters are CC numbers
// (0..127), in CC units. The host turns this block's queued events for those ids into
// MIDI messages, each stamped with its absolute frame, for the page to send with Web
// MIDI timestamps (devices-send.ts). No allocation after `new`.

import { EventKind } from "../audio/ring";
import type { EventQueue } from "./dests";

/** Aim ids from here up are outside devices (sequencer ids and engine slots are below). */
export const DEVICE_BASE = 64;
/** Devices the host takes, and channels each. */
export const DEVICES = 16;
export const CHANNELS = 16;
/** The device number of the desk's MIDI clock (DK12.3): the page sends it to every port
 * that has SEND CLOCK on. */
export const CLOCK_DEVICE = 255;
/** Records in one block's batch: [frame, device, status, data1, data2]. */
export const RECORD = 5;
const RECORDS = 1024;
/** CCs moved by an LFO: at most one message per CC this often (DIN MIDI keeps up). */
const CC_GAP_S = 0.005;

/** The aim id for `channel` (0..15) of device `device`. */
export const deviceAim = (device: number, channel: number): number => DEVICE_BASE + device * CHANNELS + channel;
/** Whether `slot` is a device's aim id. */
export const isDeviceAim = (slot: number): boolean => slot >= DEVICE_BASE && slot < DEVICE_BASE + DEVICES * CHANNELS;

export class DeviceOut {
  /** The CCs' own values (the knobs), per aim id and CC; NaN unknown (not locked or moved). */
  private readonly knob = new Float32Array(DEVICES * CHANNELS * 128).fill(NaN);
  /** What was last sent per CC (−1 nothing), when, and a value waiting for its gap. */
  private readonly sent = new Int16Array(DEVICES * CHANNELS * 128).fill(-1);
  private readonly sentAt = new Float64Array(DEVICES * CHANNELS * 128).fill(-Infinity);
  private readonly wait = new Int16Array(DEVICES * CHANNELS * 128).fill(-1);
  private readonly waiting = new Int32Array(1024);
  private waitN = 0;
  /** Knobs the page moved since the last block (CC indices). */
  private readonly moved = new Int32Array(256);
  private movedN = 0;
  private readonly gap: number;
  /** This block's batch, gathered here; the host posts `packet()` when `n` > 0. */
  readonly batch = { type: "midi" as const, n: 0, data: new Float64Array(RECORDS * RECORD) };
  /** Buffers of 4, 16, 64, 256 and 1024 records: a packet goes in the smallest that holds
   * it, so posting it (a copy of the whole buffer) costs what its records need (DK12.10). */
  private readonly sizes = [4, 16, 64, 256, RECORDS].map((n) => new Float64Array(n * RECORD));
  private readonly pkt = { type: "midi" as const, n: 0, data: this.sizes[0] };

  constructor(rate: number) {
    this.gap = Math.round(CC_GAP_S * rate);
  }

  /** A device parameter's own value (for the destination table); NaN unknown. */
  read(slot: number, cc: number): number {
    if (!isDeviceAim(slot) || cc < 0 || cc > 127) return NaN;
    return this.knob[(slot - DEVICE_BASE) * 128 + cc];
  }

  /** The page moved a knob (`send`: it is sent at the next block unless a lock holds it)
   * or tells the CC's value (not sent: the item loaded). NaN forgets the value. */
  set(slot: number, cc: number, value: number, send = true): void {
    if (!isDeviceAim(slot) || cc < 0 || cc > 127) return;
    const i = (slot - DEVICE_BASE) * 128 + cc;
    this.knob[i] = value;
    if (send && value === value && this.movedN < this.moved.length) this.moved[this.movedN++] = i;
  }

  /** Forget a device (removed or re-ported): its values, what was sent and what waits. */
  drop(device: number): void {
    const a = device * CHANNELS * 128;
    const b = a + CHANNELS * 128;
    this.knob.fill(NaN, a, b);
    this.sent.fill(-1, a, b);
    this.sentAt.fill(-Infinity, a, b);
    this.wait.fill(-1, a, b);
  }

  /** This block's records in the smallest buffer that holds them (the same buffers each
   * block: no allocation), for the host to post. */
  packet(): { type: "midi"; n: number; data: Float64Array } {
    const n = this.batch.n;
    let k = 0;
    while (this.sizes[k].length < n * RECORD) k++;
    const to = this.sizes[k];
    const from = this.batch.data;
    for (let j = n * RECORD - 1; j >= 0; j--) to[j] = from[j];
    this.pkt.n = n;
    this.pkt.data = to;
    return this.pkt;
  }

  /** A message as it is (the desk's clock, DK12.3), at absolute frame `frame`. */
  raw(frame: number, device: number, status: number, d1: number, d2: number): void {
    this.push(frame, device, status, d1, d2);
  }

  private push(frame: number, device: number, status: number, d1: number, d2: number): void {
    const bt = this.batch;
    if (bt.n >= RECORDS) return;
    const o = bt.n++ * RECORD;
    const d = bt.data;
    d[o] = frame;
    d[o + 1] = device;
    d[o + 2] = status;
    d[o + 3] = d1;
    d[o + 4] = d2;
  }

  /** A CC to send at absolute frame `at`: only a change of its 7-bit value, and at most one
   * per gap (a later one waits, the latest value kept). */
  private cc(i: number, at: number, value: number): void {
    const v = value < 0 ? 0 : value > 127 ? 127 : Math.round(value);
    if (at - this.sentAt[i] < this.gap) {
      if (v === this.sent[i]) {
        this.wait[i] = -1;
        return;
      }
      if (this.wait[i] < 0) {
        // The waiting list full (DK12.10): early rather than lost.
        if (this.waitN >= this.waiting.length) {
          this.send(i, at, v);
          return;
        }
        this.waiting[this.waitN++] = i;
      }
      this.wait[i] = v;
      return;
    }
    this.wait[i] = -1;
    if (v === this.sent[i]) return;
    this.send(i, at, v);
  }

  private send(i: number, at: number, v: number): void {
    const aim = (i / 128) | 0;
    this.push(at, (aim / CHANNELS) | 0, 0xb0 | aim % CHANNELS, i % 128, v);
    this.sent[i] = v;
    this.sentAt[i] = at;
  }

  /** One block, after the sequencers (the queue holds their events) at absolute frame
   * `start`: the devices' notes and CCs into the batch, by frame. `current` gives what
   * the destination table holds for a CC (NaN: not in the table). */
  collect(q: EventQueue, start: number, frames: number, current: (slot: number, cc: number) => number): void {
    this.batch.n = 0;
    // CCs whose gap has passed, at its frame.
    let keep = 0;
    for (let j = 0; j < this.waitN; j++) {
      const i = this.waiting[j];
      if (this.wait[i] < 0) continue;
      const due = this.sentAt[i] + this.gap;
      if (due < start + frames) {
        const v = this.wait[i];
        this.wait[i] = -1;
        if (v !== this.sent[i]) this.send(i, due < start ? start : due, v);
      } else this.waiting[keep++] = i;
    }
    this.waitN = keep;
    // Knobs the page moved, unless the table holds them (a lock keeps its value).
    for (let j = 0; j < this.movedN; j++) {
      const i = this.moved[j];
      const slot = DEVICE_BASE + ((i / 128) | 0);
      const t = current(slot, i % 128);
      this.cc(i, start, t === t ? t : this.knob[i]);
    }
    this.movedN = 0;
    // The sequencers' events, in the order they were made; a block's frames are in order
    // per track, and Web MIDI sorts by timestamp.
    for (let k = 0; k < q.n; k++) {
      const slot = q.slot[k];
      if (!isDeviceAim(slot)) continue;
      const aim = slot - DEVICE_BASE;
      const dev = (aim / CHANNELS) | 0;
      const ch = aim % CHANNELS;
      const at = start + q.frame[k];
      switch (q.kind[k]) {
        case EventKind.NoteOn: {
          const v = Math.round(q.b[k]);
          this.push(at, dev, 0x90 | ch, q.a[k] & 127, v < 1 ? 1 : v > 127 ? 127 : v);
          break;
        }
        case EventKind.NoteOff:
          this.push(at, dev, 0x80 | ch, q.a[k] & 127, 0);
          break;
        case EventKind.Set:
          if (q.a[k] >= 0 && q.a[k] < 128) this.cc(aim * 128 + q.a[k], at, q.b[k]);
          break;
        case EventKind.Midi: {
          // A channel message (a program change, DK12.6) on the aim's channel.
          const b = q.b[k] | 0;
          this.push(at, dev, (q.a[k] & 0xf0) | ch, b & 127, (b >> 8) & 127);
          break;
        }
      }
    }
  }
}
