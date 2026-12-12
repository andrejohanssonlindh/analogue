// P11.1: the front panel, generated from the instrument's controls.json (its generated
// control table, registered with useInstrument).
// Sections in the controls.json order (the original's panel order); knobs are rotary
// knobs, switches latching buttons, the wheels vertical sliders, the pedal a momentary
// button and Retune a plain button. Styling is our own (panel.css).
//
// Interaction here is the basic set; P11.2 extends and tests it.

import { instrument, type ControlDef } from "../instrument";
import { formatValue } from "./format";
import "./panel.css";

export type Value = number | boolean;

export interface PanelOptions {
  onChange?: (id: string, value: Value) => void;
  onAction?: (id: string) => void;
}

const SWEEP = 270; // knob travel, degrees
const DRAG_PX = 200; // vertical pixels for the full range
const TAP_MS = 350; // double-tap window
const TOUCH_TIP_MS = 1500; // how long the readout stays after a touch

interface Entry {
  def: ControlDef;
  el: HTMLElement;
  value: Value;
  render: () => void;
}

export class Panel {
  readonly root: HTMLElement;
  /** Section strip (P11.5): jump buttons, shown in the mobile (swipe pages) layout. */
  readonly nav: HTMLElement;
  private readonly entries = new Map<string, Entry>();
  private readonly tip: Tip;

