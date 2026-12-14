// DK7.3: REEL records each channel apart. Two test pass-throughs with DC 0.25 and -0.5 into
// REEL's channels 1 and 2, REEL into a TAPE: a 1-bar take at the desk's 120 BPM gives each
// channel its own input exactly, 2.000 s to a sample and the same length on both, and TAPE
// records their sum (REEL's output). The take downloads as one ZIP of the channels' WAVs,
// named after the channels. A disarmed channel is not kept. Audio: Chromium (WebKit in CI).
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";

type Lib = import("../src/kit/samples/library").SampleLibrary;
type W = {
  desk: {
    samples: Lib;
    view: { set(v: object): void };
    ctx(): AudioContext | undefined;
    slots: { synth?: { set(id: string, v: number): void; indicators: readonly number[] } }[];
  };
};

async function open(page: Page) {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./");
  await page.evaluate(
    () =>
      new Promise<void>((res, rej) => {
        localStorage.clear();
        const it = (slot: number, kind: string, x: number, y = 0) => ({ slot, kind, x, y, midi: "off", theme: "desk" });
        localStorage.setItem("desk.v1", JSON.stringify({ items: [it(0, "probe", 480), it(1, "reel", 0), it(2, "probe", 480, 250), it(3, "tape", 480, 500)], theme: "black" }));
        localStorage.setItem(
          "desk.audio.v1",
          JSON.stringify([
            { from: 0, to: 1, gain: 1 },
            { from: 2, to: 1, gain: 1, port: 1 },
            { from: 1, to: 3, gain: 1 },
          ]),
        );
        const r = indexedDB.deleteDatabase("kit-samples");
        r.onsuccess = () => res();
        r.onerror = () => rej(r.error);
      }),
  );
  await page.goto("./desk/");
  // The test pass-throughs are wide: at 80 % nothing covers another item.
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: 10, zoom: 0.8 }));
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => [0, 1, 2, 3].every((k) => !!(window as unknown as W).desk.slots[k]?.synth)), { timeout: 10_000 }).toBe(true);
  await page.evaluate(() => {
    const s = (window as unknown as W).desk.slots;
    s[0].synth!.set("dc", 0.25);
    s[2].synth!.set("dc", -0.5);
  });
  return {
    reel: page.locator(".panel.look-pedal").filter({ hasText: "multitrack recorder" }),
    tape: page.locator(".panel.look-pedal").filter({ hasText: /^(?!.*multitrack).*recorder/ }),
  };
}

/** The library's takes: name, frames, rate, and the one value both sides hold (or null). */
const takes = (page: Page) =>
  page.evaluate(async () => {
    const lib = (window as unknown as W).desk.samples;
    const out = [];
    for (const m of await lib.list()) {
      const s = (await lib.get(m.id))!;
      const v = s.l[0];
      out.push({ name: m.name, source: m.source, frames: m.frames, rate: m.rate, flat: s.l.every((x) => x === v) && s.r.every((x) => x === v) ? v : null });
    }
    return out.sort((a, b) => a.name.localeCompare(b.name));
  });

/** A stored ZIP's entries: name and data. */
function unzip(buf: Buffer): { name: string; data: Buffer }[] {
  const out = [];
  let at = 0;
  while (buf.readUInt32LE(at) === 0x04034b50) {
    expect(buf.readUInt16LE(at + 8), "stored").toBe(0);
    const size = buf.readUInt32LE(at + 18);
    const n = buf.readUInt16LE(at + 26);
    const extra = buf.readUInt16LE(at + 28);
    const name = buf.toString("utf8", at + 30, at + 30 + n);
    const data = buf.subarray(at + 30 + n + extra, at + 30 + n + extra + size);
    out.push({ name, data });
    at += 30 + n + extra + size;
  }
  expect(buf.readUInt32LE(at), "the central directory follows").toBe(0x02014b50);
  return out;
}

