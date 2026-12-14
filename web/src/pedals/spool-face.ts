// SPOOL's face (DK5.2), after FXboard's (refs/fxboard ui/src/faces/spool.ts): the big
// SPEED knob beside LIVE and ROOT, a display (the sound held, or LIVE; the voices and the
// last note; the newest voice's playhead), CLEAR and SAMPLES, a one-octave strip from ROOT
// to play it without MIDI, the shaping knobs, and CAPTURE as a footswitch by BYPASS.
// FXboard's MIDI CH stepper is the desk item's MIDI channel (in its header).
//
// Captures go into the desk's sample library (kind "capture") as the engine makes them;
// SAMPLES loads one from the library (at the engine's rate, up to 12 s). The sample held
// is the face's state, kept with the desk and in scenes (D-168): after a reload, or a
// restore onto an engine already playing another sound, it comes back from the library.
import "./spool-face.css";
import type { Face, FaceHost } from "./index";
import { hms, resample } from "./face-samples";
import { describe, type SampleMeta } from "../kit/samples/library";

const MAX_SEC = 12;
/** ROOT's first choice (C1). */
const ROOT_LO = 24;
const NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
export const noteName = (n: number) => `${NAMES[((n % 12) + 12) % 12]}${Math.floor(n / 12) - 1}`;
const BLACK = [1, 3, 6, 8, 10];

export interface SpoolState {
  /** The library sample held (null: none, or not kept). */
  sample: number | null;
}

/** Why a saved SPOOL face state is broken, or null. */
export function spoolStateProblem(s: unknown): string | null {
  if (typeof s !== "object" || s === null || Array.isArray(s)) return "its state is not an object";
  const v = (s as Record<string, unknown>).sample;
  if (v !== null && !(typeof v === "number" && Number.isInteger(v) && v > 0)) return "its sample is broken";
  return null;
}

