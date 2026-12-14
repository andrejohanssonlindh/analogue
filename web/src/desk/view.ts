// DK1.1: the desk's view: a surface moved and scaled inside a viewport (CSS transform,
// origin top left). Desk units are the surface's own CSS pixels; a point s on the surface
// shows at offset + s × zoom in the viewport.
// - Drag the empty desk to pan (mouse or one finger); two fingers on the empty desk pan
//   and pinch-zoom together.
// - The wheel zooms about the pointer (Shift: finer steps), unless a control under it used the wheel (a knob
//   turns: it prevents the default).
// - −, +, 100 % and Fit; the view is kept in localStorage.

export const MIN_ZOOM = 0.2;
export const MAX_ZOOM = 1.5;
const VIEW_KEY = "desk.view.v1";
/** The surface is at least this big, and this much bigger than its furthest item. */
const MIN_W = 6000;
const MIN_H = 4000;
const MARGIN_W = 2000;
const MARGIN_H = 1500;

export interface ViewState {
  x: number;
  y: number;
  zoom: number;
}

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

const clampZoom = (z: number) => Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, z));

export class DeskView {
  private state: ViewState;
  /** Called after every change of the view (cables redraw). */
  onChange?: () => void;
  /** Pointers moving the desk (pan, pinch), by id. */
  private readonly pointers = new Map<number, { x: number; y: number }>();
  /** Every touch down in the viewport, on the desk or an item, and where it went down. */
  private readonly touches = new Map<number, { x: number; y: number; el: Element }>();
  /** Set while the view cancels an item's own drag (its pointercancel is not ours). */
  private cancelling = false;
  private saveTimer = 0;

  constructor(
    readonly viewport: HTMLElement,
    readonly surface: HTMLElement,
  ) {
    this.state = DeskView.load();
    viewport.addEventListener("wheel", (e) => this.wheel(e), { passive: false });
    // Capture phase: two touches anywhere in the viewport move the desk, even on an item.
    viewport.addEventListener("pointerdown", (e) => this.touchDown(e), { capture: true });
    viewport.addEventListener("pointerdown", (e) => this.down(e));
    viewport.addEventListener("pointermove", (e) => this.move(e), { capture: true });
    for (const t of ["pointerup", "pointercancel"] as const)
      viewport.addEventListener(t, (e) => this.up(e), { capture: true });
    // An item's control letting go of its capture does not end a desk gesture.
    viewport.addEventListener("lostpointercapture", (e) => {
      if (e.target === viewport) this.pointers.delete(e.pointerId);
    });
    // The browser scrolls the viewport to show a control that takes focus (Tab) or is
    // scrolled into view: turn that into a pan, so the transform stays the only offset.
    viewport.addEventListener("scroll", () => {
      const { scrollLeft: dx, scrollTop: dy } = viewport;
      if (dx === 0 && dy === 0) return;
      viewport.scrollLeft = 0;
      viewport.scrollTop = 0;
      this.panBy(-dx, -dy);
    });
    this.apply();
  }

  get view(): ViewState {
    return { ...this.state };
  }

  /** A viewport point (client coordinates) in desk units. */
  toDesk(clientX: number, clientY: number): { x: number; y: number } {
    const r = this.viewport.getBoundingClientRect();
    return { x: (clientX - r.left - this.state.x) / this.state.zoom, y: (clientY - r.top - this.state.y) / this.state.zoom };
  }

  /** The middle of the viewport in desk units. */
  centre(): { x: number; y: number } {
    const r = this.viewport.getBoundingClientRect();
    return this.toDesk(r.left + r.width / 2, r.top + r.height / 2);
  }

  set(v: ViewState): void {
    this.state = { x: v.x, y: v.y, zoom: clampZoom(v.zoom) };
    this.apply();
  }

  /** Zoom to `zoom` keeping the viewport point (client coordinates) where it is. */
  zoomAt(clientX: number, clientY: number, zoom: number): void {
    const r = this.viewport.getBoundingClientRect();
    const px = clientX - r.left;
    const py = clientY - r.top;
    const z = clampZoom(zoom);
    const sx = (px - this.state.x) / this.state.zoom;
    const sy = (py - this.state.y) / this.state.zoom;
    this.set({ x: px - sx * z, y: py - sy * z, zoom: z });
  }

  /** Zoom by `factor` about the viewport's middle. */
  zoomBy(factor: number): void {
    const r = this.viewport.getBoundingClientRect();
    this.zoomAt(r.left + r.width / 2, r.top + r.height / 2, this.state.zoom * factor);
  }

  panBy(dx: number, dy: number): void {
    this.set({ ...this.state, x: this.state.x + dx, y: this.state.y + dy });
  }

  /** Frame every rect (desk units) in the viewport, with a margin; nothing to frame: 100 %
   * at the origin. */
  fit(rects: readonly Rect[]): void {
    const r = this.viewport.getBoundingClientRect();
    if (rects.length === 0 || r.width === 0 || r.height === 0) {
      this.set({ x: 0, y: 0, zoom: 1 });
      return;
    }
    const x0 = Math.min(...rects.map((b) => b.x));
    const y0 = Math.min(...rects.map((b) => b.y));
    const x1 = Math.max(...rects.map((b) => b.x + b.w));
    const y1 = Math.max(...rects.map((b) => b.y + b.h));
    const pad = 24;
    const z = clampZoom(Math.min(1, (r.width - 2 * pad) / (x1 - x0), (r.height - 2 * pad) / (y1 - y0)));
    this.set({ x: (r.width - (x1 - x0) * z) / 2 - x0 * z, y: (r.height - (y1 - y0) * z) / 2 - y0 * z, zoom: z });
  }

