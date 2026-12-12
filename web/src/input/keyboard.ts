// P10.4: computer keyboard ("musical typing") and the on-screen keyboard.
//
// Computer keys, by physical position (KeyboardEvent.code, so it works on any layout).
// Default (P14.6 makes it a setting, input/keymap.ts):
// A W S E D F T G Y H U J K O L P ; = C C# D D# E F F# G G# A A# B C C# D D# E
// starting at C of the current octave (default C3 = MIDI 48), Z / X = octave down / up.
// Key repeat is ignored; focus loss releases every key. With `linkKeyboards` (P14.8) the
// octave is the on-screen strip's: the computer keys play the keys shown, from its first C.

import { copyKeyMap, DEFAULT_KEYMAP, keyLabel, type KeyMap } from "./keymap";
import type { NoteRouter } from "./notes";

export const DEFAULT_BASE = 48;
const VELOCITY = 100;

export class ComputerKeyboard {
  base = DEFAULT_BASE;
  private keymap: KeyMap = copyKeyMap(DEFAULT_KEYMAP);
  private readonly down = new Map<string, number>();
  private readonly onDown = (e: KeyboardEvent) => this.keyDown(e);
  private readonly onUp = (e: KeyboardEvent) => this.keyUp(e);
  private readonly onBlur = () => this.releaseAll();
  /** Called after an octave key or a new key map (see `linkKeyboards`). */
  onChange?: () => void;

  constructor(private readonly router: NoteRouter, private readonly target: Window = window) {}

  attach(): void {
    this.target.addEventListener("keydown", this.onDown);
    this.target.addEventListener("keyup", this.onUp);
    this.target.addEventListener("blur", this.onBlur);
  }

  detach(): void {
    this.target.removeEventListener("keydown", this.onDown);
    this.target.removeEventListener("keyup", this.onUp);
    this.target.removeEventListener("blur", this.onBlur);
    this.releaseAll();
  }

  get map(): KeyMap {
    return copyKeyMap(this.keymap);
  }

  /** Use another key map; keys held under the old one are released. */
  setMap(m: KeyMap): void {
    this.releaseAll();
    this.keymap = copyKeyMap(m);
    this.onChange?.();
  }

  /** The computer key that plays `note` at the current octave, if any. */
  labelFor(note: number): string | undefined {
    const code = this.keymap.notes[note - this.base];
    return code === undefined ? undefined : keyLabel(this.keymap, code);
  }

  private typing(e: KeyboardEvent): boolean {
    const t = e.target as HTMLElement | null;
    return !!t && (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName));
  }

  private keyDown(e: KeyboardEvent): void {
    if (e.repeat || e.ctrlKey || e.metaKey || e.altKey || this.typing(e)) return;
    const m = this.keymap;
    if (e.code === m.octaveDown || e.code === m.octaveUp) {
      const next = this.base + (e.code === m.octaveDown ? -12 : 12);
      if (next >= 0 && next <= 108) {
        this.base = next;
        this.onChange?.();
      }
      e.preventDefault();
      return;
    }
    const i = m.notes.indexOf(e.code);
    if (i < 0 || this.down.has(e.code)) return;
    const note = this.base + i;
    this.down.set(e.code, note);
    this.router.on(note, VELOCITY, "keyboard");
    e.preventDefault();
  }

  private keyUp(e: KeyboardEvent): void {
    const note = this.down.get(e.code);
    if (note === undefined) return;
    this.down.delete(e.code);
    this.router.off(note, "keyboard");
  }

  releaseAll(): void {
    for (const note of this.down.values()) this.router.off(note, "keyboard");
    this.down.clear();
  }
}

const BLACK = new Set([1, 3, 6, 8, 10]);

/** On-screen keyboard: pointer events (mouse, pen, multi-touch), glissando by dragging. */
const NAMES = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"];
const noteName = (n: number) => `${NAMES[n % 12]}${Math.floor(n / 12) - 1}`;
/** Narrowest white key: with black keys at least 44 px (P11.5 touch targets). */
const WHITE_MIN_PX = 52;
const WHITE_MAX = 15; // two octaves and a C
const WHITE_MIN = 7;
const LOWEST = 12; // C0
const HIGHEST = 108; // C8

/** The on-screen keyboard strip (P10.4, P11.5): as many keys as fit (7 to 15 white keys,
 * starting at a C), octave shift buttons, glide across keys while pressed. */
export class KeyboardStrip {
  readonly root: HTMLElement;
  readonly keys: HTMLElement;
  /** Called after every layout with the first (lowest) note shown. */
  onRange?: (first: number) => void;
  /** Text shown on a key (the computer key that plays it), if any. */
  keyLabel?: (note: number) => string | undefined;
  private start: number;
  private whites = 0;
  private held: readonly number[] = [];
  private readonly range: HTMLElement;
  private readonly down: HTMLButtonElement;
  private readonly up: HTMLButtonElement;

