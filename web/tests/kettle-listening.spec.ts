// K5.2: Kettle's listening page (web/kettle/listen/) lists every factory program with its
// render (built by tools/build_audition.py), and the programs are in the Kettle page's
// program list. Live play is in kettle-audio.spec.ts.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { openPrograms } from "./support/programs";
import { expect, test } from "@playwright/test";

const index = JSON.parse(readFileSync(fileURLToPath(new URL("../../presets/kettle/index.json", import.meta.url)), "utf-8"));

test("the listening page lists every program with a playable render", async ({ page, request }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto("./kettle/listen/");
  await expect(page.locator("h1")).toContainText("Listening");
  const rows = page.locator(".aud-preset");
  await expect(rows).toHaveCount(index.presets.length);
  expect(index.presets.length).toBe(12);
  for (const e of index.presets) {
    const row = rows.filter({ has: page.locator(".aud-name", { hasText: new RegExp(`^${e.name}$`) }) });
    await expect(row).toHaveCount(1);
    const src = await row.locator("audio").getAttribute("src");
    expect(new URL(src!, page.url()).pathname).toMatch(/\/audition\/kettle\/.+\.wav$/);
    const res = await request.get(new URL(src!, page.url()).href);
    expect(res.status(), src!).toBe(200);
    const body = await res.body();
    expect(body.subarray(0, 4).toString("latin1"), src!).toBe("RIFF");
    expect(body.length, src!).toBeGreaterThan(48_000 * 2);
  }
  expect(errors).toEqual([]);
});

test("the factory programs are in the Kettle page's program list, with their cables", async ({ page }) => {
  await page.goto("./kettle/");
  const list = page.locator("#programs [role=option]");
  await expect(list).toHaveCount(index.presets.length);
  await openPrograms(page);
  await list.filter({ hasText: /^Filter Melody/ }).click();
  expect(await page.evaluate(() => window.kettleBay.get())).toEqual({ in_vcf_mod: "out_pitch" });
  await openPrograms(page);
  await list.filter({ hasText: /^Deep Kick/ }).click();
  expect(await page.evaluate(() => window.kettleBay.get())).toEqual({});
  await expect(page.getByRole("link", { name: "listening page" })).toHaveAttribute("href", "listen/");
});