  /** Grow the surface to hold every rect with room to spare. */
  grow(rects: readonly Rect[]): void {
    const w = Math.max(MIN_W, ...rects.map((b) => b.x + b.w + MARGIN_W));
    const h = Math.max(MIN_H, ...rects.map((b) => b.y + b.h + MARGIN_H));
    this.surface.style.width = `${w}px`;
    this.surface.style.height = `${h}px`;
  }

  private apply(): void {
    const { x, y, zoom } = this.state;
    this.surface.style.transform = `translate(${x}px, ${y}px) scale(${zoom})`;
    this.viewport.style.setProperty("--zoom", String(zoom));
    // The grid is the desk's own: it pans with the items (DK8.1).
    this.viewport.style.backgroundPosition = `${x}px ${y}px`;
    this.viewport.dataset.zoom = zoom.toFixed(3);
    window.clearTimeout(this.saveTimer);
    this.saveTimer = window.setTimeout(() => localStorage.setItem(VIEW_KEY, JSON.stringify(this.state)), 150);
    this.onChange?.();
  }

  /** Save now (tests, page hide). */
  save(): void {
    window.clearTimeout(this.saveTimer);
    localStorage.setItem(VIEW_KEY, JSON.stringify(this.state));
  }

  private static load(): ViewState {
    try {
      const v = JSON.parse(localStorage.getItem(VIEW_KEY) ?? "null") as Partial<ViewState> | null;
      if (v && Number.isFinite(v.x) && Number.isFinite(v.y) && Number.isFinite(v.zoom))
        return { x: v.x!, y: v.y!, zoom: clampZoom(v.zoom!) };
    } catch {
      // fall through
    }
    return { x: 24, y: 24, zoom: 1 };
  }

  private wheel(e: WheelEvent): void {
    if (e.defaultPrevented) return; // a knob turned
    e.preventDefault();
    const lines = e.deltaMode === 1 ? 40 : e.deltaMode === 2 ? 800 : 1;
    // Shift zooms in steps a fifth the size (DK8.1). Windows browsers send Shift + wheel
    // as a sideways scroll, so the larger of the two deltas counts.
    const d = e.shiftKey && Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    const rate = e.shiftKey ? 0.0003 : 0.0015;
    this.zoomAt(e.clientX, e.clientY, this.state.zoom * Math.exp(-d * lines * rate));
  }

  /** The empty desk: the viewport or the surface itself, not an item on it (the cable
   * layer takes no pointer events, so a press on a cable reaches what lies under it). */
  private empty(t: EventTarget | null): boolean {
    return t === this.viewport || t === this.surface;
  }

  private down(e: PointerEvent): void {
    if (!this.empty(e.target) || (e.pointerType === "mouse" && e.button !== 0)) return;
    e.preventDefault();
    try {
      this.viewport.setPointerCapture(e.pointerId);
    } catch {
      // A pointer the browser does not track (a synthetic event): no capture.
    }
    this.pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
  }

  /** A second touch starts a desk gesture wherever the fingers are: an item's drag under
   * the first finger is cancelled, and the item sees no more of either finger. */
  private touchDown(e: PointerEvent): void {
    if (e.pointerType !== "touch") return;
    this.touches.set(e.pointerId, { x: e.clientX, y: e.clientY, el: e.target as Element });
    if (this.touches.size !== 2) return;
    for (const [id, t] of this.touches) {
      if (this.pointers.has(id) || id === e.pointerId) continue;
      this.cancelling = true;
      t.el.dispatchEvent(new PointerEvent("pointercancel", { pointerId: id, pointerType: "touch", bubbles: true }));
      this.cancelling = false;
    }
    for (const [id, t] of this.touches) this.pointers.set(id, { x: t.x, y: t.y });
    if (!this.empty(e.target)) {
      e.preventDefault();
      e.stopPropagation();
    }
  }

  private up(e: PointerEvent): void {
    if (this.cancelling) return;
    const t = this.touches.get(e.pointerId);
    this.touches.delete(e.pointerId);
    if (!this.pointers.delete(e.pointerId)) return;
    // The end of a finger the desk took from an item: the item already had its cancel.
    if (t && !this.empty(t.el)) e.stopPropagation();
  }

  private move(e: PointerEvent): void {
    const t = this.touches.get(e.pointerId);
    if (t) {
      t.x = e.clientX;
      t.y = e.clientY;
    }
    const last = this.pointers.get(e.pointerId);
    if (!last) return;
    e.stopPropagation();
    if (this.pointers.size === 1) {
      this.pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
      this.panBy(e.clientX - last.x, e.clientY - last.y);
      return;
    }
    // Two (or more) fingers: the first two pan by their midpoint and zoom by their spread.
    const [a, b] = [...this.pointers.entries()];
    const before = { a: a[1], b: b[1] };
    this.pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
    const after = { a: this.pointers.get(a[0])!, b: this.pointers.get(b[0])! };
    const mid0 = { x: (before.a.x + before.b.x) / 2, y: (before.a.y + before.b.y) / 2 };
    const mid1 = { x: (after.a.x + after.b.x) / 2, y: (after.a.y + after.b.y) / 2 };
    const d0 = Math.hypot(before.a.x - before.b.x, before.a.y - before.b.y);
    const d1 = Math.hypot(after.a.x - after.b.x, after.a.y - after.b.y);
    this.panBy(mid1.x - mid0.x, mid1.y - mid0.y);
    if (d0 > 0 && d1 > 0) this.zoomAt(mid1.x, mid1.y, this.state.zoom * (d1 / d0));
  }
}
