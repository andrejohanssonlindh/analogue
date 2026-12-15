// P11.1: the front panel, generated from the instrument's controls.json (its generated
// control table, registered with useInstrument).
// Sections in the controls.json order (the original's panel order); knobs are rotary
// knobs, switches latching buttons, the wheels vertical sliders, the pedal a momentary
// button and Retune a plain button. Styling is our own (panel.css).
//
// Interaction here is the basic set; P11.2 extends and tests it.

import { instrument, type ControlDef, type PanelLayout, type PedalDef, type SectionDef } from "../instrument";
import { formatValue } from "./format";
import "./panel.css";

export type Value = number | boolean;

export interface PanelOptions {
  onChange?: (id: string, value: Value) => void;
  onAction?: (id: string) => void;
  /** The controls to show; default the page's instrument. A page with several
   * instruments (the desk) passes each its own. */
  def?: PanelDef;
  /** Knob face: "arc" (a coloured arc follows the value) or "scale" (fixed white scale
   * marks round a dark skirted knob with a pointer line, D-075). Default "arc". "pedal"
   * (DK3.1): a desk pedal's enclosure in its colour (the def's `pedal`), with screws, a
   * name plate (the def's `name` and tagline), big knobs in a row and its footswitch
   * with a lamp at the foot. */
  look?: "arc" | "scale" | "pedal";
  /** Show each value under its control (default true); hidden values still show in the
   * readout bubble on hover, focus and drag. */
  values?: boolean;
  /** Readout override: return text for a control's value, or undefined for the default. */
  format?: (c: ControlDef, v: number) => string | undefined;
  /** When to draw the controls at the original's places (D-077; needs the table's
   * `layout`): a media query, default the desktop one; false never. Otherwise sections
   * flow in rows (and become swipe pages on phones). */
  place?: string | false;
}

/** What a panel draws: an instrument's tables (and, for the pedal look, its name and
 * enclosure). */
export type PanelDef = {
  sections: readonly SectionDef[];
  controls: readonly ControlDef[];
  layout?: PanelLayout;
  name?: string;
  pedal?: PedalDef;
};

/** Legend ink for an enclosure colour: dark on light paint, light on dark (WCAG
 * relative luminance). */
function inkFor(hex: string): "dark" | "light" {
  const ch = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  const lum = 0.2126 * ch[0] + 0.7152 * ch[1] + 0.0722 * ch[2];
  // Above about 0.18 dark ink has the better contrast.
  return lum > 0.18 ? "dark" : "light";
}

/** The desktop media query (the kit's phone layout is below it, P11.5). */
export const DESKTOP = "(min-width: 901px) and (min-height: 501px)";

/** Face sizes in mm for a placed panel (D-077): from the closest spacing of each kind,
 * so neighbours never touch; capped at a usual hardware size. */
function faceSizes(controls: readonly ControlDef[]): { knob: number; small: number; cap: number; lever: number } {
  const placed = controls.filter((c) => c.at);
  const near = (c: ControlDef) =>
    Math.min(...placed.filter((o) => o !== c).map((o) => Math.hypot(o.at![0] - c.at![0], o.at![1] - c.at![1])));
  const closest = (f: (c: ControlDef) => boolean) => Math.min(Infinity, ...placed.filter(f).map(near));
  const knob = Math.min(15, 0.72 * closest((c) => c.kind === "knob" && !c.lever && c.size !== "small"));
  const small = Math.min(knob * 0.72, 0.72 * closest((c) => c.kind === "knob" && !c.lever && c.size === "small"));
  const cap = Math.min(7.5, 0.6 * closest((c) => !c.lever && (c.kind === "button" || c.kind === "switch")));
  const lever = Math.min(7, 0.5 * closest((c) => !!c.lever));
  return { knob, small, cap, lever };
}

/** Room for a lever's middle legend, beside it on the right (mm): up to the nearest face
 * in its row, the line of the printed frame it sits in, or the face's edge (DK8.7). */
function midRoom(
  c: ControlDef,
  controls: readonly ControlDef[],
  frames: readonly (readonly number[])[],
  f: { knob: number; small: number; cap: number; lever: number },
  faceWidth: number,
): number {
  const [x, y] = c.at!;
  const half = (o: ControlDef) => (o.lever ? f.lever : o.kind === "knob" ? (o.size === "small" ? f.small : f.knob) : f.cap) / 2;
  let edge = faceWidth;
  for (const o of controls)
    if (o !== c && o.at && o.at[0] > x && Math.abs(o.at[1] - y) < half(o) + 3) edge = Math.min(edge, o.at[0] - half(o));
  for (const [fx, fy, fw, fh] of frames) if (x > fx && x < fx + fw && y > fy && y < fy + fh) edge = Math.min(edge, fx + fw);
  return edge - x - f.lever / 2 - 1;
}

/** How wide a control's legend may be (mm): the distance to the nearest control in its
 * row. A control straight above or below does not narrow it (DK8.7: a narrower legend
 * wraps to more lines and reaches down into the one below). */
function room(c: ControlDef, controls: readonly ControlDef[]): number {
  let d = Infinity;
  for (const o of controls) {
    if (o === c || !o.at) continue;
    const [dx, dy] = [Math.abs(o.at[0] - c.at![0]), Math.abs(o.at[1] - c.at![1])];
    if (dx < 4 && dy > 4) continue;
    d = Math.min(d, Math.hypot(dx, dy));
  }
  return Math.min(d, 24);
}

const SWEEP = 270; // knob travel, degrees
const DRAG_PX = 200; // vertical pixels for the full range
const TAP_MS = 350; // double-tap window
const TOUCH_TIP_MS = 1500; // how long the readout stays after a touch
const LONG_MS = 600; // a long press (second functions, J6)

