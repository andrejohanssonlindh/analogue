// DK3.6: the pedals' listening page (web/desk/listen/). Each pedal at its defaults and a
// few settings, on a source from an instrument: the source is rendered once through the
// desk's engine host (an instrument on its first factory program), then through one pedal
// at a time, fed into the host's own input (INPUT, DK6.1), so a row costs one small pedal
// engine and not an instrument too. Rendered on first play and kept.
import "../kit/audition/listening.css";
import { EngineHost } from "../kit/audio/host";
import { INPUT, type AudioCable } from "../kit/audio/graph";
import type { InstrumentDef } from "../kit/instrument";
import { fromDict, patchControls } from "../kit/programs/patch";
import { FIVEFOLD } from "../instruments/fivefold/instrument";
import { KETTLE } from "../instruments/kettle/instrument";
import { pedalById } from "../pedals";

const RATE = 48_000;
/** Seconds after the source for the pedals' tails. */
const TAIL = 3;
/** The panel value of an exp knob (min·(max/min)^v) at `x`. */
const exp = (x: number, min: number, max: number) => Math.log(x / min) / Math.log(max / min);

interface Source {
  id: string;
  name: string;
  def: InstrumentDef;
  seconds: number;
  /** Start playing; `at(t, f)` runs `f` at `t` seconds into the render. */
  play(s: { set(id: string, v: number | boolean): void; noteOn(n: number, v: number): void; noteOff(n: number): void }, at: (t: number, f: () => void) => void): void;
}
const CHORD = [48, 55, 60, 64, 67];
export const SOURCES: Source[] = [
  {
    id: "kettle",
    name: "Kettle: its first program's pattern",
    def: KETTLE as InstrumentDef,
    seconds: 4,
    play: (s, at) => {
      s.set("run", true);
      at(3.5, () => s.set("run", false));
    },
  },
  {
    id: "fivefold",
    name: "Fivefold: a held chord, its first program",
    def: FIVEFOLD as InstrumentDef,
    seconds: 4,
    play: (s, at) => {
      for (const n of CHORD) s.noteOn(n, 100);
      at(2.5, () => {
        for (const n of CHORD) s.noteOff(n);
      });
    },
  },
];

export interface Setting {
  name: string;
  /** Control values (panel values), over the pedal's defaults. */
  values: Record<string, number | boolean>;
}
/** Per pedal: its defaults first, then settings that show its range. */
export const SETTINGS: Record<string, Setting[]> = {
  sieve: [
    { name: "Defaults: low-pass at 1.2 kHz", values: {} },
    { name: "Low-pass at 300 Hz, resonant", values: { cutoff: exp(300, 20, 20000), reso: 0.85 } },
    { name: "Band-pass at 1 kHz, driven", values: { mode: 1, cutoff: exp(1000, 20, 20000), reso: 0.6, drive: 0.7 } },
    { name: "High-pass at 500 Hz", values: { mode: 2, cutoff: exp(500, 20, 20000) } },
  ],
  bitcrush: [
    { name: "Defaults: 8 bits at 8 kHz", values: {} },
    { name: "4 bits at 3 kHz", values: { bits: 4, rate: exp(3000, 100, 48000) } },
    { name: "RAW, 12 bits at 22 kHz", values: { raw: true, bits: 12, rate: exp(22050, 100, 48000) } },
  ],
  chorus: [
    { name: "Defaults", values: {} },
    { name: "Slow and deep, full width", values: { rate: exp(0.15, 0.05, 8), depth: 1, width: 1 } },
    { name: "Wet only, fast (vibrato), mono", values: { rate: exp(5, 0.05, 8), depth: 0.4, mix: 1, width: 0 } },
  ],
  delay: [
    { name: "Defaults: dotted eighth at 120 BPM", values: {} },
    { name: "Ping-pong, quarter notes, feedback 0.7", values: { div: 6, mode: true, feedback: 0.7 } },
    { name: "Free 80 ms slapback", values: { sync: false, time: exp(0.08, 0.01, 2), feedback: 0.1, mix: 0.5 } },
    { name: "Dark long repeats", values: { div: 7, feedback: 0.8, tone: 0.2 } },
  ],
  reverb: [
    { name: "Defaults: 2.5 s", values: {} },
    { name: "Small room", values: { size: 0.1, decay: exp(0.6, 0.2, 20), damping: 0.6, mix: 0.3 } },
    { name: "Big dark hall, 8 s", values: { size: 1, decay: exp(8, 0.2, 20), damping: 0.8, mix: 0.45 } },
    { name: "Bright and long, 12 s", values: { size: 0.8, decay: exp(12, 0.2, 20), damping: 0, mix: 0.5 } },
  ],
};
export const PEDAL_ORDER = ["sieve", "bitcrush", "chorus", "delay", "reverb"] as const;

