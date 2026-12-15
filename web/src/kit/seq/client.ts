// DK10.2 (D-182): the page's side of a sequencer in the desk host: it posts programs and
// FILL, and hears where the sequencer plays.

import type { EngineHost } from "../audio/host";
import type { SeqCommand, SeqKind, SeqReport } from "./core";
import type { SeqProgram } from "./model";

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
