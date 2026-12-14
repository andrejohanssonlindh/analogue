// TANGLE's face (DK5.1), after FXboard's (refs/fxboard ui/src/faces/tangle.ts and the
// control side, engine/src/control/tangle.rs): the big WEAVE knob beside a display with
// the three slots' steps and the selected slot's pattern history; BACK, FWD, CLEAR and
// SAMPLES under it; slot buttons with their lamps; CAPTURE as a footswitch by BYPASS.
//
// What FXboard's control thread did is done here. The engine plays each slot's hidden
// seed, weave, mode and pitch (s1_seed ...); WEAVE, MODE and PITCH on the face are the
// selected slot's. Crossing one of WEAVE's 16 detents rolls a new pattern: a new seed from
// a fixed hash of the slot's newest one (so the same moves give the same patterns), kept
// in the slot's history with its WEAVE, MODE, PITCH, time and sample. MODE and PITCH add
// an entry too. BACK, FWD or a click on a line recall an entry, its sample with it.
//
// Captures go into the desk's sample library (kind "capture") as the engine makes them;
// SAMPLES loads one from the library into the selected slot (at the engine's rate, up to
// 4 s). The history and each slot's sample are the face's state, kept with the desk and in
// scenes (D-168); after a reload each slot's sample comes back from the library.
import "./tangle-face.css";
import type { Face, FaceHost } from "./index";
import { nextSeed } from "./fray-face";
import { describe, type SampleMeta } from "../kit/samples/library";

export const SLOTS = 3;
const STEPS = 16;
const DETENTS = 16;
/** Entries kept per slot; the oldest go first. */
export const HISTORY_MAX = 500;
const MAX_SEC = 4;

export interface Entry {
  seed: number;
  weave: number;
  mode: number;
  pitch: number;
  /** Unix ms. */
  time: number;
  /** The library sample in the slot when the entry was made. */
  cap?: number;
}
export interface TangleState {
  hist: Entry[][];
  idx: number[];
  /** Each slot's sample in the library (none when empty or not kept). */
  cur: (number | null)[];
}

const isNum = (v: unknown, lo: number, hi: number) => typeof v === "number" && Number.isFinite(v) && v >= lo && v <= hi;
const isId = (v: unknown) => typeof v === "number" && Number.isInteger(v) && v > 0;

/** Why a saved TANGLE face state is broken, or null. */
export function tangleStateProblem(s: unknown): string | null {
  if (typeof s !== "object" || s === null || Array.isArray(s)) return "its history is not an object";
  const { hist, idx, cur } = s as Record<string, unknown>;
  if (!Array.isArray(hist) || hist.length !== SLOTS) return "its history needs 3 slots";
  if (!Array.isArray(idx) || idx.length !== SLOTS) return "its history positions need 3 slots";
  if (!Array.isArray(cur) || cur.length !== SLOTS) return "its slot samples need 3 slots";
  for (let k = 0; k < SLOTS; k++) {
    const h = hist[k];
    if (!Array.isArray(h) || h.length < 1 || h.length > HISTORY_MAX) return `slot ${k + 1}'s history needs 1 to ${HISTORY_MAX} entries`;
    for (const e of h as unknown[]) {
      if (typeof e !== "object" || e === null) return `slot ${k + 1} has a broken entry`;
      const x = e as Record<string, unknown>;
      const ok =
        isNum(x.seed, 0, 0xffffff) && Number.isInteger(x.seed) && isNum(x.weave, 0, 1) && (x.mode === 0 || x.mode === 1) && (x.pitch === 0 || x.pitch === 1) && isNum(x.time, 0, 8.64e15) && (x.cap === undefined || isId(x.cap));
      if (!ok) return `slot ${k + 1} has a broken entry`;
    }
    if (!Number.isInteger(idx[k]) || (idx[k] as number) < 0 || (idx[k] as number) >= h.length) return `slot ${k + 1}'s history position is out of range`;
    if (cur[k] !== null && !isId(cur[k])) return `slot ${k + 1}'s sample is broken`;
  }
  return null;
}

const two = (n: number) => String(n).padStart(2, "0");
const hms = (t: number) => {
  const d = new Date(t);
  return `${two(d.getHours())}:${two(d.getMinutes())}:${two(d.getSeconds())}`;
};
const detent = (w: number) => Math.min(DETENTS - 1, Math.floor(w * DETENTS));

/** Linear resampling to the engine's rate (samples come from anywhere). */
function resample(x: Float32Array, from: number, to: number, max: number): Float32Array {
  if (from === to) return x.slice(0, Math.min(x.length, max));
  const n = Math.min(max, Math.floor((x.length * to) / from));
  const y = new Float32Array(n);
  const k = from / to;
  for (let i = 0; i < n; i++) {
    const p = i * k;
    const j = Math.floor(p);
    const t = p - j;
    y[i] = (x[j] ?? 0) * (1 - t) + (x[Math.min(j + 1, x.length - 1)] ?? 0) * t;
  }
  return y;
}

