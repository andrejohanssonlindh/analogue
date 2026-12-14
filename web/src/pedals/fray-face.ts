// FRAY's face (DK4.1), after FXboard's (refs/fxboard ui/src/faces/fray.ts): the generic
// pedal look with its section titles shown, two lamps by CHANCE (the LFO, and what gets
// in: new sound green, old sound amber), and a display under it: what got in, the delay
// time heard and the clocks GLITCH chose, what GLITCH and DISSOLVE are set to, and the
// seed with DICE and UNDO.
//
// SEED and the seed before the last DICE (PREV) are hidden patch controls, saved with the
// desk like any control (D-163). DICE sets PREV to the seed and the seed to the next one
// from a fixed hash of it (so a run of DICE is the same every time); UNDO swaps them.
import "./fray-face.css";
import type { Face, FaceHost } from "./index";

/** The next seed after `s` for DICE: 24 bits (exact in a float), never `s` itself. */
export function nextSeed(s: number): number {
  let z = (Math.round(s) + 0x9e3779b9) >>> 0;
  z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0;
  z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0;
  z = (z ^ (z >>> 16)) & 0xffffff;
  return z === Math.round(s) ? (z + 1) & 0xffffff : z;
}

/** What DISSOLVE is doing at this knob position (as crates/pedals/src/fray does). */
export function dissolveText(v: number): string {
  if (v < 0.48) return `lo-fi ${Math.round(((0.48 - v) / 0.48) * 100)} %`;
  if (v > 0.52) return `reverse ×${2 ** Math.min(3, Math.floor(((v - 0.52) / 0.48) * 4))}`;
  return "clean";
}

/** What GLITCH is set to (as crates/pedals/src/fray does). */
export function glitchText(v: number): string {
  if (v >= 0.45 && v <= 0.55) return "normal clocks";
  if (v > 0.55) return `random jumps ${Math.round(((v - 0.55) / 0.45) * 100)} %`;
  return ["LFO ½ · delay ½", "delay clock ½", "LFO ½", "delay clock ×2", "LFO ×2"][Math.min(4, Math.floor(v / 0.09))];
}

const mult = (v: number) => (v < 0.75 ? "×½" : v > 1.5 ? "×2" : "×1");
const REPEATS = ["off", "1 bar", "2 bars", "4 bars"];

export function frayFace(host: FaceHost): Face {
  const { panel } = host;
  const root = panel.root;
  root.classList.add("pedal-face-fray");
  const num = (id: string) => Number(panel.get(id));

  // Lamps by CHANCE.
  const lamp = (cls: string, label: string) => {
    const w = document.createElement("span");
    w.className = "fray-lamp-box";
    const l = document.createElement("span");
    l.className = `fray-lamp ${cls}`;
    l.setAttribute("aria-hidden", "true");
    const t = document.createElement("span");
    t.textContent = label;
    w.append(l, t);
    return { w, l };
  };
  const lfo = lamp("lfo", "LFO");
  const inp = lamp("in", "IN");
  const lamps = document.createElement("div");
  lamps.className = "fray-lamps";
  lamps.append(lfo.w, inp.w);
  const chance = root.querySelector<HTMLElement>('.panel-section[data-section="chance"]');
  chance?.querySelector(".panel-controls")?.append(lamps);

  // The display, with DICE and UNDO.
  const display = document.createElement("div");
  display.className = "fray-display";
  const screen = document.createElement("div");
  screen.className = "fray-screen";
  screen.setAttribute("role", "group");
  screen.setAttribute("aria-label", "Fray display");
  const lines = [0, 1, 2, 3].map(() => {
    const d = document.createElement("div");
    d.className = "fray-line";
    screen.append(d);
    return d;
  });
  const btn = (text: string, label: string, f: () => void) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "fray-btn";
    b.textContent = text;
    b.setAttribute("aria-label", label);
    b.addEventListener("click", f);
    return b;
  };
  const dice = btn("DICE", "Dice: a new seed (new moments)", () => {
    const s = num("seed");
    host.set("prev", s);
    host.set("seed", nextSeed(s));
  });
  const undo = btn("UNDO", "Undo: back to the seed before the last dice", () => {
    const [s, p] = [num("seed"), num("prev")];
    host.set("prev", s);
    host.set("seed", p);
  });
  const nav = document.createElement("div");
  nav.className = "fray-nav";
  nav.append(dice, undo);
  display.append(screen, nav);
  chance?.after(display);

  let ind: readonly number[] = [];
  const draw = () => {
    const gate = Math.round(ind[1] ?? 0);
    const env = Math.round(num("shape")) === 6;
    lines[0].textContent = env
      ? `ENV ${gate & 1 ? "● letting the input in" : "○ waiting for a loud note"}`
      : `${gate & 1 ? "● NEW" : "○ new"}  ${gate & 2 ? "● OLD" : "○ old"}  ${num("chance") > 0.5 ? "input always in" : "chance moments"}`;
    lines[1].textContent = ind.length
      ? `delay ${(ind[7] ?? 0).toFixed(2)} s  clock ${mult(ind[3] ?? 1)}  LFO ${mult(ind[2] ?? 1)}`
      : "delay: start audio to see it";
    lines[2].textContent = `GLITCH ${glitchText(num("glitch"))} · DISSOLVE ${dissolveText(num("dissolve"))}`;
    const rep = REPEATS[Math.round(num("repeat"))] ?? "off";
    lines[3].textContent = `seed ${String(Math.round(num("seed"))).padStart(8, "0")}  ${rep === "off" ? "dice keep rolling" : `repeats every ${rep}`}`;
    lfo.l.style.opacity = String(0.2 + 0.8 * (ind[0] ?? 0));
    inp.l.dataset.state = gate & 1 ? "new" : gate & 2 ? "old" : "off";
  };
  draw();
  return {
    changed: () => draw(),
    indicators(v) {
      ind = v;
      draw();
    },
    dispose() {
      ind = [];
    },
  };
}
