// R2b, DK0.2: one AudioWorklet node hosting several engines ("kit-host",
// worklet/processor.ts) with one stereo output, the mix. Each engine is a Synth with its
// own MessagePort (Synth.createIn), so pages drive it exactly as a stand-alone one.
// - CV cables between engines carry an output jack's value at the end of each block to an
//   input jack for the next block (D-085).
// - Audio cables (graph.ts) carry an engine's output into another engine's audio input,
//   or into OUTPUT, at a send level. Engines render in cable order each block, so a chain
//   adds no delay. An engine with no audio cable out plays straight into the mix, or with
//   `unwired: "silent"` is not heard (DK2.6).
// - One transport (DK0.3): a tempo or MIDI clock, given to every engine each block.

import type { HostCommand, HostOptions, HostReply, ProcessorOptions } from "../worklet/processor";
import { audioOrder, portOf, type AudioCable } from "./graph";
import type { ClockSource, TransportState } from "./transport";
import type { SeqKind } from "../seq/core";
import { loadWorklet, Synth, type SynthOptions } from "./synth";

/** A CV cable between two engines of a host: output jack `out` of slot `from` into input
 * jack `inp` of slot `to` (jack indices in each instrument's own order). */
export interface HostCable {
  from: number;
  out: number;
  to: number;
  inp: number;
}

export class EngineHost {
  private readonly pending: ((r: HostReply) => void)[] = [];
  /** MIDI for outside devices (DK12.1): `n` records of [frame, device, status, data1,
   * data2] in `data`, frames absolute (kit/seq/devices.ts); see DeviceSender. */
  onMidi?: (data: Float64Array, n: number) => void;
  private onsetWait?: (frame: number) => void;

  private constructor(
    readonly node: AudioWorkletNode,
    /** Engines this host can hold (slots 0..slots-1). */
    readonly slots: number,
  ) {
    node.port.onmessage = (e: MessageEvent<HostReply>) => {
      // MIDI for outside devices comes unasked (DK12.1), not as an answer.
      if (e.data.type === "midi") {
        this.onMidi?.(e.data.data, e.data.n);
        return;
      }
      // An input onset (DK12.5), also unasked.
      if (e.data.type === "onset") {
        const f = this.onsetWait;
        this.onsetWait = undefined;
        f?.(e.data.frame);
        return;
      }
      if (e.data.type === "error") console.error(`engine host: ${e.data.message}`);
      this.pending.shift()?.(e.data);
    };
  }

  /** A host for up to `slots` engines; its node's one output is the stereo mix, and its
   * one input (stereo; a mono source on both sides) is INPUT for audio cables (DK6.1).
   * `unwired`: an engine with no audio cable out plays into the mix ("mix", the default) or
   * is not heard ("silent", DK2.6). */
  static async create(ctx: BaseAudioContext, slots = 16, unwired: "mix" | "silent" = "mix"): Promise<EngineHost> {
    await loadWorklet(ctx);
    const node = new AudioWorkletNode(ctx, "kit-host", {
      numberOfInputs: 1,
      channelCount: 2,
      channelCountMode: "explicit",
      channelInterpretation: "speakers",
      numberOfOutputs: 1,
      outputChannelCount: [2],
      processorOptions: { slots, unwired } satisfies HostOptions,
    });
    return new EngineHost(node, slots);
  }

  /** Start an engine in `slot` (replacing any there); see Synth.createIn. */
  engine<S = unknown>(slot: number, opts: SynthOptions<S> = {}): Promise<Synth<S>> {
    return Synth.createIn<S>(this, slot, opts);
  }

  /** Used by Synth.createIn: the processor builds the engine on `port`. */
  add(slot: number, options: ProcessorOptions, port: MessagePort): Promise<void> {
    return this.send({ type: "add", slot, options, port }, [port]).then(() => undefined);
  }

  /** Stop the engine in `slot`, with its cables. */
  remove(slot: number): Promise<void> {
    return this.send({ type: "remove", slot }).then(() => undefined);
  }

  /** Replace every CV cable between engines. */
  setCables(cables: readonly HostCable[]): Promise<void> {
    return this.send({ type: "cables", cables: cables.flatMap((c) => [c.from, c.out, c.to, c.inp]) }).then(() => undefined);
  }

  /** Why these audio cables would be refused (a loop, a bad slot or level), or null. */
  check(cables: readonly AudioCable[]): string | null {
    const r = audioOrder(this.slots, cables);
    return "refused" in r ? r.refused : null;
  }

  /** Replace every audio cable. Resolves to null when the host took them, or to why it
   * refused them (a loop, or a cable into an engine without audio in; the cables before
   * stay). Cables to an empty slot are kept and carry nothing until an engine arrives. */
  async setAudio(cables: readonly AudioCable[]): Promise<string | null> {
    const r = await this.send({ type: "audio", cables: cables.flatMap((c) => [c.from, c.to, c.gain, portOf(c)]) });
    return r.type === "refused" ? r.message : null;
  }

