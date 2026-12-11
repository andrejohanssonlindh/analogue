// P10.4: computer keyboard ("musical typing") and the on-screen keyboard.
//
// Computer keys, by physical position (KeyboardEvent.code, so it works on any layout):
// A W S E D F T G Y H U J K O L P ; = C C# D D# E F F# G G# A A# B C C# D D# E
// starting at C of the current octave (default C3 = MIDI 48), Z / X = octave down / up.
// Key repeat is ignored; focus loss releases every key.

import type { NoteRouter } from "./notes";

const CODES = [
  "KeyA", "KeyW", "KeyS", "KeyE", "KeyD", "KeyF", "KeyT", "KeyG", "KeyY", "KeyH", "KeyU", "KeyJ",
  "KeyK", "KeyO", "KeyL", "KeyP", "Semicolon",
];

export const DEFAULT_BASE = 48;
const VELOCITY = 100;

export class ComputerKeyboard {
  base = DEFAULT_BASE;
  private readonly down = new Map<string, number>();
  private readonly onDown = (e: KeyboardEvent) => this.keyDown(e);
  private readonly onUp = (e: KeyboardEvent) => this.keyUp(e);
  private readonly onBlur = () => this.releaseAll();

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

  private typing(e: KeyboardEvent): boolean {
    const t = e.target as HTMLElement | null;
    return !!t && (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName));
  }

  private keyDown(e: KeyboardEvent): void {
    if (e.repeat || e.ctrlKey || e.metaKey || e.altKey || this.typing(e)) return;
    if (e.code === "KeyZ" || e.code === "KeyX") {
      const next = this.base + (e.code === "KeyZ" ? -12 : 12);
      if (next >= 0 && next <= 108) this.base = next;
      e.preventDefault();
      return;
    }
    const i = CODES.indexOf(e.code);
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
export function onScreenKeyboard(router: NoteRouter, first = 48, keys = 25): HTMLElement {
  const root = document.createElement("div");
  root.className = "osk";
  root.setAttribute("role", "group");
  root.setAttribute("aria-label", "On-screen keyboard");
  root.style.touchAction = "none";
  const names = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"];
  for (let n = first; n < first + keys; n++) {
    const k = document.createElement("button");
    k.type = "button";
    k.className = BLACK.has(n % 12) ? "osk-key black" : "osk-key white";
    k.dataset.note = String(n);
    k.setAttribute("aria-label", `${names[n % 12]}${Math.floor(n / 12) - 1}`);
    root.append(k);
  }
  const byPointer = new Map<number, number>();
  const noteAt = (x: number, y: number): number | undefined => {
    const el = document.elementFromPoint(x, y) as HTMLElement | null;
    const n = el?.closest<HTMLElement>(".osk-key")?.dataset.note;
    return n === undefined ? undefined : Number(n);
  };
  const press = (id: number, note: number | undefined) => {
    const prev = byPointer.get(id);
    if (prev === note) return;
    if (prev !== undefined) router.off(prev, "screen");
    if (note === undefined) byPointer.delete(id);
    else {
      byPointer.set(id, note);
      router.on(note, VELOCITY, "screen");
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
  router.subscribe((held) => {
    for (const k of root.querySelectorAll<HTMLElement>(".osk-key")) {
      k.classList.toggle("down", held.includes(Number(k.dataset.note)));
    }
  });
  return root;
}
