// REEL's face (DK7.3, D-170): a multitrack recorder. A display over the controls, then the
// channels: each its own audio IN jack (a port of the engine, DK7.1), a name, an arm switch
// and a meter; + adds a channel (up to eight) and × takes one away (its cables with it).
// One REC footswitch for all of them, as TAPE's.
//
// The recording: the engine writes every port into its own ring (sample slots ch1..ch8)
// and reports the take's number and frame count; this face reads the armed channels'
// frames out as they come (TAPE's way, for several rings at once) and, when the take
// ends, keeps each armed channel's take in the desk's sample library, named after its
// channel. The take downloads as one ZIP of WAVs. The channels (port, name, arm) are the
// face's state, kept with the item's sound and in scenes (D-168).
import "./reel-face.css";
import "./tape-face.css";
import type { Face, FaceHost } from "./index";
import { describe, fileName } from "../kit/samples/library";
import { zip } from "../kit/samples/zip";

const PORTS = 8;
const NAME_MAX = 40;
const STATES = ["STOPPED", "ARMED · waits for the bar", "● REC", "● REC · ends at the bar"];
const BARS = ["until REC", "1 bar", "2 bars", "4 bars", "8 bars", "16 bars"];
const mmss = (s: number) => `${String(Math.floor(s / 60)).padStart(2, "0")}:${(s % 60).toFixed(1).padStart(4, "0")}`;
const clock = () => new Date().toTimeString().slice(0, 8);

interface Channel {
  port: number;
  name: string;
  arm: boolean;
}
interface ReelState {
  channels: Channel[];
}

/** Why a saved REEL face state is broken, or null. */
export function reelStateProblem(s: unknown): string | null {
  if (typeof s !== "object" || s === null || !Array.isArray((s as ReelState).channels)) return "it has no channel list";
  const ch = (s as ReelState).channels;
  if (ch.length > PORTS) return `it has ${ch.length} channels (at most ${PORTS})`;
  const seen = new Set<number>();
  for (const [k, c] of ch.entries()) {
    if (typeof c !== "object" || c === null) return `channel ${k + 1} is broken`;
    if (!Number.isInteger(c.port) || c.port < 0 || c.port >= PORTS || seen.has(c.port)) return `channel ${k + 1} has a bad input number`;
    seen.add(c.port);
    if (typeof c.name !== "string" || c.name.length > NAME_MAX) return `channel ${k + 1}'s name is not text of at most ${NAME_MAX} characters`;
    if (typeof c.arm !== "boolean") return `channel ${k + 1}'s arm switch is not on or off`;
  }
  return null;
}

