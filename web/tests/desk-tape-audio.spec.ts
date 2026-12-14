// DK4.3: TAPE records into the sample library. The test pass-through's DC into TAPE at the
// desk's 120 BPM: a 1-bar take on the bar is 2.000 s to a sample and holds the input
// exactly; a FREE open take runs until REC again and is as long as the engine counted; the
// last take downloads as a WAV. Audio: Chromium (WebKit in CI).
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";

type Lib = import("../src/kit/samples/library").SampleLibrary;
type W = {
  desk: {
    samples: Lib;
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
        const it = (slot: number, kind: string, x: number) => ({ slot, kind, x, y: 0, midi: "off", theme: "desk" });
        localStorage.setItem("desk.v1", JSON.stringify({ items: [it(0, "probe", 0), it(1, "tape", 500)], theme: "black" }));
        localStorage.setItem("desk.audio.v1", JSON.stringify([{ from: 0, to: 1, gain: 1 }]));
        const r = indexedDB.deleteDatabase("kit-samples");
        r.onsuccess = () => res();
        r.onerror = () => rej(r.error);
      }),
  );
  await page.goto("./desk/");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => [0, 1].every((k) => !!(window as unknown as W).desk.slots[k]?.synth)), { timeout: 10_000 }).toBe(true);
  await page.evaluate(() => (window as unknown as W).desk.slots[0].synth!.set("dc", 0.25));
  return page.locator(".panel.look-pedal").filter({ hasText: "recorder" });
}

/** The library's takes: frames, rate, whether every value is `v` on both sides. */
const takes = (page: Page, v: number) =>
  page.evaluate(async (v) => {
    const lib = (window as unknown as W).desk.samples;
    const out = [];
    for (const m of await lib.list()) {
      const s = (await lib.get(m.id))!;
      out.push({ kind: m.kind, source: m.source, frames: m.frames, rate: m.rate, flat: s.l.every((x) => x === v) && s.r.every((x) => x === v) });
    }
    return out;
  }, v);

test("a 1-bar take at 120 BPM is 2.000 s to a sample, on the bar, the input exactly", async ({ page }) => {
  const panel = await open(page);
  const rate = await page.evaluate(() => (window as unknown as W).desk.ctx()!.sampleRate);
  await panel.locator('[data-control="bars"]').focus();
  await page.keyboard.press("Home");
  await page.keyboard.press("ArrowRight");
  await expect(panel.locator('[data-control="bars"] .ctl-value')).toHaveText("1 bar");
  const lines = panel.getByRole("group", { name: "Tape display" }).locator(".tape-line");
  // Armed while the transport is stopped; PLAY, and it starts on the next bar line.
  await panel.getByRole("button", { name: /^Tape Rec/ }).click();
  await expect(lines.first()).toHaveText("ARMED · waits for the bar");
  await expect(panel.locator(".tape-lamp")).toHaveClass(/\bblink\b/);
  await page.getByRole("group", { name: "Transport" }).getByRole("button", { name: /Play/ }).click();
  await expect(lines.first()).toHaveText("● REC", { timeout: 5000 });
  await expect(panel.locator(".tape-lamp")).toHaveAttribute("data-lit", "true");
  await expect(lines.first()).toHaveText("STOPPED", { timeout: 6000 });
  await expect(lines.nth(1)).toHaveText("1 take this session");
  await expect(lines.nth(2)).toHaveText(/^last take 2\.00 s · \d+(\.\d+)? kHz → Samples$/, { timeout: 5000 });
  const t = await takes(page, 0.25);
  expect(t).toHaveLength(1);
  const name = await page.locator(".desk-item").filter({ has: panel }).getByRole("heading").first().textContent();
  expect(name).toMatch(/^Tape \d+$/);
  expect(t[0]).toMatchObject({ kind: "take", source: name, rate, flat: true });
  expect(Math.abs(t[0].frames - 2 * rate)).toBeLessThanOrEqual(1);
  // It shows in the SAMPLES list as a take from this TAPE.
  await expect(page.getByRole("button", { name: /^Samples: 1/ })).toBeVisible();
  // The last take downloads as a WAV.
  const dl = page.waitForEvent("download");
  await panel.getByRole("button", { name: "Download last take" }).click();
  const d = await dl;
  // WebKit writes the download's spaces as underscores; the name is the same.
  const sp = (t: string) => t.replace(/ /g, "[ _]");
  expect(d.suggestedFilename()).toMatch(new RegExp(`^${sp(`${name} · `)}\\d\\d_\\d\\d_\\d\\d\\.wav$`));
  const w = readFileSync(await d.path());
  expect([w.toString("latin1", 0, 4), w.toString("latin1", 8, 12), w.readUInt16LE(20), w.readUInt16LE(22), w.readUInt32LE(24), w.readUInt32LE(46)]).toEqual([
    "RIFF",
    "WAVE",
    3,
    2,
    rate,
    t[0].frames,
  ]);
  expect(w.readFloatLE(58)).toBe(0.25);
});

test("a FREE open take runs until REC again, as long as the engine counted", async ({ page }) => {
  const panel = await open(page);
  await panel.getByRole("button", { name: "Tape Sync" }).click();
  const rec = panel.getByRole("button", { name: /^Tape Rec/ });
  await rec.click();
  const lines = panel.getByRole("group", { name: "Tape display" }).locator(".tape-line");
  await expect(lines.first()).toHaveText("● REC");
  await expect(lines.nth(1)).toHaveText(/^00:01\.\d$/, { timeout: 5000 });
  await rec.click();
  await expect(lines.first()).toHaveText("STOPPED");
  await expect(lines.nth(2)).toHaveText(/^last take 1\.\d\d s/, { timeout: 5000 });
  const counted = await page.evaluate(() => (window as unknown as W).desk.slots[1].synth!.indicators[6]);
  const t = await takes(page, 0.25);
  expect(t).toHaveLength(1);
  expect(t[0].frames).toBe(counted);
  expect(t[0].flat).toBe(true);
});