interface Entry {
  def: ControlDef;
  el: HTMLElement;
  value: Value;
  render: () => void;
}

/** The page help line for the mouse latches (J15). */
export const LATCH_HELP =
  "With a mouse, Alt-click (Option-click) holds a button for the next button press, right-click holds it until clicked again; Esc lets go.";

export class Panel {
  readonly root: HTMLElement;
  /** Section strip (P11.5): jump buttons, shown in the mobile (swipe pages) layout. */
  readonly nav: HTMLElement;
  private readonly entries = new Map<string, Entry>();
  /** Second functions (`hold`) by their parameter id, with the button that owns each. */
  private readonly holds = new Map<string, { on: boolean; owner: string }>();
  /** Others told of each change the player makes (a sequencer recording knob moves). */
  private readonly listeners = new Set<(id: string, value: Value) => void>();
  /** Second functions (S3.8): the page's flags on, and for a button id, an alt target or
   * `flag:<name>`, the knobs to re-draw when it changes. */
  private readonly flags = new Set<string>();
  private readonly altDeps = new Map<string, string[]>();
  private readonly tip: Tip;
  /** Momentary buttons held by a mouse latch (J15): `once` until the next button press
   * ends, `hold` until clicked again. */
  private readonly latches = new Map<string, { mode: "once" | "hold"; unlatch: () => void }>();
  private unlatching = false;

  constructor(private readonly opts: PanelOptions = {}) {
    window.addEventListener("keydown", (ev) => {
      if (ev.key === "Escape") for (const l of [...this.latches.values()]) l.unlatch();
    });
    this.root = document.createElement("div");
    this.root.className = `panel look-${opts.look ?? "arc"}`;
    this.def = opts.def ?? instrument();
    const pedal = opts.look === "pedal" ? this.def.pedal : undefined;
    if (pedal) {
      // DK3.1: the enclosure, its screws and the name plate.
      this.root.style.setProperty("--body", pedal.color);
      this.root.classList.add(`ink-${inkFor(pedal.color)}`);
      for (const pos of ["tl", "tr", "bl", "br"]) {
        const s = document.createElement("span");
        s.className = `pedal-screw ${pos}`;
        s.setAttribute("aria-hidden", "true");
        this.root.append(s);
      }
      const plate = document.createElement("div");
      plate.className = "pedal-plate";
      const nm = document.createElement("span");
      nm.className = "pedal-name";
      nm.textContent = this.def.name ?? "";
      const tag = document.createElement("span");
      tag.className = "pedal-tagline";
      tag.textContent = pedal.tagline;
      plate.append(nm, tag);
      this.root.append(plate);
    }
    this.tip = new Tip((c) => `${c.label}: ${this.text(c, this.get(c.id) as number)}`);
    this.showValues(opts.values ?? true);
    this.nav = document.createElement("nav");
    this.nav.className = "panel-nav";
    this.nav.setAttribute("aria-label", "Panel sections");
    const tabs: HTMLButtonElement[] = [];
    const { sections: SECTIONS, controls: CONTROLS } = this.def;
    for (const s of SECTIONS) {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = s.label;
      b.dataset.target = s.id;
      b.addEventListener("click", () => {
        const sec = this.root.querySelector<HTMLElement>(`.panel-section[data-section="${s.id}"]`)!;
        this.root.scrollTo({ left: sec.offsetLeft - this.root.offsetLeft, behavior: "smooth" });
        mark(tabs.indexOf(b));
      });
      if (s.extended) b.hidden = true; // post-original, see showExtended (D-053)
      tabs.push(b);
    }
    this.nav.append(...tabs);
    const mark = (i: number) => {
      tabs.forEach((t, k) => (k === i ? t.setAttribute("aria-current", "true") : t.removeAttribute("aria-current")));
      tabs[i]?.scrollIntoView({ block: "nearest", inline: "nearest" });
    };
    mark(0);
    // Swipe pages: the page in view is the one at the scroll position.
    this.root.addEventListener(
      "scroll",
      () => {
        const w = this.root.clientWidth;
        if (w > 0 && this.root.scrollWidth > w + 1) mark(Math.round(this.root.scrollLeft / w));
      },
      { passive: true },
    );
    // Drawn at the original's places (D-077): one face, sized in mm; every control keeps
    // its section in the DOM (for the rows and swipe pages below the media query).
    const layout = this.def.layout;
    const placing = layout && opts.place !== false && CONTROLS.some((c) => c.at);
    const host = placing ? document.createElement("div") : this.root;
    if (placing) {
      host.className = "panel-face";
      const f = faceSizes(CONTROLS);
      const vars: Record<string, number> = {
        "--pw": layout.bay_x_mm,
        "--ph": layout.height_mm,
        "--knob": f.knob,
        "--knob-s": f.small,
        "--cap": f.cap,
        "--lever": f.lever,
      };
      for (const [k, v] of Object.entries(vars)) host.style.setProperty(k, String(Math.round(v * 100) / 100));
      for (const s of SECTIONS.filter((s) => s.frame)) {
        const fr = document.createElement("div");
        fr.className = "panel-frame";
        fr.setAttribute("aria-hidden", "true");
        fr.textContent = s.label;
        const [x, y, w, h] = s.frame!;
        fr.style.cssText = `--fx:${x};--fy:${y};--fw:${w};--fh:${h}`;
        host.append(fr);
      }
      this.root.append(host);
    }
    // Sections that name a panel row are grouped into one row each (in file order).
    const rows = new Map<number, HTMLElement>();
    const holder = (s: SectionDef): HTMLElement => {
      if (s.row === undefined) return host;
      let r = rows.get(s.row);
      if (!r) {
        r = document.createElement("div");
        r.className = "panel-row";
        r.dataset.row = String(s.row);
        rows.set(s.row, r);
        host.append(r);
      }
      return r;
    };
    const unplaced: [HTMLElement, ControlDef][] = [];
    const sizes = faceSizes(CONTROLS);
    const frames = SECTIONS.flatMap((s) => (s.frame ? [s.frame] : []));
    for (const s of SECTIONS) {
      const sec = document.createElement("section");
      sec.className = `panel-section sec-${s.id}`;
      sec.dataset.section = s.id;
      sec.setAttribute("aria-label", s.label);
      if (s.extended) {
        sec.hidden = true;
        sec.classList.add("extended");
      }
      const h = document.createElement("h2");
      h.textContent = s.label;
      const body = document.createElement("div");
      body.className = "panel-controls";
      sec.append(h, body);
      for (const c of CONTROLS.filter((c) => c.section === s.id)) {
        const el = this.build(c, s.label);
        if (placing && c.at) {
          el.style.setProperty("--x", String(c.at[0]));
          el.style.setProperty("--y", String(c.at[1]));
          el.style.setProperty("--room", String(Math.round(room(c, CONTROLS) * 10) / 10));
          if (c.lever?.labels.length === 3)
            el.style.setProperty("--mid-room", String(Math.round(midRoom(c, CONTROLS, frames, sizes, layout.bay_x_mm) * 10) / 10));
          // Drawn as the original prints it (capitals, the shorter legend).
          el.querySelector(".ctl-label")?.setAttribute("data-legend", c.legend ?? c.label);
        } else if (placing) unplaced.push([el, c]);
        body.append(el);
      }
      holder(s).append(sec);
    }
    if (pedal) {
      // The footswitches leave their sections for the foot of the enclosure.
      const foot = document.createElement("div");
      foot.className = "pedal-foot";
      foot.append(...this.root.querySelectorAll<HTMLElement>(".ctl.footswitch"));
      if (foot.childElementCount) this.root.append(foot);
    }
    if (placing) {
      // Controls the original's panel lacks (clone extras) are drawn in a strip under
      // the original's face, in a row; they stay in their sections (D-077). The strip
      // leaves room under its knobs for two-line legends (DK8.5).
      const STRIP = 22;
      unplaced.forEach(([el, c], i) => {
        el.classList.add("extra");
        el.style.setProperty("--x", String(10 + i * 18));
        el.style.setProperty("--y", String(layout.height_mm + 8.5));
        el.style.setProperty("--room", "17");
        el.querySelector(".ctl-label")?.setAttribute("data-legend", c.legend ?? c.label);
      });
      if (unplaced.length) host.style.setProperty("--strip", String(STRIP));
      const mq = window.matchMedia(opts.place || DESKTOP);
      const apply = () => this.root.classList.toggle("placed", mq.matches);
      mq.addEventListener("change", apply);
      apply();
    }
  }

