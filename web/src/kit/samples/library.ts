// The sample library (DK4.2): stereo 32-bit float samples kept in the browser's IndexedDB,
// each with an id and its metadata, for samplers to load and recorders to fill. Samples
// are shared by everything on a page (a scene refers to them by id; deleting a scene
// never deletes a sample). IndexedDB can be evicted under storage pressure, so the
// library asks for persistent storage and every sample can leave as a WAV file.
import { decodeWav, encodeWav, type Audio } from "./wav";

/** Where a sample came from. */
export type SampleKind = "take" | "capture" | "import";

/** One sample's metadata. */
export interface SampleMeta {
  id: number;
  name: string;
  kind: SampleKind;
  /** Unix ms when it was kept. */
  time: number;
  frames: number;
  rate: number;
  /** What made it (an item's name), if anything. */
  source?: string;
}

/** A sample: its metadata and its audio. */
export interface Sample extends SampleMeta {
  l: Float32Array;
  r: Float32Array;
}

const META = "meta";
const AUDIO = "audio";

export class SampleLibrary {
  private db?: Promise<IDBDatabase>;
  private readonly listeners = new Set<() => void>();

  constructor(private readonly dbName = "kit-samples") {}

  private open(): Promise<IDBDatabase> {
    this.db ??= new Promise((resolve, reject) => {
      const req = indexedDB.open(this.dbName, 1);
      req.onupgradeneeded = () => {
        req.result.createObjectStore(META, { keyPath: "id", autoIncrement: true });
        req.result.createObjectStore(AUDIO);
      };
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error ?? new Error("IndexedDB would not open"));
    });
    return this.db;
  }

  /** Run `f` in one transaction over both stores; resolves when it has committed. */
  private async tx<T>(mode: IDBTransactionMode, f: (meta: IDBObjectStore, audio: IDBObjectStore) => IDBRequest<T> | undefined): Promise<T> {
    const db = await this.open();
    return new Promise((resolve, reject) => {
      const t = db.transaction([META, AUDIO], mode);
      const req = f(t.objectStore(META), t.objectStore(AUDIO));
      t.oncomplete = () => resolve(req?.result as T);
      t.onerror = () => reject(t.error ?? new Error("IndexedDB request failed"));
      t.onabort = () => reject(t.error ?? new Error("IndexedDB transaction aborted"));
    });
  }

  /** Told after every change (add, rename, delete). */
  onChange(f: () => void): () => void {
    this.listeners.add(f);
    return () => this.listeners.delete(f);
  }
  private changed(): void {
    for (const f of this.listeners) f();
  }

  /** Every sample's metadata, newest first. */
  async list(): Promise<SampleMeta[]> {
    const all = await this.tx<SampleMeta[]>("readonly", (m) => m.getAll());
    return all.sort((a, b) => b.time - a.time || b.id - a.id);
  }

  /** A sample with its audio, or undefined if it is gone. */
  async get(id: number): Promise<Sample | undefined> {
    let meta: IDBRequest<SampleMeta | undefined> | undefined;
    const audio = await this.tx<{ l: Float32Array; r: Float32Array } | undefined>("readonly", (m, a) => {
      meta = m.get(id);
      return a.get(id);
    });
    const m = meta?.result;
    return m && audio ? { ...m, l: audio.l, r: audio.r } : undefined;
  }

  /** Keep `a` as a new sample; returns its metadata (with its new id). */
  async add(a: Audio & { name: string; kind: SampleKind; source?: string }): Promise<SampleMeta> {
    const n = a.l.length;
    if (a.r.length !== n) throw new Error("the two sides of a sample differ in length");
    if (!(a.rate >= 1000 && a.rate <= 384_000)) throw new Error(`sample rate ${a.rate} is out of range`);
    const meta: Omit<SampleMeta, "id"> = {
      name: a.name.trim().slice(0, 80) || "Untitled",
      kind: a.kind,
      time: Date.now(),
      frames: n,
      rate: a.rate,
      ...(a.source ? { source: a.source } : {}),
    };
    let key: IDBValidKey | undefined;
    await this.tx("readwrite", (m, au) => {
      const req = m.add(meta);
      req.onsuccess = () => {
        key = req.result;
        au.put({ l: a.l, r: a.r }, key);
      };
      return req;
    });
    void this.persist();
    this.changed();
    return { ...meta, id: Number(key) };
  }

  async rename(id: number, name: string): Promise<void> {
    await this.tx("readwrite", (m) => {
      const req = m.get(id);
      req.onsuccess = () => {
        if (req.result) m.put({ ...req.result, name: name.trim().slice(0, 80) || "Untitled" });
      };
      return req;
    });
    this.changed();
  }

  async remove(id: number): Promise<void> {
    await this.tx("readwrite", (m, a) => {
      m.delete(id);
      return a.delete(id);
    });
    this.changed();
  }

  /** Keep a WAV file's audio as a new sample, named after the file. */
  async importWav(name: string, bytes: ArrayBuffer): Promise<SampleMeta> {
    const a = decodeWav(bytes);
    return this.add({ ...a, name: name.replace(/\.wave?$/i, ""), kind: "import" });
  }

  /** A sample as a 32-bit float stereo WAV file. */
  async exportWav(id: number): Promise<{ name: string; blob: Blob }> {
    const s = await this.get(id);
    if (!s) throw new Error("that sample is gone");
    return { name: `${fileName(s.name)}.wav`, blob: new Blob([encodeWav(s)], { type: "audio/wav" }) };
  }

  /** Ask the browser to keep the library under storage pressure (once granted, it stays). */
  async persist(): Promise<boolean> {
    try {
      return (await navigator.storage?.persisted?.()) || ((await navigator.storage?.persist?.()) ?? false);
    } catch {
      return false;
    }
  }
}

/** A name safe as a file name. */
export function fileName(name: string): string {
  return name.replace(/[\\/:*?"<>|\u0000-\u001f]+/g, "_").trim() || "sample";
}

/** "4.00 s · 48 kHz" */
export function describe(m: Pick<SampleMeta, "frames" | "rate">): string {
  const s = m.frames / m.rate;
  const len = s < 60 ? `${s.toFixed(2)} s` : `${Math.floor(s / 60)}:${(s % 60).toFixed(1).padStart(4, "0")}`;
  return `${len} · ${+(m.rate / 1000).toFixed(2)} kHz`;
}