/** Offline: an instrument on its first factory program, playing `src` (padded by TAIL). */
async function renderSource(src: Source): Promise<AudioBuffer> {
  const ctx = new OfflineAudioContext(2, Math.round((src.seconds + TAIL) * RATE), RATE);
  const host = await EngineHost.create(ctx, 1);
  host.node.connect(ctx.destination);
  await host.output({ level: 1, limit: true });
  const def = src.def;
  const s = await host.engine(0, { def, settleSeconds: 0 });
  const entry = def.factory?.()[0];
  if (entry) {
    const p = fromDict(entry.data, def);
    await s.loadPatch(Float32Array.from(patchControls(def).map((c) => Number(p.params[c.id]))));
    for (const [k, b] of (def.data ?? []).entries()) if (p.data[b.id]) await s.setData(k, p.data[b.id]);
  }
  src.play(s, (t, f) => void ctx.suspend(t).then(() => (f(), ctx.resume())));
  await s.flush();
  return ctx.startRendering();
}

/** Offline: `dry` into the host's input, through `pedal` at `setting`, into the mix. */
async function renderWet(dry: AudioBuffer, pedal: string, setting: Setting): Promise<AudioBuffer> {
  const ctx = new OfflineAudioContext(2, dry.length, RATE);
  const host = await EngineHost.create(ctx, 1);
  host.node.connect(ctx.destination);
  await host.output({ level: 1, limit: true });
  host.transport({ bpm: 120 });
  const p = await host.engine(0, { def: pedalById(pedal)!.def, settleSeconds: 0 });
  for (const [id, v] of Object.entries(setting.values)) p.set(id, v);
  await p.flush();
  const cables: AudioCable[] = [{ from: INPUT, to: 0, gain: 1 }];
  const refused = await host.setAudio(cables);
  if (refused) throw new Error(refused);
  const play = ctx.createBufferSource();
  play.buffer = dry;
  play.connect(host.node);
  play.start(0);
  return ctx.startRendering();
}

const peakOf = (b: AudioBuffer) => {
  let m = 0;
  for (let c = 0; c < b.numberOfChannels; c++) for (const v of b.getChannelData(c)) m = Math.max(m, Math.abs(v));
  return m;
};
const dbfs = (p: number) => (p > 0 ? `${(20 * Math.log10(p)).toFixed(1)} dBFS` : "silent");

// ---- The page. ----
const dryCache = new Map<string, Promise<AudioBuffer>>();
const wetCache = new Map<string, Promise<AudioBuffer>>();
export function dryOf(source: string): Promise<AudioBuffer> {
  if (!dryCache.has(source)) dryCache.set(source, renderSource(SOURCES.find((s) => s.id === source)!));
  return dryCache.get(source)!;
}
export function wetOf(source: string, pedal: string, k: number): Promise<AudioBuffer> {
  const key = `${source}/${pedal}/${k}`;
  if (!wetCache.has(key)) wetCache.set(key, dryOf(source).then((d) => renderWet(d, pedal, SETTINGS[pedal][k])));
  return wetCache.get(key)!;
}

let player: AudioContext | undefined;
let playing: AudioBufferSourceNode | undefined;
const status = document.getElementById("aud-status")!;
async function play(what: string, buf: Promise<AudioBuffer>): Promise<void> {
  playing?.stop();
  status.textContent = `Rendering ${what}…`;
  const b = await buf;
  player ??= new AudioContext({ sampleRate: RATE });
  await player.resume();
  const node = player.createBufferSource();
  node.buffer = b;
  node.connect(player.destination);
  node.onended = () => {
    if (playing === node) status.textContent = "Nothing playing";
  };
  node.start();
  playing = node;
  status.textContent = `Playing ${what}`;
}

const sourceSel = document.getElementById("pl-source") as HTMLSelectElement;
for (const s of SOURCES) sourceSel.append(new Option(s.name, s.id));
const list = document.getElementById("aud-list")!;
for (const id of PEDAL_ORDER) {
  const info = pedalById(id)!;
  const h = document.createElement("h2");
  h.textContent = `${info.name}: ${info.def.pedal?.tagline ?? ""}`;
  list.append(h);
  SETTINGS[id].forEach((st, k) => {
    const el = document.createElement("section");
    el.className = "aud-preset";
    el.dataset.pedal = id;
    el.dataset.setting = String(k);
    const head = document.createElement("div");
    head.className = "aud-head";
    const name = document.createElement("h3");
    name.className = "aud-name";
    name.textContent = st.name;
    const meta = document.createElement("p");
    meta.className = "meta";
    meta.textContent = "Not rendered yet";
    const btn = (text: string, label: string, f: () => void) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "aud-play";
      b.textContent = text;
      b.setAttribute("aria-label", label);
      b.addEventListener("click", f);
      return b;
    };
    const what = () => `${info.name}, ${st.name}`;
    const dry = btn("Dry", `Play dry: ${what()}`, () => void play(`the dry source (${sourceSel.value})`, dryOf(sourceSel.value)));
    const wet = btn("Wet", `Play wet: ${what()}`, () => {
      const buf = wetOf(sourceSel.value, id, k);
      void buf.then((b) => (meta.textContent = `Peak ${dbfs(peakOf(b))} on ${sourceSel.value}`));
      void play(what(), buf);
    });
    head.append(name, dry, wet);
    el.append(head, meta);
    list.append(el);
  });
}

declare global {
  interface Window {
    /** Tests: the renders behind the buttons. */
    pedalListen: { dryOf: typeof dryOf; wetOf: typeof wetOf; settings: typeof SETTINGS };
  }
}
window.pedalListen = { dryOf, wetOf, settings: SETTINGS };