  private readonly def: PanelDef;

  /** Show or hide the values under the controls. */
  showValues(on: boolean): void {
    this.root.classList.toggle("values-off", !on);
  }

  /** Readout text for a control's value (the page's override first). */
  private text(c: ControlDef, v: number): string {
    return this.opts.format?.(c, v) ?? formatValue(c, v, this.peek, this.def.controls);
  }

  /** Re-render every readout (after a change to the page's readout override). */
  refresh(): void {
    for (const e of this.entries.values()) e.render();
  }

  /** Show or hide the post-original sections (Settings → Extended features, D-053). */
  showExtended(on: boolean): void {
    for (const s of this.def.sections.filter((s) => s.extended)) {
      this.root.querySelector<HTMLElement>(`.panel-section[data-section="${s.id}"]`)!.hidden = !on;
      this.nav.querySelector<HTMLElement>(`button[data-target="${s.id}"]`)!.hidden = !on;
    }
  }

  /** A page flag for knobs' second functions (`alt` entries with `flag`, S3.8). */
  setFlag(name: string, on: boolean): void {
    if (this.flags.has(name) === on) return;
    if (on) this.flags.add(name);
    else this.flags.delete(name);
    this.redrawAlts(`flag:${name}`);
  }

  /** The control a knob sets now: its first `alt` whose buttons are all held and whose
   * flag is on, else itself. */
  private active(c: ControlDef): ControlDef {
    for (const a of c.alt ?? []) {
      const held = (a.held ?? []).every((id) => Number(this.entries.get(id)?.value ?? 0) >= 0.5);
      const flag = !a.flag || this.flags.has(a.flag);
      const t = this.entries.get(a.id);
      if (held && flag && t) return t.def;
    }
    return c;
  }

  private redrawAlts(key: string): void {
    for (const id of this.altDeps.get(key) ?? []) {
      const e = this.entries.get(id)!;
      e.render();
      this.tip.refresh(e.el, this.active(e.def));
    }
  }

  /** For readouts: another control's value, or false while it is not built yet. */
  private readonly peek = (id: string): Value => this.entries.get(id)?.value ?? false;

  get(id: string): Value {
    const e = this.entries.get(id);
    if (!e) throw new Error(`unknown control ${id}`);
    return e.value;
  }

  /** Tell `fn` of every change reported through onChange too; returns the undo. */
  listen(fn: (id: string, value: Value) => void): () => void {
    this.listeners.add(fn);
    return () => this.listeners.delete(fn);
  }

  private changed(id: string, value: Value): void {
    this.opts.onChange?.(id, value);
    for (const fn of this.listeners) fn(id, value);
  }

