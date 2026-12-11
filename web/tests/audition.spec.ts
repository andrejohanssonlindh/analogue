// P5.10: the filter audition page loads, lists every rendered clip from its manifest,
// and every audio file and spectrogram is served and decodes.
import { expect, test } from "@playwright/test";

interface Clip {
  id: string;
  audio: string;
  image: string;
  seconds: number;
}

test("filter audition page lists every clip and all files load", async ({ page, request }) => {
  const failed: string[] = [];
  const errors: string[] = [];
  page.on("response", (r) => {
    if (r.status() >= 400) failed.push(`${r.status()} ${r.url()}`);
  });
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => {
    if (m.type() === "error") errors.push(m.text());
  });

  const response = await page.goto("./audition/filter.html");
  expect(response?.status()).toBe(200);
  await expect(page.getByRole("heading", { level: 1 })).toContainText("Filter audition");

  // The page sits at <base>audition/filter.html; clip files at <base>audition/filter/.
  const dir = new URL("filter/", page.url());
  const manifestUrl = new URL("manifest.json", dir).href;
  const manifest = (await (await request.get(manifestUrl)).json()) as { clips: Clip[] };
  expect(manifest.clips.length).toBeGreaterThanOrEqual(10);

  // One player per clip, in manifest order.
  const players = page.locator("audio[data-clip]");
  await expect(players).toHaveCount(manifest.clips.length);
  expect(await players.evaluateAll((els) => els.map((e) => e.getAttribute("data-clip")))).toEqual(
    manifest.clips.map((c) => c.id),
  );

  // Every file is served; every WAV decodes to the length the manifest states.
  for (const c of manifest.clips) {
    for (const f of [c.audio, c.image]) {
      const r = await request.get(new URL(f, dir).href);
      expect(r.status(), f).toBe(200);
    }
    // Duration from the RIFF header everywhere; also decoded where the browser can
    // (Playwright's WebKit on Windows has no Web Audio).
    const { header, decoded } = await page.evaluate(async (src) => {
      const buf = await (await fetch(src)).arrayBuffer();
      const v = new DataView(buf);
      const tag = (o: number) => String.fromCharCode(...new Uint8Array(buf, o, 4));
      if (tag(0) !== "RIFF" || tag(8) !== "WAVE") return { header: -1, decoded: null };
      let o = 12;
      let rate = 0;
      let blockAlign = 0;
      let dataLen = 0;
      while (o + 8 <= buf.byteLength) {
        const id = tag(o);
        const len = v.getUint32(o + 4, true);
        if (id === "fmt ") {
          rate = v.getUint32(o + 12, true);
          blockAlign = v.getUint16(o + 20, true);
        } else if (id === "data") dataLen = len;
        o += 8 + len + (len % 2);
      }
      const header = rate && blockAlign ? dataLen / blockAlign / rate : -1;
      let decoded: number | null = null;
      if (typeof OfflineAudioContext !== "undefined") {
        const ctx = new OfflineAudioContext(1, 1, 48000);
        decoded = (await ctx.decodeAudioData(buf)).duration;
      }
      return { header, decoded };
    }, new URL(c.audio, dir).href);
    for (const seconds of [header, decoded ?? header]) {
      expect(Math.abs(seconds - c.seconds), c.id).toBeLessThan(0.01);
    }
  }

  expect(failed).toEqual([]);
  expect(errors).toEqual([]);
});

// P5.13a: the listening guide lists every pair (two players each) and its files load.
test("listening guide lists every pair and all files load", async ({ page, request }) => {
  const failed: string[] = [];
  const errors: string[] = [];
  page.on("response", (r) => {
    if (r.status() >= 400) failed.push(`${r.status()} ${r.url()}`);
  });
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => {
    if (m.type() === "error") errors.push(m.text());
  });
  const response = await page.goto("./audition/guide.html");
  expect(response?.status()).toBe(200);
  await expect(page.getByRole("heading", { level: 1 })).toContainText("Listening guide");
  const dir = new URL("guide/", page.url());
  const manifest = (await (await request.get(new URL("manifest.json", dir).href)).json()) as {
    pairs: { id: string; natural: boolean; clips: Clip[] }[];
  };
  expect(manifest.pairs.length).toBeGreaterThanOrEqual(8);
  const ids = manifest.pairs.flatMap((p) => p.clips.map((c) => c.id));
  const players = page.locator("audio[data-clip]");
  await expect(players).toHaveCount(ids.length);
  expect(await players.evaluateAll((els) => els.map((e) => e.getAttribute("data-clip")))).toEqual(ids);
  await expect(page.locator(".tag", { hasText: "natural, wanted" })).toHaveCount(
    manifest.pairs.filter((p) => p.natural).length,
  );
  for (const p of manifest.pairs) {
    for (const c of p.clips) {
      for (const f of [c.audio, c.image]) {
        const r = await request.get(new URL(f, dir).href);
        expect(r.status(), f).toBe(200);
      }
    }
  }
  // The filter audition links here.
  await page.goto("./audition/filter.html");
  await expect(page.getByRole("link", { name: "listening guide" })).toHaveAttribute("href", "./guide.html");
  expect(failed).toEqual([]);
  expect(errors).toEqual([]);
});
