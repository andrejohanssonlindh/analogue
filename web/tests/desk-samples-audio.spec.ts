// DK4.2: a library sample reaches an engine. A 4 s stereo sample (48 kHz) from the
// library goes into the test pedal's sample slot, written straight into the engine's own
// storage between quanta (ABI 11), and reads back bit for bit; one longer than the slot
// holds is refused with the reason, leaving the slot as it was. Audio: Chromium (WebKit
// in CI).
import { expect, test } from "@playwright/test";

type Lib = import("../src/kit/samples/library").SampleLibrary;
type W = {
  desk: {
    samples: Lib;
    loadSample(slot: number, k: number, id: number): Promise<void>;
    slots: { synth?: { getSample(k: number): Promise<{ l: Float32Array; r: Float32Array; rate: number }> } }[];
  };
};

test("a 4 s sample reaches a test engine intact", async ({ page }) => {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    localStorage.setItem("desk.v1", JSON.stringify({ items: [{ slot: 0, kind: "thru", x: 0, y: 0, midi: "off", theme: "desk" }], theme: "black" }));
  });
  await page.reload();
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => !!(window as unknown as W).desk.slots[0]?.synth), { timeout: 10_000 }).toBe(true);
  const out = await page.evaluate(async () => {
    const d = (window as unknown as W).desk;
    const n = 4 * 48000;
    // Every bit pattern matters: values over the whole float range, both signs, tiny ones.
    const l = Float32Array.from({ length: n }, (_, i) => Math.sin(i * 0.0137) * (1 + (i % 5)));
    const r = Float32Array.from({ length: n }, (_, i) => ((i * 2654435761) % 1000003) / 1000003 - 0.5 + (i % 11 === 0 ? 1e-30 : 0));
    const m = await d.samples.add({ name: "four", kind: "import", rate: 48000, l, r });
    await d.loadSample(0, 0, m.id);
    const s = await d.slots[0].synth!.getSample(0);
    const bits = (a: Float32Array) => new Uint32Array(a.buffer, a.byteOffset, a.length);
    const same = (a: Float32Array, b: Float32Array) => a.length === b.length && bits(a).every((v, i) => v === bits(b)[i]);
    // Too long for the slot (10 s): refused, the slot keeps the 4 s sample.
    const big = await d.samples.add({ name: "long", kind: "import", rate: 48000, l: new Float32Array(480_001), r: new Float32Array(480_001) });
    const refused = await d.loadSample(0, 0, big.id).then(
      () => "",
      (e: Error) => e.message,
    );
    const after = await d.slots[0].synth!.getSample(0);
    return { frames: s.l.length, rate: s.rate, same: same(s.l, l) && same(s.r, r), refused, kept: same(after.l, l) && same(after.r, r) };
  });
  expect(out).toEqual({ frames: 192000, rate: 48000, same: true, refused: expect.stringMatching(/sample slot 0: no room for 480001 frames$/), kept: true });
});
