// DK13.1 (D-197): a step-order clock in the desk host, on its own MessagePort like the other
// sequencers: the page posts its program, RESET and the notes played into it; it posts the
// target's step about 30 times a second. Notes from another sequencer aimed at it come
// through the host (input()). Instrument-neutral.

import { AIM_SLOTS, type HostSeq } from "./core";
import type { SeqSink } from "./notes";
import { TimerSeq, type TimerProgram } from "./timer";

export type TimerCommand =
  | { type: "program"; program: TimerProgram }
  /** A note in (velocity 0 is ignored), from the page's keys or MIDI. */
  | { type: "input"; note: number; vel: number }
  /** RESET: the pattern's first step next. */
  | { type: "reset" }
  | { type: "ping" };

export interface TimerReport {
  type: "timer";
  running: boolean;
  /** The target's step last played (−1 none). */
  step: number;
  /** Steps played since the item started (tests). */
  played: number;
}

const REPORT_SECONDS = 1 / 30;

export class TimerCore implements HostSeq {
  readonly aims = new Uint8Array(AIM_SLOTS);
  private readonly timer: TimerSeq;
  private pending: TimerProgram | undefined;
  private reportFrames = 0;
  private readonly report: TimerReport = { type: "timer", running: false, step: -1, played: 0 };
  private lastStep = -2;
  private lastPlayed = -1;
  private lastRunning = false;

  constructor(
    private readonly port: MessagePort,
    private readonly rate: number,
    owner: number,
  ) {
    this.timer = new TimerSeq(rate, owner);
    this.port.onmessage = (e: MessageEvent<TimerCommand>) => this.command(e.data);
    this.port.postMessage({ type: "ready" });
  }

  private command(c: TimerCommand): void {
    switch (c.type) {
      case "program":
        this.pending = c.program;
        this.aims.fill(0);
        if (c.program.slot >= 0 && c.program.slot < AIM_SLOTS) this.aims[c.program.slot] = 1;
        break;
      case "input":
        this.timer.input(c.note, c.vel);
        break;
      case "reset":
        this.timer.reset();
        break;
      case "ping":
        this.port.postMessage({ type: "pong" });
        break;
    }
  }

  /** A note from another sequencer, at beat `t`. */
  input(note: number, vel: number, t: number): void {
    this.timer.input(note, vel, t);
  }

  block(b0: number, bpm: number, frames: number, running: boolean, starts: number, sink: SeqSink): void {
    if (this.pending) {
      this.timer.setProgram(this.pending, sink);
      this.pending = undefined;
    }
    this.timer.block(b0, bpm, frames, running, starts, sink);
    this.reportFrames += frames;
    if (this.reportFrames >= this.rate * REPORT_SECONDS) {
      this.reportFrames = 0;
      const t = this.timer;
      if (t.running === this.lastRunning && t.step === this.lastStep && t.played === this.lastPlayed) return;
      const r = this.report;
      r.running = this.lastRunning = t.running;
      r.step = this.lastStep = t.step;
      r.played = this.lastPlayed = t.played;
      this.port.postMessage(r);
    }
  }

  dispose(sink: SeqSink): void {
    this.timer.silence(sink);
    this.port.close();
  }
}
