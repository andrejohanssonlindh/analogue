// P11.3: the Programs view. A searchable list of named programs (factory and user),
// the current program's name with an "edited" flag, and Save / Save as / Rename /
// Duplicate / Export / Import. Replaces bank/group/number and Record.

import { cablesDiffer, dataDiffer, defaultData, differs, fromDict, initParams, PatchError, patchControls, toDict, type Cables, type Data, type Params } from "../programs/patch";
import { copyData, ProgramStore, type Program } from "../programs/store";
import type { Panel } from "./panel";
import "./programs.css";

/** Where the page keeps its patch bay cables (instruments with jacks, K4.2). */
export interface CableHost {
  get(): Cables;
  set(cables: Cables): void;
}

/** Where the page keeps its data blocks (instruments with InstrumentDef.data, J5a): the
 * page holds the current values and sends them to the engine itself. */
export interface DataHost {
  get(): Data;
  set(data: Data): void;
}

/** A program view's state in a desk scene: the program's id, and the sound as a patch. */
export interface ProgramSnapshot {
  program?: string;
  patch: unknown;
}

export interface ProgramsOptions {
  /** The page's data blocks, saved with each program. */
  data?: DataHost;
  /** A compact dropdown: the head is a button that opens the list and actions over the
   * page (closed again by choosing a program, Escape or a click outside). */
  dropdown?: boolean;
  /** Appended to the view's element ids, for several views on one page (the desk). */
  idSuffix?: string;
}

export class ProgramsView {
  readonly root: HTMLElement;
  private current?: Program;
  private stored: Params;
  private storedCables: Cables = {};
  private storedData: Data;
  private readonly listEl: HTMLElement;
  private readonly nameEl: HTMLElement;
  private readonly editedEl: HTMLElement;
  private readonly statusEl: HTMLElement;
  private readonly search: HTMLInputElement;
  private readonly nameInput: HTMLInputElement;
  private readonly buttons: Record<string, HTMLButtonElement> = {};

  constructor(
    private readonly store: ProgramStore,
    private readonly panel: Panel,
    private readonly onLoad: (params: Params, cables: Cables, data: Data) => void,
    private readonly bay?: CableHost,
    private readonly opts: ProgramsOptions = {},
  ) {
    // The store's instrument (S5.1a: the desk has several kinds).
    this.stored = initParams(store.def);
    this.storedData = defaultData(store.def);
    const x = opts.idSuffix ?? "";
    this.root = document.createElement("section");
    this.root.id = `programs${x}`;
    this.root.className = "programs";
    this.root.setAttribute("aria-label", "Programs");
    const head = `
        <span class="prog-title">Program</span>
        <span id="program-name${x}" class="program-name">Init</span>
        <span id="program-edited${x}" class="prog-edited" hidden>edited</span>`;
    this.root.innerHTML = `
      ${
        opts.dropdown
          ? `<button type="button" id="program-toggle${x}" class="prog-head program-toggle" aria-expanded="false" aria-controls="program-body${x}">${head}<span class="prog-caret" aria-hidden="true">▾</span></button>`
          : `<div class="prog-head">${head}</div>`
      }
      <div class="prog-body" id="program-body${x}"${opts.dropdown ? " hidden" : ""}>
        <div class="prog-browse">
          <input type="search" aria-label="Search programs" placeholder="Search programs" />
          <div class="prog-list" role="listbox" aria-label="Programs"></div>
        </div>
        <div class="prog-actions">
          <input type="text" aria-label="Program name" placeholder="Name" maxlength="60" />
          <div class="prog-buttons"></div>
          <input id="program-import${x}" class="program-import" type="file" accept=".json,application/json" hidden />
          <p id="program-status${x}" class="program-status" role="status"></p>
        </div>
      </div>`;
    this.listEl = this.root.querySelector(".prog-list")!;
    this.nameEl = this.root.querySelector(".program-name")!;
    this.editedEl = this.root.querySelector(".prog-edited")!;
    this.statusEl = this.root.querySelector(".program-status")!;
    this.search = this.root.querySelector('input[type="search"]')!;
    this.nameInput = this.root.querySelector('input[type="text"]')!;
    const file = this.root.querySelector<HTMLInputElement>(".program-import")!;
    const bar = this.root.querySelector(".prog-buttons")!;
    const add = (label: string, fn: () => void) => {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = label;
      b.addEventListener("click", () => this.guard(fn));
      bar.append(b);
      this.buttons[label] = b;
    };
    add("Save", () => this.save());
    add("Save as", () => this.saveAs());
    add("Rename", () => this.rename());
    add("Duplicate", () => this.duplicate());
    add("Export", () => this.exportCurrent());
    add("Import", () => file.click());
    file.addEventListener("change", () => {
      const f = file.files?.[0];
      file.value = "";
      if (f) void f.text().then((t) => this.guard(() => this.importText(t, f.name.replace(/\.json$/i, ""))));
    });
    this.search.addEventListener("input", () => this.renderList());
    if (opts.dropdown) this.dropdown();
    this.renderList();
    this.refresh();
  }