  /** Set a value (clamped); `notify` also reports it through onChange and to listeners. */
  set(id: string, value: Value, notify = false): void {
    const h = this.holds.get(id);
    if (h) {
      // A second function (J6): drawn on the button that owns it.
      if (Boolean(value) === h.on) return;
      h.on = Boolean(value);
      this.entries.get(h.owner)!.render();
      if (notify) this.changed(id, h.on);
      return;
    }
    const e = this.entries.get(id);
    if (!e) throw new Error(`unknown control ${id}`);
    if (typeof e.def.default === "number" && typeof value === "number") {
      value = Math.min(e.def.max!, Math.max(e.def.min!, value));
    }
    if (value === e.value) return;
    e.value = value;
    e.render();
    this.tip.refresh(e.el, e.def);
    this.redrawAlts(id);
    // A switch that re-maps a knob (Lo Freq) changes that knob's readout (P11.8a).
    const dep = e.def.effect && this.entries.get(e.def.effect.target);
    if (dep) {
      dep.render();
      this.tip.refresh(dep.el, dep.def);
    }
    if (notify) this.changed(id, value);
    // The end of another button's press lets go of an Alt-click latch (J15).
    const b = e.def.button;
    if (notify && b && !this.unlatching && !this.latches.has(id) && (b.mode !== "momentary" || !value)) this.endOnce();
  }

  /** Let go of the buttons an Alt-click holds (J15). */
  private endOnce(): void {
    for (const l of [...this.latches.values()]) if (l.mode === "once") l.unlatch();
  }

  /** Every settable control's current value (buttons excluded). */
  values(): Map<string, Value> {
    const m = new Map<string, Value>();
    for (const [id, e] of this.entries) if (e.def.kind !== "button" || e.def.button) m.set(id, e.value);
    return m;
  }

  private build(c: ControlDef, sectionLabel: string): HTMLElement {
    if (c.hidden) {
      // A patch value with no control on the face (DK4.1): set, read and saved like any
      // other, drawn by nothing.
      const el = document.createElement("span");
      el.hidden = true;
      this.register(c, el, () => {});
      return el;
    }
    switch (c.kind) {
      case "knob":
        return c.lever ? this.lever(c, sectionLabel) : this.knob(c, sectionLabel);
      case "wheel":
        return this.wheel(c, sectionLabel);
      case "switch":
      case "pedal":
        if (c.footswitch) return this.footswitch(c, sectionLabel);
        return c.lever ? this.lever(c, sectionLabel) : this.toggle(c, sectionLabel);
      case "button":
        return c.button ? this.paramButton(c, sectionLabel) : this.action(c, sectionLabel);
    }
  }

  private register(c: ControlDef, el: HTMLElement, render: () => void): Entry {
    el.dataset.control = c.id;
    const e: Entry = { def: c, el, value: c.default ?? 0, render };
    this.entries.set(c.id, e);
    for (const a of c.alt ?? []) {
      for (const key of [a.id, ...(a.held ?? []), ...(a.flag ? [`flag:${a.flag}`] : [])]) {
        const l = this.altDeps.get(key) ?? [];
        if (!l.includes(c.id)) l.push(c.id);
        this.altDeps.set(key, l);
      }
    }
    render();
    return e;
  }

  private continuous(el: HTMLElement, c: ControlDef, label: string, vertical: boolean, tapReset = true): void {
    el.tabIndex = 0;
    el.setAttribute("role", "slider");
    el.setAttribute("aria-label", `${label} ${c.label}`);
    el.setAttribute("aria-valuemin", String(c.min));
    el.setAttribute("aria-valuemax", String(c.max));
    if (vertical) el.setAttribute("aria-orientation", "vertical");
    // The control the gestures set: the knob's own, or a second function (S3.8).
    const t = () => this.active(c);
    const spanOf = () => t().max! - t().min!;
    const stepOf = () => spanOf() / (t().levels ? t().levels! - 1 : 100);
    const nudge = (d: number) => this.set(t().id, (this.get(t().id) as number) + d, true);
    const reset = () => this.set(t().id, t().default as number, true);

    // Keyboard: arrows one stored step, Shift+arrows and PageUp/PageDown ten, Home/End.
    el.addEventListener("keydown", (ev) => {
      const big = ev.shiftKey ? 10 : 1;
      const step = stepOf();
      if (ev.key === "ArrowUp" || ev.key === "ArrowRight") nudge(step * big);
      else if (ev.key === "ArrowDown" || ev.key === "ArrowLeft") nudge(-step * big);
      else if (ev.key === "PageUp") nudge(step * 10);
      else if (ev.key === "PageDown") nudge(-step * 10);
      else if (ev.key === "Home") this.set(t().id, t().min!, true);
      else if (ev.key === "End") this.set(t().id, t().max!, true);
      else return;
      ev.preventDefault();
    });
    // Mouse wheel: two stored steps per notch, one with Shift.
    el.addEventListener("wheel", (ev) => {
      ev.preventDefault();
      nudge(-Math.sign(ev.deltaY) * stepOf() * (ev.shiftKey ? 1 : 2));
    }, { passive: false });
    if (tapReset) el.addEventListener("dblclick", reset);

    // Drag: vertical, DRAG_PX for the full range. Fine (x0.1) with Shift or with two
    // fingers on the control; then only the first finger's movement counts. A second
    // tap within TAP_MS (little movement) restores the default.
    const pointers = new Map<number, number>(); // id -> last clientY
    let first = -1;
    let moved = 0;
    let lastTap = 0;
    el.addEventListener("pointerdown", (ev) => {
      try {
        el.setPointerCapture(ev.pointerId);
      } catch {
        // synthetic or already-released pointer: capture is a nicety
      }
      if (pointers.size === 0) {
        first = ev.pointerId;
        moved = 0;
        el.focus({ preventScroll: true });
      }
      pointers.set(ev.pointerId, ev.clientY);
      this.tip.show(el, t(), true);
      ev.preventDefault();
    });
    el.addEventListener("pointermove", (ev) => {
      const last = pointers.get(ev.pointerId);
      if (last === undefined) return;
      pointers.set(ev.pointerId, ev.clientY);
      if (ev.pointerId !== first) return;
      const dy = last - ev.clientY;
      moved += Math.abs(dy);
      const fine = ev.shiftKey || pointers.size >= 2 ? 0.1 : 1;
      nudge((dy / DRAG_PX) * spanOf() * fine);
      this.tip.show(el, t(), true);
    });
    const up = (ev: PointerEvent) => {
      if (!pointers.delete(ev.pointerId)) return;
      if (pointers.size > 0) {
        if (ev.pointerId === first) first = pointers.keys().next().value!;
        return;
      }
      const t = performance.now();
      if (tapReset && moved < 4 && ev.type === "pointerup") {
        if (t - lastTap < TAP_MS) {
          reset();
          lastTap = 0;
        } else lastTap = t;
      }
      // The pitch wheel springs back to its centre detent.
      if (c.detent !== undefined) this.set(c.id, c.detent, true);
      this.tip.release(el, ev.pointerType === "touch");
    };
    el.addEventListener("pointerup", up);
    el.addEventListener("pointercancel", up);
    el.addEventListener("pointerenter", (ev) => {
      if (ev.pointerType === "mouse") this.tip.show(el, t(), false);
    });
    el.addEventListener("pointerleave", () => this.tip.left(el));
    el.addEventListener("focus", () => this.tip.show(el, t(), false));
    el.addEventListener("blur", () => this.tip.blurred(el));
  }

