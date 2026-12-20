// DK10.2 (D-182): the page's side of a sequencer in the desk host: it posts programs and
// FILL, and hears where the sequencer plays.

import type { EngineHost } from "../audio/host";
import type { SeqCommand, SeqKind, SeqReport } from "./core";
import type { GenProgram } from "./gen";
import type { GenCommand, GenReport } from "./gen-core";
import type { SeqProgram } from "./model";
import type { TimerProgram } from "./timer";
import type { TimerCommand, TimerReport } from "./timer-core";
import type { SongPlace, SongProgram } from "./song";
import type { SongCommand, SongReport } from "./song-core";

export class SeqClient {
  /** Where it plays, about 30 times a second while something moves. */
  onReport?: (r: SeqReport) => void;
  last: SeqReport | undefined;
  private pongs: (() => void)[] = [];

  private constructor(
    private readonly host: EngineHost,
    readonly slot: number,
    private readonly port: MessagePort,
  ) {
    port.onmessage = (e: MessageEvent<SeqReport | { type: "ready" } | { type: "pong" }>) => {
      if (e.data.type === "pong") this.pongs.shift()?.();
      if (e.data.type !== "pos") return;
      this.last = e.data;
      this.onReport?.(e.data);
    };
  }

  static async create(host: EngineHost, slot: number, kind: SeqKind): Promise<SeqClient> {
    const ch = new MessageChannel();
    const c = new SeqClient(host, slot, ch.port1);
    await host.addSeq(slot, kind, ch.port2);
    return c;
  }

  program(program: SeqProgram): void {
    this.post({ type: "program", program });
  }

  fill(on: boolean): void {
    this.post({ type: "fill", on });
  }

  /** Resolves once the sequencer has taken everything posted before. */
  sync(): Promise<void> {
    return new Promise((resolve) => {
      this.pongs.push(resolve);
      this.post({ type: "ping" });
    });
  }

  private post(c: SeqCommand): void {
    this.port.postMessage(c);
  }

  async dispose(): Promise<void> {
    this.port.onmessage = null;
    await this.host.removeSeq(this.slot);
    this.port.close();
  }
}

/** The page's side of a generator (DK11.1): its program, the notes played into it,
 * and what it plays. */
export class GenClient {
  onReport?: (r: GenReport) => void;
  last: GenReport | undefined;
  private pongs: (() => void)[] = [];

  private constructor(
    private readonly host: EngineHost,
    readonly slot: number,
    private readonly port: MessagePort,
  ) {
    port.onmessage = (e: MessageEvent<GenReport | { type: "ready" } | { type: "pong" }>) => {
      if (e.data.type === "pong") this.pongs.shift()?.();
      if (e.data.type !== "gen") return;
      this.last = e.data;
      this.onReport?.(e.data);
    };
  }

  static async create(host: EngineHost, slot: number): Promise<GenClient> {
    const ch = new MessageChannel();
    const c = new GenClient(host, slot, ch.port1);
    await host.addSeq(slot, "gen", ch.port2);
    return c;
  }

  program(program: GenProgram): void {
    this.post({ type: "program", program });
  }

  /** A note in (velocity 0: let go). */
  input(note: number, vel: number): void {
    this.post({ type: "input", note, vel });
  }

  /** CHAIN forgets what it learnt. */
  forget(): void {
    this.post({ type: "forget" });
  }

  sync(): Promise<void> {
    return new Promise((resolve) => {
      this.pongs.push(resolve);
      this.post({ type: "ping" });
    });
  }

  private post(c: GenCommand): void {
    this.port.postMessage(c);
  }

  async dispose(): Promise<void> {
    this.port.onmessage = null;
    await this.host.removeSeq(this.slot);
    this.port.close();
  }
}

/** The page's side of a step-order clock (DK13.1): its program, RESET, the notes played into
 * it, and the target's step it played. */
export class TimerClient {
  onReport?: (r: TimerReport) => void;
  last: TimerReport | undefined;
  private pongs: (() => void)[] = [];

  private constructor(
    private readonly host: EngineHost,
    readonly slot: number,
    private readonly port: MessagePort,
  ) {
    port.onmessage = (e: MessageEvent<TimerReport | { type: "ready" } | { type: "pong" }>) => {
      if (e.data.type === "pong") this.pongs.shift()?.();
      if (e.data.type !== "timer") return;
      this.last = e.data;
      this.onReport?.(e.data);
    };
  }

  static async create(host: EngineHost, slot: number): Promise<TimerClient> {
    const ch = new MessageChannel();
    const c = new TimerClient(host, slot, ch.port1);
    await host.addSeq(slot, "timer", ch.port2);
    return c;
  }

  program(program: TimerProgram): void {
    this.post({ type: "program", program });
  }

  /** A note in (velocity 0 is ignored). */
  input(note: number, vel: number): void {
    this.post({ type: "input", note, vel });
  }

  reset(): void {
    this.post({ type: "reset" });
  }

  sync(): Promise<void> {
    return new Promise((resolve) => {
      this.pongs.push(resolve);
      this.post({ type: "ping" });
    });
  }

  private post(c: TimerCommand): void {
    this.port.postMessage(c);
  }

  async dispose(): Promise<void> {
    this.port.onmessage = null;
    await this.host.removeSeq(this.slot);
    this.port.close();
  }
}

/** The page's side of a song arranger (DK14.3): its song, launches, jumps, sections applied
 * at once, and where the song is. */
export class SongClient {
  onReport?: (r: SongReport) => void;
  last: SongReport | undefined;
  private pongs: (() => void)[] = [];

  private constructor(
    private readonly host: EngineHost,
    readonly slot: number,
    private readonly port: MessagePort,
  ) {
    port.onmessage = (e: MessageEvent<SongReport | { type: "ready" } | { type: "pong" }>) => {
      if (e.data.type === "pong") this.pongs.shift()?.();
      if (e.data.type !== "song") return;
      this.last = e.data;
      this.onReport?.(e.data);
    };
  }

  static async create(host: EngineHost, slot: number): Promise<SongClient> {
    const ch = new MessageChannel();
    const c = new SongClient(host, slot, ch.port1);
    await host.addSeq(slot, "song", ch.port2);
    return c;
  }

  program(program: SongProgram, place?: SongPlace): void {
    this.post(place ? { type: "program", program, place } : { type: "program", program });
  }

  launch(section: number): void {
    this.post({ type: "launch", section });
  }

  jump(entry: number): void {
    this.post({ type: "jump", entry });
  }

  apply(section: number): void {
    this.post({ type: "apply", section });
  }

  sync(): Promise<void> {
    return new Promise((resolve) => {
      this.pongs.push(resolve);
      this.post({ type: "ping" });
    });
  }

  private post(c: SongCommand): void {
    this.port.postMessage(c);
  }

  async dispose(): Promise<void> {
    this.port.onmessage = null;
    await this.host.removeSeq(this.slot);
    this.port.close();
  }
}
