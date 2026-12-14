// R2c: cables between the rack's slots. A drag that ends on another slot's jack makes one
// (output to input, either way round); they are drawn across the middle over the rack,
// listed in the top bar with Remove buttons, kept in localStorage, and sent to the
// engine host as jack indices (block-rate CV, D-085). An input takes one plug: a rack
// cable replaces the slot's own cable at that input and the other way round.

import type { HostCable } from "../kit/audio/host";
import type { JackDef } from "../kit/instrument";
import type { ExternalCable } from "../kit/ui/patchbay";

export interface RackCable {
  from: number;
  out: string;
  to: number;
  inp: string;
}

const KEY = "rack.cables.v1";
const SVG = "http://www.w3.org/2000/svg";

export interface CableHost {
  /** The jacks of the module in `slot` (undefined: empty slot). */
  jacks(slot: number): readonly JackDef[] | undefined;
  /** The socket element of a jack in a slot. */
  socket(slot: number, id: string): HTMLElement | null;
  /** Called with the cables whenever they change (engine wiring, marking sockets). */
  changed(cables: readonly RackCable[]): void;
}

/** Where a cable layer keeps its cables and how it names things (the rack's defaults, or
 * the desk's, DK1.3). */
export interface CableOptions {
  /** localStorage key. */
  key?: string;
  /** A slot's name in the cable list, e.g. "Slot 2" or "Kettle 2". */
  slotName?: (slot: number) => string;
  /** The word for these cables in the list ("Rack" or "Desk"). */
  noun?: string;
  /** The container's CSS scale (a zoomed desk): cables are drawn in its own units. */
  scale?: () => number;
  /** Cables to start with when nothing is saved under `key` (a migration). */
  initial?: () => RackCable[];
  /** What to do, shown when there are no cables. */
  hint?: string;
}

export class RackCables {
  readonly list: HTMLDetailsElement;
  private readonly summary: HTMLElement;
  private readonly items: HTMLUListElement;
  private readonly svg: SVGSVGElement;
  private cables: RackCable[] = [];
  private readonly key: string;
  private readonly slotName: (slot: number) => string;
  private readonly noun: string;
  private readonly scale: () => number;
  private readonly hint: string;

  constructor(
    private readonly rack: HTMLElement,
    private readonly host: CableHost,
    opts: CableOptions = {},
  ) {
    this.key = opts.key ?? KEY;
    this.slotName = opts.slotName ?? ((slot) => `Slot ${slot + 1}`);
    this.noun = opts.noun ?? "Rack";
    this.scale = opts.scale ?? (() => 1);
    this.hint = opts.hint ?? "Drag from a jack to a jack in another slot.";
    this.list = document.createElement("details");
    this.list.className = "rack-cables";
    this.summary = document.createElement("summary");
    this.items = document.createElement("ul");
    this.items.setAttribute("aria-label", opts.noun ? `${opts.noun} cables` : "Cables between slots");
    this.list.append(this.summary, this.items);
    this.svg = document.createElementNS(SVG, "svg");
    this.svg.classList.add("rack-cable-layer");
    this.svg.setAttribute("aria-hidden", "true");
    rack.append(this.svg);
    new ResizeObserver(() => this.draw()).observe(rack);
    window.addEventListener("scroll", () => this.draw(), { passive: true });
    this.cables = localStorage.getItem(this.key) === null && opts.initial ? opts.initial() : this.load();
  }

  get(): readonly RackCable[] {
    return this.cables;
  }

  /** A drag from `from` (a jack of slot `slot`) ended on `el`, outside that slot's bay. */
  dropped(slot: number, from: JackDef, el: HTMLElement): void {
    const cell = el.closest<HTMLElement>("[data-slot]");
    const id = el.dataset.jack;
    if (!cell || !id) return;
    const other = Number(cell.dataset.slot);
    if (other === slot) return;
    const to = this.host.jacks(other)?.find((j) => j.id === id);
    if (!to || to.direction === from.direction || to.cable === false || from.cable === false) return;
    const c =
      from.direction === "out" ? { from: slot, out: from.id, to: other, inp: to.id } : { from: other, out: to.id, to: slot, inp: from.id };
    this.connect(c);
  }

  /** Replace every cable (a desk scene, DK2.4). */
  replace(list: readonly RackCable[]): void {
    this.cables = list.map((c) => ({ ...c }));
    this.update();
  }

  connect(c: RackCable): void {
    this.cables = this.cables.filter((x) => !(x.to === c.to && x.inp === c.inp)).concat(c);
    this.update();
  }

  disconnect(c: RackCable): void {
    this.cables = this.cables.filter((x) => x !== c);
    this.update();
  }

  /** The cables that end on `slot`'s jacks, as its bay lists them: tapping the input end
   * (or Remove) disconnects one. */
  touching(slot: number): ExternalCable[] {
    return this.cables.flatMap((c) => {
      const out: ExternalCable[] = [];
      const remove = () => this.disconnect(c);
      if (c.from === slot) out.push({ jack: c.out, text: this.label(c), remove });
      if (c.to === slot) out.push({ jack: c.inp, text: this.label(c), remove });
      return out;
    });
  }

