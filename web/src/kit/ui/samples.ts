// The SAMPLES list (DK4.2): a toggle with the library's count, and a group listing every
// sample (name, length, rate, where it came from) with Export (a WAV file) and Delete
// (asks once more), and Import (WAV files). One action at a time; an error shows as the
// message.
import "./samples.css";
import { describe, type SampleLibrary, type SampleMeta } from "../samples/library";
import { WavError } from "../samples/wav";

const KIND: Record<SampleMeta["kind"], string> = { take: "take", capture: "capture", import: "imported" };

export class SamplesView {
  readonly root: HTMLElement;
  private readonly toggle: HTMLButtonElement;
  private readonly body: HTMLElement;
  private readonly list: HTMLUListElement;
  private readonly message: HTMLElement;
  private busy = Promise.resolve();
  private deleting: { id: number; until: number } | undefined;
  private count = 0;

  constructor(private readonly library: SampleLibrary) {
    this.root = document.createElement("div");
    this.root.className = "kit-samples";
    this.root.innerHTML = `
      <button type="button" class="kit-samples-toggle" aria-expanded="false" aria-controls="kit-samples-body"></button>
      <div id="kit-samples-body" class="kit-samples-body" role="group" aria-label="Samples" hidden>
        <ul class="kit-samples-list" aria-label="Sample library"></ul>
        <div class="kit-samples-buttons"><button type="button" class="kit-samples-import">Import WAV</button></div>
        <input type="file" accept=".wav,.wave,audio/wav,audio/x-wav,audio/wave" multiple hidden />
        <p class="kit-samples-msg" role="status"></p>
      </div>`;
    this.toggle = this.root.querySelector(".kit-samples-toggle")!;
    this.body = this.root.querySelector(".kit-samples-body")!;
    this.list = this.root.querySelector(".kit-samples-list")!;
    this.message = this.root.querySelector(".kit-samples-msg")!;
    const file = this.root.querySelector<HTMLInputElement>('input[type="file"]')!;
    this.root.querySelector(".kit-samples-import")!.addEventListener("click", () => file.click());
    file.addEventListener("change", () => {
      const files = [...(file.files ?? [])];
      file.value = "";
      for (const f of files) this.queue(async () => this.importFile(f));
    });
    this.toggle.addEventListener("click", () => this.show(this.body.hidden !== false));
    this.root.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && !this.body.hidden) {
        e.preventDefault();
        this.show(false);
        this.toggle.focus();
      }
    });
    library.onChange(() => this.queue(() => this.refresh()));
    this.title();
    this.queue(() => this.refresh());
  }

  private show(on: boolean): void {
    this.body.hidden = !on;
    this.toggle.setAttribute("aria-expanded", String(on));
  }

  private title(): void {
    this.toggle.textContent = `Samples: ${this.count} `;
    const caret = document.createElement("span");
    caret.setAttribute("aria-hidden", "true");
    caret.textContent = "▾";
    this.toggle.append(caret);
  }

  private queue(fn: () => Promise<void> | void): void {
    this.busy = this.busy.then(async () => {
      try {
        await fn();
      } catch (e) {
        this.say(e instanceof WavError ? `Not imported: ${e.message}.` : String(e instanceof Error ? e.message : e));
      }
    });
  }

  private say(text: string): void {
    this.message.textContent = text;
  }

  /** Done once every queued action has run (tests). */
  settled(): Promise<void> {
    return this.busy;
  }

  private async refresh(): Promise<void> {
    const all = await this.library.list();
    this.count = all.length;
    this.title();
    if (!all.length) {
      const li = document.createElement("li");
      li.className = "kit-samples-empty";
      li.textContent = "No samples yet: import a WAV file, or record one.";
      this.list.replaceChildren(li);
      return;
    }
    this.list.replaceChildren(...all.map((m) => this.row(m)));
  }

  private row(m: SampleMeta): HTMLLIElement {
    const li = document.createElement("li");
    li.dataset.sample = String(m.id);
    const name = document.createElement("span");
    name.className = "kit-samples-name";
    name.textContent = m.name;
    const info = document.createElement("span");
    info.className = "kit-samples-info";
    info.textContent = `${describe(m)} · ${KIND[m.kind]}${m.source ? ` from ${m.source}` : ""}`;
    const btn = (text: string, label: string, fn: () => Promise<void> | void) => {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = text;
      b.setAttribute("aria-label", `${label} ${m.name}`);
      b.addEventListener("click", () => this.queue(fn));
      return b;
    };
    const del = btn("Delete", "Delete", () => this.remove(m, del));
    li.append(name, info, btn("Export", "Export", () => this.exportOne(m)), del);
    return li;
  }

  private async importFile(f: File): Promise<void> {
    const m = await this.library.importWav(f.name, await f.arrayBuffer());
    this.say(`Imported “${m.name}” (${describe(m)}).`);
  }

  private async exportOne(m: SampleMeta): Promise<void> {
    const { name, blob } = await this.library.exportWav(m.id);
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10_000);
    this.say(`Exported “${m.name}” as ${name}.`);
  }

  private async remove(m: SampleMeta, b: HTMLButtonElement): Promise<void> {
    const now = performance.now();
    if (this.deleting?.id !== m.id || now > this.deleting.until) {
      this.deleting = { id: m.id, until: now + 5000 };
      b.textContent = "Sure?";
      this.say(`Delete “${m.name}” for good? Press Sure? to delete it (export it first to keep a copy).`);
      return;
    }
    this.deleting = undefined;
    await this.library.remove(m.id);
    this.say(`Deleted “${m.name}”.`);
  }
}