test("a 1-bar take: each channel its own input, 2.000 s on every channel; TAPE after REEL records the sum; one ZIP", async ({ page }) => {
  const { reel, tape } = await open(page);
  const rate = await page.evaluate(() => (window as unknown as W).desk.ctx()!.sampleRate);
  for (const p of [reel, tape]) {
    await p.locator('[data-control="bars"]').focus();
    await page.keyboard.press("Home");
    await page.keyboard.press("ArrowRight");
    await expect(p.locator('[data-control="bars"] .ctl-value')).toHaveText("1 bar");
  }
  await reel.getByRole("textbox", { name: "Channel 2 name" }).fill("Low");
  const lines = reel.getByRole("group", { name: "Reel display" }).locator(".tape-line");
  await reel.getByRole("button", { name: /^Reel Rec/ }).click();
  await tape.getByRole("button", { name: /^Tape Rec/ }).click();
  await expect(lines.first()).toHaveText("ARMED · waits for the bar · 2 of 2 armed");
  // Channels stay put while armed.
  await expect(reel.getByRole("button", { name: "Remove channel 1" })).toBeDisabled();
  await expect(reel.getByRole("button", { name: "Add a channel" })).toBeDisabled();
  await page.getByRole("group", { name: "Transport" }).getByRole("button", { name: /Play/ }).click();
  await expect(lines.first()).toHaveText(/^● REC/, { timeout: 5000 });
  await expect(lines.first()).toHaveText(/^STOPPED/, { timeout: 6000 });
  await expect(lines.nth(2)).toHaveText(/^last take: 2 channels, 2\.00 s · \d+(\.\d+)? kHz → Samples$/, { timeout: 5000 });
  await expect.poll(async () => (await takes(page)).length, { timeout: 5000 }).toBe(3);
  const t = await takes(page);
  expect(t.map((x) => [x.name.replace(/ · \d\d:\d\d:\d\d$/, ""), x.source, x.flat])).toEqual([
    ["Reel 2 · Low", "Reel 2", -0.5],
    ["Reel 2 · Test pass-through 1", "Reel 2", 0.25],
    ["Tape 4", "Tape 4", -0.25],
  ]);
  expect(t[0].frames).toBe(t[1].frames);
  expect(Math.abs(t[0].frames - 2 * rate)).toBeLessThanOrEqual(1);
  // The take as one ZIP: a WAV per channel, named after it.
  const dl = page.waitForEvent("download");
  await reel.getByRole("button", { name: "Download take (ZIP)" }).click();
  const d = await dl;
  expect(d.suggestedFilename()).toMatch(/^Reel[ _]2[ _]take[ _]1[ _].*\.zip$/);
  const files = unzip(readFileSync(await d.path()));
  expect(files.map((f) => f.name)).toEqual(["Test pass-through 1.wav", "Low.wav"]);
  for (const [f, v] of [
    [files[0], 0.25],
    [files[1], -0.5],
  ] as const) {
    expect([f.data.toString("latin1", 0, 4), f.data.readUInt16LE(20), f.data.readUInt16LE(22), f.data.readUInt32LE(24), f.data.readUInt32LE(46)]).toEqual(["RIFF", 3, 2, rate, t[0].frames]);
    expect(f.data.readFloatLE(58)).toBe(v);
  }
});

test("a disarmed channel is not kept; a FREE open take runs until REC again", async ({ page }) => {
  const { reel } = await open(page);
  await reel.getByRole("button", { name: "Arm channel 1" }).click();
  await reel.getByRole("button", { name: "Reel Sync" }).click();
  const rec = reel.getByRole("button", { name: /^Reel Rec/ });
  const lines = reel.getByRole("group", { name: "Reel display" }).locator(".tape-line");
  await rec.click();
  await expect(lines.first()).toHaveText("● REC · 1 of 2 armed");
  await expect(lines.nth(1)).toHaveText(/^00:01\.\d$/, { timeout: 5000 });
  await rec.click();
  await expect(lines.first()).toHaveText(/^STOPPED/);
  await expect(lines.nth(2)).toHaveText(/^last take: 1 channel, 1\.\d\d s/, { timeout: 5000 });
  const counted = await page.evaluate(() => (window as unknown as W).desk.slots[1].synth!.indicators[4]);
  const t = await takes(page);
  expect(t).toHaveLength(1);
  expect(t[0]).toMatchObject({ source: "Reel 2", frames: counted, flat: -0.5 });
  expect(t[0].name).toMatch(/^Reel 2 · Test pass-through 3 · /);
});