  /** Drop the cables into `slot`'s input `inp` (the slot patched its own cable there). */
  freeInput(slot: number, inp: string): void {
    const n = this.cables.length;
    this.cables = this.cables.filter((x) => !(x.to === slot && x.inp === inp));
    if (this.cables.length !== n) this.update();
  }

  /** Drop every cable to or from `slot` (it was emptied or refilled). */
  freeSlot(slot: number): void {
    const n = this.cables.length;
    this.cables = this.cables.filter((x) => x.from !== slot && x.to !== slot);
    if (this.cables.length !== n) this.update();
  }

  /** Re-check the saved cables against the slots' jacks (after a load), and report them. */
  refresh(): void {
    this.cables = this.cables.filter((c) => {
      const o = this.host.jacks(c.from)?.find((j) => j.id === c.out);
      const i = this.host.jacks(c.to)?.find((j) => j.id === c.inp);
      return o?.direction === "out" && i?.direction === "in" && c.from !== c.to;
    });
    this.update();
  }

  /** The cables as engine-host cables (jack indices in each module's own order). */
  forHost(playable: (slot: number) => boolean): HostCable[] {
    const index = (slot: number, id: string, dir: "in" | "out") =>
      (this.host.jacks(slot) ?? []).filter((j) => j.direction === dir).findIndex((j) => j.id === id);
    return this.cables
      .filter((c) => playable(c.from) && playable(c.to))
      .map((c) => ({ from: c.from, out: index(c.from, c.out, "out"), to: c.to, inp: index(c.to, c.inp, "in") }))
      .filter((c) => c.out >= 0 && c.inp >= 0);
  }

  private label(c: RackCable): string {
    const name = (slot: number, id: string) => this.host.jacks(slot)?.find((j) => j.id === id)?.label ?? id;
    return `${this.slotName(c.from)} ${name(c.from, c.out)} → ${this.slotName(c.to)} ${name(c.to, c.inp)}`;
  }

  private update(): void {
    localStorage.setItem(this.key, JSON.stringify(this.cables));
    const noun = this.noun.toLowerCase();
    this.summary.textContent = this.cables.length ? `${this.noun} cables: ${this.cables.length}` : `No ${noun} cables`;
    const lis = this.cables.map((c) => {
      const li = document.createElement("li");
      li.dataset.rackCable = `${c.from}:${c.out}>${c.to}:${c.inp}`;
      const text = this.label(c);
      const span = document.createElement("span");
      span.textContent = text;
      const rm = document.createElement("button");
      rm.type = "button";
      rm.textContent = "Remove";
      rm.setAttribute("aria-label", `Remove ${this.noun.toLowerCase()} cable ${text}`);
      rm.addEventListener("click", () => this.disconnect(c));
      li.append(span, rm);
      return li;
    });
    if (!lis.length) {
      const li = document.createElement("li");
      li.className = "rack-cables-empty";
      li.textContent = this.hint;
      lis.push(li);
    }
    this.items.replaceChildren(...lis);
    this.host.changed(this.cables);
    this.draw();
  }

  /** Redraw every cable between socket centres, over the rack (in its own units). */
  draw(): void {
    const box = this.rack.getBoundingClientRect();
    const k = this.scale() || 1;
    this.svg.setAttribute("viewBox", `0 0 ${box.width / k} ${box.height / k}`);
    const paths = this.cables.flatMap((c, n) => {
      const a = this.host.socket(c.from, c.out);
      const b = this.host.socket(c.to, c.inp);
      if (!a || !b) return [];
      const [p, q] = [a.getBoundingClientRect(), b.getBoundingClientRect()];
      const x1 = (p.left + p.width / 2 - box.left) / k;
      const y1 = (p.top + p.height / 2 - box.top) / k;
      const x2 = (q.left + q.width / 2 - box.left) / k;
      const y2 = (q.top + q.height / 2 - box.top) / k;
      const sag = Math.min(120, 30 + Math.hypot(x2 - x1, y2 - y1) * 0.15);
      const path = document.createElementNS(SVG, "path");
      path.setAttribute("d", `M ${x1} ${y1} C ${x1} ${y1 + sag}, ${x2} ${y2 + sag}, ${x2} ${y2}`);
      path.setAttribute("class", "rack-cable");
      path.style.setProperty("--k", String(n % 6));
      return [path];
    });
    this.svg.replaceChildren(...paths);
  }

  private load(): RackCable[] {
    try {
      const raw = JSON.parse(localStorage.getItem(this.key) ?? "[]") as unknown;
      if (!Array.isArray(raw)) return [];
      return raw.filter(
        (c): c is RackCable =>
          typeof c === "object" &&
          c !== null &&
          Number.isInteger((c as RackCable).from) &&
          Number.isInteger((c as RackCable).to) &&
          typeof (c as RackCable).out === "string" &&
          typeof (c as RackCable).inp === "string",
      );
    } catch {
      return [];
    }
  }
}
