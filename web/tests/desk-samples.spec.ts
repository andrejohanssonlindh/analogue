// DK4.2: the kit sample library on the desk. A WAV file imports into IndexedDB and shows
// in the SAMPLES list; it is kept over a reload; it exports as 32-bit float stereo (the
// header checked byte by byte, the audio exactly what was imported); a file that is not a
// WAV is refused with a reason; Delete asks once more.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";

/** A mono 16-bit PCM WAV: `n` frames at `rate`, sample i = round(sin(i / 7) * 20000). */
function pcm16(n: number, rate: number): Buffer {
  const b = Buffer.alloc(44 + n * 2);
  b.write("RIFF", 0);
  b.writeUInt32LE(36 + n * 2, 4);
  b.write("WAVEfmt ", 8);
  b.writeUInt32LE(16, 16);
  b.writeUInt16LE(1, 20);
  b.writeUInt16LE(1, 22);
  b.writeUInt32LE(rate, 24);
  b.writeUInt32LE(rate * 2, 28);
  b.writeUInt16LE(2, 32);
  b.writeUInt16LE(16, 34);
  b.write("data", 36);
  b.writeUInt32LE(n * 2, 40);
  for (let i = 0; i < n; i++) b.writeInt16LE(Math.round(Math.sin(i / 7) * 20000), 44 + i * 2);
  return b;
}

async function open(page: Page) {
  await page.setViewportSize({ width: 1600, height: 1000 });
  // Start from an empty library (deleted from another page, so nothing holds it open).
  await page.goto("./");
  await page.evaluate(
    () =>
      new Promise<void>((res, rej) => {
        localStorage.clear();
        const r = indexedDB.deleteDatabase("kit-samples");
        r.onsuccess = () => res();
        r.onerror = () => rej(r.error);
      }),
  );
  await page.goto("./desk/");
}

test("SAMPLES: import a WAV, list it, keep it over a reload, export it as float WAV, delete it", async ({ page }) => {
  await open(page);
  const toggle = page.getByRole("button", { name: /^Samples: \d+/ });
  await expect(toggle).toHaveText(/^Samples: 0/);
  await toggle.click();
  const group = page.getByRole("group", { name: "Samples" });
  await expect(group.getByRole("list", { name: "Sample library" })).toContainText("No samples yet");
  const n = 22050;
  await group.locator('input[type="file"]').setInputFiles({ name: "tone.wav", mimeType: "audio/wav", buffer: pcm16(n, 44100) });
  const row = group.getByRole("listitem").filter({ hasText: "tone" });
  await expect(row.locator(".kit-samples-name")).toHaveText("tone");
  await expect(row.locator(".kit-samples-info")).toHaveText("0.50 s · 44.1 kHz · imported");
  await expect(group.getByRole("status")).toHaveText("Imported “tone” (0.50 s · 44.1 kHz).");
  await expect(toggle).toHaveText(/^Samples: 1/);
  // Kept over a reload.
  await page.reload();
  await page.getByRole("button", { name: /^Samples: 1/ }).click();
  await expect(group.getByRole("listitem").filter({ hasText: "tone" })).toBeVisible();
  // Export: a 32-bit float stereo WAV, the mono file on both sides, exactly.
  const dl = page.waitForEvent("download");
  await group.getByRole("button", { name: "Export tone" }).click();
  const d = await dl;
  expect(d.suggestedFilename()).toBe("tone.wav");
  const w = readFileSync(await d.path());
  expect(w.length).toBe(58 + n * 8);
  expect(w.toString("latin1", 0, 4)).toBe("RIFF");
  expect(w.readUInt32LE(4)).toBe(w.length - 8);
  expect(w.toString("latin1", 8, 16)).toBe("WAVEfmt ");
  expect(w.readUInt32LE(16)).toBe(18); // fmt chunk size (with cbSize)
  expect(w.readUInt16LE(20)).toBe(3); // IEEE float
  expect(w.readUInt16LE(22)).toBe(2); // channels
  expect(w.readUInt32LE(24)).toBe(44100);
  expect(w.readUInt32LE(28)).toBe(44100 * 8); // bytes a second
  expect(w.readUInt16LE(32)).toBe(8); // block align
  expect(w.readUInt16LE(34)).toBe(32); // bits
  expect(w.readUInt16LE(36)).toBe(0); // cbSize
  expect(w.toString("latin1", 38, 42)).toBe("fact");
  expect(w.readUInt32LE(46)).toBe(n);
  expect(w.toString("latin1", 50, 54)).toBe("data");
  expect(w.readUInt32LE(54)).toBe(n * 8);
  for (const i of [0, 1, 7, 1000, n - 1]) {
    const v = Math.fround(Math.round(Math.sin(i / 7) * 20000) / 32768);
    expect([w.readFloatLE(58 + i * 8), w.readFloatLE(62 + i * 8)]).toEqual([v, v]);
  }
  // Not a WAV: refused, with the reason.
  await group.locator('input[type="file"]').setInputFiles({ name: "notes.wav", mimeType: "audio/wav", buffer: Buffer.from("hello, not audio") });
  await expect(group.getByRole("status")).toHaveText("Not imported: not a WAV file.");
  await expect(page.getByRole("button", { name: /^Samples: 1/ })).toBeVisible();
  // Delete asks once more.
  await group.getByRole("button", { name: "Delete tone" }).click();
  await expect(group.getByRole("button", { name: "Delete tone" })).toHaveText("Sure?");
  await expect(group.getByRole("listitem").filter({ hasText: "tone" })).toBeVisible();
  await group.getByRole("button", { name: "Delete tone" }).click();
  await expect(group.getByRole("status")).toHaveText("Deleted “tone”.");
  await expect(page.getByRole("button", { name: /^Samples: 0/ })).toBeVisible();
  await expect(group.getByRole("list", { name: "Sample library" })).toContainText("No samples yet");
});