  private knob(c: ControlDef, label: string): HTMLElement {
    const el = document.createElement("div");
    el.className = `ctl knob${c.size ? ` ${c.size}` : ""}`;
    el.innerHTML =
      this.opts.look === "scale"
        ? `<svg viewBox="0 0 48 48" aria-hidden="true">${scaleMarks(c)}
            <g class="knob-turn"><circle class="knob-skirt" cx="24" cy="24" r="16"/>
            <circle class="knob-cap" cx="24" cy="24" r="11"/>
            <line class="knob-line" x1="24" y1="21" x2="24" y2="9"/></g></svg>
          <span class="ctl-label"></span><span class="ctl-value"></span>`
        : `<svg viewBox="0 0 48 48" aria-hidden="true">
            <circle class="knob-body" cx="24" cy="24" r="15"/>
            <path class="knob-track"/><path class="knob-arc"/>
            <line class="knob-pointer" x1="24" y1="24" x2="24" y2="11"/></svg>
          <span class="ctl-label"></span><span class="ctl-value"></span>`;
    const name = el.querySelector(".ctl-label")!;
    name.textContent = c.label;
    const arc = el.querySelector(".knob-arc");
    el.querySelector(".knob-track")?.setAttribute("d", arcPath(0, 1));
    const pointer = el.querySelector(".knob-pointer, .knob-turn")!;
    const readout = el.querySelector(".ctl-value")!;
    this.continuous(el, c, label, false);
    this.register(c, el, () => {
      // A second function shows its own name, value and range (S3.8).
      const a = this.active(c);
      if (c.alt) {
        name.textContent = a.label;
        // A placed panel draws the printed legend: the second function's name instead.
        if (name.hasAttribute("data-legend")) name.setAttribute("data-legend", a === c ? (c.legend ?? c.label) : a.label);
        el.classList.toggle("alt", a !== c);
        if (a !== c) el.dataset.alt = a.id;
        else delete el.dataset.alt;
        el.setAttribute("aria-label", `${label} ${a.label}`);
        el.setAttribute("aria-valuemin", String(a.min));
        el.setAttribute("aria-valuemax", String(a.max));
      }
      const v = this.get(a.id) as number;
      const t = (v - a.min!) / (a.max! - a.min!);
      arc?.setAttribute("d", arcPath(a.min! < 0 ? 0.5 : 0, t));
      pointer.setAttribute("transform", `rotate(${-SWEEP / 2 + t * SWEEP} 24 24)`);
      el.setAttribute("aria-valuenow", String(v));
      const text = this.text(a, v);
      el.setAttribute("aria-valuetext", text);
      readout.textContent = text;
    });
    return el;
  }

