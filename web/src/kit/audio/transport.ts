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
  /** STARTs so far (a restart while running is one too, for ClockOut). */
  private starts = 0;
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
  get startsNow(): number {
    return this.starts;
  }

  /** A MIDI real-time byte: 0xF8 tick (MIDI source only), 0xFA start, 0xFB continue,
   * 0xFC stop. */
  realtime(status: number): void {
    switch (status) {
      case 0xfa:
        this.starts++;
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

/** Ticks sent at most in one block (a tempo jump or a long block cannot flood an engine). */
export const MAX_TICKS_PER_BLOCK = 96;

/** DK8.14: the desk transport as MIDI clock for the engines that follow it. Called at the
 * start of each block with the clock's state: START when the clock started (beat 0, also a
 * restart while running), CONTINUE when it runs on from elsewhere, a tick (0xF8) for each
 * 1/24 beat reached since the last block (the tick on beat 0 is the downbeat), STOP when
 * it stops. No allocation. */
export class ClockOut {
  private was = false;
  private starts = 0;
  /** The last tick sent (ticks are floor(beat × 24)); -1 before the downbeat. */
  private last = -1;

  get running(): boolean {
    return this.was;
  }

  step(running: boolean, beat: number, starts: number, emit: (status: number) => void): void {
    const tick = Math.floor(beat * PPQ + 1e-6);
    if (starts !== this.starts) {
      this.starts = starts;
      if (running) {
        emit(0xfa);
        this.last = tick - 1;
      }
    } else if (running && !this.was) {
      emit(0xfb);
      // The tick at the position it continues from was sent (or stands for the song
      // position); the next one moves on.
      this.last = tick;
    } else if (!running && this.was) emit(0xfc);
    this.was = running;
    if (!running) return;
    if (tick < this.last) this.last = tick;
    const n = Math.min(tick - this.last, MAX_TICKS_PER_BLOCK);
    for (let i = 0; i < n; i++) emit(0xf8);
    this.last = tick;
  }
}

/** DK12.3: the desk transport as MIDI clock for outside gear, each message on its frame.
 * Called once a block with the clock's state at the block's start: START (then the tick on
 * beat 0, the downbeat) when the clock started; a song position and CONTINUE when it runs on
 * from elsewhere, the position being the next sixteenth, whose tick is the first one sent
 * after; a tick (0xF8) on the first frame at or after each 1/24 beat; STOP when it stops.
 * `resync()` makes a running clock send a song position and CONTINUE again (a port just
 * switched on). No allocation. */
export class ClockTicks {
  private was = false;
  private starts = 0;
  /** The last tick sent (tick k is at beat k / 24). */
  private last = -1;
  private again = false;

  resync(): void {
    this.again = true;
  }

  step(
    running: boolean,
    beat: number,
    bpm: number,
    frames: number,
    rate: number,
    starts: number,
    emit: (frame: number, status: number, d1: number, d2: number) => void,
  ): void {
    const bpf = bpm / (60 * rate);
    if (starts !== this.starts) {
      this.starts = starts;
      if (running) {
        emit(0, 0xfa, 0, 0);
        this.last = Math.ceil(beat * PPQ - 1e-6) - 1;
        this.again = false;
      }
    } else if (running && (!this.was || this.again)) {
      // Go on from the next sixteenth: its tick is the first after CONTINUE.
      const six = Math.ceil(beat * 4 - 1e-6);
      // A song position is 14 bits: past 16 383 sixteenths (1024 bars of 4/4) it wraps, and
      // the gear goes on from an earlier place (DK12.12; the manual says so).
      emit(0, 0xf2, six & 127, (six >> 7) & 127);
      emit(0, 0xfb, 0, 0);
      this.last = six * (PPQ / 4) - 1;
      this.again = false;
    } else if (!running && this.was) emit(0, 0xfc, 0, 0);
    this.was = running;
    if (!running) return;
    // Ticks with beats in (beat − 1 frame, beat + frames − 1 frames], each on the first frame
    // at or after it (the sequencers' rule).
    const hi = beat + (frames - 1) * bpf;
    let n = 0;
    for (let k = this.last + 1; k / PPQ <= hi + 1e-9 && n < MAX_TICKS_PER_BLOCK; k++, n++) {
      const f = Math.ceil((k / PPQ - beat) / bpf - 1e-6);
      emit(f < 0 ? 0 : f >= frames ? frames - 1 : f, 0xf8, 0, 0);
      this.last = k;
    }
  }
}
