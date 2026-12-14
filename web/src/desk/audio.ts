// DK2.1: audio cables between desk items. An item's audio OUT (every instrument; pedals
// later) feeds any audio IN (the Output item; pedals later) at a send level; an out may feed
// many ins and an in sums everything patched into it. A cable that would close a loop is
// refused here, before the host sees it, with a message in the items' names.
// Cables are drawn on their own layer over the desk, thicker than CV cables, and listed in
// the top bar (where they unplug). Each carries a send tag at its middle (DK2.2): drag it
// up or down for 0–200 % (Shift: fine), or arrow keys, Home and End; double-click, Delete,
// or a tap and a second tap unplug it. They are kept in desk.audio.v1 and sent to the host as
// kit AudioCables (to = OUTPUT for the Output item, from = INPUT for the Input item, DK6.1).
// An item may have several audio ins (DK7.1: REEL's channels), each a port of its engine:
// a cable names the port it plugs into, and its label names the port.

import { audioOrder, INPUT, MAX_GAIN, MAX_PORTS, OUTPUT, portOf, type AudioCable } from "../kit/audio/graph";

const SVG = "http://www.w3.org/2000/svg";
export type End = "in" | "out";

export interface AudioHost {
  /** An item's audio jack (slot OUTPUT: the Output item; INPUT: the Input item; `port`
   * for an in of several), or null if it has none. */
  jack(slot: number, end: End, port?: number): HTMLElement | null;
  /** An item's name, for lists and messages (with `port`: the name of that audio in). */
  name(slot: number, port?: number): string;
  /** Called with the cables whenever they change (to the host). */
  changed(cables: readonly AudioCable[]): void;
}

const valid = (c: unknown, slots: number): c is AudioCable => {
  const x = c as AudioCable;
  return (
    typeof c === "object" &&
    c !== null &&
    Number.isInteger(x.from) &&
    (x.from === INPUT || (x.from >= 0 && x.from < slots)) &&
    Number.isInteger(x.to) &&
    (x.to === OUTPUT || (x.to >= 0 && x.to < slots)) &&
    Number.isFinite(x.gain) &&
    x.gain >= 0 &&
    x.gain <= MAX_GAIN &&
    (x.port === undefined || (Number.isInteger(x.port) && x.port >= 0 && x.port < MAX_PORTS && (x.port === 0 || x.to !== OUTPUT)))
  );
};
/** A cable as kept: its port only when it is not 0. */
const norm = (c: AudioCable): AudioCable => (portOf(c) ? { from: c.from, to: c.to, gain: c.gain, port: portOf(c) } : { from: c.from, to: c.to, gain: c.gain });
type JackAt = { slot: number; end: End; port: number };

export class DeskAudio {
  readonly layer: SVGSVGElement;
  /** The send tags, over the cables (HTML, so they take focus and keys). */
  readonly tagLayer: HTMLElement;
  private tags: HTMLElement[] = [];
  /** The top-bar list (details) of audio cables. */
  readonly list: HTMLDetailsElement;
  /** Messages: what was patched, or why a cable was refused. */
  readonly message: HTMLElement;
  private cables: AudioCable[];
  private readonly summary: HTMLElement;
  private readonly items: HTMLUListElement;
  private armed?: JackAt & { el: HTMLElement };
  private drag?: JackAt & { el: HTMLElement; x: number; y: number; moved: boolean; path?: SVGPathElement };
  /** Every jack made with `bind` (dropped once out of the page). */
  private readonly bound = new Map<HTMLElement, JackAt>();
  /** A drag that ended on a jack: the click that follows is not a second pick. */
  private swallowClick = false;