  /** A toggle lever (D-075): a switch (aria-pressed button, a click flips it) or a
   * stepped knob of 2–3 positions (a slider: click above or below the bushing to move,
   * keys and drag as for knobs). Printed legends above and below, the middle one beside. */
  private lever(c: ControlDef, label: string): HTMLElement {
    const lv = c.lever!;
    const isSwitch = c.kind !== "knob";
    // The lever itself is the control (no text inside, so its name is its label); the
    // printed legends and the label sit round it in a wrapper.
    const wrap = document.createElement("div");
    wrap.className = "ctl lever";
    const el: HTMLElement = document.createElement(isSwitch ? "button" : "div");
    el.className = "lever-hit";
    const [top, mid, bottom] = lv.labels.length === 3 ? lv.labels : [lv.labels[0], "", lv.labels[1] ?? ""];
    el.innerHTML = `<svg viewBox="0 0 24 34" aria-hidden="true">
        <circle class="lever-nut" cx="12" cy="17" r="7"/><circle class="lever-bush" cx="12" cy="17" r="4.2"/>
        <line class="lever-bat" x1="12" y1="17" x2="12" y2="4"/><circle class="lever-tip" cx="12" cy="4" r="3"/></svg>`;
    wrap.innerHTML = `<span class="lever-legend lever-top"></span><span class="lever-body"></span>
      <span class="lever-legend lever-bottom"></span><span class="ctl-label"></span><span class="ctl-value"></span>`;
    const body = wrap.querySelector(".lever-body")!;
    const midEl = document.createElement("span");
    midEl.className = "lever-legend lever-mid";
    midEl.textContent = mid;
    body.append(el, midEl);
    wrap.querySelector(".lever-top")!.textContent = top;
    wrap.querySelector(".lever-bottom")!.textContent = bottom;
    wrap.querySelector(".ctl-label")!.textContent = c.label;
    const bat = el.querySelector(".lever-bat")!;
    const tip = el.querySelector(".lever-tip")!;
    const readout = wrap.querySelector(".ctl-value")!;
    // Position from the top: 0 (up), 1 (middle of three), last (down).
    const place = (fromTop: number, count: number) => {
      const y = count === 3 && fromTop === 1 ? 17 : fromTop === 0 ? 4 : 30;
      bat.setAttribute("y2", String(y));
      tip.setAttribute("cy", String(y));
      el.dataset.position = count === 3 && fromTop === 1 ? "middle" : fromTop === 0 ? "up" : "down";
    };
    if (isSwitch) {
      (el as HTMLButtonElement).type = "button";
      el.setAttribute("role", "button");
      el.setAttribute("aria-label", `${label} ${c.label}`);
      el.addEventListener("click", () => this.set(c.id, !this.get(c.id), true));
      this.register(c, el, () => {
        const on = this.get(c.id) === true;
        el.setAttribute("aria-pressed", String(on));
        place(on === (lv.top === "on") ? 0 : 1, 2);
        readout.textContent = on === (lv.top === "on") ? top : bottom;
      });
      return wrap;
    }
    const n = c.max! - c.min! + 1;
    const fromTop = (v: number) => (lv.top === "min" ? v - c.min! : c.max! - v);
    this.continuous(el, c, label, true, false); // a click moves a lever: no tap reset
    el.addEventListener("click", (ev) => {
      const r = el.getBoundingClientRect();
      const up = ev.clientY < r.top + r.height / 2;
      const v = this.get(c.id) as number;
      this.set(c.id, v + (up ? -1 : 1) * (lv.top === "min" ? 1 : -1), true);
    });
    this.register(c, el, () => {
      const v = this.get(c.id) as number;
      place(fromTop(Math.round(v)), n);
      el.setAttribute("aria-valuenow", String(v));
      const text = this.text(c, v);
      el.setAttribute("aria-valuetext", text);
      readout.textContent = text;
    });
    return wrap;
  }

  private wheel(c: ControlDef, label: string): HTMLElement {
    const el = document.createElement("div");
    el.className = "ctl wheel";
    el.innerHTML = `<div class="wheel-slot"><div class="wheel-thumb"></div></div>
      <span class="ctl-label"></span><span class="ctl-value"></span>`;
    el.querySelector(".ctl-label")!.textContent = c.label;
    const thumb = el.querySelector<HTMLElement>(".wheel-thumb")!;
    const readout = el.querySelector(".ctl-value")!;
    this.continuous(el, c, label, true);
    this.register(c, el, () => {
      const v = this.get(c.id) as number;
      const t = (v - c.min!) / (c.max! - c.min!);
      thumb.style.bottom = `${t * 100}%`;
      el.setAttribute("aria-valuenow", String(v));
      const text = this.text(c, v);
      el.setAttribute("aria-valuetext", text);
      readout.textContent = text;
    });
    return el;
  }

  private toggle(c: ControlDef, label: string): HTMLElement {
    const el = document.createElement("button");
    el.type = "button";
    const push = this.opts.look === "scale";
    el.className = `ctl toggle${c.kind === "pedal" ? " pedal" : ""}${push ? " push latch" : ""}`;
    el.setAttribute("role", "button");
    el.setAttribute("aria-label", `${label} ${c.label}`);
    // Desktop look (D-077): a round push cap with its light above and the label below.
    el.innerHTML = push
      ? `<span class="led" aria-hidden="true"></span><span class="push-cap" aria-hidden="true"></span><span class="ctl-label"></span>`
      : `<span class="led" aria-hidden="true"></span><span class="ctl-label"></span>`;
    el.querySelector(".ctl-label")!.textContent = c.label;
    if (c.kind === "pedal") {
      // Momentary: held while pressed.
      el.addEventListener("pointerdown", (ev) => {
        el.setPointerCapture(ev.pointerId);
        this.set(c.id, true, true);
      });
      const release = () => this.set(c.id, false, true);
      el.addEventListener("pointerup", release);
      el.addEventListener("pointercancel", release);
      el.addEventListener("keydown", (ev) => {
        if ((ev.key === " " || ev.key === "Enter") && !ev.repeat) this.set(c.id, true, true);
      });
      el.addEventListener("keyup", (ev) => {
        if (ev.key === " " || ev.key === "Enter") release();
      });
    } else {
      el.addEventListener("click", () => this.set(c.id, !this.get(c.id), true));
    }
    this.register(c, el, () => {
      el.setAttribute("aria-pressed", String(this.get(c.id)));
    });
    return el;
  }

  /** A pedal's footswitch (DK3.1): a round stomp button (a toggle) under its lamp. The
   * lamp is lit while the switch is off (a bypass: the pedal is in) or on. */
  private footswitch(c: ControlDef, label: string): HTMLElement {
    const wrap = document.createElement("div");
    wrap.className = "ctl footswitch";
    const lamp = document.createElement("span");
    lamp.className = "pedal-lamp";
    lamp.setAttribute("aria-hidden", "true");
    const el = document.createElement("button");
    el.type = "button";
    el.className = "stomp";
    el.setAttribute("aria-label", `${label} ${c.label}`);
    el.innerHTML = `<span class="stomp-cap" aria-hidden="true"></span><span class="ctl-label"></span>`;
    el.querySelector(".ctl-label")!.textContent = c.label;
    el.addEventListener("click", () => this.set(c.id, !this.get(c.id), true));
    wrap.append(lamp, el);
    this.register(c, el, () => {
      const on = this.get(c.id) === true;
      el.setAttribute("aria-pressed", String(on));
      lamp.dataset.lit = String(c.footswitch!.lamp === "when_off" ? !on : on);
    });
    return wrap;
  }

