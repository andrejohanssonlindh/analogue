// R2b: one AudioWorklet node hosting several engines ("kit-rack", worklet/processor.ts),
// one output each, so cables can run between them. Each engine is a Synth with its own
// MessagePort (Synth.createIn), so pages drive it exactly as a stand-alone one. A cable
// between engines carries an output jack's value at the end of each block to an input
// jack for the next block (D-085).

import type { ProcessorOptions, RackCommand, RackReply } from "../worklet/processor";
import { loadWorklet, Synth, type SynthOptions } from "./synth";

/** A cable between two engines of a host: output jack `out` of slot `from` into input jack
 * `inp` of slot `to` (jack indices in each instrument's own order). */
export interface HostCable {
  from: number;
  out: number;
  to: number;
  inp: number;
}

export class EngineHost {
  private readonly pending: ((r: RackReply) => void)[] = [];

  private constructor(readonly node: AudioWorkletNode) {
    node.port.onmessage = (e: MessageEvent<RackReply>) => {
      if (e.data.type === "error") console.error(`engine host: ${e.data.message}`);
      this.pending.shift()?.(e.data);
    };
  }

  /** A host with `slots` outputs (stereo each). */
  static async create(ctx: BaseAudioContext, slots: number): Promise<EngineHost> {
    await loadWorklet(ctx);
    const node = new AudioWorkletNode(ctx, "kit-rack", {
      numberOfInputs: 0,
      numberOfOutputs: slots,
      outputChannelCount: new Array<number>(slots).fill(2),
    });
    return new EngineHost(node);
  }

  /** Start an engine in `slot` (replacing any there); see Synth.createIn. */
  engine<S = unknown>(slot: number, opts: SynthOptions = {}): Promise<Synth<S>> {
    return Synth.createIn<S>(this, slot, opts);
  }

  /** Used by Synth.createIn: the processor builds the engine on `port`. */
  add(slot: number, options: ProcessorOptions, port: MessagePort): Promise<void> {
    return this.send({ type: "add", slot, options, port }, [port]);
  }

  /** Stop the engine in `slot`, with its cables. */
  remove(slot: number): Promise<void> {
    return this.send({ type: "remove", slot });
  }

  /** Replace every cable between engines. */
  setCables(cables: readonly HostCable[]): Promise<void> {
    return this.send({ type: "cables", cables: cables.flatMap((c) => [c.from, c.out, c.to, c.inp]) });
  }

  private send(c: RackCommand, transfer: Transferable[] = []): Promise<void> {
    return new Promise((resolve, reject) => {
      this.pending.push((r) => (r.type === "error" ? reject(new Error(r.message)) : resolve()));
      this.node.port.postMessage(c, transfer);
    });
  }
}
