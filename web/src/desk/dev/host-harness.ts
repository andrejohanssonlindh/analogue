// Engine host test page (web/dev/host.html), rendered offline.
// - R2b: two Kettles in one host. Engine 0 runs its sequencer and is muted (an audio
//   cable into OUTPUT at 0); engine 1 is stopped and only heard. A CV cable from engine
//   0's TRIGGER out to engine 1's TRIGGER in makes engine 1 play.
// - DK0.2: audio cables between probe engines (kit::probe: input × gain + dc, plus a
//   one-sample impulse), as window.deskRender.
// - DK0.3: the transport, as window.transportRender, and the clock itself (DeskClock).
// - DK3.1: a pedal in the chain, as window.pedalRender: Kettle straight to the mix, or
//   through the test pedal (Thru) with its footswitch either way, or (DK3.2) through any
//   pedal with the given control values.
// - DK3.4: DELAY on the desk transport, as window.delayRender: the probe's impulse into
//   DELAY, the tempo changed partway through the render.
// - DK2.6: deskRender's `unwired` "silent" (the desk's): an engine with no audio cable out
//   is not heard.
// - DK6.1: the host's own input, as window.inputRender: a known buffer into the host node,
//   patched from INPUT (or not).
// - DK14.2: SUPPER's timed changes in the host, as window.songRender: a song (slot 6) sets
//   the probe's DC, mutes it, cues a RECIPE pattern (slot 5), sets the tempo and stops.
import { KETTLE } from "../../instruments/kettle/instrument"; // registers Kettle: first
import { EngineHost } from "../../kit/audio/host";
import { Synth } from "../../kit/audio/synth";
import { INPUT, OUTPUT, type AudioCable } from "../../kit/audio/graph";
import { ClockOut, DeskClock, type TransportState } from "../../kit/audio/transport";
import { pedalById } from "../../pedals";
import { SeqClient, SongClient } from "../../kit/seq/client";
import { NEXT, SongOp, STOP, type SongProgram, type SongSection, type SongStep } from "../../kit/seq/song";
import type { SongReport } from "../../kit/seq/song-core";
import { blankStep, emptyPattern, LfoMode, Trig, Wave, type SeqProgram, type SeqStep } from "../../kit/seq/model";
import { deviceAim } from "../../kit/seq/devices";

const outs = (KETTLE.jacks ?? []).filter((j) => j.direction === "out").map((j) => j.id);
const ins = (KETTLE.jacks ?? []).filter((j) => j.direction === "in").map((j) => j.id);
const RATE = 48_000;

export interface HostRun {
  rms: number;
  run: [number, number];
}

async function render(cable: "none" | "on" | "removed"): Promise<HostRun> {
  const ctx = new OfflineAudioContext(2, RATE, RATE);
  const host = await EngineHost.create(ctx, 2);
  const a = await host.engine(0, { settleSeconds: 0.1 });
  const b = await host.engine(1, { settleSeconds: 0.1 });
  host.node.connect(ctx.destination);
  await host.setAudio([{ from: 0, to: OUTPUT, gain: 0 }]);
  a.set("tempo", 8);
  a.set("run", true);
  const c = { from: 0, out: outs.indexOf("out_trigger"), to: 1, inp: ins.indexOf("in_trigger") };
  if (cable !== "none") await host.setCables([c]);
  if (cable === "removed") await host.setCables([]);
  await Promise.all([a.flush(), b.flush()]);
  const buf = await ctx.startRendering();
  // Events reach the engines as they render (the ring drains in process()).
  const [da, db] = await Promise.all([a.debug(), b.debug()]);
  const y = buf.getChannelData(0);
  let s = 0;
  for (const v of y) s += v * v;
  return { rms: Math.sqrt(s / y.length), run: [da.values.run, db.values.run] };
}

/** One probe engine in the desk test: its slot and settings. */
export interface ProbeSpec {
  slot: number;
  gain?: number;
  dc?: number;
  impulse?: boolean;
}

export interface DeskRun {
  left: number[];
  right: number[];
  /** setAudio's answer for each cable set, in order (null = taken). */
  refusals: (string | null)[];
}

/** Render `frames` of probe engines with audio cable sets applied in order (a refused
 * set leaves the one before). Returns the mix's first `keep` frames. */
