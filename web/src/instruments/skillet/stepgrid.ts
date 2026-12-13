// S5.3: the step view, an Extended feature. A 32-step grid of the active pattern (note,
// gate, accent, rest, glide, ratchet), editable, mirroring the engine's `pattern` data
// block (crates/skillet pattern.rs `write_data`): 4 header values (end, division, swing,
// swing interval), then 7 per step, each relative to an initialized step: note − (−1 V),
// gate − 4 eighths, accent, rest, glide, ratchet − 1, edited. An edit marks its step
// edited, as a panel edit does. Steps past the pattern's end are dimmed.

export const STEPS = 32;
const HEADER = 4;
const PER_STEP = 7;
const INIT_NOTE_V = -1;
const INIT_GATE = 4;
/** Note range of a step, semitones from 0 V (±5 V). */
const NOTE_MIN = -60;
const NOTE_MAX = 60;
const NAMES = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"];

/** A note name for `semis` from 0 V (0 V is the keyboard's middle C, MIDI note 60). */
export function noteName(semis: number): string {
  const midi = 60 + semis;
  return `${NAMES[((midi % 12) + 12) % 12]}${Math.floor(midi / 12) - 1}`;
}

export interface StepValues {
  semis: number;
  gate: number;
  accent: boolean;
  rest: boolean;
  glide: boolean;
  ratchet: number;
}

/** Step `i` of a pattern block. */
export function readStep(block: readonly number[], i: number): StepValues {
  const o = HEADER + i * PER_STEP;
  const v = (k: number) => block[o + k] ?? 0;
  return {
    semis: Math.round((v(0) + INIT_NOTE_V) * 12),
    gate: Math.min(8, Math.max(1, Math.round(v(1) + INIT_GATE))),
    accent: v(2) >= 0.5,
    rest: v(3) >= 0.5,
    glide: v(4) >= 0.5,
    ratchet: Math.min(4, Math.max(1, Math.round(v(5) + 1))),
  };
}

/** The pattern's last step, 1-based. */
export function endStep(block: readonly number[]): number {
  return Math.min(STEPS, Math.max(1, Math.round((block[0] ?? 0) + 1)));
}

/** A copy of `block` with step `i`'s field changed and the step marked edited. */
export function writeStep(block: readonly number[], i: number, field: keyof StepValues, value: number | boolean): number[] {
  const out = Array.from({ length: HEADER + STEPS * PER_STEP }, (_, k) => block[k] ?? 0);
  const o = HEADER + i * PER_STEP;
  const n = Number(value);
  switch (field) {
    case "semis":
      out[o] = Math.min(NOTE_MAX, Math.max(NOTE_MIN, n)) / 12 - INIT_NOTE_V;
      break;
    case "gate":
      out[o + 1] = Math.min(8, Math.max(1, n)) - INIT_GATE;
      break;
    case "accent":
      out[o + 2] = n ? 1 : 0;
      break;
    case "rest":
      out[o + 3] = n ? 1 : 0;
      break;
    case "glide":
      out[o + 4] = n ? 1 : 0;
      break;
    case "ratchet":
      out[o + 5] = Math.min(4, Math.max(1, n)) - 1;
      break;
  }
  out[o + 6] = 1;
  return out;
}

const ROWS: { field: keyof StepValues; label: string }[] = [
  { field: "semis", label: "Note" },
  { field: "gate", label: "Gate" },
  { field: "accent", label: "Accent" },
  { field: "rest", label: "Rest" },
  { field: "glide", label: "Glide" },
  { field: "ratchet", label: "Ratchet" },
];

const noteOptions = Array.from({ length: NOTE_MAX - NOTE_MIN + 1 }, (_, k) => {
  const s = NOTE_MIN + k;
  return `<option value="${s}">${noteName(s)}</option>`;
}).join("");
const gateOptions = Array.from({ length: 8 }, (_, k) => `<option value="${k + 1}">${k === 7 ? "tie" : `${k + 1}/8`}</option>`).join("");
const ratchetOptions = Array.from({ length: 4 }, (_, k) => `<option value="${k + 1}">${k + 1}×</option>`).join("");

/** The grid. `edit` gets the changed block; `show` mirrors one from the engine. */
export class StepGrid {
  readonly root: HTMLElement;
  private block: number[] = [];
  private readonly cells = new Map<string, HTMLInputElement | HTMLSelectElement>();
  private readonly cols: HTMLTableCellElement[][] = [];

  constructor(private readonly edit: (block: number[]) => void) {
    this.root = document.createElement("section");
    this.root.className = "step-view";
    this.root.setAttribute("aria-labelledby", "step-view-title");
    const h = document.createElement("h2");
    h.id = "step-view-title";
    h.textContent = "Steps";
    const scroll = document.createElement("div");
    scroll.className = "step-scroll";
    scroll.tabIndex = 0;
    scroll.setAttribute("role", "group");
    scroll.setAttribute("aria-label", "Pattern steps, scrolls sideways");
    const table = document.createElement("table");
    table.className = "step-grid";
    const head = table.createTHead().insertRow();
    const corner = document.createElement("th");
    corner.scope = "col";
    corner.textContent = "Step";
    head.append(corner);
    for (let i = 0; i < STEPS; i++) {
      const th = document.createElement("th");
      th.scope = "col";
      th.textContent = String(i + 1);
      head.append(th);
      this.cols[i] = [th];
    }
    const body = table.createTBody();
    for (const r of ROWS) {
      const tr = body.insertRow();
      const th = document.createElement("th");
      th.scope = "row";
      th.textContent = r.label;
      tr.append(th);
      for (let i = 0; i < STEPS; i++) {
        const td = tr.insertCell();
        const name = `Step ${i + 1} ${r.label.toLowerCase()}`;
        let el: HTMLInputElement | HTMLSelectElement;
        if (r.field === "accent" || r.field === "rest" || r.field === "glide") {
          const c = document.createElement("input");
          c.type = "checkbox";
          c.addEventListener("change", () => this.change(i, r.field, c.checked));
          el = c;
        } else {
          const s = document.createElement("select");
          s.innerHTML = r.field === "semis" ? noteOptions : r.field === "gate" ? gateOptions : ratchetOptions;
          s.addEventListener("change", () => this.change(i, r.field, Number(s.value)));
          el = s;
        }
        el.setAttribute("aria-label", name);
        el.dataset.step = String(i);
        el.dataset.field = r.field;
        td.append(el);
        this.cells.set(`${i}:${r.field}`, el);
        this.cols[i].push(td);
      }
    }
    scroll.append(table);
    this.root.append(h, scroll);
  }

  /** Mirror a pattern block (from the engine or a program). */
  show(block: readonly number[]): void {
    this.block = Array.from(block);
    const end = endStep(this.block);
    for (let i = 0; i < STEPS; i++) {
      const s = readStep(this.block, i);
      for (const r of ROWS) {
        const el = this.cells.get(`${i}:${r.field}`)!;
        if (document.activeElement === el) continue; // not under the user's hand
        const v = s[r.field];
        if (el instanceof HTMLInputElement) el.checked = v === true;
        else el.value = String(v);
      }
      for (const c of this.cols[i]) c.classList.toggle("past-end", i >= end);
    }
  }

  /** Highlight the playing step (−1: none). */
  current(step: number): void {
    for (let i = 0; i < STEPS; i++) for (const c of this.cols[i]) c.classList.toggle("current", i === step);
  }

  private change(i: number, field: keyof StepValues, value: number | boolean): void {
    this.block = writeStep(this.block, i, field, value);
    this.edit(this.block);
  }
}
