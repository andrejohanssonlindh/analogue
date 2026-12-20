// The dish (CU1.4): Curdle's swarms drawn live from the engine's indicators. One ring a
// voice, its 32 oscillators as dots at their phase relative to the voice's mean phase
// (0 at the top). A scattered swarm's dots circle apart; as it curdles they gather into
// one clump (or, with CLUSTERS m, into m clumps). Each dot leaves a short trail; a voice's
// brightness is its envelope. Beside it, an order bar a voice (R, 0–100 %). The page shows
// it always; the desk item behind its header button (CU1.11).

import { INDICATOR, OSCILLATORS } from "./instrument";
import "./dish.css";

const COLORS = ["#cfe07a", "#f0d9a6", "#e8a35a", "#d98a9a"];
const VOICES = 4;

export class Dish {
  readonly root = document.createElement("section");
  private readonly canvas = document.createElement("canvas");
  private readonly ctx: CanvasRenderingContext2D | null;
  private readonly bars: HTMLSpanElement[] = [];
  private readonly texts: HTMLSpanElement[] = [];
  private values: readonly number[] = [];
  private frame = 0;
  private lastText = 0;
  /** The number of voices the engine plays (the voices setting). */
  voices = VOICES;
  private readonly onResize = () => this.resize();

  /** `id`: its title's element id (one a page: the desk has a dish an item). */
  constructor(id = "dish-title") {
    this.root.className = "dish";
    this.root.setAttribute("aria-labelledby", id);
    this.canvas.setAttribute("role", "img");
    this.canvas.setAttribute("aria-label", "The dish: each voice's 32 oscillators as dots on a ring; they gather as the swarm curdles");
    this.ctx = this.canvas.getContext("2d");
    const legend = document.createElement("div");
    legend.className = "dish-legend";
    const title = document.createElement("p");
    title.id = id;
    title.innerHTML = "<strong>The dish</strong>: every oscillator of every voice. Scattered dots are a cloud; gathered dots are a curdled tone.";
    const grid = document.createElement("div");
    grid.className = "dish-bars";
    for (let v = 0; v < VOICES; v++) {
      const name = document.createElement("span");
      name.textContent = `Voice ${v + 1}`;
      const bar = document.createElement("div");
      bar.className = "dish-bar";
      bar.style.setProperty("--voice", COLORS[v]);
      const fill = document.createElement("span");
      bar.append(fill);
      const text = document.createElement("span");
      text.className = "dish-order";
      text.dataset.voice = String(v + 1);
      text.textContent = "–";
      grid.append(name, bar, text);
      this.bars.push(fill);
      this.texts.push(text);
    }
    legend.append(title, grid);
    this.root.append(this.canvas, legend);
    this.resize();
    window.addEventListener("resize", this.onResize);
    this.draw(true);
  }

  /** New indicator values (crates/curdle/src/indicators.rs order). */
  update(values: readonly number[]): void {
    this.values = values;
    if (!this.frame) this.frame = requestAnimationFrame(() => this.paint());
  }

  private paint(): void {
    this.frame = 0;
    this.draw(false);
    const now = performance.now();
    if (now - this.lastText > 250) {
      this.lastText = now;
      for (let v = 0; v < VOICES; v++) {
        const r = this.values[INDICATOR.order + v] ?? 0;
        const sounding = (this.values[INDICATOR.level + v] ?? 0) > 0.001;
        this.bars[v].style.width = `${Math.round(r * 100)}%`;
        this.texts[v].textContent = v >= this.voices ? "off" : sounding ? `${Math.round(r * 100)} %` : "–";
      }
    }
  }

  /** Stop drawing and listening (the desk item went away). */
  dispose(): void {
    window.removeEventListener("resize", this.onResize);
    if (this.frame) cancelAnimationFrame(this.frame);
    this.frame = 0;
  }

  /** Size the canvas to its laid-out width (unscaled: the desk zooms with a transform);
   * call it when a hidden dish is shown. */
  resize(): void {
    const css = this.canvas.clientWidth || 220;
    const px = Math.round(css * (window.devicePixelRatio || 1));
    if (this.canvas.width !== px) {
      this.canvas.width = px;
      this.canvas.height = px;
      this.draw(true);
    }
  }

  private draw(clear: boolean): void {
    const g = this.ctx;
    if (!g) return;
    const s = this.canvas.width;
    const c = s / 2;
    // Fade the last frame toward transparent: the dots leave short trails.
    if (clear) g.clearRect(0, 0, s, s);
    else {
      g.globalCompositeOperation = "destination-out";
      g.fillStyle = "rgba(0, 0, 0, 0.35)";
      g.fillRect(0, 0, s, s);
      g.globalCompositeOperation = "source-over";
    }
    const ring = (v: number) => s * (0.16 + 0.095 * v);
    g.lineWidth = Math.max(1, s / 300);
    for (let v = 0; v < VOICES; v++) {
      g.strokeStyle = v < this.voices ? "rgba(243, 236, 220, 0.12)" : "rgba(243, 236, 220, 0.04)";
      g.beginPath();
      g.arc(c, c, ring(v), 0, 2 * Math.PI);
      g.stroke();
    }
    const dot = Math.max(1.5, s / 110);
    for (let v = 0; v < Math.min(this.voices, VOICES); v++) {
      const level = this.values[INDICATOR.level + v] ?? 0;
      if (level <= 0.001) continue;
      g.fillStyle = COLORS[v];
      g.globalAlpha = Math.min(1, 0.25 + level);
      const r = ring(v);
      for (let j = 0; j < OSCILLATORS; j++) {
        const p = this.values[INDICATOR.phase + v * OSCILLATORS + j];
        if (!Number.isFinite(p)) continue;
        const a = 2 * Math.PI * p - Math.PI / 2;
        g.beginPath();
        g.arc(c + r * Math.cos(a), c + r * Math.sin(a), dot, 0, 2 * Math.PI);
        g.fill();
      }
      // The order: a needle from the centre toward the clump, as long as R.
      const order = this.values[INDICATOR.order + v] ?? 0;
      g.strokeStyle = COLORS[v];
      g.globalAlpha = 0.5 * Math.min(1, level + 0.2);
      g.beginPath();
      g.moveTo(c, c);
      g.lineTo(c, c - r * order);
      g.stroke();
    }
    g.globalAlpha = 1;
  }
}
