// CRUMB's face (DK9.7, D-173): the selector ring with the 11 effects and USER around the
// preset selector, the A–D lights, SELECT/SHIFT, PHRASE LOOPER with its options and
// REVERSE, a display, the 8 knobs with their second functions under SHIFT, and three
// footswitches: TAP, BYPASS and HOLD, or with the looper on REC/PLAY/DUB, BYPASS and
// STOP/ERASE (hold the outer two to undo the overdubs or erase the loop).
//
// The selector walks 60 places, as the user's pedal does: the 44 effect presets (each
// effect A–D) and then the 16 user presets in four banks. A user preset keeps every
// control but BYPASS and HOLD, and the loop: saving one mixes the overdubs down (the
// engine's FLATTEN) and keeps the loop in the desk's sample library (kind "capture");
// recalling it loads that sample into the looper. The user presets are the face's state,
// kept with the desk and in scenes (D-168).
import "./crumb-face.css";
import type { Face, FaceHost } from "./index";
import { hms, resample } from "./face-samples";

export const EFFECTS = ["Mosaic", "Seq", "Glide", "Haze", "Tunnel", "Strum", "Blocks", "Interrupt", "Arp", "Pattern", "Warp"] as const;
export const LETTERS = ["A", "B", "C", "D"] as const;
export const BANKS = ["Red", "Yellow", "Green", "Blue"] as const;
/** The selector's places: 44 effect presets, then 16 user presets. */
export const PLACES = EFFECTS.length * 4 + 16;
export const USER_SLOTS = 16;
/** Controls a user preset does not keep (the footswitch states). */
const NOT_KEPT = new Set(["bypass", "hold"]);
/** Each knob's second function under SHIFT (TIME's only with the looper on). */
export const SECOND: Readonly<Record<string, string>> = {
  repeats: "mod_depth",
  shape: "mod_rate",
  filter: "resonance",
  mix: "fx_volume",
  time: "loop_speed",
  space: "reverb_mode",
  loop_level: "fade_time",
};
/** MIDI CCs that turn a 0–1 knob (GL p.20). */
export const CC_KNOBS: Readonly<Record<number, string>> = {
  6: "activity",
  7: "shape",
  8: "filter",
  9: "mix",
  10: "time",
  11: "repeats",
  12: "space",
  13: "loop_level",
  14: "mod_rate",
  15: "resonance",
  16: "fx_volume",
  19: "mod_depth",
  21: "fade_time",
};
/** MIDI CCs that set a switch (64 and up: on, GL p.20). */
export const CC_SWITCHES: Readonly<Record<number, string>> = {
  22: "looper",
  23: "loop_reverse",
  24: "loop_pre",
  25: "loop_only",
  26: "loop_burst",
  27: "loop_quantize",
  48: "hold",
};
/** The effects in the program change chart's order (GL p.21): PC 1–44 four each, A–D. */
export const PC_EFFECTS = ["Arp", "Interrupt", "Blocks", "Glide", "Seq", "Mosaic", "Haze", "Tunnel", "Strum", "Pattern", "Warp"] as const;
const HOLD_MS = 450;
const LOOP_SEC = 60;
const LOOP_STATES = ["empty", "recording", "playing", "overdubbing", "stopped"];
const SUBDIVS = ["whole notes", "half notes", "quarter notes", "8th notes", "16th notes", "32nd notes"];

export interface CrumbUser {
  name: string;
  values: Record<string, number>;
  /** The loop in the sample library, if one was playing when it was saved. */
  loop: number | null;
  /** Unix ms. */
  time: number;
}
export interface CrumbState {
  user: (CrumbUser | null)[];
}

const isFinite = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);

