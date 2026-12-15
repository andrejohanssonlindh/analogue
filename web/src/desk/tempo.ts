// DK4.3a: the desk's transport in the top bar. PLAY / STOP, the tempo (20–10 000 BPM, D-167) and
// the clock source (the desk's own, or MIDI clock from the desk's MIDI input), with the
// position as bar.beat. The engine host keeps the clock (kit transport, DK0.3); this bar
// sets it and shows it. Tempo and source are kept with the desk and in scenes.
import { MAX_BPM, MIN_BPM, type ClockSource, type TransportState } from "../kit/audio/transport";

export interface Tempo {
  bpm: number;
  source: ClockSource;
}

export const TEMPO_DEFAULT: Tempo = { bpm: 120, source: "internal" };

/** A tempo from storage or a scene, or why it is not one. */
export function tempoProblem(t: unknown): string | null {
  if (typeof t !== "object" || t === null) return "it is not a tempo";
  const x = t as Record<string, unknown>;
  if (typeof x.bpm !== "number" || !(x.bpm >= MIN_BPM && x.bpm <= MAX_BPM)) return `its tempo ${String(x.bpm)} is outside ${MIN_BPM}–${MAX_BPM} BPM`;
  if (x.source !== "internal" && x.source !== "midi") return `its clock source ${String(x.source)} is unknown`;
  return null;
}

/** What the bar needs from the desk: the host's transport, when audio runs. */
export interface TempoHost {
  transport(t: { source?: ClockSource; bpm?: number; realtime?: number }): Promise<void> | undefined;
  state(): Promise<TransportState> | undefined;
  /** The tempo changed (to keep it). */
  changed(t: Tempo): void;
}

export class TempoBar {
  readonly root: HTMLElement;
  private readonly play: HTMLButtonElement;
  private readonly bpmInput: HTMLInputElement;
  private readonly source: HTMLSelectElement;
  private readonly pos: HTMLOutputElement;
  private t: Tempo;
  private timer = 0;

  constructor(
    private readonly host: TempoHost,
    initial: Tempo,
  ) {
    this.t = { ...initial };
    this.root = document.createElement("div");
    this.root.className = "desk-tempo";
    this.root.setAttribute("role", "group");
    this.root.setAttribute("aria-label", "Transport");
    this.root.innerHTML = `
      <button type="button" class="desk-tempo-play" aria-pressed="false" aria-label="Play">▶</button>
      <label class="desk-tempo-bpm"><input type="number" min="${MIN_BPM}" max="${MAX_BPM}" step="0.1" aria-label="Tempo (BPM)" /> BPM</label>
      <select aria-label="Clock source">
        <option value="internal">Desk</option>
        <option value="midi">MIDI</option>
      </select>
      <output class="desk-tempo-pos" aria-label="Position">–</output>`;
    this.play = this.root.querySelector(".desk-tempo-play")!;
    this.bpmInput = this.root.querySelector("input")!;
    this.source = this.root.querySelector("select")!;
    this.pos = this.root.querySelector("output")!;
    this.play.addEventListener("click", () => this.toggle());
    this.bpmInput.addEventListener("change", () => {
      const v = Number(this.bpmInput.value);
      this.set({ bpm: Number.isFinite(v) ? Math.round(Math.min(MAX_BPM, Math.max(MIN_BPM, v)) * 10) / 10 : this.t.bpm });
    });
    this.source.addEventListener("change", () => this.set({ source: this.source.value as ClockSource }));
    this.show();
  }

  /** PLAY or STOP (the bar's button; a sequencer's too, DK10.3). */
  toggle(): void {
    const on = !this.running;
    this.showRunning(on);
    void this.host.transport({ realtime: on ? 0xfa : 0xfc });
  }

  /** Running, as last shown. */
  get running(): boolean {
    return this.play.getAttribute("aria-pressed") === "true";
  }

  /** The tempo now: the clock's under MIDI clock (as last polled). */
  get bpm(): number {
    return this.t.source === "midi" ? this.heard : this.t.bpm;
  }
  private heard = TEMPO_DEFAULT.bpm;

  get tempo(): Tempo {
    return { ...this.t };
  }

  /** Change the tempo or source (from the bar, a scene, or storage). */
  set(t: Partial<Tempo>): void {
    this.t = { ...this.t, ...t };
    this.show();
    this.host.changed(this.tempo);
    void this.host.transport({ source: this.t.source, bpm: this.t.bpm });
  }

  /** Audio started: give the host the tempo and follow its clock. */
  started(): void {
    void this.host.transport({ source: this.t.source, bpm: this.t.bpm });
    clearInterval(this.timer);
    this.timer = window.setInterval(() => void this.poll(), 100);
  }

  private async poll(): Promise<void> {
    const s = await this.host.state()?.catch(() => undefined);
    if (!s) return;
    this.showRunning(s.running);
    this.heard = s.bpm;
    const beat = Math.max(0, s.beat);
    this.pos.textContent = `${Math.floor(beat / 4) + 1}.${(Math.floor(beat) % 4) + 1}`;
    // Under MIDI clock the tempo is the clock's.
    if (this.t.source === "midi" && document.activeElement !== this.bpmInput) this.bpmInput.value = s.bpm.toFixed(1);
  }

  private showRunning(on: boolean): void {
    this.play.setAttribute("aria-pressed", String(on));
    this.play.textContent = on ? "■" : "▶";
    this.play.setAttribute("aria-label", on ? "Stop" : "Play");
  }

  private show(): void {
    this.bpmInput.value = String(this.t.bpm);
    this.source.value = this.t.source;
    this.bpmInput.disabled = this.t.source === "midi";
  }
}