async function deskRender(
  probes: ProbeSpec[],
  cableSets: AudioCable[][],
  frames = 1024,
  keep = 512,
  cablesFirst = false,
  output?: { level?: number; limit?: boolean },
  unwired: "mix" | "silent" = "mix",
): Promise<DeskRun> {
  const ctx = new OfflineAudioContext(2, frames, RATE);
  const host = await EngineHost.create(ctx, 8, unwired);
  host.node.connect(ctx.destination);
  const refusals: (string | null)[] = [];
  // DK0.5: cables patched before their engines arrive stay.
  if (cablesFirst) for (const set of cableSets) refusals.push(await host.setAudio(set));
  for (const p of probes) {
    const s = await host.engine(p.slot, { wasmUrl: `${import.meta.env.BASE_URL}wasm/probe.wasm`, settleSeconds: 0 });
    if (p.gain !== undefined) s.set("gain", p.gain);
    if (p.dc !== undefined) s.set("dc", p.dc);
    if (p.impulse) s.action("impulse");
    await s.flush();
  }
  if (!cablesFirst) for (const set of cableSets) refusals.push(await host.setAudio(set));
  if (output) await host.output(output); // DK2.3
  const buf = await ctx.startRendering();
  return {
    left: Array.from(buf.getChannelData(0).subarray(0, keep)),
    right: Array.from(buf.getChannelData(1).subarray(0, keep)),
    refusals,
  };
}

/** DK0.5: an audio cable into an engine without audio in (Kettle) is refused. */
async function cableIntoInstrument(): Promise<string | null> {
  const ctx = new OfflineAudioContext(2, 128, RATE);
  const host = await EngineHost.create(ctx, 2);
  await host.engine(0, { wasmUrl: `${import.meta.env.BASE_URL}wasm/probe.wasm`, settleSeconds: 0 });
  await host.engine(1, { settleSeconds: 0 });
  return host.setAudio([{ from: 0, to: 1, gain: 1 }]);
}

/** DK0.5: a stand-alone engine node (Synth.create) feeds its node input to an engine with
 * audio in: a constant 0.25 into the probe comes out as 0.25 on both sides. */
async function standaloneInput(): Promise<number[]> {
  const ctx = new OfflineAudioContext(2, 512, RATE);
  const s = await Synth.create(ctx, { wasmUrl: `${import.meta.env.BASE_URL}wasm/probe.wasm`, settleSeconds: 0, mode: "message" });
  const src = ctx.createConstantSource();
  src.offset.value = 0.25;
  src.connect(s.node);
  src.start();
  s.connect(ctx.destination);
  const buf = await ctx.startRendering();
  return [buf.getChannelData(0)[300], buf.getChannelData(1)[300]];
}

/** Render `seconds` with the internal clock started at `bpm`; the host's transport after
 * it, and what a probe engine was told last (its indicators: beat, bpm, running). */
async function transportRender(bpm: number, seconds: number): Promise<{ host: TransportState; probe: number[] }> {
  const ctx = new OfflineAudioContext(2, Math.round(seconds * RATE), RATE);
  const host = await EngineHost.create(ctx, 2);
  host.node.connect(ctx.destination);
  const s = await host.engine(0, { wasmUrl: `${import.meta.env.BASE_URL}wasm/probe.wasm`, settleSeconds: 0 });
  await host.transport({ bpm, realtime: 0xfa });
  await ctx.startRendering();
  const state = await host.transportState();
  // A round trip on the probe's own port: its last indicator report (posted before the
  // answer) has arrived. flush() alone returns at once with a shared ring.
  await s.debug();
  return { host: state, probe: [...s.indicators] };
}

/** DK8.14: two probe engines, the slots in `follow` following the desk clock; START at
 * `bpm`, STOP at `stopAt` s (if given), rendered for `seconds`. Each probe's MIDI
 * indicators: [frames, beat, bpm, running, ticks, starts, stops, continues]. */