  /** Dropdown mode: the head button toggles the body; Escape or a click outside closes. */
  private dropdown(): void {
    this.root.classList.add("prog-dropdown");
    const toggle = this.root.querySelector<HTMLButtonElement>(".program-toggle")!;
    const body = this.root.querySelector<HTMLElement>(".prog-body")!;
    toggle.addEventListener("click", () => this.open(body.hidden !== false));
    this.root.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && !body.hidden) {
        e.preventDefault();
        this.open(false);
        toggle.focus();
      }
    });
    document.addEventListener("pointerdown", (e) => {
      if (!body.hidden && !this.root.contains(e.target as Node)) this.open(false);
    });
  }

  /** Open or close the dropdown (no-op without one). */
  open(on: boolean): void {
    const toggle = this.root.querySelector<HTMLButtonElement>(".program-toggle");
    if (!toggle) return;
    this.root.querySelector<HTMLElement>(".prog-body")!.hidden = !on;
    toggle.setAttribute("aria-expanded", String(on));
    if (on) this.search.focus();
  }

  /** Call after any panel change: updates the edited flag. */
  changed(): void {
    this.refresh();
  }

  select(p: Program): void {
    this.current = p;
    this.stored = { ...p.params };
    this.storedCables = { ...p.cables };
    this.storedData = copyData(p.data);
    for (const c of patchControls(this.store.def)) this.panel.set(c.id, p.params[c.id]);
    this.bay?.set(p.cables);
    this.opts.data?.set(copyData(p.data));
    if (!this.quiet) this.onLoad(p.params, p.cables, copyData(p.data));
    if (this.opts.dropdown) this.open(false);
    this.nameInput.value = p.name;
    this.status("");
    this.renderList();
    this.refresh();
  }

  /** What the page holds now, for a desk scene (DK2.4): the program it came from and the
   * whole sound as a patch file (unsaved edits included). */
  snapshot(): ProgramSnapshot {
    return {
      program: this.current?.id,
      patch: toDict(this.current?.name ?? "Init", this.panelParams(), this.panelCables(), this.pageData(), this.store.def),
    };
  }

  /** Put a snapshot back: its sound on the page, and the program it came from (when the
   * store still has it) as the current one, so the edited flag compares with that.
   * Throws a PatchError for a broken patch, before anything changes. */
  restore(s: ProgramSnapshot): void {
    const p = fromDict(s.patch, this.store.def);
    const base = s.program === undefined ? undefined : this.store.all().find((x) => x.id === s.program);
    this.select({ id: base?.id ?? "", name: p.name, params: p.params, cables: p.cables, data: p.data, factory: base?.factory ?? true });
    if (base) this.keep(base);
    else {
      this.current = undefined;
      this.stored = initParams(this.store.def);
      this.storedCables = {};
      this.storedData = defaultData(this.store.def);
    }
    this.renderList();
    this.refresh();
  }

  /** As restore, for a sound the engine already has (a desk host applied it on a frame,
   * DK14.2): the page shows it without loading it into the engine again. */
  reflect(s: ProgramSnapshot): void {
    this.quiet = true;
    try {
      this.restore(s);
    } finally {
      this.quiet = false;
    }
  }
  private quiet = false;

  /** The stored programs (factory and the user's), by id and name. */
  list(): { id: string; name: string }[] {
    return this.store.all().map((p) => ({ id: p.id, name: p.name }));
  }

  /** Stored program `id` as a snapshot (as `snapshot` gives the page's sound), or undefined. */
  snapshotOf(id: string): ProgramSnapshot | undefined {
    const p = this.store.get(id);
    return p && { program: p.id, patch: toDict(p.name, p.params, p.cables, p.data, this.store.def) };
  }

  private panelParams(): Params {
    return Object.fromEntries(patchControls(this.store.def).map((c) => [c.id, this.panel.get(c.id)]));
  }

  private panelCables(): Cables {
    return this.bay?.get() ?? {};
  }

  private pageData(): Data {
    return this.opts.data ? copyData(this.opts.data.get()) : defaultData(this.store.def);
  }

  private keep(p: Program): void {
    this.current = p;
    this.stored = { ...p.params };
    this.storedCables = { ...p.cables };
    this.storedData = copyData(p.data);
  }

  private save(): void {
    if (!this.current || this.current.factory) throw new Error("factory programs are read-only: use Save as");
    this.keep(this.store.save(this.current.id, this.panelParams(), this.panelCables(), this.pageData()));
    this.status(`Saved “${this.current.name}”.`);
    this.refresh();
  }

  private saveAs(): void {
    const name = this.nameInput.value.trim() || this.current?.name || "Untitled";
    const p = this.store.saveAs(name, this.panelParams(), this.panelCables(), this.pageData());
    this.keep(p);
    this.nameInput.value = p.name;
    this.status(`Saved as “${p.name}”.`);
    this.renderList();
    this.refresh();
  }

  private rename(): void {
    if (!this.current || this.current.factory) throw new Error("factory programs cannot be renamed: duplicate first");
    this.current = this.store.rename(this.current.id, this.nameInput.value);
    this.nameInput.value = this.current.name;
    this.renderList();
    this.refresh();
  }

  /** A new user program from what the panel shows (unsaved edits included). */
  private duplicate(): void {
    if (!this.current) throw new Error("select a program first");
    const p = this.store.saveAs(`${this.current.name} copy`, this.panelParams(), this.panelCables(), this.pageData());
    this.keep(p);
    this.nameInput.value = p.name;
    this.renderList();
    this.refresh();
  }

  private exportCurrent(): void {
    const name = this.current?.name ?? "Init";
    const json = JSON.stringify(toDict(name, this.panelParams(), this.panelCables(), this.pageData(), this.store.def), null, 2) + "\n";
    const url = URL.createObjectURL(new Blob([json], { type: "application/json" }));
    const a = document.createElement("a");
    a.href = url;
    a.download = `${name.replace(/[\\/:*?"<>|]/g, "_")}.json`;
    document.body.append(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  private importText(text: string, fallback: string): void {
    const p = this.store.importJson(text, fallback);
    this.select(p);
    this.status(`Imported “${p.name}”.`);
  }

  private guard(fn: () => void): void {
    try {
      fn();
    } catch (e) {
      this.status(e instanceof PatchError ? `Not a valid patch: ${e.message}` : (e as Error).message);
    }
  }

  private status(text: string): void {
    this.statusEl.textContent = text;
  }

  private refresh(): void {
    this.nameEl.textContent = this.current?.name ?? "Init";
    this.editedEl.hidden =
      !differs(this.stored, this.panelParams(), this.store.def) &&
      !cablesDiffer(this.storedCables, this.panelCables()) &&
      !dataDiffer(this.storedData, this.pageData(), this.store.def);
    const user = !!this.current && !this.current.factory;
    this.buttons.Save.disabled = !user;
    this.buttons.Rename.disabled = !user;
    this.buttons.Duplicate.disabled = !this.current;
  }

  private renderList(): void {
    this.listEl.replaceChildren(
      ...this.store.search(this.search.value).map((p) => {
        const o = document.createElement("div");
        o.setAttribute("role", "option");
        o.tabIndex = 0;
        o.className = "prog-item";
        o.setAttribute("aria-selected", String(p.id === this.current?.id));
        const name = document.createElement("span");
        name.textContent = p.name;
        const tag = document.createElement("small");
        tag.textContent = p.factory ? (p.category ?? "factory") : "user";
        o.append(name, " ", tag);
        o.addEventListener("click", () => this.select(p));
        o.addEventListener("keydown", (e) => {
          if (e.key === "Enter" || e.key === " ") {
            e.preventDefault();
            this.select(p);
          }
        });
        return o;
      }),
    );
  }
}
