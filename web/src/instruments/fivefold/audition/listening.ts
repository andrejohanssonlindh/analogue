// P14.1: the listening page for the final session (H4). Lists every factory program
// with its offline render (web/public/audition/presets/, built by
// tools/build_audition.py) and plays it live: program change, then the same demo phrase.

import "../instrument"; // registers Fivefold: first
import { AudioRuntime } from "../../../kit/audio/runtime";
import { ensureIsolation } from "../../../kit/app/coi";
import { ComputerKeyboard, KeyboardStrip, linkKeyboards } from "../../../kit/input/keyboard";
import { loadKeyMap } from "../../../kit/input/keymap";
import { MidiInput } from "../../../kit/input/midi";
import { NoteRouter } from "../../../kit/input/notes";
import { initParams, type Params } from "../../../kit/programs/patch";
import { ProgramStore } from "../../../kit/programs/store";

ensureIsolation();

interface DemoEvent {
  t: number;
  type: "note_on" | "note_off" | "set";
  note?: number;
  velocity?: number;
  id?: string;
  value?: number;
}

interface Item {
  name: string;
  category: string;
  notes: string;
  level_note: string;
  file: string;
  seconds: number;
  lufs: number;
  lu_from_median: number;
  demo: DemoEvent[];
}

const base = `${import.meta.env.BASE_URL}audition/presets/`;
const status = document.querySelector<HTMLElement>("#aud-status")!;
const list = document.querySelector<HTMLElement>("#aud-list")!;

const runtime = new AudioRuntime();
const router = new NoteRouter();
const keyboard = new ComputerKeyboard(router);
keyboard.setMap(loadKeyMap()); // the key map learned in the app's settings (P14.6)
keyboard.attach();
const midi = new MidiInput(router);
const strip = new KeyboardStrip(router);
linkKeyboards(keyboard, strip);
document.querySelector("#aud-keys")!.append(strip.root);
const programs = new Map(new ProgramStore().all().filter((p) => p.factory).map((p) => [p.name, p.params]));

let timers: number[] = [];
const sounding = new Set<number>();

function stopPhrase(): void {
  for (const t of timers) clearTimeout(t);
  timers = [];
  const s = runtime.synth;
  for (const n of sounding) s?.noteOff(n);
  sounding.clear();
}

async function playLive(item: Item): Promise<void> {
  stopPhrase();
  status.textContent = `Live: starting audio…`;
  await runtime.start();
  const s = runtime.synth;
  if (!s) {
    status.textContent = "Live: audio could not start in this browser.";
    return;
  }
  router.attach(s);
  void midi.start();
  const params: Params = { ...initParams(), ...(programs.get(item.name) ?? {}) };
  await s.loadPatchParams(params, new Float32Array(s.patchCount));
  // Demo phrases may move the wheels: start every phrase from rest, as the render does.
  s.set("mod_wheel", 0);
  s.set("pitch_wheel", 0);
  status.textContent = `Live: ${item.name} — demo phrase playing; the keyboard plays this program.`;
  for (const e of item.demo) {
    timers.push(
      window.setTimeout(() => {
        if (e.type === "note_on" && e.note !== undefined) {
          s.noteOn(e.note, e.velocity ?? 100);
          sounding.add(e.note);
        } else if (e.type === "note_off" && e.note !== undefined) {
          s.noteOff(e.note);
          sounding.delete(e.note);
        } else if (e.type === "set" && e.id) {
          s.set(e.id, e.value ?? 0);
        }
      }, e.t * 1000),
    );
  }
}

function row(item: Item): HTMLElement {
  const el = document.createElement("section");
  el.className = "aud-preset";
  const head = document.createElement("div");
  head.className = "aud-head";
  const name = document.createElement("h3");
  name.className = "aud-name";
  name.textContent = item.name;
  const meta = document.createElement("span");
  meta.className = "meta";
  const lu = item.lu_from_median;
  meta.textContent = `${item.lufs.toFixed(1)} LUFS (${lu >= 0 ? "+" : "−"}${Math.abs(lu).toFixed(1)} LU from median) · ${item.seconds} s`;
  head.append(name, meta);
  const notes = document.createElement("p");
  notes.className = "notes";
  notes.textContent = [item.notes, item.level_note].filter(Boolean).join(" ");
  const play = document.createElement("div");
  play.className = "aud-play";
  const audio = document.createElement("audio");
  audio.controls = true;
  audio.preload = "none";
  audio.src = `${base}${item.file}`;
  audio.setAttribute("aria-label", `${item.name}, offline render`);
  const live = document.createElement("button");
  live.type = "button";
  live.className = "live";
  live.textContent = "Play live";
  live.setAttribute("aria-label", "Play live");
  live.addEventListener("click", () => {
    audio.pause();
    void playLive(item).catch((e) => (status.textContent = `Live: error (${String(e)})`));
  });
  play.append(audio, live);
  el.append(head, notes, play);
  return el;
}

async function load(): Promise<void> {
  const res = await fetch(`${base}manifest.json`);
  if (!res.ok) {
    list.innerHTML = `<p class="meta">The renders are missing: run <code>tools/build_audition.py</code>.</p>`;
    return;
  }
  const m = (await res.json()) as { presets: Item[] };
  const groups = new Map<string, Item[]>();
  for (const it of m.presets) groups.set(it.category, [...(groups.get(it.category) ?? []), it]);
  list.replaceChildren();
  for (const [cat, items] of groups) {
    const h = document.createElement("h2");
    h.textContent = cat.replace(/-/g, " ");
    list.append(h, ...items.map(row));
  }
}

void load();

declare global {
  interface Window {
    fivefoldAudition: { runtime: AudioRuntime; router: NoteRouter };
  }
}
window.fivefoldAudition = { runtime, router };
