// DK14.3 (D-202): a song arranger in the desk host, on its own MessagePort like the other
// sequencers: the page posts its song, launches, jumps and sections to apply at once; it
// posts where the song is about 30 times a second, and at once when a section starts (so
// the page shows the new sounds). Instrument-neutral.

import { AIM_SLOTS, type HostSeq } from "./core";
import type { SeqSink } from "./notes";
import { SongSeq, type SongPlace, type SongProgram } from "./song";

export type SongCommand =
  /** `place`: where the playing song is in it (an edit while playing, DK14.9). */
  | { type: "program"; program: SongProgram; place?: SongPlace }
  /** LIVE: section `section` on the next quantized beat. */
  | { type: "launch"; section: number }
  /** SONG: entry `entry` on the next quantized beat (stopped: where START begins). */
  | { type: "jump"; entry: number }
  /** Section `section` applied at once (stopped: to hear it). */
  | { type: "apply"; section: number }
  | { type: "ping" };

export interface SongReport {
  type: "song";
  running: boolean;
  entry: number;
  rep: number;
  section: number;
  /** Beats into the playing pass. */
  beat: number;
  /** Sections started so far (a repeat is not a start) and passes (repeats too). */
  started: number;
  passes: number;
  /** The tempo the song asked for last (0 none). */
  bpm: number;
}

const REPORT_SECONDS = 1 / 30;

export class SongCore implements HostSeq {
  readonly aims = new Uint8Array(AIM_SLOTS);
  private readonly song: SongSeq;
  private pending: SongProgram | undefined;
  private pendingPlace: SongPlace | undefined;
  private reportFrames = 0;
  private readonly report: SongReport = { type: "song", running: false, entry: -1, rep: 0, section: -1, beat: 0, started: 0, passes: 0, bpm: 0 };

  constructor(
    private readonly port: MessagePort,
    private readonly rate: number,
  ) {
    this.song = new SongSeq(rate);
    this.port.onmessage = (e: MessageEvent<SongCommand>) => this.command(e.data);
    this.port.postMessage({ type: "ready" });
  }

  private command(c: SongCommand): void {
    switch (c.type) {
      case "program":
        this.pending = c.program;
        this.pendingPlace = c.place ?? this.pendingPlace;
        // Every other sequencer runs after it in a block (DK11.6): a section's changes reach
        // any item on its first frame, before a note another sequencer plays there.
        this.aims.fill(1);
        break;
      case "launch":
        this.song.launch(c.section);
        break;
      case "jump":
        this.song.jump(c.entry);
        break;
      case "apply":
        this.song.apply(c.section);
        break;
      case "ping":
        this.port.postMessage({ type: "pong" });
        break;
    }
  }

  /** A song arranger takes no notes. */
  input(): void {}

  block(b0: number, bpm: number, frames: number, running: boolean, starts: number, sink: SeqSink): void {
    if (this.pending) {
      this.song.setProgram(this.pending, this.pendingPlace);
      this.pending = undefined;
      this.pendingPlace = undefined;
    }
    const s = this.song;
    const started = s.started;
    const passes = s.passes;
    s.block(b0, bpm, frames, running, starts, sink);
    this.reportFrames += frames;
    const r = this.report;
    // At once when a section or pass starts; else about 30 times a second while it runs.
    const now = s.started !== started || s.passes !== passes;
    if (!now && this.reportFrames < this.rate * REPORT_SECONDS) return;
    this.reportFrames = 0;
    if (!now && !s.running && !r.running) return;
    r.running = s.running;
    r.entry = s.entry;
    r.rep = s.rep;
    r.section = s.section;
    r.beat = s.beat;
    r.started = s.started;
    r.passes = s.passes;
    r.bpm = s.bpm;
    this.port.postMessage(r);
  }

  dispose(): void {
    this.port.close();
  }
}
