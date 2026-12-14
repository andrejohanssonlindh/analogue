// TAPE's face (DK4.3), after FXboard's (refs/fxboard ui/src/faces/tape.ts): a display
// (state, time, takes, the last take), SYNC and BARS from the panel, the REC footswitch
// with its lamp (lit while recording, blinking while armed) and what REC will do, meters,
// and a download of the last take as WAV.
//
// The recording itself: the engine writes each take into a ring (its sample slot "take")
// and reports the take's number and frame count as indicators; this face reads the new
// frames out as they come and, when the take ends, keeps it in the desk's sample library
// (kind "take", from this item). Should the page fall more than the ring behind, the lost
// frames become silence (the take keeps its length) and the display says so.
import "./tape-face.css";
import type { Face, FaceHost } from "./index";
import { describe } from "../kit/samples/library";

const STATES = ["STOPPED", "ARMED · waits for the bar", "● REC", "● REC · ends at the bar"];
const BARS = ["until REC", "1 bar", "2 bars", "4 bars", "8 bars", "16 bars"];
const mmss = (s: number) => `${String(Math.floor(s / 60)).padStart(2, "0")}:${(s % 60).toFixed(1).padStart(4, "0")}`;
const clock = () => new Date().toTimeString().slice(0, 8);

export function tapeFace(host: FaceHost): Face {
  const { panel } = host;
  const root = panel.root;
  root.classList.add("pedal-face-tape");
  const num = (id: string) => Number(panel.get(id));

  // The display, over the controls.
  const screen = document.createElement("div");
  screen.className = "tape-screen";
  screen.setAttribute("role", "group");
  screen.setAttribute("aria-label", "Tape display");
  const lines = [0, 1, 2].map(() => {
    const d = document.createElement("div");
    d.className = "tape-line";
    screen.append(d);
    return d;
  });
  const download = document.createElement("button");
  download.type = "button";
  download.className = "tape-btn";
  download.textContent = "Download last take";
  download.disabled = true;
  root.querySelector(".panel-section")?.before(screen, download);

  // The foot: meters, and REC under its lamp.
  const foot = document.createElement("div");
  foot.className = "pedal-foot";
  const meters = document.createElement("div");
  meters.className = "tape-meters";
  meters.setAttribute("aria-hidden", "true");
  const bars = [0, 1].map(() => {
    const m = document.createElement("span");
    m.className = "tape-meter";
    const f = document.createElement("span");
    m.append(f);
    meters.append(m);
    return f;
  });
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
  foot.append(meters, wrap);
  root.append(foot);
  const sub = rec.querySelector<HTMLElement>(".tape-sub")!;

  // ---- Takes out of the engine's ring. ----
  let ind: readonly number[] = [];
  let take = 0; // the take being read (its number)
  let have = 0; // its frames read so far
  let parts: [Float32Array, Float32Array][] = [];
  let lost = 0;
  let cap = 0;
  let rate = 0;
  let saved = 0; // the last take kept
  let last: { id: number; frames: number; rate: number; lost: number } | undefined;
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
    const no = Math.round(ind[5] ?? 0);
    if (!synth || no === 0) return;
    if (no !== take) {
      // A new take began (an unread end of the one before is gone: noted as lost).
      take = no;
      have = 0;
      parts = [];
      lost = 0;
    }
    const frames = Math.round(ind[6] ?? 0);
    if (!cap) {
      // Learn the ring's length first, so even a first read more than a ring behind
      // starts from the right place.
      const s = await synth.getSample(0, 0, 1);
      cap = s.frames;
      rate = s.rate;
      if (!cap) return;
    }
    const done = Math.round(ind[4] ?? 0) >= take;
    // The engine writes on while a read is on its way: frames closer than half a second
    // to being overwritten count as lost too. A finished take is no longer written over.
    const room = done ? cap : cap - Math.floor(cap / 20);
    while (have < frames) {
      if (frames - have > room) {
        const gap = frames - room - have;
        parts.push([new Float32Array(gap), new Float32Array(gap)]);
        lost += gap;
        have += gap;
      }
      const from = have % cap;
      const count = Math.min(frames - have, cap - from);
      const s = await synth.getSample(0, from, count);
      rate = s.rate;
      if (!s.l.length) break;
      parts.push([s.l, s.r]);
      have += s.l.length;
    }
    if (done && have >= frames && saved !== take && frames > 0) {
      saved = take;
      const l = new Float32Array(have);
      const r = new Float32Array(have);
      let o = 0;
      for (const [a, b] of parts) {
        l.set(a, o);
        r.set(b, o);
        o += a.length;
      }
      parts = [];
      const lib = host.library();
      if (lib) {
        const m = await lib.add({ name: `${host.name()} · ${clock()}`, kind: "take", source: host.name(), rate, l, r });
        last = { id: m.id, frames: m.frames, rate: m.rate, lost };
        download.disabled = false;
      }
      draw();
    }
  };

  download.addEventListener("click", async () => {
    const lib = host.library();
    if (!last || !lib) return;
    const { name, blob } = await lib.exportWav(last.id);
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10_000);
  });

  const draw = () => {
    const st = Math.round(ind[0] ?? 0);
    const secs = ind[1] ?? 0;
    const takes = Math.round(ind[4] ?? 0);
    lines[0].textContent = STATES[st] ?? "STOPPED";
    lines[1].textContent = st >= 2 ? mmss(secs) : `${takes} take${takes === 1 ? "" : "s"} this session`;
    lines[2].textContent = last
      ? `last take ${describe(last)} → Samples${last.lost ? `  ⚠ ${(last.lost / last.rate).toFixed(2)} s lost` : ""}`
      : "no takes yet";
    lamp.dataset.lit = String(st >= 2);
    lamp.classList.toggle("blink", st === 1);
    rec.setAttribute("aria-label", `Tape Rec (${st === 0 ? "start a take" : st === 1 ? "disarm" : "end the take"})`);
    const synced = num("sync") > 0.5;
    sub.textContent = `${synced ? "on the bar" : "now"} · ${BARS[Math.round(num("bars"))] ?? ""}`;
    for (const [k, b] of bars.entries()) b.style.height = `${Math.min(100, Math.max(0, 100 + (20 * Math.log10(Math.max(1e-6, ind[2 + k] ?? 0))) * (100 / 60)))}%`;
  };
  draw();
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
  };
}