async function clockRender(bpm: number, seconds: number, follow: number[], stopAt?: number): Promise<number[][]> {
  const ctx = new OfflineAudioContext(2, Math.round(seconds * RATE), RATE);
  const host = await EngineHost.create(ctx, 2);
  host.node.connect(ctx.destination);
  const probes = [];
  for (const k of [0, 1]) probes.push(await host.engine(k, { wasmUrl: `${import.meta.env.BASE_URL}wasm/probe.wasm`, settleSeconds: 0 }));
  await host.clockFollow(follow);
  await host.transport({ bpm, realtime: 0xfa });
  if (stopAt !== undefined) void ctx.suspend(stopAt).then(async () => {
    await host.transport({ realtime: 0xfc });
    await ctx.resume();
  });
  await ctx.startRendering();
  // A round trip on each probe's own port, so its last indicator report has arrived
  // (flush() returns at once with a shared ring; the CI WebKit run read a stale report).
  await Promise.all(probes.map((p) => p.debug()));
  return probes.map((p) => [...p.indicators]);
}

/** DK3.1: Kettle (slot 0, one trigger) straight into the mix, or through the test pedal
 * (slot 1) at `level` with `bypass`; the mix, left and right, for `frames`. */
async function pedalRender(
  through: boolean,
  bypass = false,
  level = 1,
  frames = 8192,
  pedal = "thru",
  values: Record<string, number | boolean> = {},
): Promise<{ left: number[]; right: number[] }> {
  const ctx = new OfflineAudioContext(2, frames, RATE);
  const host = await EngineHost.create(ctx, 2);
  host.node.connect(ctx.destination);
  const k = await host.engine(0, { def: KETTLE, settleSeconds: 0 });
  if (through) {
    const p = await host.engine(1, { def: pedalById(pedal)!.def, settleSeconds: 0 });
    p.set("bypass", bypass);
    if (pedal === "thru") p.set("level", level);
    for (const [id, v] of Object.entries(values)) p.set(id, v);
    await p.flush();
    await host.setAudio([
      { from: 0, to: 1, gain: 1 },
      { from: 1, to: OUTPUT, gain: 1 },
    ]);
  }
  k.action("trigger");
  await k.flush();
  const buf = await ctx.startRendering();
  return { left: Array.from(buf.getChannelData(0)), right: Array.from(buf.getChannelData(1)) };
}

/** DK3.4: the probe's impulse (slot 0) into DELAY (slot 1, wet only, the given values)
 * into the mix; the desk tempo `bpm`, changed to `then` at `at` seconds. The left side. */
async function delayRender(values: Record<string, number | boolean>, bpm: number, then: number, at: number, seconds: number): Promise<number[]> {
  const ctx = new OfflineAudioContext(2, Math.round(seconds * RATE), RATE);
  const host = await EngineHost.create(ctx, 2);
  host.node.connect(ctx.destination);
  const probe = await host.engine(0, { wasmUrl: `${import.meta.env.BASE_URL}wasm/probe.wasm`, settleSeconds: 0 });
  const d = await host.engine(1, { def: pedalById("delay")!.def, settleSeconds: 0 });
  d.set("mix", 1);
  for (const [id, v] of Object.entries(values)) d.set(id, v);
  await d.flush();
  await host.setAudio([
    { from: 0, to: 1, gain: 0.5 },
    { from: 1, to: OUTPUT, gain: 1 },
  ]);
  await host.transport({ bpm, realtime: 0xfa });
  probe.action("impulse");
  await probe.flush();
  void ctx.suspend(at).then(async () => {
    await host.transport({ bpm: then });
    await ctx.resume();
  });
  const buf = await ctx.startRendering();
  return Array.from(buf.getChannelData(0));
}

/** DK6.1: a known buffer (stereo, or mono when `mono`) into the host node's input, the
 * probe in slot 0, and `cables` (INPUT is the input). The mix, and what went in. */
async function inputRender(
  cables: AudioCable[],
  mono = false,
): Promise<{ left: number[]; right: number[]; inL: number[]; inR: number[]; refused: string | null }> {
  const frames = 1024;
  const ctx = new OfflineAudioContext(2, frames, RATE);
  const host = await EngineHost.create(ctx, 2);
  host.node.connect(ctx.destination);
  await host.engine(0, { wasmUrl: `${import.meta.env.BASE_URL}wasm/probe.wasm`, settleSeconds: 0 });
  const buf = ctx.createBuffer(mono ? 1 : 2, frames, RATE);
  const inL = Array.from({ length: frames }, (_, i) => 0.5 * Math.sin(i * 0.05));
  const inR = mono ? inL : Array.from({ length: frames }, (_, i) => 0.25 * Math.cos(i * 0.11));
  buf.copyToChannel(Float32Array.from(inL), 0);
  if (!mono) buf.copyToChannel(Float32Array.from(inR), 1);
  const src = ctx.createBufferSource();
  src.buffer = buf;
  src.connect(host.node);
  src.start(0);
  const refused = await host.setAudio(cables);
  const out = await ctx.startRendering();
  return {
    left: Array.from(out.getChannelData(0)),
    right: Array.from(out.getChannelData(1)),
    inL: Array.from(Float32Array.from(inL)),
    inR: Array.from(Float32Array.from(inR)),
    refused,
  };
}