  constructor(private readonly router: NoteRouter, first = DEFAULT_BASE) {
    this.start = first;
    this.root = document.createElement("div");
    this.root.className = "kbd-strip";
    const bar = document.createElement("div");
    bar.className = "kbd-bar";
    this.down = this.octaveButton("Octave down", "−", -12);
    this.up = this.octaveButton("Octave up", "+", 12);
    this.range = document.createElement("span");
    this.range.className = "kbd-range";
    bar.append(this.down, this.range, this.up);
    this.keys = document.createElement("div");
    this.keys.className = "osk";
    this.keys.setAttribute("role", "group");
    this.keys.setAttribute("aria-label", "On-screen keyboard");
    this.keys.style.touchAction = "none";
    this.root.append(bar, this.keys);
    this.wire();
    router.subscribe((held) => {
      this.held = held;
      this.paint();
    });
    this.build(WHITE_MAX);
    new ResizeObserver(() => this.fit()).observe(this.keys);
  }

  private octaveButton(name: string, text: string, step: number): HTMLButtonElement {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "kbd-oct";
    b.textContent = text;
    b.setAttribute("aria-label", name);
    b.addEventListener("click", () => this.setFirst(this.start + step));
    return b;
  }

  /** Lowest note shown (always a C). */
  get first(): number {
    return this.start;
  }

  /** Show the range from `first` (a C), kept inside C0..C8. */
  setFirst(first: number): void {
    this.start = first;
    this.build(this.whites);
  }

  /** Redraw the key labels (the octave or the key map changed). */
  relabel(): void {
    for (const k of this.keys.querySelectorAll<HTMLElement>(".osk-key")) this.label(k, Number(k.dataset.note));
  }

  private label(k: HTMLElement, n: number): void {
    const text = this.keyLabel?.(n);
    k.replaceChildren();
    if (text) {
      const span = document.createElement("span");
      span.className = "osk-label";
      span.textContent = text;
      k.append(span);
    }
    // The visible key letter is part of the name (WCAG 2.5.3).
    k.setAttribute("aria-label", text ? `${noteName(n)}, key ${text}` : noteName(n));
  }

  private fit(): void {
    const w = this.keys.clientWidth;
    if (w <= 0) return;
    const n = Math.max(WHITE_MIN, Math.min(WHITE_MAX, Math.floor(w / WHITE_MIN_PX)));
    if (n !== this.whites) this.build(n);
  }

  /** Lay out `whites` white keys from `first` (a C), and the black keys between them. */
  private build(whites: number): void {
    this.whites = whites;
    let last = this.start;
    for (let k = 0, n = this.start; k < whites; n++) if (!BLACK.has(n % 12) && ++k === whites) last = n;
    // Keep the whole range inside C0..C8.
    const span = last - this.start;
    this.start = Math.max(LOWEST, Math.min(HIGHEST - span, this.start));
    last = this.start + span;
    this.keys.style.setProperty("--n", String(whites));
    const els: HTMLElement[] = [];
    let x = 0;
    for (let n = this.start; n <= last; n++) {
      const k = document.createElement("button");
      k.type = "button";
      k.dataset.note = String(n);
      if (BLACK.has(n % 12)) {
        k.className = "osk-key black";
        k.style.setProperty("--x", String(x));
      } else {
        k.className = "osk-key white";
        x++;
      }
      this.label(k, n);
      els.push(k);
    }
    this.keys.replaceChildren(...els);
    this.range.textContent = `${noteName(this.start)}–${noteName(last)}`;
    this.down.disabled = this.start <= LOWEST;
    this.up.disabled = last + 12 > HIGHEST;
    this.paint();
    this.onRange?.(this.start);
  }

  private paint(): void {
    for (const k of this.keys.querySelectorAll<HTMLElement>(".osk-key")) {
      k.classList.toggle("down", this.held.includes(Number(k.dataset.note)));
    }
  }

  private wire(): void {
    const root = this.keys;
    const byPointer = new Map<number, number>();
    const noteAt = (x: number, y: number): number | undefined => {
      const el = document.elementFromPoint(x, y) as HTMLElement | null;
      const n = el?.closest<HTMLElement>(".osk-key")?.dataset.note;
      return n === undefined ? undefined : Number(n);
    };
    const press = (id: number, note: number | undefined) => {
      const prev = byPointer.get(id);
      if (prev === note) return;
      if (prev !== undefined) this.router.off(prev, "screen");
      if (note === undefined) byPointer.delete(id);
      else {
        byPointer.set(id, note);
        this.router.on(note, VELOCITY, "screen");
      }
    };
    root.addEventListener("pointerdown", (e) => {
      (e.target as Element).releasePointerCapture?.(e.pointerId);
      press(e.pointerId, noteAt(e.clientX, e.clientY));
      e.preventDefault();
    });
    root.addEventListener("pointermove", (e) => {
      if (byPointer.has(e.pointerId)) press(e.pointerId, noteAt(e.clientX, e.clientY));
    });
    for (const ev of ["pointerup", "pointercancel", "pointerleave"] as const) {
      root.addEventListener(ev, (e) => press(e.pointerId, undefined));
    }
  }
}

/** P14.8: one octave for both. The computer keys play the notes the strip shows, from its
 * first C; Z / X move the strip; the strip's buttons move the computer keys; each shown
 * key carries the computer key that plays it. */
export function linkKeyboards(kb: ComputerKeyboard, strip: KeyboardStrip): void {
  strip.keyLabel = (n) => kb.labelFor(n);
  strip.onRange = (first) => {
    kb.base = first;
    strip.relabel();
  };
  kb.onChange = () => {
    if (strip.first !== kb.base) strip.setFirst(kb.base);
    else strip.relabel();
  };
  strip.setFirst(kb.base);
}