  /** Change the transport (DK0.3): its source, internal tempo, a MIDI real-time byte
   * (0xF8 clock, 0xFA start, 0xFB continue, 0xFC stop) or a song position, applied at
   * the next block. The page forwards the desk's MIDI clock here. */
  transport(t: { source?: ClockSource; bpm?: number; realtime?: number; songPosition?: number }): Promise<void> {
    return this.send({ type: "transport", ...t }).then(() => undefined);
  }

  /** The engines that follow the transport as MIDI clock (DK8.14): START, CONTINUE, STOP
   * and 24 ticks a beat, at the start of each block. */
  clockFollow(slots: readonly number[]): Promise<void> {
    return this.send({ type: "clock-follow", slots: [...slots] }).then(() => undefined);
  }

  /** Start a sequencer in `slot` (DK10.2): it talks over `port` (kit/seq/client.ts). */
  addSeq(slot: number, kind: SeqKind, port: MessagePort): Promise<void> {
    return this.send({ type: "seq-add", slot, kind, port }, [port]).then(() => undefined);
  }

  /** Stop the sequencer in `slot`: its notes end and its locks let go. */
  removeSeq(slot: number): Promise<void> {
    return this.send({ type: "seq-remove", slot }).then(() => undefined);
  }

  /** An outside device's CC (aim id `slot`, kit/seq/devices.ts) is at `value` (0..127; NaN
   * forgets it): `send`, a knob moved, sent at the next block unless a lock holds it; not,
   * the value as loaded, not sent (DK12.1). */
  deviceSet(slot: number, cc: number, value: number, send = true): Promise<void> {
    return this.send({ type: "device-set", slot, cc, value, send }).then(() => undefined);
  }

  /** LINE UP (DK12.4): delay the outputs of the engines in `slots` by `frames` (at most
   * 0.15 s); every other engine none. */
  lineUp(frames: number, slots: readonly number[]): Promise<void> {
    return this.send({ type: "line-up", frames, slots: [...slots] }).then(() => undefined);
  }

  /** MEASURE (DK12.5): the first absolute frame in `from`..`until` at which the node's input
   * passes `threshold`, or −1. One at a time. */
  onset(threshold: number, from: number, until: number): Promise<number> {
    this.onsetWait?.(-1);
    return new Promise((resolve) => {
      this.onsetWait = resolve;
      void this.send({ type: "onset", threshold, from, until });
    });
  }

  /** Send the desk's clock to outside gear (DK12.3): records for CLOCK_DEVICE in `onMidi`. */
  clockOut(on: boolean): Promise<void> {
    return this.send({ type: "clock-out", on }).then(() => undefined);
  }

  /** Forget device `device`'s CC values (it was removed, or its port changed). */
  deviceDrop(device: number): Promise<void> {
    return this.send({ type: "device-drop", device }).then(() => undefined);
  }

  /** Debug read (DK10.2): the base the destination table keeps for an engine's parameter
   * (NaN when not in the table), the entries in use, and the value the engine holds now. */
  async destsState(slot: number, param: number): Promise<{ base: number; active: number; value: number }> {
    const r = await this.send({ type: "dests-state", slot, param });
    if (r.type !== "dests") throw new Error(`engine host: ${r.type}`);
    return { base: r.base, active: r.active, value: r.value };
  }

  /** The audio cables the host plays, as it took them (a debug read, DK2.2). */
  async audioState(): Promise<AudioCable[]> {
    const r = await this.send({ type: "audio-state" });
    if (r.type !== "audio") throw new Error(`engine host: ${r.type}`);
    const out: AudioCable[] = [];
    for (let i = 0; i + 3 < r.cables.length; i += 4) {
      const c: AudioCable = { from: r.cables[i], to: r.cables[i + 1], gain: r.cables[i + 2] };
      if (r.cables[i + 3]) c.port = r.cables[i + 3];
      out.push(c);
    }
    return out;
  }

  /** The output stage (DK2.3): the mix's level (linear gain, 0..4, applied before the
   * limiter) and the limiter (at most -1 dBFS, a soft clip under 1.0 behind it). */
  output(o: { level?: number; limit?: boolean }): Promise<void> {
    return this.send({ type: "output", ...o }).then(() => undefined);
  }

  /** The transport now. */
  async transportState(): Promise<TransportState> {
    const r = await this.send({ type: "transport-state" });
    if (r.type !== "transport") throw new Error(`engine host: ${r.type}`);
    return r.state;
  }

  private send(c: HostCommand, transfer: Transferable[] = []): Promise<HostReply> {
    return new Promise((resolve, reject) => {
      this.pending.push((r) => (r.type === "error" ? reject(new Error(r.message)) : resolve(r)));
      this.node.port.postMessage(c, transfer);
    });
  }
}