export function spoolFace(host: FaceHost): Face {
  const { panel } = host;
  const root = panel.root;
  root.classList.add("pedal-face-spool");
  const num = (id: string) => Number(panel.get(id));
  const rootNote = () => ROOT_LO + Math.round(num("root"));
  let st: SpoolState = { sample: null };
  /** The held sample's name, when it came from the library. */
  let held = "";

  // ---- The display, CLEAR and SAMPLES. ----
  const screen = document.createElement("div");
  screen.className = "spool-screen";
  screen.setAttribute("role", "group");
  screen.setAttribute("aria-label", "Spool display");
  const head = document.createElement("div");
  head.className = "spool-head";
  const line = document.createElement("div");
  line.className = "spool-line";
  const bar = document.createElement("div");
  bar.className = "spool-bar";
  const playhead = document.createElement("div");
  playhead.className = "spool-playhead";
  bar.append(playhead);
  const note = document.createElement("div");
  note.className = "spool-note";
  note.setAttribute("role", "status");
  screen.append(head, line, bar, note);

  const btn = (text: string, label: string, f: () => void) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "spool-btn";
    b.textContent = text;
    b.setAttribute("aria-label", label);
    b.addEventListener("click", f);
    return b;
  };
  const nav = document.createElement("div");
  nav.className = "spool-nav";
  const picker = document.createElement("div");
  picker.className = "spool-picker";
  picker.hidden = true;
  picker.setAttribute("role", "group");
  picker.setAttribute("aria-label", "Load a sample");
  nav.append(
    btn("CLEAR", "Clear the sound", () => {
      host.action("clear");
      st.sample = null;
      held = "";
      draw();
    }),
    btn("SAMPLES", "Samples: load one to play", () => void togglePicker()),
  );

  // ---- A one-octave strip from ROOT. ----
  const strip = document.createElement("div");
  strip.className = "spool-keys";
  strip.setAttribute("role", "group");
  strip.setAttribute("aria-label", "Spool keys");
  const keys = Array.from({ length: 13 }, (_, k) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = `spool-key${BLACK.includes(k % 12) ? " black" : ""}`;
    let down = -1;
    const on = () => {
      if (down >= 0) return;
      down = rootNote() + k;
      b.classList.add("down");
      host.play(down, true);
    };
    const off = () => {
      if (down < 0) return;
      host.play(down, false);
      b.classList.remove("down");
      down = -1;
    };
    b.addEventListener("pointerdown", (e) => {
      e.stopPropagation();
      b.setPointerCapture(e.pointerId);
      on();
    });
    b.addEventListener("pointerup", off);
    b.addEventListener("pointercancel", off);
    b.addEventListener("keydown", (e) => {
      if ((e.key === "Enter" || e.key === " ") && !e.repeat) {
        e.preventDefault();
        on();
      }
    });
    b.addEventListener("keyup", (e) => {
      if (e.key === "Enter" || e.key === " ") off();
    });
    b.addEventListener("blur", off);
    strip.append(b);
    return { b, off };
  });

  root.querySelector('.panel-section[data-section="main"]')?.after(screen, nav, picker, strip);

  // ---- CAPTURE by BYPASS. ----
  const wrap = document.createElement("div");
  wrap.className = "ctl footswitch";
  const cap = document.createElement("button");
  cap.type = "button";
  cap.className = "stomp";
  cap.setAttribute("aria-label", "Spool Capture");
  cap.innerHTML = `<span class="stomp-cap" aria-hidden="true"></span><span class="ctl-label">Capture</span><span class="spool-sub"></span>`;
  cap.addEventListener("click", () => host.action("capture"));
  wrap.append(cap);
  root.querySelector(".pedal-foot")?.prepend(wrap);
  const sub = cap.querySelector<HTMLElement>(".spool-sub")!;

  // ---- Samples: captures out to the library, the library back in. ----
  let ind: readonly number[] = [];
  let seen = 0;
  let restored: unknown;
  /** A state was just restored: the engine takes its sound whatever it holds now. */
  let forced = false;
  const message = (t: string) => {
    note.textContent = t;
  };

  async function loadIn(id: number): Promise<void> {
    const lib = host.library();
    const synth = host.synth();
    if (!lib || !synth) return;
    const s = await lib.get(id);
    if (!s) {
      message(`sample #${id} is no longer in the library`);
      return;
    }
    const rate = synth.node.context.sampleRate;
    const max = Math.floor(MAX_SEC * rate);
    const l = resample(s.l, s.rate, rate, max);
    const r = resample(s.r, s.rate, rate, max);
    if (l.length < 64) {
      message(`${s.name} is too short`);
      return;
    }
    try {
      await synth.setSample(0, { l, r, rate });
      st.sample = id;
      held = s.name;
      message(`loaded ${s.name}${s.frames / s.rate > MAX_SEC ? " (its first 12 s)" : ""}`);
    } catch (e) {
      message(e instanceof Error ? e.message : String(e));
    }
    draw();
  }

  /** A capture the engine just made: into the library. */
  async function keep(): Promise<void> {
    const lib = host.library();
    const synth = host.synth();
    if (!lib || !synth) return;
    const s = await synth.getSample(0);
    if (!s.l.length) return;
    const m = await lib.add({ name: `${host.name()} · ${hms(Date.now())}`, kind: "capture", source: host.name(), rate: s.rate, l: s.l, r: s.r });
    st.sample = m.id;
    held = m.name;
    message(`captured ${describe(m)} → Samples`);
    draw();
  }

  async function togglePicker(): Promise<void> {
    picker.hidden = !picker.hidden;
    if (picker.hidden) return;
    const lib = host.library();
    const all: SampleMeta[] = lib ? await lib.list() : [];
    const title = document.createElement("div");
    title.className = "spool-picker-title";
    title.textContent = all.length ? "Load into Spool (the first 12 s of longer ones)" : "No samples in the library yet";
    picker.replaceChildren(
      title,
      ...all.map((m) => {
        const b = document.createElement("button");
        b.type = "button";
        b.className = "spool-pick";
        b.textContent = `${m.name} · ${describe(m)}`;
        b.addEventListener("click", async () => {
          picker.hidden = true;
          await loadIn(m.id);
        });
        return b;
      }),
    );
  }

  /** The sound the engine does not have, but the library does: put it back (after a
   * reload, or a new engine), once per engine; after a restore, whatever it holds. */
  const sync = () => {
    const synth = host.synth();
    if (!synth || restored === synth) return;
    restored = synth;
    const holds = Math.round(ind[6] ?? 0) > 0;
    if (st.sample !== null && (forced || !holds)) void loadIn(st.sample);
    else if (st.sample === null && forced && holds) host.action("clear");
    forced = false;
  };

  // ---- Drawing. ----
  const draw = () => {
    const live = num("source") > 0.5;
    const secs = ind[2] ?? 0;
    head.textContent = live ? "LIVE · pitching the input" : secs > 0 ? `${st.sample ? `#${st.sample} ${held}` : "HELD"} · ${secs.toFixed(2)} s` : "EMPTY · CAPTURE or SAMPLES";
    const voices = Math.round(ind[0] ?? 0);
    const last = Math.round(ind[3] ?? -1);
    line.textContent = `${voices} voice${voices === 1 ? "" : "s"} · last ${last >= 0 ? noteName(last) : "--"}`;
    const pos = ind[4] ?? -1;
    playhead.hidden = !(pos >= 0 && !live);
    playhead.style.left = `${Math.max(0, Math.min(1, pos)) * 100}%`;
    sub.textContent = `last ${(0.25 * 48 ** num("length")).toFixed(1)} s`;
    const r = rootNote();
    keys.forEach(({ b }, k) => b.setAttribute("aria-label", `Play ${noteName(r + k)}`));
  };

  draw();
  return {
    changed(id) {
      // A new ROOT: let go of what the strip holds (its notes were from the old one).
      if (id === "root") keys.forEach((k) => k.off());
      draw();
    },
    indicators(v) {
      ind = v;
      const n = Math.round(v[5] ?? 0);
      if (n < seen) seen = 0; // a new engine counts from 0
      if (n > seen) void keep();
      seen = n;
      sync();
      draw();
    },
    state: () => structuredClone(st),
    restore(s) {
      st = s !== undefined && spoolStateProblem(s) === null ? structuredClone(s as SpoolState) : { sample: null };
      held = "";
      restored = undefined;
      forced = true;
      // A running engine posts indicators only when they change: apply it now.
      sync();
      if (st.sample !== null) {
        const id = st.sample;
        void host
          .library()
          ?.get(id)
          .then((m) => {
            if (m && st.sample === id) held = m.name;
            draw();
          });
      }
      draw();
    },
    dispose() {
      keys.forEach((k) => k.off());
      ind = [];
    },
  };
}
