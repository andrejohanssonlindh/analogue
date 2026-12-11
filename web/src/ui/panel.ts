// P11.1: the front panel, generated from spec/controls.json (src/generated/controls.ts).
// Sections in the controls.json order (the original's panel order); knobs are rotary
// knobs, switches latching buttons, the wheels vertical sliders, the pedal a momentary
// button and Retune a plain button. Styling is our own (panel.css).
//
// Interaction here is the basic set; P11.2 extends and tests it.

import { CONTROLS, SECTIONS, type ControlDef } from "../generated/controls";
import { formatValue } from "./format";
import "./panel.css";

export type Value = number | boolean;

export interface PanelOptions {
  onChange?: (id: string, value: Value) => void;
  onAction?: (id: string) => void;
}

const SWEEP = 270; // knob travel, degrees
const DRAG_PX = 200; // vertical pixels for the full range

interface Entry {
  def: ControlDef;
  el: HTMLElement;
  value: Value;
  render: () => void;
}

export class Panel {
  readonly root: HTMLElement;
  private readonly entries = new Map<string, Entry>();

  constructor(private readonly opts: PanelOptions = {}) {
    this.root = document.createElement("div");
    this.root.className = "panel";
    for (const s of SECTIONS) {
      const sec = document.createElement("section");
      sec.className = `panel-section sec-${s.id}`;
      sec.dataset.section = s.id;
      sec.setAttribute("aria-label", s.label);
      const h = document.createElement("h2");
      h.textContent = s.label;
      const body = document.createElement("div");
      body.className = "panel-controls";
      sec.append(h, body);
      for (const c of CONTROLS.filter((c) => c.section === s.id)) body.append(this.build(c, s.label));
      this.root.append(sec);
    }
  }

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
    el.addEventListener("keydown", (ev) => {
      const big = ev.shiftKey ? 10 : 1;
      if (ev.key === "ArrowUp" || ev.key === "ArrowRight") nudge(step * big);
      else if (ev.key === "ArrowDown" || ev.key === "ArrowLeft") nudge(-step * big);
      else if (ev.key === "Home") this.set(c.id, c.min!, true);
      else if (ev.key === "End") this.set(c.id, c.max!, true);
      else return;
      ev.preventDefault();
    });
    el.addEventListener("wheel", (ev) => {
      ev.preventDefault();
      nudge(-Math.sign(ev.deltaY) * step * (ev.shiftKey ? 1 : 2));
    }, { passive: false });
    el.addEventListener("dblclick", () => this.set(c.id, c.default as number, true));
    el.addEventListener("pointerdown", (ev) => {
      el.setPointerCapture(ev.pointerId);
      el.focus();
      const y0 = ev.clientY;
      const v0 = this.get(c.id) as number;
      const move = (m: PointerEvent) => this.set(c.id, v0 + ((y0 - m.clientY) / DRAG_PX) * span, true);
      const up = () => {
        el.removeEventListener("pointermove", move);
        el.removeEventListener("pointerup", up);
        el.removeEventListener("pointercancel", up);
        // The pitch wheel springs back to its centre detent.
        if (c.detent !== undefined) this.set(c.id, c.detent, true);
      };
      el.addEventListener("pointermove", move);
      el.addEventListener("pointerup", up);
      el.addEventListener("pointercancel", up);
      ev.preventDefault();
    });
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
      const text = formatValue(c, v);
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
      const text = formatValue(c, v);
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