  /** A button that is a parameter (J6): momentary, cycling with a light row, or
   * tri-state; with `hold`, a long press (or Shift+Enter) toggles a second function. */
  private paramButton(c: ControlDef, label: string): HTMLElement {
    const mode = c.button!.mode;
    const el = document.createElement("button");
    el.type = "button";
    const push = this.opts.look === "scale";
    el.className = `ctl param-button ${mode}${push ? " push" : ""}`;
    const n = (c.max ?? 1) + 1;
    const lights =
      mode === "cycle"
        ? `<span class="led-row" aria-hidden="true">${'<span class="led"></span>'.repeat(n)}</span>`
        : mode === "tristate"
          ? '<span class="led" aria-hidden="true"></span>'
          : '<span class="led-space" aria-hidden="true"></span>';
    el.innerHTML = `${lights}${push ? '<span class="push-cap" aria-hidden="true"></span>' : ""}<span class="ctl-label"></span>`;
    el.querySelector(".ctl-label")!.textContent = c.label;
    if (c.hold) this.holds.set(c.hold.id, { on: false, owner: c.id });
    const v = () => Number(this.get(c.id));
    if (mode === "momentary") this.momentary(el, c);
    else {
      const long = c.hold
        ? () => this.set(c.hold!.id, !this.holds.get(c.hold!.id)!.on, true)
        : mode === "tristate"
          ? () => this.set(c.id, 2, true)
          : undefined;
      this.pressable(el, () => this.set(c.id, mode === "cycle" ? (v() + 1) % n : v() === 0 ? 1 : 0, true), long);
    }
    this.register(c, el, () => {
      const x = v();
      const h = c.hold && this.holds.get(c.hold.id);
      const second = c.hold ? `, ${c.hold.label} ${h?.on ? "on" : "off"}` : "";
      if (mode === "cycle") {
        el.querySelectorAll(".led-row .led").forEach((l, i) => l.classList.toggle("on", i === x));
        el.setAttribute("aria-label", `${label} ${c.label}, position ${x + 1} of ${n}${second}`);
      } else {
        el.setAttribute("aria-pressed", mode === "tristate" && x === 2 ? "mixed" : String(x >= 1));
        el.setAttribute("aria-label", `${label} ${c.label}${second}`);
        el.querySelector(".led")?.classList.toggle("blink", x === 2);
      }
      if (c.hold) el.dataset.hold = h?.on ? "on" : "off";
    });
    return el;
  }

  /** 1 while held: by any number of pointers, Space or Enter; blur lets go. With
   * `touch_latch`, a touch tap holds it until the next tap (two-button combinations on
   * one-finger screens). With a mouse (J15), Alt-click holds it until the next button
   * press ends, right-click until it is clicked again; Escape lets all go. */
  private momentary(el: HTMLElement, c: ControlDef): void {
    const pointers = new Set<number>();
    let key = false;
    let latched = false;
    const press = () => this.set(c.id, 1, true);
    const maybeRelease = () => {
      if (pointers.size === 0 && !key && !latched && !this.latches.has(c.id)) this.set(c.id, 0, true);
    };
    const unlatch = () => {
      if (!this.latches.delete(c.id)) return;
      delete el.dataset.latch;
      this.unlatching = true;
      try {
        maybeRelease();
      } finally {
        this.unlatching = false;
      }
    };
    const mouseLatch = (mode: "once" | "hold") => {
      if (this.latches.has(c.id)) return unlatch();
      this.latches.set(c.id, { mode, unlatch });
      el.dataset.latch = mode;
      press();
    };
    el.addEventListener("contextmenu", (ev) => ev.preventDefault());
    el.addEventListener("pointerdown", (ev) => {
      if (c.button!.touch_latch && ev.pointerType === "touch") {
        latched = !latched;
        if (latched) press();
        else maybeRelease();
        return;
      }
      if (ev.pointerType === "mouse" && ev.button === 2) return mouseLatch("hold");
      if (ev.pointerType === "mouse" && ev.button !== 0) return;
      if (ev.pointerType === "mouse" && ev.altKey) return mouseLatch("once");
      // A plain press of a held button: it lets go at the end of this press.
      if (this.latches.delete(c.id)) delete el.dataset.latch;
      try {
        el.setPointerCapture(ev.pointerId);
      } catch {
        // A synthetic pointer: no capture, the up still arrives here.
      }
      pointers.add(ev.pointerId);
      press();
    });
    const up = (ev: PointerEvent) => {
      if (pointers.delete(ev.pointerId)) maybeRelease();
    };
    el.addEventListener("pointerup", up);
    el.addEventListener("pointercancel", up);
    el.addEventListener("lostpointercapture", up);
    el.addEventListener("keydown", (ev) => {
      if (ev.key !== " " && ev.key !== "Enter") return;
      ev.preventDefault();
      if (ev.repeat || key) return;
      key = true;
      press();
    });
    el.addEventListener("keyup", (ev) => {
      if ((ev.key === " " || ev.key === "Enter") && key) {
        key = false;
        maybeRelease();
      }
    });
    el.addEventListener("blur", () => {
      key = false;
      pointers.clear();
      maybeRelease();
    });
  }

