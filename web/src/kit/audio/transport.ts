// DK0.3: the desk transport in the engine host, the same rules as kit::transport::Clock
// (crates/kit/src/transport.rs; the browser test runs the Rust tests' cases): a tempo of
// 20–10 000 BPM (D-167) or MIDI clock (24 per beat), START (beat 0; with MIDI clock the next tick is
// the downbeat), STOP, CONTINUE, SONG POSITION while stopped. The host tells every engine
// the transport at the start of each block, then advances it by the block.

export const MIN_BPM = 20;
// Up to the instruments' own clock ranges (Kettle 10 000 BPM), not a song's (D-167).
export const MAX_BPM = 10_000;
export const PPQ = 24;

export type ClockSource = "internal" | "midi";

export interface TransportState {
  bpm: number;
  beat: number;
  running: boolean;
}

export class DeskClock {
  private src: ClockSource = "internal";
  private bpm = 120;
  private beat = 0;
  private running = false;
  private ticks = 0;
  private armed = false;
  /** Samples since the last tick; -1 = none yet. */
  private sinceTick = -1;
  private readonly intervals = new Float64Array(PPQ);
  private filled = 0;
  private next = 0;
  private sum = 0;

  constructor(private readonly rate: number) {}

  get source(): ClockSource {
    return this.src;
  }

  setSource(s: ClockSource): void {
    if (s === this.src) return;
    this.src = s;
    this.sinceTick = -1;
    this.filled = this.next = this.sum = 0;
    this.ticks = Math.max(0, Math.floor(this.beat * PPQ));
    // The next tick moves on from here (DK0.5): no downbeat pending.
    this.armed = false;
  }

  /** The internal tempo, clamped (ignored while following MIDI clock). */
  setBpm(bpm: number): void {
    if (Number.isFinite(bpm) && this.src === "internal") this.bpm = Math.min(MAX_BPM, Math.max(MIN_BPM, bpm));
  }

  state(): TransportState {
    return { bpm: this.bpm, beat: this.beat, running: this.running };
  }

  /** For the audio thread: no object made. */
  get bpmNow(): number {
    return this.bpm;
  }
  get beatNow(): number {
    return this.beat;
  }
  get runningNow(): boolean {
    return this.running;
  }

  /** A MIDI real-time byte: 0xF8 tick (MIDI source only), 0xFA start, 0xFB continue,
   * 0xFC stop. */
  realtime(status: number): void {
    switch (status) {
      case 0xfa:
        this.beat = 0;
        this.ticks = 0;
        this.running = true;
        this.armed = true;
        // The interval across START is not a tempo (DK0.5).
        this.sinceTick = -1;
        break;
      case 0xfb:
        this.running = true;
        break;
      case 0xfc:
        this.running = false;
        break;
      case 0xf8:
        if (this.src === "midi") this.tick();
        break;
    }
  }

  /** Song position in sixteenths (MIDI 0xF2); taken while stopped. */
  songPosition(sixteenths: number): void {
    if (this.running) return;
    this.ticks = Math.max(0, Math.floor(sixteenths)) * (PPQ / 4);
    this.beat = this.ticks / PPQ;
    this.armed = this.src === "midi";
  }

  private tick(): void {
    // A gap longer than a tick at MIN_BPM is a pause, not a tempo (DK0.5).
    const slowest = (60 * this.rate) / (MIN_BPM * PPQ);
    if (this.sinceTick >= 0 && this.sinceTick <= slowest) {
      const dt = this.sinceTick;
      if (this.filled === PPQ) this.sum -= this.intervals[this.next];
      else this.filled++;
      this.intervals[this.next] = dt;
      this.sum += dt;
      this.next = (this.next + 1) % PPQ;
      if (this.sum > 0) {
        const perTick = this.sum / this.filled;
        this.bpm = Math.min(MAX_BPM, Math.max(MIN_BPM, (60 * this.rate) / (perTick * PPQ)));
      }
    }
    this.sinceTick = 0;
    if (!this.running) return;
    if (this.armed) this.armed = false;
    else this.ticks++;
    this.beat = this.ticks / PPQ;
  }

  /** Advance by a block of `frames`, after the engines rendered it. */
  advance(frames: number): void {
    if (this.src === "internal") {
      if (this.running) this.beat += (frames * this.bpm) / (60 * this.rate);
      return;
    }
    if (this.sinceTick >= 0) this.sinceTick += frames;
    if (this.running && !this.armed && this.filled > 0) {
      const perTick = this.sum / this.filled;
      const frac = Math.min(this.sinceTick / perTick, 0.999);
      this.beat = (this.ticks + frac) / PPQ;
    }
  }
}