/** Why a saved CRUMB face state is broken, or null. */
export function crumbStateProblem(s: unknown): string | null {
  if (typeof s !== "object" || s === null || Array.isArray(s)) return "its user presets are not an object";
  const { user } = s as Record<string, unknown>;
  if (!Array.isArray(user) || user.length !== USER_SLOTS) return `its user presets need ${USER_SLOTS} slots`;
  for (const [k, u] of user.entries()) {
    if (u === null) continue;
    if (typeof u !== "object" || Array.isArray(u)) return `user preset ${k + 1} is not an object`;
    const { name, values, loop, time } = u as Record<string, unknown>;
    if (typeof name !== "string" || name.length > 60) return `user preset ${k + 1} needs a name`;
    if (typeof values !== "object" || values === null || Array.isArray(values)) return `user preset ${k + 1} needs its values`;
    for (const v of Object.values(values)) if (!isFinite(v)) return `user preset ${k + 1} has a value that is not a number`;
    if (loop !== null && !(typeof loop === "number" && Number.isInteger(loop) && loop > 0)) return `user preset ${k + 1} has a broken loop id`;
    if (!isFinite(time)) return `user preset ${k + 1} needs a time`;
  }
  return null;
}

/** A user slot's name: "Red A". */
export const slotName = (k: number) => `${BANKS[k >> 2]} ${LETTERS[k & 3]}`;