export function reelFace(host: FaceHost): Face {
  const { panel } = host;
  const root = panel.root;
  root.classList.add("pedal-face-reel");
  const num = (id: string) => Number(panel.get(id));

  // The display and the download, over the controls.
  const screen = document.createElement("div");
  screen.className = "tape-screen";
  screen.setAttribute("role", "group");
  screen.setAttribute("aria-label", "Reel display");
  const lines = [0, 1, 2].map(() => {
    const d = document.createElement("div");
    d.className = "tape-line";
    screen.append(d);
    return d;
  });
  const download = document.createElement("button");
  download.type = "button";
  download.className = "tape-btn";
  download.textContent = "Download take (ZIP)";
  download.disabled = true;
  root.querySelector(".panel-section")?.before(screen, download);

  // The channels.
  const box = document.createElement("div");
  box.className = "reel-channels";
  box.setAttribute("role", "group");
  box.setAttribute("aria-label", "Reel channels");
  const rows = document.createElement("div");
  rows.className = "reel-rows";
  const add = document.createElement("button");
  add.type = "button";
  add.className = "tape-btn reel-add";
  add.textContent = "+ Channel";
  add.setAttribute("aria-label", "Add a channel");
  box.append(rows, add);

  // The foot: REC under its lamp.
  const foot = document.createElement("div");
  foot.className = "pedal-foot";
  const wrap = document.createElement("div");
  wrap.className = "ctl footswitch";
  const lamp = document.createElement("span");
  lamp.className = "pedal-lamp tape-lamp";
  lamp.setAttribute("aria-hidden", "true");
  const rec = document.createElement("button");
  rec.type = "button";
  rec.className = "stomp";
  rec.innerHTML = `<span class="stomp-cap" aria-hidden="true"></span><span class="ctl-label">Rec</span><span class="tape-sub"></span>`;
  rec.addEventListener("click", () => host.action("rec"));
  wrap.append(lamp, rec);
  foot.append(wrap);
  root.append(box, foot);
  const sub = rec.querySelector<HTMLElement>(".tape-sub")!;

  // ---- Channels. ----
  let channels: Channel[] = [
    { port: 0, name: "", arm: true },
    { port: 1, name: "", arm: true },
  ];
  type Row = { el: HTMLElement; name: HTMLInputElement; arm: HTMLButtonElement; rm: HTMLButtonElement; meter: HTMLElement; jack: HTMLButtonElement };
  const rowOf = new Map<number, Row>();
  /** A channel's name: its own, else what is patched into it, else its number. */
  const portName = (port: number): string => {
    const c = channels.find((x) => x.port === port);
    if (c?.name.trim()) return c.name.trim();
    const from = host.sources(port);
    return from.length ? from.join(" + ") : `Channel ${port + 1}`;
  };
  const build = () => {
    for (const r of rowOf.values()) r.el.remove();
    rowOf.clear();
    channels.sort((a, b) => a.port - b.port);
    for (const c of channels) {
      const el = document.createElement("div");
      el.className = "reel-ch";
      el.dataset.port = String(c.port);
      const jack = document.createElement("button");
      jack.type = "button";
      // A socket only: the row's number names it (DK8.3).
      jack.className = "desk-audio-jack reel-jack";
      jack.setAttribute("aria-label", `Audio in of ${host.name()}, channel ${c.port + 1}`);
      host.jack(jack, c.port);
      const no = document.createElement("span");
      no.className = "reel-no";
      no.textContent = String(c.port + 1);
      no.setAttribute("aria-hidden", "true");
      const name = document.createElement("input");
      name.type = "text";
      name.className = "reel-name";
      name.maxLength = NAME_MAX;
      name.value = c.name;
      name.spellcheck = false;
      name.setAttribute("aria-label", `Channel ${c.port + 1} name`);
      name.addEventListener("input", () => {
        c.name = name.value.slice(0, NAME_MAX);
        changedState();
      });
      // Typing a name is not playing the desk's keys or moving the item.
      name.addEventListener("keydown", (e) => e.stopPropagation());
      name.addEventListener("pointerdown", (e) => e.stopPropagation());
      const arm = document.createElement("button");
      arm.type = "button";
      arm.className = "reel-arm";
      arm.textContent = "●";
      arm.setAttribute("aria-label", `Arm channel ${c.port + 1}`);
      arm.addEventListener("click", () => {
        c.arm = !c.arm;
        changedState();
      });
      const meter = document.createElement("span");
      meter.className = "tape-meter reel-meter";
      meter.setAttribute("aria-hidden", "true");
      const fill = document.createElement("span");
      meter.append(fill);
      const rm = document.createElement("button");
      rm.type = "button";
      rm.className = "reel-rm";
      rm.textContent = "×";
      rm.setAttribute("aria-label", `Remove channel ${c.port + 1}`);
      rm.addEventListener("click", () => {
        channels = channels.filter((x) => x !== c);
        host.unplug(c.port);
        build();
        changedState();
      });
      el.append(jack, no, name, arm, meter, rm);
      rows.append(el);
      rowOf.set(c.port, { el, name, arm, rm, meter: fill, jack });
    }
    draw();
  };
  add.addEventListener("click", () => {
    const port = [...Array(PORTS).keys()].find((p) => !channels.some((c) => c.port === p));
    if (port === undefined) return;
    channels.push({ port, name: "", arm: true });
    build();
    changedState();
    rowOf.get(port)?.name.focus();
  });
  /** A name or an arm switch changed: the labels that show it (the desk keeps the face's
   * state with the item's sound when the page is hidden or left). */
  const changedState = () => {
    host.relabel();
    draw();
  };
  /** Every port with a cable in it has a channel (a scene's or an old desk's cables are
   * never left out of sight). */
  const cover = () => {
    let grew = false;
    for (let p = 0; p < PORTS; p++)
      if (!channels.some((c) => c.port === p) && host.sources(p).length) {
        channels.push({ port: p, name: "", arm: true });
        grew = true;
      }
    if (grew) build();
  };

  // ---- Takes out of the engine's rings. ----
  let ind: readonly number[] = [];
  let take = 0; // the take being read
  let keep: number[] = []; // its armed channels' ports (as at its start)
  let have = 0; // frames read so far (every kept port alike)
  let parts = new Map<number, [Float32Array, Float32Array][]>();
  let lost = 0;
  let cap = 0;
  let rate = 0;
  let saved = 0; // the last take kept
  let last: { no: number; files: { id: number; name: string }[]; frames: number; rate: number; lost: number } | undefined;
  /** The last take had no channel armed: nothing was kept. */
  let none = false;
  let busy = false;
  let again = false;

  const follow = async (): Promise<void> => {
    if (busy) {
      again = true;
      return;
    }
    busy = true;
    try {
      do {
        again = false;
        await step();
      } while (again);
    } finally {
      busy = false;
    }
  };
  const step = async (): Promise<void> => {
    const synth = host.synth();
    const no = Math.round(ind[3] ?? 0);
    if (!synth || no === 0) return;
    if (no !== take) {
      take = no;
      keep = channels.filter((c) => c.arm).map((c) => c.port);
      have = 0;
      parts = new Map(keep.map((p) => [p, []]));
      lost = 0;
    }
    const frames = Math.round(ind[4] ?? 0);
    if (!cap) {
      const s = await synth.getSample(0, 0, 1);
      cap = s.frames;
      rate = s.rate;
      if (!cap) return;
    }
    const done = Math.round(ind[2] ?? 0) >= take;
    if (done && !keep.length && saved !== take) {
      saved = take;
      none = true;
      draw();
      return;
    }
    // As TAPE's face: frames closer than a twentieth of the ring to being overwritten
    // count as lost while the take runs.
    const room = done ? cap : cap - Math.floor(cap / 20);
    while (have < frames && keep.length) {
      if (frames - have > room) {
        const gap = frames - room - have;
        for (const p of keep) parts.get(p)!.push([new Float32Array(gap), new Float32Array(gap)]);
        lost += gap;
        have += gap;
      }
      const from = have % cap;
      const count = Math.min(frames - have, cap - from);
      let got = count;
      for (const p of keep) {
        const s = await synth.getSample(p, from, count);
        rate = s.rate;
        got = Math.min(got, s.l.length);
        parts.get(p)!.push([s.l, s.r]);
      }
      if (!got) break;
      if (got < count) for (const p of keep) parts.get(p)!.at(-1)!.forEach((x, i, a) => (a[i] = x.subarray(0, got)));
      have += got;
    }
    if (done && have >= frames && saved !== take && frames > 0) {
      saved = take;
      const lib = host.library();
      const files: { id: number; name: string }[] = [];
      const at = clock();
      for (const p of keep) {
        const l = new Float32Array(have);
        const r = new Float32Array(have);
        let o = 0;
        for (const [a, b] of parts.get(p)!) {
          l.set(a, o);
          r.set(b, o);
          o += a.length;
        }
        if (!lib) continue;
        const name = portName(p);
        const m = await lib.add({ name: `${host.name()} · ${name} · ${at}`, kind: "take", source: host.name(), rate, l, r });
        files.push({ id: m.id, name });
      }
      parts = new Map();
      if (files.length) {
        last = { no: take, files, frames: have, rate, lost };
        none = false;
        download.disabled = false;
      }
      draw();
    }
  };

  download.addEventListener("click", async () => {
    const lib = host.library();
    const t = last;
    if (!t || !lib) return;
    const used = new Set<string>();
    const files: { name: string; data: Uint8Array }[] = [];
    for (const f of t.files) {
      const { blob } = await lib.exportWav(f.id);
      let base = fileName(f.name);
      for (let k = 2; used.has(base.toLowerCase()); k++) base = `${fileName(f.name)} ${k}`;
      used.add(base.toLowerCase());
      files.push({ name: `${base}.wav`, data: new Uint8Array(await blob.arrayBuffer()) });
    }
    const a = document.createElement("a");
    a.href = URL.createObjectURL(zip(files));
    a.download = `${fileName(`${host.name()} take ${t.no} ${new Date().toISOString().slice(0, 16).replace("T", " ").replace(":", "-")}`)}.zip`;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10_000);
  });

  const draw = () => {
    const st = Math.round(ind[0] ?? 0);
    const secs = ind[1] ?? 0;
    const takes = Math.round(ind[2] ?? 0);
    const armed = channels.filter((c) => c.arm).length;
    lines[0].textContent = `${STATES[st] ?? "STOPPED"} · ${armed} of ${channels.length} armed`;
    lines[1].textContent = st >= 2 ? mmss(secs) : `${takes} take${takes === 1 ? "" : "s"} this session`;
    lines[2].textContent = none
      ? "last take: no channel armed, nothing kept"
      : last
      ? `last take: ${last.files.length} channel${last.files.length === 1 ? "" : "s"}, ${describe(last)} → Samples${last.lost ? `  ⚠ ${(last.lost / last.rate).toFixed(2)} s lost` : ""}`
      : "no takes yet";
    lamp.dataset.lit = String(st >= 2);
    lamp.classList.toggle("blink", st === 1);
    rec.setAttribute("aria-label", `Reel Rec (${st === 0 ? "start a take" : st === 1 ? "disarm" : "end the take"})`);
    sub.textContent = `${num("sync") > 0.5 ? "on the bar" : "now"} · ${BARS[Math.round(num("bars"))] ?? ""}`;
    add.disabled = channels.length >= PORTS || st !== 0;
    for (const c of channels) {
      const r = rowOf.get(c.port);
      if (!r) continue;
      r.arm.setAttribute("aria-pressed", String(c.arm));
      r.name.placeholder = portName(c.port);
      r.rm.disabled = st !== 0; // not while armed or recording
      const pk = ind[5 + c.port] ?? 0;
      r.meter.style.height = `${Math.min(100, Math.max(0, 100 + 20 * Math.log10(Math.max(1e-6, pk)) * (100 / 60)))}%`;
    }
  };
  build();
  cover();
  return {
    changed: () => draw(),
    indicators(v) {
      ind = v;
      draw();
      void follow();
    },
    dispose() {
      ind = [];
    },
    state: (): ReelState => ({ channels: channels.map((c) => ({ port: c.port, name: c.name, arm: c.arm })) }),
    restore(s) {
      if (s === undefined || reelStateProblem(s)) return;
      channels = (s as ReelState).channels.map((c) => ({ port: c.port, name: c.name, arm: c.arm }));
      build();
      cover();
    },
    cables() {
      cover();
      draw();
    },
    portName,
  };
}
