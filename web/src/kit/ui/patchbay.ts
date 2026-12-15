// K4.2: the patch bay view (kit). Jacks come from InstrumentDef.jacks: outputs and
// inputs as buttons, cables drawn as curves between them, and a text list of the cables,
// each with a Remove button (the list is also the phone fallback, PLAN risk).
//
// Pointer: drag from a jack to a jack of the other direction to connect. Tap a patched
// input to remove its cable.
// Tap and keyboard: activate a jack to select it, then a jack of the other direction to
// connect. Escape cancels. Delete or Backspace on a patched input removes its cable.
//
// An input holds one cable, and a new one replaces it. An output feeds any number of
// inputs. A patched input breaks its normal (the engine's kit::patchbay).
//
// A gate input (`gate`, S4.5) has its legend circled, as the original marks them.
//
// A dummy plug (S4.3) is a plug with no cable: it breaks an input's normal, which then
// reads 0 V. The "Dummy plug" socket below the jacks is a source of them, used like an
// output (drag, or select it and then an input); a plugged input shows a short stub.
// Patches write it as "none" (DUMMY_PLUG).
//
// When every jack has a `pos`, the bay is one grid in the original's order, outputs
// marked by an inverted legend (D-075); else outputs and inputs are two groups.

import type { JackDef } from "../instrument";
import { DUMMY_PLUG, type Cables } from "../programs/patch";
import "./patchbay.css";

const SVG = "http://www.w3.org/2000/svg";
const DRAG_PX = 6;
/** A cable that ends on one of this bay's jacks but is kept elsewhere (see `external`). */
export interface ExternalCable {
  /** This bay's jack it ends on. */
  jack: string;
  /** Its name in the list, e.g. "Slot 1 Trigger → Slot 2 Trigger". */
  text: string;
  remove(): void;
}

/** The dummy plug's source, used like an output jack. */
const DUMMY: JackDef = { id: DUMMY_PLUG, label: "Dummy plug", direction: "out" } as JackDef;
/** Cable colours, by input jack index (our own palette). */
const COLOURS = ["#e0a23a", "#5fbfa9", "#d9644a", "#8fa8e0", "#c9c25a", "#c77fc0", "#7fcf6a", "#e08a8a"];

export class PatchBayView {
  readonly root: HTMLElement;
  private cables: Cables = {};
  private selected?: JackDef;
  private readonly byId = new Map<string, JackDef>();
  private readonly buttons = new Map<string, HTMLButtonElement>();
  /** Jacks that take no cable (J8), by id: the socket and its light state. */
  private readonly fixed = new Map<string, { el: HTMLElement; on: boolean }>();
  private readonly field: HTMLElement;
  private readonly svg: SVGSVGElement;
  private readonly listEl: HTMLElement;
  private readonly statusEl: HTMLElement;
  private drag?: { from: JackDef; pointer: number; x0: number; y0: number; moved: boolean; path?: SVGPathElement };
  private suppressClick = false;
  private summary?: HTMLElement;
  private readonly onForeignDrop?: (from: JackDef, el: HTMLElement) => void;
  private readonly external?: () => readonly ExternalCable[];
  private readonly onPick?: (j: JackDef | undefined) => void;
  private readonly onForeignPick?: (j: JackDef) => boolean;