/** DK7.1: audio ports. Probes with DC 0.25 (slot 0), -0.5 (slot 1) and 0.0625 (slot 2)
 * into REEL (slot 3) on its ports 0, 1 and 7 (the last at a send of 2), REEL to the mix;
 * REEL records a FREE take, so each port's ring shows what reached it. Then the
 * refusals: a port past the kit's eight, and a second port on an engine with one. */
async function portsRender(): Promise<{ mix: number[]; rings: number[][]; taken: AudioCable[]; refusals: (string | null)[] }> {
  const ctx = new OfflineAudioContext(2, 2048, RATE);
  const host = await EngineHost.create(ctx, 4);
  host.node.connect(ctx.destination);
  for (const [slot, dc] of [[0, 0.25], [1, -0.5], [2, 0.0625]]) {
    const s = await host.engine(slot, { wasmUrl: `${import.meta.env.BASE_URL}wasm/probe.wasm`, settleSeconds: 0 });
    s.set("dc", dc);
    await s.flush();
  }
  const reel = await host.engine(3, { wasmUrl: `${import.meta.env.BASE_URL}wasm/pedal-reel.wasm`, settleSeconds: 0 });
  reel.set("sync", false);
  reel.action("rec");
  await reel.flush();
  const cables: AudioCable[] = [
    { from: 0, to: 3, gain: 1, port: 0 },
    { from: 1, to: 3, gain: 1, port: 1 },
    { from: 2, to: 3, gain: 2, port: 7 },
    { from: 3, to: OUTPUT, gain: 1 },
  ];
  const refusals = [await host.setAudio(cables)];
  refusals.push(await host.setAudio([...cables, { from: 2, to: 3, gain: 1, port: 8 }]));
  refusals.push(await host.setAudio([...cables, { from: 2, to: 0, gain: 1, port: 1 }]));
  const taken = await host.audioState();
  const buf = await ctx.startRendering();
  // Each port's ring, left and right, at frame 1000 of the take (read back from the engine,
  // not from its indicators, which post on their own schedule).
  const rings: number[][] = [];
  for (let k = 0; k < 8; k++) {
    const s = await reel.getSample(k, 1000, 1);
    rings.push([s.l[0], s.r[0]]);
  }
  return { mix: Array.from(buf.getChannelData(0).subarray(1024, 1032)), rings, taken, refusals };
}

export interface SeqRunSpec {
  /** "lock": a lock on the probe's DC at step 1, a lock trig without it at step 3; "lfo": a
   * sine LFO on DC over 16 steps, depth 0.5; "note": a note on Kettle (slot 1). */
  what: "lock" | "lfo" | "note";
  /** The probe's DC before the sequencer (its base). */
  base: number;
  /** Turn DC to `value` at `at` s (the panel), if given. */
  turn?: { at: number; value: number };
  /** STOP at this time (s). */
  stopAt?: number;
  /** LINE UP (DK12.4): the probe's output delayed by this many frames. */
  delay?: number;
  seconds: number;
}

/** DK10.2: a sequencer in the host (slot 5) on a probe (slot 0), or on Kettle (slot 1),
 * started at 120 BPM; the mix's left channel, and the table's state after. */
