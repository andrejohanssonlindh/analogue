// DK12.1 (D-189): the page's side of MIDI out to outside devices. The host posts each
// block's messages stamped with their absolute frames (devices.ts); this sends them on
// each device's Web MIDI output with the time that frame is heard, so the browser's MIDI
// scheduler does the timing, not the page's timers.

import { DEVICES, RECORD } from "./devices";

/** A Web MIDI output, as far as sending goes. */
export interface MidiPort {
  send(data: number[], timestamp?: number): void;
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

export class DeviceSender {
  /** Each device's output (index = device); none: its messages are dropped. */
  readonly ports: (MidiPort | undefined)[] = new Array<MidiPort | undefined>(DEVICES).fill(undefined);

  constructor(
    private readonly ctx: StampSource,
    private readonly now: () => number = () => performance.now(),
  ) {}

  /** One batch from the host (EngineHost.onMidi). */
  take(data: Float64Array, n: number): void {
    const ts = this.ctx.getOutputTimestamp();
    const rate = this.ctx.sampleRate;
    const now = this.now();
    for (let k = 0; k < n; k++) {
      const o = k * RECORD;
      const port = this.ports[data[o + 1]];
      if (!port) continue;
      const at = heardAt(data[o], rate, ts);
      const bytes = [data[o + 2], data[o + 3], data[o + 4]];
      // A time already past (or none yet) goes out at once.
      if (at === at && at > now) port.send(bytes, at);
      else port.send(bytes);
    }
  }
}