  constructor(
    private readonly jacks: readonly JackDef[],
    private readonly onChange: (cables: Cables) => void,
    opts: {
      id?: string;
      /** The cable list as a dropdown ("Cables: n") and the status line for screen
       * readers only (D-077); else both are shown under the jacks. */
      menu?: boolean;
      /** A drag from one of this bay's jacks ended on a jack of another bay (R2c). */
      onForeignDrop?: (from: JackDef, el: HTMLElement) => void;
      /** Cables that end on this bay's jacks but belong elsewhere (a rack's cables between
       * bays): listed with this bay's own, their sockets patched; tapping their input here
       * removes them. Call `externalChanged()` when the list changes. */
      external?: () => readonly ExternalCable[];
      /** This bay's selected jack changed (undefined: none; a dummy plug counts as none,
       * it stays in its own bay): a host lets the next tap on another bay finish it. */
      onPick?: (j: JackDef | undefined) => void;
      /** A jack was tapped with nothing selected here: return true when the host made a
       * cable from another bay's selected jack to it (DK8.11). */
      onForeignPick?: (j: JackDef) => boolean;
    } = {},
  ) {
    this.onForeignDrop = opts.onForeignDrop;
    this.external = opts.external;
    this.onPick = opts.onPick;
    this.onForeignPick = opts.onForeignPick;
    this.root = document.createElement("section");
    this.root.id = opts.id ?? "patchbay"; // several bays on a page (the rack) need their own
    this.root.className = "patchbay";
    this.root.setAttribute("aria-label", "Patch bay");
    this.root.innerHTML = `
      <h2>Patch bay</h2>
      <p class="pb-help">Drag from an output to an input, or select one jack and then the other.
        Tap a patched input to remove its cable.</p>
      <div class="pb-field"></div>
      <ul class="pb-list" aria-label="Cables"></ul>
      <p class="pb-status" role="status"></p>`;
    this.field = this.root.querySelector(".pb-field")!;
    this.listEl = this.root.querySelector(".pb-list")!;
    this.statusEl = this.root.querySelector(".pb-status")!;
    if (opts.menu) {
      const menu = document.createElement("details");
      menu.className = "pb-menu";
      this.summary = document.createElement("summary");
      menu.append(this.summary);
      this.listEl.replaceWith(menu);
      menu.append(this.listEl);
      this.statusEl.classList.add("pb-sr");
      this.root.classList.add("pb-menu-mode");
    }
    this.svg = document.createElementNS(SVG, "svg");
    this.svg.classList.add("pb-cables");
    this.svg.setAttribute("aria-hidden", "true");
    this.field.append(this.svg);
    const grid = jacks.length > 0 && jacks.every((j) => j.pos);
    if (grid) {
      this.root.classList.add("pb-grid-mode");
      const g = document.createElement("div");
      g.className = "pb-grid";
      g.setAttribute("role", "group");
      g.setAttribute("aria-label", "Jacks");
      const cols = Math.max(...jacks.map((j) => j.pos![1]));
      g.style.setProperty("--pb-cols", String(cols));
      const order = [...jacks].sort((a, b) => a.pos![0] - b.pos![0] || a.pos![1] - b.pos![1]);
      for (const j of order) {
        this.byId.set(j.id, j);
        const cell = this.jackButton(j).parentElement!;
        cell.style.gridRow = String(j.pos![0]);
        cell.style.gridColumn = String(j.pos![1]);
        g.append(cell);
      }
      this.field.prepend(g);
    } else {
      this.field.insertAdjacentHTML(
        "afterbegin",
        `<div class="pb-group" role="group" aria-label="Outputs"><h3>Out</h3><div class="pb-jacks"></div></div>
        <div class="pb-group" role="group" aria-label="Inputs"><h3>In</h3><div class="pb-jacks"></div></div>`,
      );
      const [outs, ins] = [...this.root.querySelectorAll<HTMLElement>(".pb-jacks")];
      for (const j of jacks) {
        this.byId.set(j.id, j);
        const b = this.jackButton(j);
        (j.direction === "out" ? outs : ins).append(b.parentElement!);
      }
    }
    if (this.inputs().length) {
      const d = document.createElement("div");
      d.className = "pb-dummy";
      this.byId.set(DUMMY.id, DUMMY);
      d.append(this.jackButton(DUMMY).parentElement!);
      this.field.append(d);
    }
    new ResizeObserver(() => this.draw()).observe(this.field);
    this.render();
  }

  /** The cables now (input id -> output id), in jack order. */
  get(): Cables {
    return { ...this.cables };
  }

