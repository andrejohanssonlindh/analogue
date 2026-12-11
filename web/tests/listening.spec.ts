// P14.1: the listening page (web/audition/index.html) for the final session (H4).
// Every factory preset is listed with its render (all files present and playable WAV)
// and can be played live through the engine with the same demo phrase.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";

const index = JSON.parse(readFileSync(fileURLToPath(new URL("../../presets/index.json", import.meta.url)), "utf-8"));

test("lists every preset with its render; every file is present", async ({ page, request }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto("./audition/");
  await expect(page.locator("h1")).toContainText("Listening");
  const rows = page.locator(".aud-preset");
  await expect(rows).toHaveCount(index.presets.length);
  for (const e of index.presets) {
    const row = rows.filter({ has: page.locator(".aud-name", { hasText: new RegExp(`^${e.name}$`) }) });
    await expect(row).toHaveCount(1);
    const src = await row.locator("audio").getAttribute("src");
    expect(src, e.name).toBeTruthy();
    const res = await request.get(new URL(src!, page.url()).href);
    expect(res.status(), src!).toBe(200);
    const body = await res.body();
    expect(body.subarray(0, 4).toString("latin1"), src!).toBe("RIFF");
    expect(body.subarray(8, 12).toString("latin1"), src!).toBe("WAVE");
    expect(body.length, src!).toBeGreaterThan(48_000 * 2); // over a second of 16-bit audio
  }
  expect(errors).toEqual([]);
});

test("a render plays in the page's audio element", async ({ page }) => {
  await page.goto("./audition/");
  const audio = page.locator(".aud-preset audio").first();
  const duration = await audio.evaluate(async (a: HTMLAudioElement) => {
    a.preload = "auto";
    a.load();
    await new Promise((r, j) => {
      a.addEventListener("loadedmetadata", r, { once: true });
      a.addEventListener("error", () => j(new Error("audio error")), { once: true });
    });
    return a.duration;
  });
  expect(duration).toBeGreaterThan(1);
});
