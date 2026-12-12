// J7: rows of lights driven by an engine indicator (kit::Instrument::INDICATORS).
// A row reads one indicator value and shows it in one of three codes:
// - "index": the light at the value is on (a step position); negative, NaN or past the
//   end: none.
// - "span": head = low byte, length = next byte: the first `length` lights are "in"
//   (dim), the head is on (a pattern's length and its current step).
// - "bits": 3 bits a light from light 0 in the lowest bits: colour 0-3 (off, c1, c2, c3)
//   and a blink bit (8 lights fit an indicator's exact f32 integers).
// Colours are CSS variables (--led-off, --led-on, --led-in, --led-c1..3). Each light
// announces its state; with `onClick` the lights are toggle buttons. With `at`, each light
// sits at a place in mm on a panel drawn to scale (D-077), above that control's face.

import "./leds.css";

export type LedMode = "index" | "span" | "bits";

export interface LedOptions {
  count: number;
  mode: LedMode;
  /** Accessible name of light i (default "Light i+1"). */
  label?: (i: number) => string;
  /** Names of colours 1-3 in announcements (default red, green, amber). */
  colours?: readonly [string, string, string];
  /** Extra class on every light, and on the row (an instrument's own styling and tests). */
  lightClass?: string;
  rowClass?: string;
  /** Dataset key holding each light's index (default "index"). */
  indexKey?: string;
  /** Place of light i on a placed panel: [x, y] in mm, the centre of the control it sits over. */
  at?: (i: number) => [number, number] | undefined;
  /** Lights become buttons; called with the light clicked. */
  onClick?: (i: number) => void;
  /** The row is described elsewhere (a live readout): hide it from assistive tech. */
  hidden?: boolean;
}

const BITS = 3;

/** The states a value gives, in the row's code: "off", "on", "in", "c1".."c3", each
 * colour state optionally followed by " blink". Exported for tests. */
export function decode(mode: LedMode, count: number, v: number): string[] {
  const out = new Array<string>(count).fill("off");
  if (!Number.isFinite(v)) return out;
  const x = Math.round(v);
  if (mode === "index") {
    if (x >= 0 && x < count) out[x] = "on";
  } else if (mode === "span") {
    if (x < 0) return out;
    const head = x & 0xff;
    const len = (x >> 8) & 0xff;
    for (let i = 0; i < Math.min(len, count); i++) out[i] = "in";
    if (x >= 0 && head < count) out[head] = "on";
  } else {
    for (let i = 0; i < count; i++) {
      const b = (x >> (i * BITS)) & 7;
      const colour = b & 3;
      out[i] = `${colour ? `c${colour}` : "off"}${b & 4 ? " blink" : ""}`;
    }
  }
  return out;
}

export class LedRow {
  readonly root: HTMLElement;
  readonly lights: HTMLElement[] = [];
  private current: string[];

  constructor(private readonly o: LedOptions) {
    this.root = document.createElement("div");
    this.root.className = `kit-leds${o.rowClass ? ` ${o.rowClass}` : ""}`;
    if (o.hidden) this.root.setAttribute("aria-hidden", "true");
    else if (!o.onClick) this.root.setAttribute("role", "group");
    for (let i = 0; i < o.count; i++) {
      const l = document.createElement(o.onClick ? "button" : "span");
      l.className = `kit-led${o.lightClass ? ` ${o.lightClass}` : ""}`;
      l.dataset[o.indexKey ?? "index"] = String(i);
      if (o.onClick) {
        (l as HTMLButtonElement).type = "button";
        l.addEventListener("click", () => o.onClick!(i));
      } else if (!o.hidden) l.setAttribute("role", "img");
      const at = o.at?.(i);
      if (at) {
        l.classList.add("kit-led-placed");
        l.style.setProperty("--x", String(at[0]));
        l.style.setProperty("--y", String(at[1]));
      }
      this.lights.push(l);
    }
    this.root.append(...this.lights);
    this.current = new Array<string>(o.count).fill("");
    this.show(NaN);
  }

  /** Show an indicator value. */
  show(v: number): void {
    const next = decode(this.o.mode, this.o.count, v);
    next.forEach((s, i) => {
      if (s === this.current[i]) return;
      this.current[i] = s;
      const l = this.lights[i];
      const [state, blink] = s.split(" ");
      l.classList.remove("on", "in", "c1", "c2", "c3", "blink");
      if (state !== "off") l.classList.add(state);
      if (blink) l.classList.add("blink");
      if (this.o.hidden) return;
      const name = this.o.label?.(i) ?? `Light ${i + 1}`;
      const said = state.startsWith("c") ? (this.o.colours ?? ["red", "green", "amber"])[Number(state[1]) - 1] : state;
      l.setAttribute("aria-label", `${name}: ${said}${blink ? ", blinking" : ""}`);
      if (this.o.onClick) l.setAttribute("aria-pressed", String(state !== "off"));
    });
  }

  /** The lights' states now (for tests). */
  states(): string[] {
    return [...this.current];
  }
}