export function tangleFace(host: FaceHost): Face {
  const { panel } = host;
  const root = panel.root;
  root.classList.add("pedal-face-tangle");
  const num = (id: string) => Number(panel.get(id));
  const active = () => Math.min(SLOTS - 1, Math.max(0, Math.round(num("slot"))));

  // ---- The state: a history per slot, from the hidden per-slot values. ----
  const fromValues = (): TangleState => {
    const now = Date.now();
    const hist = [0, 1, 2].map((k) => [
      {
        seed: Math.round(num(`s${k + 1}_seed`)),
        weave: num(`s${k + 1}_weave`),
        mode: num(`s${k + 1}_mode`) >= 0.5 ? 1 : 0,
        pitch: num(`s${k + 1}_pitch`) >= 0.5 ? 1 : 0,
        time: now,
      },
    ]);
    return { hist, idx: [0, 0, 0], cur: [null, null, null] };
  };
  let st = fromValues();
  let detents = st.hist.map((h, k) => detent(h[st.idx[k]].weave));
  /** Writes of our own (the visible controls follow the slot): not a player's move. */
  let syncing = false;

  const entry = (k: number) => st.hist[k][st.idx[k]];
  const push = (k: number, e: Entry) => {
    const h = st.hist[k];
    h.push(e);
    if (h.length > HISTORY_MAX) h.splice(0, h.length - HISTORY_MAX);
    st.idx[k] = h.length - 1;
  };
  /** The slot's entry into the engine (its hidden values). */
  const apply = (k: number) => {
    const e = entry(k);
    syncing = true;
    host.set(`s${k + 1}_seed`, e.seed);
    host.set(`s${k + 1}_weave`, e.weave);
    host.set(`s${k + 1}_mode`, e.mode);
    host.set(`s${k + 1}_pitch`, e.pitch);
    syncing = false;
  };
  /** The selected slot's entry onto the visible WEAVE, MODE and PITCH. */
  const show = () => {
    const e = entry(active());
    syncing = true;
    host.set("weave", e.weave);
    host.set("mode", e.mode >= 0.5);
    host.set("pitch", e.pitch >= 0.5);
    syncing = false;
  };

  // ---- The display. ----
  const top = document.createElement("div");
  top.className = "tangle-top";
  const screen = document.createElement("div");
  screen.className = "tangle-screen";
  screen.setAttribute("role", "group");
  screen.setAttribute("aria-label", "Tangle display");
  const head = document.createElement("div");
  head.className = "tangle-head";
  const rows = [0, 1, 2].map((k) => {
    const row = document.createElement("div");
    row.className = "tangle-steps";
    row.setAttribute("aria-label", `Slot ${k + 1} steps`);
    const n = document.createElement("span");
    n.className = "tangle-slotnum";
    n.textContent = String(k + 1);
    row.append(n);
    const cells = Array.from({ length: STEPS }, (_, i) => {
      const c = document.createElement("span");
      c.className = `tangle-cell${i % 4 === 0 ? " beat" : ""}`;
      row.append(c);
      return c;
    });
    screen.append(row);
    return { row, cells };
  });
  screen.prepend(head);
  const list = document.createElement("div");
  list.className = "tangle-list";
  list.setAttribute("role", "list");
  list.setAttribute("aria-label", "Pattern history");
  const note = document.createElement("div");
  note.className = "tangle-note";
  note.setAttribute("role", "status");
  screen.append(list, note);

  const btn = (text: string, label: string, f: () => void) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "tangle-btn";
    b.textContent = text;
    b.setAttribute("aria-label", label);
    b.addEventListener("click", f);
    return b;
  };
  const go = (k: number, i: number) => {
    if (i < 0 || i >= st.hist[k].length || i === st.idx[k]) return;
    st.idx[k] = i;
    detents[k] = detent(entry(k).weave);
    apply(k);
    if (k === active()) show();
    const cap = entry(k).cap;
    if (cap !== undefined && cap !== st.cur[k]) void loadInto(k, cap);
    draw();
  };
  const nav = document.createElement("div");
  nav.className = "tangle-nav";
  const picker = document.createElement("div");
  picker.className = "tangle-picker";
  picker.hidden = true;
  picker.setAttribute("role", "group");
  picker.setAttribute("aria-label", "Load a sample");
  nav.append(
    btn("◀ BACK", "Back: the pattern before", () => go(active(), st.idx[active()] - 1)),
    btn("FWD ▶", "Forward: the pattern after", () => go(active(), st.idx[active()] + 1)),
    btn("CLEAR", "Clear the selected slot", () => {
      host.action("clear");
      st.cur[active()] = null;
      draw();
    }),
    btn("SAMPLES", "Samples: load one into the selected slot", () => void togglePicker()),
  );

  const weaveKnob = root.querySelector<HTMLElement>('.panel-section[data-section="loop"] .panel-controls');
  top.append(screen);
  root.querySelector('.panel-section[data-section="loop"]')?.after(top, nav, picker);

  // ---- Slot buttons with lamps. ----
  const slotRow = document.createElement("div");
  slotRow.className = "tangle-slots";
  slotRow.setAttribute("role", "group");
  slotRow.setAttribute("aria-label", "Slots");
  const slotBtns = [0, 1, 2].map((k) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "tangle-slot";
    const l = document.createElement("span");
    l.className = "tangle-lamp";
    l.setAttribute("aria-hidden", "true");
    const t = document.createElement("span");
    t.textContent = `Slot ${k + 1}`;
    b.append(l, t);
    b.addEventListener("click", () => host.set("slot", k));
    slotRow.append(b);
    return { b, l };
  });
  weaveKnob?.append(slotRow);

  // ---- CAPTURE by BYPASS. ----
  const wrap = document.createElement("div");
  wrap.className = "ctl footswitch";
  const capLamp = document.createElement("span");
  capLamp.className = "pedal-lamp tangle-caplamp";
  capLamp.setAttribute("aria-hidden", "true");
  const cap = document.createElement("button");
  cap.type = "button";
  cap.className = "stomp";
  cap.innerHTML = `<span class="stomp-cap" aria-hidden="true"></span><span class="ctl-label">Capture</span><span class="tangle-sub"></span>`;
  cap.addEventListener("click", () => host.action("capture"));
  wrap.append(capLamp, cap);
  const foot = root.querySelector(".pedal-foot");
  foot?.prepend(wrap);
  const sub = cap.querySelector<HTMLElement>(".tangle-sub")!;

  // ---- Samples: captures out to the library, the library back into slots. ----
  let ind: readonly number[] = [];
  const seen = [0, 0, 0];
  let restored: unknown;
  const message = (t: string) => {
    note.textContent = t;
  };
  const engineRate = () => host.synth()?.node.context.sampleRate ?? 0;

  async function loadInto(k: number, id: number): Promise<void> {
    const lib = host.library();
    const synth = host.synth();
    if (!lib || !synth) return;
    const s = await lib.get(id);
    if (!s) {
      message(`sample #${id} is no longer in the library`);
      return;
    }
    const rate = engineRate();
    const max = Math.floor(MAX_SEC * rate);
    const l = resample(s.l, s.rate, rate, max);
    const r = resample(s.r, s.rate, rate, max);
    if (l.length < 64) {
      message(`${s.name} is too short for a slot`);
      return;
    }
    try {
      await synth.setSample(k, { l, r, rate });
      st.cur[k] = id;
      message(`slot ${k + 1}: ${s.name}${s.frames / s.rate > MAX_SEC ? " (its first 4 s)" : ""}`);
    } catch (e) {
      message(`slot ${k + 1}: ${e instanceof Error ? e.message : String(e)}`);
    }
    draw();
  }

  /** A capture the engine just made into slot k: into the library, and the history. */
  async function keep(k: number): Promise<void> {
    const lib = host.library();
    const synth = host.synth();
    if (!lib || !synth) return;
    const s = await synth.getSample(k);
    if (!s.l.length) return;
    const m = await lib.add({ name: `${host.name()} · slot ${k + 1} · ${hms(Date.now())}`, kind: "capture", source: host.name(), rate: s.rate, l: s.l, r: s.r });
    st.cur[k] = m.id;
    push(k, { ...entry(k), time: m.time, cap: m.id });
    message(`slot ${k + 1}: captured ${describe(m)} → Samples`);
    draw();
  }

  async function togglePicker(): Promise<void> {
    picker.hidden = !picker.hidden;
    if (picker.hidden) return;
    const lib = host.library();
    const all: SampleMeta[] = lib ? await lib.list() : [];
    const k = active();
    const title = document.createElement("div");
    title.className = "tangle-picker-title";
    title.textContent = all.length ? `Load into slot ${k + 1} (the first 4 s of longer ones)` : "No samples in the library yet";
    picker.replaceChildren(
      title,
      ...all.map((m) => {
        const b = document.createElement("button");
        b.type = "button";
        b.className = "tangle-pick";
        b.textContent = `${m.name} · ${describe(m)}`;
        b.addEventListener("click", async () => {
          picker.hidden = true;
          await loadInto(k, m.id);
          if (st.cur[k] === m.id) push(k, { ...entry(k), time: Date.now(), cap: m.id });
          draw();
        });
        return b;
      }),
    );
  }

  // ---- Drawing. ----
  const draw = () => {
    const a = active();
    const h = st.hist[a];
    const i = st.idx[a];
    head.textContent = `SLOT ${a + 1}   PATTERN ${String(i + 1).padStart(3, "0")}/${String(h.length).padStart(3, "0")}`;
    list.replaceChildren(
      ...h.map((e, j) => {
        const b = document.createElement("button");
        b.type = "button";
        b.className = `tangle-row${j === i ? " cur" : ""}`;
        b.setAttribute("role", "listitem");
        b.setAttribute("aria-current", String(j === i));
        const w = String(Math.round(e.weave * 100)).padStart(3, " ");
        b.textContent = `${String(j + 1).padStart(3, "0")} ${hms(e.time)} ${e.cap ? `#${e.cap}` : "—"} W${w} ${e.mode ? "RHY" : "TEX"} ${e.pitch ? "SCL" : "RND"}`;
        b.title = `seed ${e.seed.toString(16).toUpperCase().padStart(6, "0")}`;
        b.addEventListener("click", () => go(a, j));
        return b;
      }),
    );
    const c = list.children[i] as HTMLElement | undefined;
    if (c) list.scrollTop = c.offsetTop - list.clientHeight / 2 + c.clientHeight / 2;
    for (const [k, s] of slotBtns.entries()) {
      const state = Math.round(ind[3 + k] ?? (st.cur[k] ? 1 : 0));
      s.b.setAttribute("aria-pressed", String(k === a));
      s.b.setAttribute("aria-label", `Slot ${k + 1} (${["empty", "playing", "waiting for a step", "recording"][state] ?? "empty"})`);
      s.l.dataset.state = String(state);
      rows[k].row.classList.toggle("active", k === a);
      const step = Math.round(ind[k] ?? -1);
      rows[k].cells.forEach((cell, j) => cell.classList.toggle("lit", state === 1 && j === step));
    }
    const synced = num("sync") > 0.5;
    const next = num("when") > 0.5;
    sub.textContent = synced ? (next ? "next cycle" : "last cycle") : `${next ? "next" : "last"} ${(0.25 * 16 ** num("length")).toFixed(1)} s`;
    const rec = [3, 4, 5].some((j) => Math.round(ind[j] ?? 0) === 3);
    capLamp.dataset.lit = String(rec);
    cap.setAttribute("aria-label", `Tangle Capture (into slot ${a + 1})`);
  };

  draw();
  return {
    changed(id) {
      if (syncing) return;
      const k = active();
      if (id === "weave") {
        const v = num("weave");
        const d = detent(v);
        if (d !== detents[k]) {
          // Crossing a detent rolls a new pattern.
          detents[k] = d;
          const newest = st.hist[k][st.hist[k].length - 1];
          push(k, { ...entry(k), seed: nextSeed(newest.seed), weave: v, time: Date.now(), cap: st.cur[k] ?? undefined });
        } else {
          entry(k).weave = v;
        }
        apply(k);
      } else if (id === "mode" || id === "pitch") {
        const e = { ...entry(k), time: Date.now(), cap: st.cur[k] ?? undefined };
        e[id] = num(id) > 0.5 ? 1 : 0;
        push(k, e);
        apply(k);
      } else if (id === "slot") {
        show();
      }
      draw();
    },
    indicators(v) {
      ind = v;
      for (let k = 0; k < SLOTS; k++) {
        const n = Math.round(v[8 + k] ?? 0);
        if (n < seen[k]) seen[k] = 0; // a new engine counts from 0
        if (n > seen[k]) void keep(k);
        seen[k] = n;
      }
      // A slot the engine has no sample for, whose sample is in the library: put it back
      // (after a reload, or a new engine), once per engine.
      const synth = host.synth();
      if (synth && restored !== synth) {
        restored = synth;
        for (let k = 0; k < SLOTS; k++) {
          const id = st.cur[k];
          if (id !== null && Math.round(v[11 + k] ?? 0) === 0) void loadInto(k, id);
        }
      }
      draw();
    },
    state: () => structuredClone(st),
    restore(s) {
      st = s !== undefined && tangleStateProblem(s) === null ? structuredClone(s as TangleState) : fromValues();
      detents = st.hist.map((h, k) => detent(h[st.idx[k]].weave));
      for (let k = 0; k < SLOTS; k++) apply(k);
      show();
      restored = undefined;
      draw();
    },
    dispose() {
      ind = [];
    },
  };
}