  /** Show `cables` (a program load). Does not call onChange. */
  set(cables: Cables): void {
    this.cables = Object.fromEntries(this.inputs().filter((j) => cables[j.id]).map((j) => [j.id, cables[j.id]]));
    this.select(undefined);
    this.render();
  }

  /** Light a jack that takes no cable (J8), e.g. MIDI IN on incoming messages. */
  light(id: string, on: boolean): void {
    const f = this.fixed.get(id);
    if (!f || f.on === on) return;
    f.on = on;
    f.el.querySelector(".pb-light")!.classList.toggle("on", on);
    f.el.setAttribute("aria-label", this.fixedLabel(this.byId.get(id)!, on));
  }

  private fixedLabel(j: JackDef, on: boolean): string {
    return `${j.label} ${j.direction}, no cable: light ${on ? "on" : "off"}`;
  }

  connect(input: string, output: string): void {
    if (this.byId.get(input)?.direction !== "in" || this.byId.get(output)?.direction !== "out") return;
    if (this.byId.get(input)!.cable === false || this.byId.get(output)!.cable === false) return;
    this.cables[input] = output;
    this.set(this.cables);
    this.say(
      output === DUMMY.id ? `Dummy plug in ${this.label(input)}: it reads 0 V.` : `Patched ${this.label(output)} to ${this.label(input)}.`,
    );
    this.onChange(this.get());
  }

  disconnect(input: string): void {
    if (!(input in this.cables)) return;
    const out = this.cables[input];
    delete this.cables[input];
    this.render();
    this.say(`Removed the cable from ${this.label(out)} to ${this.label(input)}.`);
    this.onChange(this.get());
  }

  private inputs(): JackDef[] {
    return this.jacks.filter((j) => j.direction === "in" && j.cable !== false);
  }

  private label(id: string): string {
    if (id === DUMMY.id) return DUMMY.label;
    const j = this.byId.get(id)!;
    return `${j.label} ${j.direction === "in" ? "input" : "output"}`;
  }