async function seqRender(spec: SeqRunSpec): Promise<{ left: number[]; dests: { base: number; active: number }; reports: number }> {
  const ctx = new OfflineAudioContext(2, Math.round(spec.seconds * RATE), RATE);
  const host = await EngineHost.create(ctx, 8);
  host.node.connect(ctx.destination);
  const probe = await host.engine(0, { wasmUrl: `${import.meta.env.BASE_URL}wasm/probe.wasm`, settleSeconds: 0 });
  probe.set("dc", spec.base);
  await probe.flush();
  if (spec.what === "note") {
    // The probe is silent here: only the instrument is heard.
    probe.set("dc", 0);
    await probe.flush();
    const k = await host.engine(1, { settleSeconds: 0 });
    await k.flush();
  }
  if (spec.delay !== undefined) await host.lineUp(spec.delay, [0]);
  const dc = { slot: 0, param: probe.indexOf("dc"), min: -1, max: 1 };
  const p = emptyPattern();
  const t = p.tracks[0];
  const step = (o: Partial<SeqStep>): SeqStep => ({ ...blankStep(), ...o });
  if (spec.what === "lock") {
    t.lanes = [dc];
    t.steps[1] = step({ trig: Trig.Lock, locks: [{ lane: 0, value: 0.5 }] });
    t.steps[3] = step({ trig: Trig.Lock });
  } else if (spec.what === "lfo") {
    t.lfos = [{ dest: dc, wave: Wave.Sine, rate: 16, depth: 0.25, mode: LfoMode.Free, phase: 0 }];
  } else {
    t.slot = 1;
    t.steps[2] = step({ notes: [48], vel: 127, gate: 2 });
  }
  const program: SeqProgram = { patterns: [p], pattern: 0, chain: [], seed: 1, fill: false };
  const seq = await SeqClient.create(host, 5, "step");
  let reports = 0;
  seq.onReport = () => reports++;
  seq.program(program);
  await seq.sync();
  await host.transport({ bpm: 120, realtime: 0xfa });
  if (spec.turn) {
    const turn = spec.turn;
    void ctx.suspend(turn.at).then(async () => {
      probe.set("dc", turn.value);
      await probe.flush();
      await ctx.resume();
    });
  }
  if (spec.stopAt !== undefined) {
    void ctx.suspend(spec.stopAt).then(async () => {
      await host.transport({ realtime: 0xfc });
      await ctx.resume();
    });
  }
  const buf = await ctx.startRendering();
  const dests = await host.destsState(0, dc.param);
  return { left: Array.from(buf.getChannelData(0)), dests, reports };
}

export interface SongRunSpec {
  /** "set": DC 0.2 at beat 0, 0.5 at beat 1; "lock": RECIPE locks DC to 0.9 over beats
   * 0.25–0.75 while the song sets 0.5 at beat 0.5; "mute": DC 0.5, muted at beat 1, back at
   * beat 2; "mute-cable": the same, the probe heard only through the test pedal (slot 1) by
   * an audio cable (DK14.10); "cue": RECIPE's pattern 0 locks DC to 0.2, pattern 1 to 0.7,
   * the song cues 1 at beat 2; "end": one 1-beat section at 60 BPM, the song's end stops
   * the transport. */
  what: "set" | "lock" | "mute" | "mute-cable" | "cue" | "end";
  seconds: number;
}

/** DK14.2: a song in the host on a probe (slot 0), with RECIPE (slot 5) where asked, from
 * START at 120 BPM; the mix's left channel, the transport after, the song's last report. */