  /** A press: `short` on click (mouse, touch, Space, Enter); with `long`, holding for
   * LONG_MS or Shift+Enter runs `long` instead. */
  private pressable(el: HTMLElement, short: () => void, long?: () => void): void {
    let timer = 0;
    let fired = false;
    el.addEventListener("click", () => {
      if (fired) fired = false;
      else short();
    });
    if (!long) return;
    el.addEventListener("pointerdown", (ev) => {
      if (ev.pointerType === "mouse" && ev.button !== 0) return;
      fired = false;
      clearTimeout(timer);
      timer = window.setTimeout(() => {
        fired = true;
        long();
      }, LONG_MS);
    });
    const cancel = () => clearTimeout(timer);
    el.addEventListener("pointerup", cancel);
    el.addEventListener("pointercancel", cancel);
    el.addEventListener("pointerleave", cancel);
    el.addEventListener("contextmenu", (ev) => ev.preventDefault());
    el.addEventListener("keydown", (ev) => {
      fired = false;
      if (ev.key === "Enter" && ev.shiftKey) {
        ev.preventDefault();
        long();
      }
    });
  }

  private action(c: ControlDef, label: string): HTMLElement {
    const el = document.createElement("button");
    el.type = "button";
    el.className = this.opts.look === "scale" ? "ctl action push" : "ctl action";
    el.setAttribute("role", "button");
    el.setAttribute("aria-label", `${label} ${c.label}`);
    if (this.opts.look === "scale") {
      // As a latching push button, without the light (D-077).
      el.innerHTML = `<span class="led-space" aria-hidden="true"></span><span class="push-cap" aria-hidden="true"></span><span class="ctl-label"></span>`;
      el.querySelector(".ctl-label")!.textContent = c.label;
    } else el.textContent = c.label;
    el.addEventListener("click", () => {
      this.opts.onAction?.(c.id);
      this.endOnce();
    });
    this.register(c, el, () => {});
    return el;
  }
}

/** White scale marks round a "scale" knob (D-075): one per position of a stepped knob
 * (up to 12), else eleven (0–10); the end and centre marks longer. */
function scaleMarks(c: ControlDef): string {
  const n = c.levels && c.levels <= 12 ? c.levels : 11;
  let out = "";
  for (let i = 0; i < n; i++) {
    const t = n === 1 ? 0.5 : i / (n - 1);
    const a = ((-SWEEP / 2 + t * SWEEP - 90) * Math.PI) / 180;
    const major = i === 0 || i === n - 1 || (c.bipolar && 2 * i === n - 1);
    const [r0, r1] = major ? [18.5, 23.5] : [19.5, 22.5];
    out += `<line class="knob-mark${major ? " major" : ""}" x1="${(24 + r0 * Math.cos(a)).toFixed(2)}" y1="${(24 + r0 * Math.sin(a)).toFixed(2)}" x2="${(24 + r1 * Math.cos(a)).toFixed(2)}" y2="${(24 + r1 * Math.sin(a)).toFixed(2)}"/>`;
  }
  return out;
}

/** SVG arc on the knob's 270° travel, from fraction a to b (0 = fully left). */
function arcPath(a: number, b: number): string {
  const [lo, hi] = a <= b ? [a, b] : [b, a];
  const r = 19;
  const ang = (t: number) => ((-SWEEP / 2 + t * SWEEP - 90) * Math.PI) / 180;
  const p = (t: number) => `${(24 + r * Math.cos(ang(t))).toFixed(2)} ${(24 + r * Math.sin(ang(t))).toFixed(2)}`;
  if (hi - lo < 1e-4) return `M ${p(lo)}`;
  return `M ${p(lo)} A ${r} ${r} 0 ${(hi - lo) * SWEEP > 180 ? 1 : 0} 1 ${p(hi)}`;
}

/** The value readout bubble (P11.2): label and value in physical units, shown on hover,
 * focus, drag and touch. One per panel. It lives on the page's body while shown, so a
 * zoomed (transformed) panel neither moves nor shrinks it (DK8.13). */
class Tip {
  private readonly el: HTMLElement;
  private owner?: HTMLElement;
  private held = false;
  private timer = 0;

  constructor(private readonly line: (c: ControlDef) => string) {
    this.el = document.createElement("div");
    this.el.className = "ctl-tip";
    this.el.hidden = true;
    this.el.setAttribute("aria-hidden", "true"); // the slider announces its own value
  }

  show(owner: HTMLElement, c: ControlDef, held: boolean): void {
    clearTimeout(this.timer);
    this.owner = owner;
    this.held = this.held || held;
    this.el.textContent = this.line(c);
    // Fixed to the viewport: never clipped by the scrolling panel (P11.5).
    const r = owner.getBoundingClientRect();
    this.el.style.left = `${r.left + r.width / 2}px`;
    this.el.style.top = `${r.top}px`;
    if (!this.el.isConnected) owner.ownerDocument.body.append(this.el);
    this.el.hidden = false;
  }

  refresh(owner: HTMLElement, c: ControlDef): void {
    if (this.owner === owner && !this.el.hidden) this.el.textContent = this.line(c);
  }

  /** End of a press: hide (after a pause for touch, so the value can be read). */
  release(owner: HTMLElement, touch: boolean): void {
    this.held = false;
    if (this.owner !== owner) return;
    if (touch) this.timer = window.setTimeout(() => this.hide(), TOUCH_TIP_MS);
    else if (!owner.matches(":hover")) this.hide();
  }

  /** Pointer left: keep while pressed or focused. */
  left(owner: HTMLElement): void {
    if (this.owner === owner && !this.held && document.activeElement !== owner) this.hide();
  }

  /** Focus lost: keep while pressed or hovered. */
  blurred(owner: HTMLElement): void {
    if (this.owner === owner && !this.held && !owner.matches(":hover")) this.hide();
  }

  private hide(): void {
    this.el.hidden = true;
    this.el.remove();
    this.owner = undefined;
  }
}