export function crumbFace(host: FaceHost): Face {
  const { panel } = host;
  const root = panel.root;
  root.classList.add("pedal-face-crumb");
  const num = (id: string) => Number(panel.get(id));
  const on = (id: string) => num(id) > 0.5;
  const ctl = (id: string) => root.querySelector<HTMLElement>(`[data-control="${id}"]`);
  const section = (id: string) => root.querySelector<HTMLElement>(`.panel-section[data-section="${id}"]`);

  let st: CrumbState = { user: Array.from({ length: USER_SLOTS }, () => null) };
  /** The user preset the selector is on (null: an effect preset). */
  let userAt: number | null = null;
  let saving = false;
  let shiftLatched = false;
  let shiftHeld = false;
  let ind: readonly number[] = [];
  let msg = "";

  const el = <K extends keyof HTMLElementTagNameMap>(tag: K, cls: string, text = "") => {
    const e = document.createElement(tag);
    e.className = cls;
    if (text) e.textContent = text;
    return e;
  };
  const button = (cls: string, text: string, label: string) => {
    const b = el("button", cls, text);
    b.type = "button";
    b.setAttribute("aria-label", label);
    return b;
  };
  /** A button with a tap and a hold (pointer or Enter/Space): `down` at once, then `hold`
   * after HOLD_MS, or `tap` on an earlier release; `up` on every release. */
  const pressable = (b: HTMLElement, f: { down?: () => void; up?: () => void; tap?: () => void; hold?: () => void }) => {
    let timer: number | undefined;
    let held = false;
    let pressed = false;
    const start = () => {
      if (pressed) return;
      pressed = true;
      held = false;
      f.down?.();
      if (f.hold)
        timer = window.setTimeout(() => {
          held = true;
          f.hold!();
        }, HOLD_MS);
    };
    const end = () => {
      if (!pressed) return;
      pressed = false;
      window.clearTimeout(timer);
      if (!held) f.tap?.();
      f.up?.();
    };
    b.addEventListener("pointerdown", (e) => {
      if (e.pointerType === "mouse" && e.button !== 0) return;
      e.preventDefault();
      try {
        b.setPointerCapture(e.pointerId);
      } catch {
        // A synthetic pointer: no capture.
      }
      b.focus();
      start();
    });
    b.addEventListener("pointerup", end);
    b.addEventListener("pointercancel", end);
    b.addEventListener("keydown", (e) => {
      if ((e.key === "Enter" || e.key === " ") && !e.repeat) {
        e.preventDefault();
        start();
      }
    });
    b.addEventListener("keyup", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        end();
      }
    });
  };

  // ---- The top: the ring round the selector, and the side column. ----
  const top = el("div", "crumb-top");
  const ringBox = el("div", "crumb-ring");
  ringBox.setAttribute("role", "group");
  ringBox.setAttribute("aria-label", "Effects");
  const ringBtns = [...EFFECTS, "User"].map((name, k) => {
    const b = button("crumb-fx", name.toUpperCase(), name === "User" ? "User presets" : name);
    const a = ((k - 5.5) / 12) * 2 * Math.PI; // round from the top-left, as a clock
    b.style.setProperty("--x", (Math.sin(a) * 128).toFixed(1) + "px");
    b.style.setProperty("--y", (-Math.cos(a) * 100).toFixed(1) + "px");
    b.addEventListener("click", () => {
      if (k === EFFECTS.length) {
        go(userAt ?? EFFECTS.length * 4);
        return;
      }
      // The effect it is on: its next variation; another: its A.
      const cur = num("effect") === k && userAt === null;
      go(k * 4 + (cur ? (Math.round(num("variation")) + 1) % 4 : 0));
    });
    ringBox.append(b);
    return b;
  });
  const selector = button("crumb-selector", "", "Preset selector");
  selector.setAttribute("aria-description", "Arrow keys or the wheel turn it through the 44 effect presets and 16 user presets; press it to play the effect forwards or backwards");
  selector.innerHTML = `<span class="crumb-sel-cap" aria-hidden="true"></span>`;
  selector.addEventListener("click", () => host.set("reverse", !on("reverse")));
  selector.addEventListener("keydown", (e) => {
    const d = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[e.key];
    if (d === undefined) return;
    e.preventDefault();
    go(place() + d);
  });
  selector.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      e.stopPropagation();
      go(place() + (e.deltaY > 0 ? 1 : -1));
    },
    { passive: false },
  );
  const lights = el("div", "crumb-lights");
  lights.setAttribute("role", "group");
  lights.setAttribute("aria-label", "Variations");
  const lightBtns = LETTERS.map((L, v) => {
    const b = button("crumb-light", L, `Variation ${L}`);
    b.addEventListener("click", () => {
      if (userAt !== null) go(EFFECTS.length * 4 + (userAt & ~3) + v);
      else go(Math.round(num("effect")) * 4 + v);
    });
    lights.append(b);
    return b;
  });
  const dirLamp = el("span", "crumb-dir");
  dirLamp.setAttribute("aria-hidden", "true");
  ringBox.append(selector, lights, dirLamp);

  const side = el("div", "crumb-side");
  const lampBtn = (text: string, label: string) => {
    const w = el("div", "crumb-key");
    const l = el("span", "crumb-lamp");
    l.setAttribute("aria-hidden", "true");
    const b = button("crumb-btn", text, label);
    w.append(l, b);
    return { w, l, b };
  };
  const select = lampBtn("SELECT", "Select (tap: SUBDIV or TEMPO) / Shift (hold: the second functions)");
  const modes = el("div", "crumb-modes");
  const subdivL = el("span", "crumb-mode", "SUBDIV");
  const tempoL = el("span", "crumb-mode", "TEMPO");
  modes.append(subdivL, tempoL);
  pressable(select.b, {
    tap: () => {
      if (shiftLatched) {
        shiftLatched = false;
        drawShift();
      } else host.set("time_mode", !on("time_mode"));
    },
    hold: () => {
      shiftLatched = !shiftLatched;
      drawShift();
    },
  });
  const looperK = lampBtn("PHRASE LOOPER", "Phrase looper (hold: its options)");
  pressable(looperK.b, { tap: () => host.set("looper", !on("looper")), hold: () => toggleOptions() });
  const optBtn = button("crumb-small", "OPTIONS", "Looper options");
  optBtn.addEventListener("click", () => toggleOptions());
  const revK = lampBtn("REVERSE", "Loop reverse");
  revK.b.addEventListener("click", () => host.set("loop_reverse", !on("loop_reverse")));
  side.append(select.w, modes, looperK.w, optBtn, revK.w);
  const sync = ctl("sync");
  if (sync) side.append(sync);

  // The looper's options (GL p.15–17, p.23).
  const options = el("div", "crumb-options");
  options.setAttribute("role", "group");
  options.setAttribute("aria-label", "Looper options");
  options.hidden = true;
  const optChecks = (
    [
      ["loop_pre", "Pre-FX (the loop plays into the effect)"],
      ["loop_quantize", "Quantize (to the beat)"],
      ["loop_only", "Looper only (the effects muted)"],
      ["loop_burst", "Burst (records while held)"],
      ["loop_order", "Rec > dub > play"],
    ] as const
  ).map(([id, text]) => {
    const lab = el("label", "crumb-opt");
    const c = document.createElement("input");
    c.type = "checkbox";
    c.addEventListener("change", () => host.set(id, c.checked));
    lab.append(c, document.createTextNode(" " + text));
    options.append(lab);
    return { id, c };
  });
  const shapeLab = el("label", "crumb-opt");
  const shapeSel = document.createElement("select");
  for (const [k, t] of ["Fade in and out", "Fade in only", "Fade out only"].entries()) shapeSel.add(new Option(t, String(k)));
  shapeSel.addEventListener("change", () => host.set("loop_shape", Number(shapeSel.value)));
  shapeLab.append(document.createTextNode("Looper shape "), shapeSel);
  options.append(shapeLab);
  const toggleOptions = () => {
    options.hidden = !options.hidden;
    optBtn.setAttribute("aria-expanded", String(!options.hidden));
  };
  optBtn.setAttribute("aria-expanded", "false");

  top.append(ringBox, side);

  // ---- The display, and the user presets. ----
  const screen = el("div", "crumb-screen");
  screen.setAttribute("role", "group");
  screen.setAttribute("aria-label", "Crumb display");
  const lines = [0, 1, 2].map(() => {
    const d = el("div", "crumb-line");
    screen.append(d);
    return d;
  });
  const status = el("div", "crumb-line crumb-msg");
  status.setAttribute("role", "status");
  screen.append(status);

  const users = el("div", "crumb-users");
  users.setAttribute("role", "group");
  users.setAttribute("aria-label", "User presets");
  users.hidden = true;
  const userBtns = Array.from({ length: USER_SLOTS }, (_, k) => {
    const b = button(`crumb-user bank-${BANKS[k >> 2].toLowerCase()}`, LETTERS[k & 3], "");
    b.addEventListener("click", () => {
      if (saving) void save(k);
      else go(EFFECTS.length * 4 + k);
    });
    users.append(b);
    return b;
  });
  const saveBtn = button("crumb-small crumb-save", "SAVE", "Save: then pick a user preset slot");
  saveBtn.addEventListener("click", () => {
    saving = !saving;
    msg = saving ? "save: pick a slot (SAVE again cancels)" : "";
    draw();
  });
  users.append(saveBtn);

  // ---- The knobs: their second functions beside them, shown under SHIFT. ----
  for (const [pri, sec] of Object.entries(SECOND)) {
    const p = ctl(pri);
    const s = ctl(sec);
    if (!p || !s) continue;
    if (pri !== "time") p.classList.add("crumb-pri");
    s.classList.add("crumb-sec");
    p.after(s);
  }
  // The generated sections the face draws itself.
  for (const id of ["effect", "shift", "tempo", "looper"]) {
    const s = section(id);
    if (s) s.hidden = true;
  }
  section("knobs")?.before(top, options, screen, users);

  // ---- The footswitches: TAP / REC by BYPASS, HOLD / STOP after it. ----
  const foot = root.querySelector(".pedal-foot");
  const stomp = (label: string) => {
    const w = el("div", "ctl footswitch crumb-foot");
    const l = el("span", "pedal-lamp crumb-footlamp");
    l.setAttribute("aria-hidden", "true");
    const b = button("stomp", "", label);
    b.innerHTML = `<span class="stomp-cap" aria-hidden="true"></span><span class="ctl-label"></span>`;
    w.append(l, b);
    return { w, l, b, t: b.querySelector<HTMLElement>(".ctl-label")! };
  };
  const left = stomp("");
  const right = stomp("");
  foot?.prepend(left.w);
  foot?.append(right.w);
  pressable(left.b, {
    down: () => host.action(on("looper") ? "rec" : "tap"),
    up: () => {
      if (on("looper")) host.action("rec_up");
    },
    hold: () => {
      if (on("looper") && !on("loop_burst")) {
        host.action("undo");
        msg = "undo: back to the first phrase";
        draw();
      }
    },
  });
  pressable(right.b, {
    down: () => {
      if (on("looper")) host.action("stop");
      else host.set("hold", !on("hold"));
    },
    hold: () => {
      if (on("looper")) {
        host.action("erase");
        msg = "loop erased";
        draw();
      }
    },
  });

  // SHIFT held on the computer keyboard while the pointer is over CRUMB.
  let over = false;
  root.addEventListener("pointerenter", () => (over = true));
  root.addEventListener("pointerleave", () => {
    over = false;
    if (shiftHeld) {
      shiftHeld = false;
      drawShift();
    }
  });
  const onKey = (e: KeyboardEvent) => {
    if (e.key !== "Shift") return;
    const held = e.type === "keydown" && over;
    if (held !== shiftHeld) {
      shiftHeld = held;
      drawShift();
    }
  };
  window.addEventListener("keydown", onKey);
  window.addEventListener("keyup", onKey);

  // ---- Places and user presets. ----
  function place(): number {
    return userAt !== null ? EFFECTS.length * 4 + userAt : Math.round(num("effect")) * 4 + Math.round(num("variation"));
  }
  function go(p: number): void {
    p = ((p % PLACES) + PLACES) % PLACES;
    saving = false;
    if (p < EFFECTS.length * 4) {
      userAt = null;
      host.set("effect", p >> 2);
      host.set("variation", p & 3);
      msg = "";
    } else {
      userAt = p - EFFECTS.length * 4;
      void recall(userAt);
    }
    draw();
  }

  async function recall(k: number): Promise<void> {
    const u = st.user[k];
    if (!u) {
      msg = `${slotName(k)}: empty (SAVE, then this slot, keeps the sound here)`;
      draw();
      return;
    }
    for (const [id, v] of Object.entries(u.values)) if (ctl(id) && !NOT_KEPT.has(id)) host.set(id, v);
    msg = `${slotName(k)}: ${u.name}`;
    draw();
    if (u.loop !== null) await loadLoop(u.loop, k);
  }

  async function loadLoop(id: number, k: number): Promise<void> {
    const lib = host.library();
    const synth = host.synth();
    if (!lib || !synth) return;
    const s = await lib.get(id);
    if (!s) {
      msg = `${slotName(k)}: its loop (#${id}) is no longer in the library`;
      draw();
      return;
    }
    const rate = synth.node.context.sampleRate;
    const max = Math.floor(Math.min(LOOP_SEC, (60 * 48000) / rate) * rate);
    try {
      await synth.setSample(0, { l: resample(s.l, s.rate, rate, max), r: resample(s.r, s.rate, rate, max), rate });
      msg = `${slotName(k)}: ${st.user[k]?.name ?? ""} with its loop`;
    } catch (e) {
      msg = `${slotName(k)}: ${e instanceof Error ? e.message : String(e)}`;
    }
    draw();
  }

  async function save(k: number): Promise<void> {
    saving = false;
    const values: Record<string, number> = {};
    for (const [id, v] of panel.values()) if (!NOT_KEPT.has(id)) values[id] = Number(v);
    const name = `${EFFECTS[Math.round(values.effect ?? 0)]} ${LETTERS[Math.round(values.variation ?? 0)]}`;
    let loop: number | null = null;
    const synth = host.synth();
    const lib = host.library();
    const state = Math.round(ind[4] ?? 0);
    if (synth && lib && state >= 2) {
      // The overdubs mixed down first (GL p.18), then the loop into the library.
      // Actions reach the engine through the event ring, read each block; the sample is
      // read over the port: wait a few blocks so it is read after FLATTEN.
      host.action("flatten");
      await new Promise((r) => setTimeout(r, 60));
      const s = await synth.getSample(0);
      if (s.frames > 0) {
        const m = await lib.add({ name: `${host.name()} · ${slotName(k)} · ${hms(Date.now())}`, kind: "capture", source: host.name(), rate: s.rate, l: s.l, r: s.r });
        loop = m.id;
      }
    }
    st.user[k] = { name, values, loop, time: Date.now() };
    userAt = k;
    msg = `saved to ${slotName(k)}: ${name}${loop !== null ? ` with its loop (#${loop})` : ""}`;
    draw();
  }

  // ---- Drawing. ----
  function drawShift(): void {
    const shifted = shiftLatched || shiftHeld;
    root.classList.toggle("crumb-shifted", shifted);
    select.l.dataset.lit = String(shifted);
    ctl("time")?.classList.toggle("crumb-pri", on("looper"));
    ctl("loop_speed")?.classList.toggle("crumb-off", !on("looper"));
  }

  function draw(): void {
    const fx = Math.round(num("effect"));
    const v = Math.round(num("variation"));
    const looper = on("looper");
    for (const [k, b] of ringBtns.entries()) {
      const at = userAt !== null ? k === EFFECTS.length : k === fx;
      b.setAttribute("aria-pressed", String(at));
    }
    for (const [k, b] of lightBtns.entries()) {
      const at = userAt !== null ? (userAt & 3) === k : v === k;
      b.setAttribute("aria-pressed", String(at));
      if (userAt !== null) b.dataset.bank = BANKS[userAt >> 2].toLowerCase();
      else delete b.dataset.bank;
    }
    const where = userAt !== null ? `User ${slotName(userAt)}` : `${EFFECTS[fx]} ${LETTERS[v]}`;
    selector.setAttribute("aria-label", `Preset selector: ${where}${on("reverse") ? ", reverse" : ""}`);
    dirLamp.dataset.dir = on("reverse") ? "rev" : "fwd";
    users.hidden = userAt === null && !saving;
    saveBtn.setAttribute("aria-pressed", String(saving));
    users.classList.toggle("saving", saving);
    for (const [k, b] of userBtns.entries()) {
      const u = st.user[k];
      b.setAttribute("aria-label", `User preset ${slotName(k)} (${u ? u.name + (u.loop !== null ? ", with a loop" : "") : "empty"})`);
      b.dataset.full = String(!!u);
      b.setAttribute("aria-pressed", String(userAt === k));
    }
    const tempo = on("time_mode");
    subdivL.dataset.lit = String(!tempo);
    tempoL.dataset.lit = String(tempo);
    looperK.l.dataset.lit = String(looper);
    revK.l.dataset.lit = String(on("loop_reverse"));
    for (const { id, c } of optChecks) c.checked = on(id);
    shapeSel.value = String(Math.round(num("loop_shape")));

    // The footswitches' roles.
    left.t.textContent = looper ? "Rec/Play/Dub" : "Tap";
    left.b.setAttribute("aria-label", looper ? (on("loop_burst") ? "Rec (burst: while held)" : "Rec, play, dub (hold: undo the overdubs)") : "Tap tempo");
    right.t.textContent = looper ? "Stop/Erase" : "Hold";
    right.b.setAttribute("aria-label", looper ? "Stop (hold: erase the loop)" : `Hold (${on("hold") ? "on" : "off"})`);
    const ls = Math.round(ind[4] ?? 0);
    const beat = ind[1] ?? 0;
    left.l.dataset.state = looper ? ["off", "rec", "play", "dub", "off"][ls] : beat % 1 < 0.15 && ind.length ? "beat" : "off";
    right.l.dataset.state = looper ? (ls === 4 ? "stopped" : "off") : on("hold") ? "hold" : "off";

    lines[0].textContent = `${where.toUpperCase()}  ${on("reverse") ? "◀ REV" : "FWD ▶"}`;
    const bpm = ind.length ? Math.round(ind[0]) : null;
    const t = num("time");
    lines[1].textContent = `${bpm ?? "--"} BPM ${on("sync") ? "(desk)" : "(own)"} · ${tempo ? "TEMPO" : SUBDIVS[Math.round(t * 5)]}`;
    const speed = 2 ** (tempo ? num("loop_speed") : Math.round(num("loop_speed")));
    lines[2].textContent = looper
      ? `LOOP ${LOOP_STATES[ls] ?? "?"}${ls ? ` ${(ind[5] ?? 0).toFixed(1)} s` : ""} · ${speed.toFixed(speed < 1 ? 2 : 1)}×${on("loop_reverse") ? " rev" : ""}`
      : on("hold") || (ind[2] ?? 0) > 0.5
        ? "HOLD: the last bar, held"
        : "looper off";
    status.textContent = msg;
    drawShift();
  }

  draw();
  return {
    changed: (id) => {
      if (id === "effect" || id === "variation") userAt = null;
      draw();
    },
    indicators(v) {
      ind = v;
      draw();
    },
    midi(status, d1, d2) {
      if (status === 0xc0) {
        // PC 1–44 the effect presets, 45–60 the user presets (the program byte is PC − 1).
        if (d1 >= PLACES) return;
        const g = d1 >> 2;
        go(g < PC_EFFECTS.length ? EFFECTS.indexOf(PC_EFFECTS[g]) * 4 + (d1 & 3) : d1);
        return;
      }
      if (status !== 0xb0) return;
      const knob = CC_KNOBS[d1];
      if (knob) return host.set(knob, d2 / 127);
      const sw = CC_SWITCHES[d1];
      if (sw) return host.set(sw, d2 >= 64);
      const ls = Math.round(ind[4] ?? 0);
      const step = Math.min(5, d2);
      switch (d1) {
        case 5: // SUBDIV: ¼, ½, TAP, 2×, 4×, 8× the tempo
          host.set("time_mode", false);
          return host.set("time", step / 5);
        case 17:
          return host.set("loop_speed", -2 + (4 * d2) / 127);
        case 18: // the looper's speed in steps: ¼, ½, TAP, 2×, 4× (8× is 4×)
          return host.set("loop_speed", Math.min(2, step - 2));
        case 20: // REVERB TIME: the four reverbs in four ranges
          return host.set("reverb_mode", Math.min(3, d2 >> 5));
        case 28: // record a new phrase
          if (ls === 0) host.action("rec");
          return;
        case 29: // play: close a recording, leave an overdub, or start again after STOP
          if (ls === 1 || ls === 3 || ls === 4) host.action("rec");
          return;
        case 30: // overdub
          if (ls === 2) host.action("rec");
          return;
        case 31:
          return host.action("stop");
        case 34:
          return host.action("erase");
        case 35:
          return host.action("undo");
        case 45: // copy: SAVE armed, as the selector's hold
          saving = true;
          msg = "save: pick a slot (SAVE again cancels)";
          return draw();
        case 46: // save to the user preset the selector is on
          if (userAt !== null) void save(userAt);
          else {
            msg = "save: turn the selector to a user preset first";
            draw();
          }
          return;
        case 47:
          return host.set("reverse", !on("reverse"));
        case 93:
          return host.action("tap");
        case 102: // 0–63 bypassed, 64–127 engaged
          return host.set("bypass", d2 < 64);
      }
    },
    state: () => structuredClone(st),
    restore(s) {
      st = s !== undefined && crumbStateProblem(s) === null ? structuredClone(s as CrumbState) : { user: Array.from({ length: USER_SLOTS }, () => null) };
      userAt = null;
      draw();
    },
    dispose() {
      ind = [];
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("keyup", onKey);
    },
  };
}