test("the library keeps float stereo exactly and reads 24-bit and extensible files", async ({ page }) => {
  await open(page);
  const out = await page.evaluate(async () => {
    const lib = (window as unknown as { desk: { samples: import("../src/kit/samples/library").SampleLibrary } }).desk.samples;
    const n = 1000;
    const l = Float32Array.from({ length: n }, (_, i) => Math.sin(i * 0.37) * 1.7);
    const r = Float32Array.from({ length: n }, (_, i) => (i % 3) - 1 + 1e-7 * i);
    const m = await lib.add({ name: "  a/b  ", kind: "take", rate: 48000, l, r, source: "Tape 1" });
    const s = (await lib.get(m.id))!;
    const same = (a: Float32Array, b: Float32Array) => a.length === b.length && a.every((v, i) => Object.is(v, b[i]));
    const exp = await lib.exportWav(m.id);
    // Back in through import: the same numbers.
    const back = await lib.importWav(exp.name, await exp.blob.arrayBuffer());
    const t = (await lib.get(back.id))!;
    // A 24-bit stereo WAVE_FORMAT_EXTENSIBLE file: 2 frames.
    const b = new ArrayBuffer(12 + 48 + 8 + 12);
    const v = new DataView(b);
    const tag = (o: number, s: string) => [...s].forEach((c, i) => v.setUint8(o + i, c.charCodeAt(0)));
    tag(0, "RIFF"); v.setUint32(4, b.byteLength - 8, true); tag(8, "WAVE");
    tag(12, "fmt "); v.setUint32(16, 40, true); v.setUint16(20, 0xfffe, true); v.setUint16(22, 2, true);
    v.setUint32(24, 96000, true); v.setUint32(28, 96000 * 6, true); v.setUint16(32, 6, true); v.setUint16(34, 24, true);
    v.setUint16(36, 22, true); v.setUint16(38, 24, true); v.setUint32(40, 3, true); v.setUint16(44, 1, true); // sub-format PCM
    tag(60, "data"); v.setUint32(64, 12, true);
    const s24 = (o: number, x: number) => { v.setUint8(o, x & 255); v.setUint8(o + 1, (x >> 8) & 255); v.setUint8(o + 2, (x >> 16) & 255); };
    s24(68, 0x400000); s24(71, -0x400000 & 0xffffff); s24(74, 0x7fffff); s24(77, -0x800000 & 0xffffff);
    const x = await lib.importWav("ext.wav", b);
    const xs = (await lib.get(x.id))!;
    return {
      meta: { name: m.name, kind: m.kind, frames: m.frames, rate: m.rate, source: m.source },
      same: same(s.l, l) && same(s.r, r),
      file: exp.name,
      roundTrip: same(t.l, l) && same(t.r, r) && t.rate === 48000,
      ext: [xs.rate, ...xs.l, ...xs.r],
      list: (await lib.list()).map((q) => q.name),
    };
  });
  expect(out.meta).toEqual({ name: "a/b", kind: "take", frames: 1000, rate: 48000, source: "Tape 1" });
  expect(out.same).toBe(true);
  expect(out.file).toBe("a_b.wav");
  expect(out.roundTrip).toBe(true);
  expect(out.ext).toEqual([96000, 0.5, 8388607 / 8388608, -0.5, -1]);
  expect(out.list.sort()).toEqual(["a/b", "a_b", "ext"]);
  // The list shows a take with where it came from.
  await page.getByRole("button", { name: /^Samples: 3/ }).click();
  await expect(page.getByRole("group", { name: "Samples" }).getByRole("listitem").filter({ hasText: /^a\/b/ }).locator(".kit-samples-info")).toHaveText("0.02 s · 48 kHz · take from Tape 1");
});