  constructor(
    private readonly surface: HTMLElement,
    private readonly host: AudioHost,
    private readonly opts: { slots: number; key: string; scale: () => number },
  ) {
    this.layer = document.createElementNS(SVG, "svg");
    this.layer.classList.add("desk-audio-layer");
    this.layer.setAttribute("aria-hidden", "true");
    this.tagLayer = document.createElement("div");
    this.tagLayer.className = "desk-audio-tags";
    surface.append(this.layer, this.tagLayer);
    this.list = document.createElement("details");
    this.list.className = "desk-audio-cables";
    this.summary = document.createElement("summary");
    this.items = document.createElement("ul");
    this.items.setAttribute("aria-label", "Audio cables");
    this.list.append(this.summary, this.items);
    this.message = document.createElement("p");
    this.message.className = "desk-audio-msg";
    this.message.setAttribute("role", "status");
    this.cables = this.load();
  }

  get all(): readonly AudioCable[] {
    return this.cables;
  }

  /** The cables between engines that run (`sounding`), for the host. */
  forHost(sounding: (slot: number) => boolean): AudioCable[] {
    return this.cables.filter((c) => sounding(c.from) && (c.to === OUTPUT || sounding(c.to))).map((c) => ({ ...c }));
  }

  /** Make `el` an item's audio jack (`port`: which of its audio ins): a click (or Enter)
   * picks it, a drag patches. */
  bind(el: HTMLElement, slot: number, end: End, port = 0): void {
    // Drawn as the bay's sockets (DK8.3): its text becomes a name beside the socket.
    const text = el.textContent ?? "";
    el.textContent = "";
    const socket = document.createElement("span");
    socket.className = "desk-jack-socket";
    if (text) {
      const name = document.createElement("span");
      name.className = "desk-jack-name";
      name.textContent = text;
      el.append(name);
    }
    el.append(socket);
    el.dataset.audioJack = end;
    el.dataset.port = String(port);
    this.bound.set(el, { slot, end, port });
    el.setAttribute("aria-pressed", "false");
    el.addEventListener("click", () => {
      if (this.swallowClick) {
        this.swallowClick = false;
        return;
      }
      this.pick({ slot, end, port }, el);
    });
    el.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && this.armed) {
        this.disarm();
        e.preventDefault();
      }
    });
    el.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      e.stopPropagation(); // not a desk pan, not an item raise's drag
      this.drag = { slot, end, port, el, x: e.clientX, y: e.clientY, moved: false };
      try {
        el.setPointerCapture(e.pointerId);
      } catch {
        // a synthetic pointer
      }
    });
    el.addEventListener("pointermove", (e) => {
      const d = this.drag;
      if (!d || d.el !== el) return;
      if (!d.moved && Math.hypot(e.clientX - d.x, e.clientY - d.y) < 6) return;
      d.moved = true;
      d.path ??= this.layer.appendChild(this.path("desk-audio-cable desk-audio-dragging", 0));
      const a = this.centre(el);
      const k = this.opts.scale() || 1;
      const box = this.surface.getBoundingClientRect();
      const b = { x: (e.clientX - box.left) / k, y: (e.clientY - box.top) / k };
      d.path.setAttribute("d", this.curve(a, b));
    });
    const end_ = (e: PointerEvent, drop: boolean) => {
      const d = this.drag;
      if (!d || d.el !== el) return;
      this.drag = undefined;
      d.path?.remove();
      if (!d.moved) return; // a click: the click handler picks
      this.swallowClick = true;
      setTimeout(() => (this.swallowClick = false), 0);
      if (!drop) return;
      const under = document.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>("[data-audio-jack]");
      const to = under ? this.find(under) : undefined;
      if (to) this.attempt(d, to);
    };
    el.addEventListener("pointerup", (e) => end_(e, true));
    el.addEventListener("pointercancel", (e) => end_(e, false));
  }

  /** Drop every cable to or from an item (removed); `slot` OUTPUT for the Output item,
   * INPUT for the Input item. */
  freeSlot(slot: number): void {
    const n = this.cables.length;
    this.cables = this.cables.filter((c) => c.from !== slot && c.to !== slot);
    if (this.armed?.slot === slot) this.disarm();
    if (this.cables.length !== n) this.commit();
  }

  /** Drop the cables into one audio in of an item (a REEL channel taken away, DK7.3). */
  freePort(slot: number, port: number): void {
    const n = this.cables.length;
    this.cables = this.cables.filter((c) => !(c.to === slot && portOf(c) === port));
    if (this.armed?.slot === slot && this.armed.port === port) this.disarm();
    if (this.cables.length !== n) this.commit();
  }

  /** Drop the saved cables into an audio in their item lacks (`ports(slot)`: how many it
   * has), so the host is not handed a set it refuses whole (DK7.6). */
  keepPorts(ports: (slot: number) => number): void {
    const n = this.cables.length;
    this.cables = this.cables.filter((c) => c.to === OUTPUT || portOf(c) < ports(c.to));
    if (this.cables.length !== n) this.commit();
  }

  /** The slots patched into one audio in of an item. */
  sources(slot: number, port: number): number[] {
    return this.cables.filter((c) => c.to === slot && portOf(c) === port).map((c) => c.from);
  }

  /** Redraw the cables, the list and every jack's state (after a move or a zoom). */
  draw(): void {
    const k = this.opts.scale() || 1;
    const box = this.surface.getBoundingClientRect();
    this.layer.setAttribute("viewBox", `0 0 ${box.width / k} ${box.height / k}`);
    const dragging = this.layer.querySelector(".desk-audio-dragging");
    const paths = this.cables.flatMap((c, n) => {
      const a = this.host.jack(c.from, "out");
      const b = this.host.jack(c.to, "in", portOf(c));
      if (!a || !b) return [];
      return [this.path("desk-audio-cable", n, this.curve(this.centre(a), this.centre(b)))];
    });
    this.layer.replaceChildren(...paths, ...(dragging ? [dragging] : []));
    // Each tag at its cable's middle, in desk units.
    let n = 0;
    this.cables.forEach((c, i) => {
      const t = this.tags[i];
      const a = this.host.jack(c.from, "out");
      const b = this.host.jack(c.to, "in", portOf(c));
      if (!t) return;
      if (!a || !b) {
        t.hidden = true;
        return;
      }
      const path = paths[n++];
      const q = path.getPointAtLength(path.getTotalLength() / 2);
      t.hidden = false;
      t.style.left = `${q.x}px`;
      t.style.top = `${q.y}px`;
    });
  }

  /** Rebuild the list and redraw (after items are built). */
  refresh(): void {
    const n = this.cables.length;
    this.summary.textContent = n ? `Audio cables: ${n}` : "No audio cables";
    const lis = this.cables.map((c, i) => {
      const li = document.createElement("li");
      li.dataset.audioCable = String(i);
      const label = this.label(c);
      const text = document.createElement("span");
      text.textContent = label;
      const rm = document.createElement("button");
      rm.type = "button";
      rm.textContent = "Remove";
      rm.setAttribute("aria-label", `Remove audio cable ${label}`);
      rm.addEventListener("click", () => {
        this.cables.splice(i, 1);
        this.say(`${label} unplugged.`);
        this.commit();
      });
      li.append(text, rm);
      return li;
    });
    if (!n) {
      const li = document.createElement("li");
      li.textContent = "Click an audio out, then an audio in.";
      lis.push(li);
    }
    this.items.replaceChildren(...lis);
    this.tags = this.cables.map((c) => this.tag(c));
    this.tagLayer.replaceChildren(...this.tags);
    for (const [el, j] of this.bound) {
      if (!el.isConnected) {
        this.bound.delete(el);
        continue;
      }
      const on = this.cables.some((c) => (j.end === "out" ? c.from === j.slot : c.to === j.slot && portOf(c) === j.port));
      el.dataset.patched = String(on);
    }
    this.draw();
  }

  /** A cable's name: "Kettle 1 → Reel 3 · Bass". */
  private label(c: AudioCable): string {
    return `${this.host.name(c.from)} → ${this.host.name(c.to, portOf(c))}`;
  }

  /** A cable's send tag: a slider in %, 0..200. */
  private tag(c: AudioCable): HTMLElement {
    const t = document.createElement("div");
    t.className = "desk-send-tag";
    t.tabIndex = 0;
    t.setAttribute("role", "slider");
    t.setAttribute("aria-label", `Send level, ${this.label(c)}`);
    t.setAttribute("aria-valuemin", "0");
    t.setAttribute("aria-valuemax", String(MAX_GAIN * 100));
    let confirm = 0;
    const show = () => {
      const pct = Math.round(c.gain * 1000) / 10;
      t.setAttribute("aria-valuenow", String(pct));
      t.setAttribute("aria-valuetext", `${pct} %`);
      if (!confirm) t.textContent = `${Math.round(pct)} %`;
    };
    const calm = () => {
      if (!confirm) return;
      window.clearTimeout(confirm);
      confirm = 0;
      delete t.dataset.confirm;
      show();
    };
    const set = (pct: number) => {
      const g = Math.round(Math.min(MAX_GAIN * 100, Math.max(0, pct)) * 10) / 1000;
      if (g === c.gain) return;
      c.gain = g;
      calm();
      show();
      this.levelChanged();
    };
    const unplug = () => {
      calm();
      const k = this.cables.indexOf(c);
      if (k < 0) return;
      this.cables.splice(k, 1);
      this.say(`${this.label(c)} unplugged.`);
      this.commit();
    };
    const tap = () => {
      if (confirm) {
        unplug();
        return;
      }
      t.dataset.confirm = "true";
      t.textContent = "Unplug?";
      confirm = window.setTimeout(calm, 3000);
    };
    let drag: { y: number; pct: number; moved: boolean } | undefined;
    t.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      e.stopPropagation();
      e.preventDefault();
      t.focus();
      try {
        t.setPointerCapture(e.pointerId);
      } catch {
        // a synthetic pointer
      }
      drag = { y: e.clientY, pct: c.gain * 100, moved: false };
    });
    t.addEventListener("pointermove", (e) => {
      if (!drag) return;
      const dy = drag.y - e.clientY;
      if (!drag.moved && Math.abs(dy) < 3) return;
      drag.moved = true;
      // 1 % a pixel (Shift: 0.2 %), counted from where the drag started.
      set(drag.pct + dy * (e.shiftKey ? 0.2 : 1));
    });
    const up = (e: PointerEvent, tapped: boolean) => {
      if (!drag) return;
      const d = drag;
      drag = undefined;
      if (!d.moved && tapped && e.type === "pointerup") tap();
    };
    t.addEventListener("pointerup", (e) => up(e, true));
    t.addEventListener("pointercancel", (e) => up(e, false));
    t.addEventListener("dblclick", unplug);
    t.addEventListener("blur", calm);
    t.addEventListener("keydown", (e) => {
      const step = e.shiftKey ? 1 : 5;
      const pct = c.gain * 100;
      const keys: Record<string, () => void> = {
        ArrowUp: () => set(pct + step),
        ArrowRight: () => set(pct + step),
        ArrowDown: () => set(pct - step),
        ArrowLeft: () => set(pct - step),
        PageUp: () => set(pct + 20),
        PageDown: () => set(pct - 20),
        Home: () => set(0),
        End: () => set(MAX_GAIN * 100),
        Delete: unplug,
        Backspace: unplug,
        Escape: calm,
      };
      const f = keys[e.key];
      if (!f) return;
      e.preventDefault();
      e.stopPropagation(); // not the computer keyboard's notes, not the item's arrows
      f();
    });
    show();
    return t;
  }

  /** A send level changed: keep it and tell the host, without rebuilding the tags (one may
   * be in the middle of a drag). */
  private levelChanged(): void {
    localStorage.setItem(this.opts.key, JSON.stringify(this.cables));
    this.host.changed(this.cables);
  }

  private pick(j: JackAt, el: HTMLElement): void {
    const a = this.armed;
    if (!a) {
      this.armed = { ...j, el };
      el.setAttribute("aria-pressed", "true");
      this.say(`${this.host.name(j.slot, j.end === "in" ? j.port : undefined)}: now pick an audio ${j.end === "out" ? "in" : "out"} (Escape lets go).`);
      return;
    }
    this.disarm();
    if (a.el === el) return;
    this.attempt(a, j);
  }

  private disarm(): void {
    this.armed?.el.setAttribute("aria-pressed", "false");
    this.armed = undefined;
  }

  private attempt(a: JackAt, b: JackAt): void {
    if (a.end === b.end) {
      this.say("Patch an audio out to an audio in.");
      return;
    }
    const [o, i] = a.end === "out" ? [a, b] : [b, a];
    const c: AudioCable = norm({ from: o.slot, to: i.slot, gain: 1, port: i.port });
    const label = this.label(c);
    if (this.cables.some((x) => x.from === c.from && x.to === c.to && portOf(x) === portOf(c))) {
      this.say(`${label} is already patched.`);
      return;
    }
    const r = audioOrder(this.opts.slots, [...this.cables, c]);
    if ("refused" in r) {
      this.say(/loop/.test(r.refused) ? `${label} refused: it would close an audio loop.` : `${label} refused: ${r.refused}.`);
      return;
    }
    this.cables.push(c);
    this.say(`${this.label(c)} patched.`); // named now it is in (a channel takes its source's name)
    this.commit();
  }

  private find(el: HTMLElement): JackAt | undefined {
    return this.bound.get(el);
  }

  private say(text: string): void {
    this.message.textContent = text;
  }

  private commit(): void {
    localStorage.setItem(this.opts.key, JSON.stringify(this.cables));
    this.refresh();
    this.host.changed(this.cables);
  }

  /** Replace every cable (a desk scene, DK2.4); invalid cables or a loop set are dropped
   * as at load. */
  replace(list: readonly AudioCable[]): void {
    const ok = list.filter((c) => valid(c, this.opts.slots)).map(norm);
    this.cables = "refused" in audioOrder(this.opts.slots, ok) ? [] : ok;
    this.commit();
  }

  private load(): AudioCable[] {
    try {
      const raw = JSON.parse(localStorage.getItem(this.opts.key) ?? "[]") as unknown;
      if (!Array.isArray(raw)) return [];
      const ok = raw.filter((c): c is AudioCable => valid(c, this.opts.slots)).map(norm);
      return "refused" in audioOrder(this.opts.slots, ok) ? [] : ok;
    } catch {
      return [];
    }
  }

  /** A jack's centre (its socket's) in desk units. */
  private centre(el: HTMLElement): { x: number; y: number } {
    const k = this.opts.scale() || 1;
    const box = this.surface.getBoundingClientRect();
    const r = (el.querySelector(".desk-jack-socket") ?? el).getBoundingClientRect();
    return { x: (r.left + r.width / 2 - box.left) / k, y: (r.top + r.height / 2 - box.top) / k };
  }

  private curve(a: { x: number; y: number }, b: { x: number; y: number }): string {
    const sag = Math.min(160, 40 + Math.hypot(b.x - a.x, b.y - a.y) * 0.18);
    return `M ${a.x} ${a.y} C ${a.x} ${a.y + sag}, ${b.x} ${b.y + sag}, ${b.x} ${b.y}`;
  }

  private path(cls: string, n: number, d?: string): SVGPathElement {
    const p = document.createElementNS(SVG, "path");
    p.setAttribute("class", cls);
    p.style.setProperty("--k", String(n % 5));
    if (d) p.setAttribute("d", d);
    return p;
  }
}