  private jackButton(j: JackDef): HTMLElement {
    const cell = document.createElement("div");
    cell.className = "pb-jack";
    if (j.cable === false) {
      // No cable (J8): a socket with a light, not a control; drops and taps find no jack.
      const s = document.createElement("span");
      s.className = "pb-socket pb-fixed";
      s.dataset.fixedJack = j.id;
      s.setAttribute("role", "img");
      s.setAttribute("aria-label", this.fixedLabel(j, false));
      s.innerHTML = '<span class="pb-light"></span>';
      const name = document.createElement("span");
      name.className = `pb-name ${j.direction}`;
      name.textContent = j.label;
      name.setAttribute("aria-hidden", "true");
      if (j.pos) cell.append(name, s);
      else cell.append(s, name);
      this.fixed.set(j.id, { el: s, on: false });
      return s;
    }
    const b = document.createElement("button");
    b.type = "button";
    b.className = "pb-socket";
    b.dataset.jack = j.id;
    b.dataset.direction = j === DUMMY ? "dummy" : j.direction;
    b.setAttribute("aria-label", this.label(j.id));
    b.setAttribute("aria-pressed", "false");
    if (j.normal) b.title = `Unpatched: ${j.normal}`;
    if (j === DUMMY) b.title = "A plug with no cable: the input it goes in reads 0 V";
    if (j.gate) b.title = `${b.title ? `${b.title}. ` : ""}Gate input`;
    const name = document.createElement("span");
    name.className = `pb-name ${j === DUMMY ? "dummy" : j.direction}${j.gate ? " gate" : ""}`; // no output legend
    name.textContent = j.label;
    name.setAttribute("aria-hidden", "true");
    if (j.pos) cell.append(name, b); // legend above the socket, as printed
    else cell.append(b, name);
    this.buttons.set(j.id, b);

    b.addEventListener("click", () => {
      if (this.suppressClick) {
        this.suppressClick = false;
        return;
      }
      this.activate(j);
    });
    b.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && this.selected) {
        e.preventDefault();
        this.select(undefined);
        this.say("Selection cleared.");
      } else if ((e.key === "Delete" || e.key === "Backspace") && j.direction === "in") {
        e.preventDefault();
        this.disconnect(j.id);
      }
    });
    b.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      b.setPointerCapture(e.pointerId);
      this.drag = { from: j, pointer: e.pointerId, x0: e.clientX, y0: e.clientY, moved: false };
    });
    b.addEventListener("pointermove", (e) => {
      const d = this.drag;
      if (!d || d.pointer !== e.pointerId) return;
      if (!d.moved && Math.hypot(e.clientX - d.x0, e.clientY - d.y0) < DRAG_PX) return;
      d.moved = true;
      // While a cable is in the hand the bay says so, so a host can lift it above its
      // neighbours (the rack: a cable dragged to another module is drawn over it, R5).
      this.root.classList.add("pb-drag-active");
      const f = this.field.getBoundingClientRect();
      const a = this.centre(j.id);
      d.path ??= this.svg.appendChild(this.path("pb-cable pb-dragging", COLOURS[0]));
      d.path.setAttribute("d", curve(a.x, a.y, e.clientX - f.left, e.clientY - f.top));
    });
    const end = (e: PointerEvent, drop: boolean) => {
      const d = this.drag;
      if (!d || d.pointer !== e.pointerId) return;
      this.drag = undefined;
      this.root.classList.remove("pb-drag-active");
      d.path?.remove();
      if (!d.moved) return;
      this.suppressClick = true;
      // A click may not follow (pointer released elsewhere); clear the flag after it would have.
      setTimeout(() => (this.suppressClick = false), 0);
      if (!drop) return;
      const el = document.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>("[data-jack]");
      // A dummy plug stays in its own bay.
      if (el && !this.root.contains(el)) return d.from === DUMMY ? undefined : this.onForeignDrop?.(d.from, el);
      const to = el ? this.byId.get(el.dataset.jack!) : undefined;
      if (!to || to.direction === d.from.direction) return;
      const [inp, out] = d.from.direction === "in" ? [d.from, to] : [to, d.from];
      this.connect(inp.id, out.id);
    };
    b.addEventListener("pointerup", (e) => end(e, true));
    b.addEventListener("pointercancel", (e) => end(e, false));
    return b;
  }

  /** Tap or keyboard activation. */
  private activate(j: JackDef): void {
    const s = this.selected;
    if (!s && j !== DUMMY && this.onForeignPick?.(j)) {
      this.say(`Patched ${this.label(j.id)} to another instrument.`);
      return;
    }
    if (!s) {
      if (j.direction === "in" && j.id in this.cables) return this.disconnect(j.id);
      const ext = j.direction === "in" ? this.external?.().find((c) => c.jack === j.id) : undefined;
      if (ext) {
        ext.remove();
        this.say(`Removed cable ${ext.text}.`);
        return;
      }
      this.select(j);
      this.say(`${this.label(j.id)} selected: now choose ${j.direction === "in" ? "an output" : "an input"}.`);
      return;
    }
    if (s.id === j.id) {
      this.select(undefined);
      this.say("Selection cleared.");
      return;
    }
    if (s.direction === j.direction) {
      this.select(j);
      this.say(`${this.label(j.id)} selected.`);
      return;
    }
    const [inp, out] = j.direction === "in" ? [j, s] : [s, j];
    this.connect(inp.id, out.id);
  }

  private select(j: JackDef | undefined): void {
    const was = this.selected;
    this.selected = j;
    for (const [id, b] of this.buttons) b.setAttribute("aria-pressed", String(id === j?.id));
    this.root.classList.toggle("pb-choosing", !!j);
    if (was !== j) this.onPick?.(j === DUMMY ? undefined : j);
  }

  /** Drop the selection (another bay's selection took over, or used it). */
  clearSelection(): void {
    this.select(undefined);
  }

  private say(text: string): void {
    this.statusEl.textContent = text;
  }

  /** The external cables changed: redraw the sockets and the list. */
  externalChanged(): void {
    this.render();
  }

  private render(): void {
    const used = new Set(Object.values(this.cables));
    const ext = this.external?.() ?? [];
    const outside = new Set(ext.map((c) => c.jack));
    for (const [id, b] of this.buttons) {
      const j = this.byId.get(id)!;
      const on = (j.direction === "in" ? id in this.cables : j !== DUMMY && used.has(id)) || outside.has(id);
      b.classList.toggle("patched", on);
      b.dataset.patched = String(on);
    }
    const items = Object.entries(this.cables).map(([inp, out]) => {
      const li = document.createElement("li");
      const text = `${this.byId.get(out)!.label} → ${this.byId.get(inp)!.label}`;
      if (out === DUMMY.id) li.classList.add("pb-dummy-item");
      const span = document.createElement("span");
      span.textContent = text;
      const rm = document.createElement("button");
      rm.type = "button";
      rm.textContent = "Remove";
      rm.setAttribute("aria-label", `Remove cable ${text}`);
      rm.addEventListener("click", () => this.disconnect(inp));
      li.dataset.cable = inp;
      li.append(span, rm);
      return li;
    });
    for (const c of ext) {
      const li = document.createElement("li");
      li.className = "pb-external";
      const span = document.createElement("span");
      span.textContent = c.text;
      const rm = document.createElement("button");
      rm.type = "button";
      rm.textContent = "Remove";
      rm.setAttribute("aria-label", `Remove cable ${c.text}`);
      rm.addEventListener("click", () => c.remove());
      li.append(span, rm);
      items.push(li);
    }
    if (!items.length) {
      const li = document.createElement("li");
      li.className = "pb-empty";
      li.textContent = "No cables: every input reads its normal.";
      items.push(li);
    }
    this.listEl.replaceChildren(...items);
    if (this.summary) {
      const n = Object.keys(this.cables).length + ext.length;
      this.summary.textContent = n ? `Cables: ${n}` : "No cables";
    }
    this.draw();
  }

  private centre(id: string): { x: number; y: number } {
    const f = this.field.getBoundingClientRect();
    const r = this.buttons.get(id)!.getBoundingClientRect();
    return { x: r.left + r.width / 2 - f.left, y: r.top + r.height / 2 - f.top };
  }

  private path(cls: string, colour: string): SVGPathElement {
    const p = document.createElementNS(SVG, "path");
    p.setAttribute("class", cls);
    p.setAttribute("stroke", colour);
    return p;
  }

  /** Redraw the cables (after a change or a layout change). */
  draw(): void {
    const f = this.field.getBoundingClientRect();
    this.svg.setAttribute("viewBox", `0 0 ${f.width} ${f.height}`);
    const ins = this.inputs().map((j) => j.id);
    const paths = Object.entries(this.cables).map(([inp, out]) => {
      const b = this.centre(inp);
      if (out === DUMMY.id) {
        // A stub: the plug's body hanging from the socket.
        const p = this.path("pb-cable pb-dummy-stub", "currentColor");
        p.setAttribute("d", `M ${b.x} ${b.y} l 0 14`);
        p.dataset.cable = inp;
        return p;
      }
      const a = this.centre(out);
      const p = this.path("pb-cable", COLOURS[ins.indexOf(inp) % COLOURS.length]);
      p.setAttribute("d", curve(a.x, a.y, b.x, b.y));
      p.dataset.cable = inp;
      return p;
    });
    const dragging = this.drag?.path;
    this.svg.replaceChildren(...paths, ...(dragging ? [dragging] : []));
  }
}

/** A hanging cable from (x1, y1) to (x2, y2): sags by a share of its length. */
function curve(x1: number, y1: number, x2: number, y2: number): string {
  const sag = Math.min(120, 20 + Math.hypot(x2 - x1, y2 - y1) * 0.25);
  return `M ${x1} ${y1} C ${x1} ${y1 + sag}, ${x2} ${y2 + sag}, ${x2} ${y2}`;
}