async function songRender(spec: SongRunSpec): Promise<{ left: number[]; transport: TransportState; report: SongReport | undefined }> {
  const ctx = new OfflineAudioContext(2, Math.round(spec.seconds * RATE), RATE);
  const host = await EngineHost.create(ctx, 8);
  host.node.connect(ctx.destination);
  const probe = await host.engine(0, { wasmUrl: `${import.meta.env.BASE_URL}wasm/probe.wasm`, settleSeconds: 0 });
  probe.set("dc", 0.1);
  await probe.flush();
  const param = probe.indexOf("dc");
  const dc = { slot: 0, param, min: -1, max: 1 };
  const sec = (beats: number, ops: SongStep[], o: Partial<SongSection> = {}): SongSection => ({ beats, ops, ramps: [], tempo: 0, tempoTo: 0, tempoBeats: 0, ...o });
  const set = (v: number): SongStep => ({ op: SongOp.Set, slot: 0, a: param, b: v });
  const mute = (on: boolean): SongStep => ({ op: SongOp.Mute, slot: 0, a: 0, b: on ? 1 : 0 });
  // The last entry plays on (a go-to itself), so the song does not stop the render.
  const on = (sections: SongSection[]): SongProgram => ({
    sections,
    entries: sections.map((_, k) => ({ section: k, repeats: 1, next: k === sections.length - 1 ? k : NEXT, once: false })),
    live: false,
    start: 0,
    loop: false,
    quantize: 4,
  });
  const step = (o: Partial<SeqStep>): SeqStep => ({ ...blankStep(), ...o });
  let program: SongProgram;
  let recipe: SeqProgram | undefined;
  if (spec.what === "set") program = on([sec(1, [set(0.2)]), sec(1, [set(0.5)])]);
  else if (spec.what === "lock") {
    const p = emptyPattern();
    p.tracks[0].lanes = [dc];
    p.tracks[0].steps[1] = step({ trig: Trig.Lock, locks: [{ lane: 0, value: 0.9 }] });
    p.tracks[0].steps[3] = step({ trig: Trig.Lock });
    recipe = { patterns: [p], pattern: 0, chain: [], seed: 1, fill: false };
    program = on([sec(0.5, [set(0.2)]), sec(0.5, [set(0.5)])]);
  } else if (spec.what === "mute" || spec.what === "mute-cable") {
    program = on([sec(1, [set(0.5)]), sec(1, [mute(true)]), sec(1, [mute(false)])]);
    if (spec.what === "mute-cable") {
      const p = await host.engine(1, { def: pedalById("thru")!.def, settleSeconds: 0 });
      p.set("level", 1);
      await p.flush();
      await host.setAudio([
        { from: 0, to: 1, gain: 1 },
        { from: 1, to: OUTPUT, gain: 1 },
      ]);
    }
  }
  else if (spec.what === "cue") {
    const pats = [0.2, 0.7].map((v) => {
      const p = emptyPattern();
      p.tracks[0].lanes = [dc];
      p.tracks[0].steps[0] = step({ trig: Trig.Lock, locks: [{ lane: 0, value: v }] });
      return p;
    });
    recipe = { patterns: pats, pattern: 0, chain: [], seed: 1, fill: false };
    program = on([sec(2, []), sec(2, [{ op: SongOp.Cue, slot: 5, a: 1, b: 0 }])]);
  } else {
    program = { ...on([sec(1, [set(0.3)], { tempo: 60 })]), entries: [{ section: 0, repeats: 1, next: STOP, once: false }] };
  }
  if (recipe) {
    const seq = await SeqClient.create(host, 5, "step");
    seq.program(recipe);
    await seq.sync();
  }
  const song = await SongClient.create(host, 6);
  song.program(program);
  await song.sync();
  await host.transport({ bpm: 120, realtime: 0xfa });
  const buf = await ctx.startRendering();
  return { left: Array.from(buf.getChannelData(0)), transport: await host.transportState(), report: song.last };
}

export interface DeviceRunSpec {
  /** "notes": a track on device 0, channel 3, notes at steps 2 (48, gate 2) and 5 (50, gate
   * 1); "lock": a lock on device 1's CC 74 (base 20) at step 1, a lock trig without it at
   * step 3; "lfo": a sine LFO on device 1's CC 74 (base 64) over 2 steps (fast enough
   * to change the CC every block), depth 0.25. */
  what: "notes" | "lock" | "lfo" | "clock" | "programs";
  /** "clock": the tempo (120 when absent), and CONTINUE at this time (s) after `stopAt`. */
  bpm?: number;
  continueAt?: number;
  /** Turn device 1's CC 74 to `value` at `at` s (the page's knob), if given. */
  turn?: { at: number; value: number };
  stopAt?: number;
  seconds: number;
}

/** DK12.1: a sequencer (slot 5) aimed at outside devices, started at 120 BPM: the MIDI the
 * host posts, as [frame, device, status, data1, data2] records. */
/** DK12.11: a step of 0.5 into the host's input from frame `at`; the frame the host's
 * onset finds from `from` (−1: none). */
async function onsetRender(at: number, from: number, level = 0.5): Promise<number> {
  const ctx = new OfflineAudioContext(2, Math.round(0.5 * RATE), RATE);
  const host = await EngineHost.create(ctx, 8);
  host.node.connect(ctx.destination);
  const src = ctx.createConstantSource();
  src.offset.value = level;
  src.connect(host.node);
  src.start(at / RATE);
  const found = host.onset(0.05, from, Math.round(0.4 * RATE));
  // A command the worklet answers, sent after: the onset is set before rendering starts.
  await host.lineUp(0, []);
  await ctx.startRendering();
  return found;
}