  constructor(private readonly opts: PanelOptions = {}) {
    this.root = document.createElement("div");
    this.root.className = "panel";
    this.tip = new Tip(this.root, (id) => this.get(id));
    this.nav = document.createElement("nav");
    this.nav.className = "panel-nav";
    this.nav.setAttribute("aria-label", "Panel sections");
    const tabs: HTMLButtonElement[] = [];
    const { sections: SECTIONS, controls: CONTROLS } = instrument();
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
      for (const c of CONTROLS.filter((c) => c.section === s.id)) body.append(this.build(c, s.label));
      this.root.append(sec);
    }
  }

  /** Show or hide the post-original sections (Settings → Extended features, D-053). */
  showExtended(on: boolean): void {
    for (const s of instrument().sections.filter((s) => s.extended)) {
      this.root.querySelector<HTMLElement>(`.panel-section[data-section="${s.id}"]`)!.hidden = !on;
      this.nav.querySelector<HTMLElement>(`button[data-target="${s.id}"]`)!.hidden = !on;
    }
  }

  /** For readouts: another control's value, or false while it is not built yet. */
  private readonly peek = (id: string): Value => this.entries.get(id)?.value ?? false;

  get(id: string): Value {
    const e = this.entries.get(id);
    if (!e) throw new Error(`unknown control ${id}`);
    return e.value;
  }

  /** Set a value (clamped); `notify` also reports it through onChange. */
  set(id: string, value: Value, notify = false): void {
    const e = this.entries.get(id);
    if (!e) throw new Error(`unknown control ${id}`);
    if (typeof e.def.default === "number" && typeof value === "number") {
      value = Math.min(e.def.max!, Math.max(e.def.min!, value));
    }
    if (value === e.value) return;
    e.value = value;
    e.render();
    this.tip.refresh(e.el, e.def);
    // A switch that re-maps a knob (Lo Freq) changes that knob's readout (P11.8a).
    const dep = e.def.effect && this.entries.get(e.def.effect.target);
    if (dep) {
      dep.render();
      this.tip.refresh(dep.el, dep.def);
    }
    if (notify) this.opts.onChange?.(id, value);
  }

  /** Every settable control's current value (buttons excluded). */
  values(): Map<string, Value> {
    const m = new Map<string, Value>();
    for (const [id, e] of this.entries) if (e.def.kind !== "button") m.set(id, e.value);
    return m;
  }

  private build(c: ControlDef, sectionLabel: string): HTMLElement {
    switch (c.kind) {
      case "knob":
        return this.knob(c, sectionLabel);
      case "wheel":
        return this.wheel(c, sectionLabel);
      case "switch":
      case "pedal":
        return this.toggle(c, sectionLabel);
      case "button":
        return this.action(c, sectionLabel);
    }
  }

  private register(c: ControlDef, el: HTMLElement, render: () => void): Entry {
    el.dataset.control = c.id;
    const e: Entry = { def: c, el, value: c.default ?? 0, render };
    this.entries.set(c.id, e);
    render();
    return e;
  }

  private continuous(el: HTMLElement, c: ControlDef, label: string, vertical: boolean): void {
    el.tabIndex = 0;
    el.setAttribute("role", "slider");
    el.setAttribute("aria-label", `${label} ${c.label}`);
    el.setAttribute("aria-valuemin", String(c.min));
    el.setAttribute("aria-valuemax", String(c.max));
    if (vertical) el.setAttribute("aria-orientation", "vertical");
    const span = c.max! - c.min!;
    const step = span / (c.levels ? c.levels - 1 : 100);
    const nudge = (d: number) => this.set(c.id, (this.get(c.id) as number) + d, true);
    const reset = () => this.set(c.id, c.default as number, true);

    // Keyboard: arrows one stored step, Shift+arrows and PageUp/PageDown ten, Home/End.
    el.addEventListener("keydown", (ev) => {
      const big = ev.shiftKey ? 10 : 1;
      if (ev.key === "ArrowUp" || ev.key === "ArrowRight") nudge(step * big);
      else if (ev.key === "ArrowDown" || ev.key === "ArrowLeft") nudge(-step * big);
      else if (ev.key === "PageUp") nudge(step * 10);
      else if (ev.key === "PageDown") nudge(-step * 10);
      else if (ev.key === "Home") this.set(c.id, c.min!, true);
      else if (ev.key === "End") this.set(c.id, c.max!, true);
      else return;
      ev.preventDefault();
    });
    // Mouse wheel: two stored steps per notch, one with Shift.
    el.addEventListener("wheel", (ev) => {
      ev.preventDefault();
      nudge(-Math.sign(ev.deltaY) * step * (ev.shiftKey ? 1 : 2));
    }, { passive: false });
    el.addEventListener("dblclick", reset);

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
      this.tip.show(el, c, true);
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
      nudge((dy / DRAG_PX) * span * fine);
      this.tip.show(el, c, true);
    });
    const up = (ev: PointerEvent) => {
      if (!pointers.delete(ev.pointerId)) return;
      if (pointers.size > 0) {
        if (ev.pointerId === first) first = pointers.keys().next().value!;
        return;
      }
      const t = performance.now();
      if (moved < 4 && ev.type === "pointerup") {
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
      if (ev.pointerType === "mouse") this.tip.show(el, c, false);
    });
    el.addEventListener("pointerleave", () => this.tip.left(el));
    el.addEventListener("focus", () => this.tip.show(el, c, false));
    el.addEventListener("blur", () => this.tip.blurred(el));
  }

  private knob(c: ControlDef, label: string): HTMLElement {
    const el = document.createElement("div");
    el.className = "ctl knob";
    el.innerHTML = `
      <svg viewBox="0 0 48 48" aria-hidden="true">
        <circle class="knob-body" cx="24" cy="24" r="15"/>
        <path class="knob-track"/><path class="knob-arc"/>
        <line class="knob-pointer" x1="24" y1="24" x2="24" y2="11"/>
      </svg>
      <span class="ctl-label"></span><span class="ctl-value"></span>`;
    el.querySelector(".ctl-label")!.textContent = c.label;
    const [track, arc] = [el.querySelector(".knob-track")!, el.querySelector(".knob-arc")!];
    const pointer = el.querySelector<SVGLineElement>(".knob-pointer")!;
    const readout = el.querySelector(".ctl-value")!;
    track.setAttribute("d", arcPath(0, 1));
    this.continuous(el, c, label, false);
    this.register(c, el, () => {
      const v = this.get(c.id) as number;
      const t = (v - c.min!) / (c.max! - c.min!);
      arc.setAttribute("d", arcPath(c.min! < 0 ? 0.5 : 0, t));
      pointer.setAttribute("transform", `rotate(${-SWEEP / 2 + t * SWEEP} 24 24)`);
      el.setAttribute("aria-valuenow", String(v));
      const text = formatValue(c, v, this.peek);
      el.setAttribute("aria-valuetext", text);
      readout.textContent = text;
    });
    return el;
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
      const text = formatValue(c, v, this.peek);
      el.setAttribute("aria-valuetext", text);
      readout.textContent = text;
    });
    return el;
  }

  private toggle(c: ControlDef, label: string): HTMLElement {
    const el = document.createElement("button");
    el.type = "button";
    el.className = `ctl toggle${c.kind === "pedal" ? " pedal" : ""}`;
    el.setAttribute("role", "button");
    el.setAttribute("aria-label", `${label} ${c.label}`);
    el.innerHTML = `<span class="led" aria-hidden="true"></span><span class="ctl-label"></span>`;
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

  private action(c: ControlDef, label: string): HTMLElement {
    const el = document.createElement("button");
    el.type = "button";
    el.className = "ctl action";
    el.setAttribute("role", "button");
    el.setAttribute("aria-label", `${label} ${c.label}`);
    el.textContent = c.label;
    el.addEventListener("click", () => this.opts.onAction?.(c.id));
    this.register(c, el, () => {});
    return el;
  }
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
 * focus, drag and touch. One per panel. */
class Tip {
  private readonly el: HTMLElement;
  private owner?: HTMLElement;
  private held = false;
  private timer = 0;

  constructor(root: HTMLElement, private readonly value: (id: string) => number | boolean) {
    this.el = document.createElement("div");
    this.el.className = "ctl-tip";
    this.el.hidden = true;
    this.el.setAttribute("aria-hidden", "true"); // the slider announces its own value
    root.append(this.el);
  }

  show(owner: HTMLElement, c: ControlDef, held: boolean): void {
    clearTimeout(this.timer);
    this.owner = owner;
    this.held = this.held || held;
    this.el.textContent = `${c.label}: ${formatValue(c, this.value(c.id) as number, this.value)}`;
    // Fixed to the viewport: never clipped by the scrolling panel (P11.5).
    const r = owner.getBoundingClientRect();
    this.el.style.left = `${r.left + r.width / 2}px`;
    this.el.style.top = `${r.top}px`;
    this.el.hidden = false;
  }

  refresh(owner: HTMLElement, c: ControlDef): void {
    if (this.owner === owner && !this.el.hidden) this.el.textContent = `${c.label}: ${formatValue(c, this.value(c.id) as number, this.value)}`;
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
    this.owner = undefined;
  }
}
