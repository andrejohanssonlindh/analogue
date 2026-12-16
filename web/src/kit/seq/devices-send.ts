// DK12.1 (D-189): the page's side of MIDI out to outside devices. The host posts each
// block's messages stamped with their absolute frames (devices.ts); this sends them on
// each device's Web MIDI output with the time that frame is heard, so the browser's MIDI
// scheduler does the timing, not the page's timers.

import { CLOCK_DEVICE, DEVICES, RECORD } from "./devices";

/** A Web MIDI output, as far as sending goes. */
export interface MidiPort {
  send(data: number[], timestamp?: number): void;
  /** LINE UP (DK12.4): ms added to each message's heard time on this port (the desk's
   * delay less the port's HEARD AFTER); absent 0. */
  shift?: number;
}

/** What maps the context's time to the page's clock: an AudioContext. */
export interface StampSource {
  readonly sampleRate: number;
  getOutputTimestamp(): AudioTimestamp;
}

/** The page time (performance.now(), ms) at which absolute frame `frame` is heard, from
 * an output timestamp; NaN when the timestamp is not there yet (the context not started). */
export function heardAt(frame: number, rate: number, ts: AudioTimestamp): number {
  const ct = ts.contextTime;
  const pt = ts.performanceTime;
  if (ct === undefined || pt === undefined || !(pt > 0)) return NaN;
  return pt + (frame / rate - ct) * 1000;
}

/** A message's bytes: one for real-time ones (clock, START, STOP), two for a program
 * change or channel pressure, three for the rest. */
export function bytesOf(status: number, d1: number, d2: number): number[] {
  if (status >= 0xf8) return [status];
  const kind = status & 0xf0;
  return kind === 0xc0 || kind === 0xd0 ? [status, d1] : [status, d1, d2];
}

export class DeviceSender {
  /** The ports the desk's clock goes to (DK12.3). */
  private clock: MidiPort[] = [];
  private clockRunning = false;

  /** Each device's output (index = device); none: its messages are dropped. Change it with
   * `setPort`, which ends the old port's notes first. */
  readonly ports: (MidiPort | undefined)[] = new Array<MidiPort | undefined>(DEVICES).fill(undefined);
  /** Per device: notes sounding (channel · 128 + note), the channels used, and the latest
   * time a message was scheduled for (ms). */
  private readonly held = Array.from({ length: DEVICES }, () => new Set<number>());
  private readonly used = new Uint16Array(DEVICES);
  private readonly last = new Float64Array(DEVICES);

  constructor(
    private readonly ctx: StampSource,
    private readonly now: () => number = () => performance.now(),
  ) {}

  /** The desk's clock goes to these ports from now; a port left out gets STOP if it ran. */
  setClockPorts(ports: MidiPort[]): void {
    for (const p of this.clock) if (!ports.includes(p) && this.clockRunning) p.send([0xfc]);
    this.clock = [...ports];
  }

  /** Device `device` sends on `port` from now; the old port's notes end first. */
  setPort(device: number, port: MidiPort | undefined): void {
    if (this.ports[device] === port) return;
    this.silence(device);
    this.ports[device] = port;
  }

  /** End device `device`'s sounding notes and send All Notes Off on each channel it used:
   * now, and again after the latest message already scheduled (a note-on stamped later
   * would otherwise sound after the off). */
  silence(device: number): void {
    const port = this.ports[device];
    if (port) {
      const after = this.last[device] > this.now() ? this.last[device] + 1 : undefined;
      for (const at of after === undefined ? [undefined] : [undefined, after]) {
        for (const h of this.held[device]) port.send([0x80 | (h >> 7), h & 127, 0], at);
        for (let ch = 0; ch < 16; ch++) if (this.used[device] & (1 << ch)) port.send([0xb0 | ch, 123, 0], at);
      }
    }
    this.held[device].clear();
    this.used[device] = 0;
    this.last[device] = 0;
  }

  /** Every device's notes end (the page is left). */
  silenceAll(): void {
    for (let d = 0; d < DEVICES; d++) this.silence(d);
  }

  /** One batch from the host (EngineHost.onMidi). */
  take(data: Float64Array, n: number): void {
    const ts = this.ctx.getOutputTimestamp();
    const rate = this.ctx.sampleRate;
    const now = this.now();
    for (let k = 0; k < n; k++) {
      const o = k * RECORD;
      const dev = data[o + 1];
      const at = heardAt(data[o], rate, ts);
      const st = data[o + 2];
      const bytes = bytesOf(st, data[o + 3], data[o + 4]);
      if (dev === CLOCK_DEVICE) {
        if (st === 0xfa || st === 0xfb) this.clockRunning = true;
        else if (st === 0xfc) this.clockRunning = false;
        for (const p of this.clock) {
          const t = at + (p.shift ?? 0);
          if (t === t && t > now) p.send(bytes, t);
          else p.send(bytes);
        }
        continue;
      }
      const port = this.ports[dev];
      if (!port) continue;
      const kind = st & 0xf0;
      const key = ((st & 15) << 7) | (data[o + 3] & 127);
      if (kind === 0x90 && data[o + 4] > 0) this.held[dev].add(key);
      else if (kind === 0x80 || kind === 0x90) this.held[dev].delete(key);
      this.used[dev] |= 1 << (st & 15);
      // A time already past (or none yet) goes out at once.
      const t = at + (port.shift ?? 0);
      if (t === t && t > now) {
        port.send(bytes, t);
        if (t > this.last[dev]) this.last[dev] = t;
      } else port.send(bytes);
    }
  }
}