/** The length of each MIDI packet the host posted (DK12.10). */
const deviceSizesSeen: number[] = [];
async function deviceSizes(): Promise<number[]> {
  deviceSizesSeen.length = 0;
  await deviceRender({ what: "clock", bpm: 120, seconds: 1 } as DeviceRunSpec);
  return [...deviceSizesSeen];
}

async function deviceRender(spec: DeviceRunSpec): Promise<number[][]> {
  const ctx = new OfflineAudioContext(2, Math.round(spec.seconds * RATE), RATE);
  const host = await EngineHost.create(ctx, 8);
  host.node.connect(ctx.destination);
  const out: number[][] = [];
  host.onMidi = (d, n) => {
    deviceSizesSeen.push(d.length);
    for (let k = 0; k < n; k++) out.push(Array.from(d.subarray(k * 5, k * 5 + 5)));
  };
  const cc = { slot: deviceAim(1, 0), param: 74, min: 0, max: 127 };
  const p = emptyPattern();
  const t = p.tracks[0];
  const step = (o: Partial<SeqStep>): SeqStep => ({ ...blankStep(), ...o });
  if (spec.what === "notes") {
    t.slot = deviceAim(0, 2);
    t.steps[2] = step({ notes: [48], vel: 100, gate: 2 });
    t.steps[5] = step({ notes: [50], vel: 127, gate: 1 });
  } else if (spec.what === "lock" || spec.what === "lfo") {
    await host.deviceSet(cc.slot, cc.param, spec.what === "lock" ? 20 : 64);
    if (spec.what === "lock") {
      t.lanes = [cc];
      t.steps[1] = step({ trig: Trig.Lock, locks: [{ lane: 0, value: 100 }] });
      t.steps[3] = step({ trig: Trig.Lock });
    } else t.lfos = [{ dest: cc, wave: Wave.Sine, rate: 2, depth: 0.25, mode: LfoMode.Free, phase: 0 }];
  }
  // "programs" (DK12.6): patterns 0 and 1 in a chain, a beat long, each starting with a
  // program change (5, then 9) and a note on device 0's channel 1.
  const patterns = [p];
  if (spec.what === "programs") {
    const q = emptyPattern();
    for (const [pat, pc, note] of [[p, 5, 60], [q, 9, 62]] as const) {
      const tr = pat.tracks[0];
      tr.slot = deviceAim(0, 0);
      tr.length = 4;
      tr.program = pc;
      tr.steps = [step({ notes: [note], vel: 100, gate: 1 }), null, null, null];
      // Pattern changes every beat (four sixteenths), whatever the empty tracks' length.
      pat.cycle = 4;
    }
    patterns.push(q);
  }
  const program: SeqProgram = { patterns, pattern: 0, chain: spec.what === "programs" ? [0, 1] : [], seed: 1, fill: false };
  const seq = await SeqClient.create(host, 5, "step");
  seq.program(program);
  await seq.sync();
  if (spec.what === "clock") await host.clockOut(true);
  await host.transport({ bpm: spec.bpm ?? 120, realtime: 0xfa });
  if (spec.continueAt !== undefined) {
    void ctx.suspend(spec.continueAt).then(async () => {
      await host.transport({ realtime: 0xfb });
      await ctx.resume();
    });
  }
  if (spec.turn) {
    const turn = spec.turn;
    void ctx.suspend(turn.at).then(async () => {
      await host.deviceSet(cc.slot, cc.param, turn.value);
      await ctx.resume();
    });
  }
  if (spec.stopAt !== undefined) {
    void ctx.suspend(spec.stopAt).then(async () => {
      await host.transport({ realtime: 0xfc });
      await ctx.resume();
    });
  }
  await ctx.startRendering();
  // A round trip: every batch posted before the answer has arrived.
  await host.transportState();
  return out;
}

Object.assign(window, { songRender, deviceRender, deviceSizes, onsetRender, seqRender, hostRender: render, deskRender, portsRender, pedalRender, delayRender, inputRender, INPUT, transportRender, clockRender, cableIntoInstrument, standaloneInput, DeskClock, ClockOut, OUTPUT });
document.getElementById("ready")!.textContent = "ready";
