// C5.2: Colander's listening page (web/colander/listen/) lists every factory program with
// its render (built by tools/build_audition.py), and the programs are in the Colander
// page's program list.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { openPrograms } from "./support/programs";
import { expect, test } from "@playwright/test";

const index = JSON.parse(readFileSync(fileURLToPath(new URL("../../presets/colander/index.json", import.meta.url)), "utf-8"));

test("the listening page lists every program with a playable render", async ({ page, request }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto("./colander/listen/");
  await expect(page.locator("h1")).toContainText("Listening");
  const rows = page.locator(".aud-preset");
  await expect(rows).toHaveCount(index.presets.length);
  expect(index.presets.length).toBe(12);
  for (const e of index.presets) {
    const row = rows.filter({ has: page.locator(".aud-name", { hasText: new RegExp(`^${e.name}$`) }) });
    await expect(row).toHaveCount(1);
    const src = await row.locator("audio").getAttribute("src");
    expect(new URL(src!, page.url()).pathname).toMatch(/\/audition\/colander\/.+\.wav$/);
    const res = await request.get(new URL(src!, page.url()).href);
    expect(res.status(), src!).toBe(200);
    const body = await res.body();
    expect(body.subarray(0, 4).toString("latin1"), src!).toBe("RIFF");
    expect(body.length, src!).toBeGreaterThan(48_000 * 2);
  }
  expect(errors).toEqual([]);
});

test("the factory programs are in the Colander page's program list", async ({ page }) => {
  await page.goto("./colander/");
  const list = page.locator("#programs [role=option]");
  await expect(list).toHaveCount(index.presets.length);
  await openPrograms(page);
  await list.filter({ hasText: /^Just Fifths/ }).click();
  await expect(page.locator("#program-name")).toHaveText("Just Fifths");
  // 12-JI is QUANTIZE's fourth position.
  await expect.poll(() => page.evaluate(() => window.colanderPanel.get("quantize"))).toBe(3);
  await expect(page.getByRole("link", { name: "listening page" })).toHaveAttribute("href", "listen/");
});
