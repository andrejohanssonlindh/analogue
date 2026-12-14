// C4.2: Colander's patch bay on its page and on the desk: the original's 8 × 4 grid in its
// order, outputs with inverted legends, MIDI IN a socket that takes no cable; cables and
// dummy plugs are part of a program (export and import round trip). Desktop and phone.
import { readFileSync } from "node:fs";
import { openPrograms } from "./support/programs";
import { JACKS } from "../src/instruments/colander/controls.generated";
import { expect, test, type Page } from "@playwright/test";

const jack = (page: Page, id: string) => page.locator(`#patchbay [data-jack="${id}"]`);
const cables = (page: Page) => page.evaluate(() => window.colanderBay.get());
const outs = JACKS.filter((j) => j.direction === "out").length;

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => localStorage.clear());
});

for (const vp of [
  { name: "desktop", width: 1440, height: 900 },
  { name: "phone", width: 390, height: 844 },
]) {
  test(`${vp.name}: the 8 × 4 grid in the original's order, outputs inverted, MIDI IN fixed`, async ({ page }) => {
    await page.setViewportSize({ width: vp.width, height: vp.height });
    await page.goto("./colander/");
    // 31 cable jacks and the MIDI IN socket.
    await expect(page.locator('#patchbay [data-jack]:not([data-jack="none"])')).toHaveCount(31);
    await expect(page.locator('#patchbay [data-fixed-jack="in_midi"]')).toHaveCount(1);
    expect(Math.max(...JACKS.map((j) => j.pos![0]))).toBe(8);
    expect(Math.max(...JACKS.map((j) => j.pos![1]))).toBe(4);
    const box = (id: string) =>
      page.locator(`#patchbay [data-jack="${id}"], #patchbay [data-fixed-jack="${id}"]`).boundingBox();
    for (let r = 1; r <= 8; r++) {
      const row = JACKS.filter((j) => j.pos![0] === r).sort((a, b) => a.pos![1] - b.pos![1]);
      const boxes = await Promise.all(row.map(async (j) => (await box(j.id))!));
      for (let k = 1; k < boxes.length; k++) {
        expect(Math.abs(boxes[k].y - boxes[0].y)).toBeLessThan(2);
        expect(boxes[k].x).toBeGreaterThan(boxes[k - 1].x);
      }
    }
    await expect(page.locator("#patchbay .pb-name.out")).toHaveCount(outs);
    const colours = (sel: string) =>
      page.locator(sel).first().evaluate((el) => {
        const c = getComputedStyle(el);
        return { bg: c.backgroundColor, fg: c.color, bayBg: getComputedStyle(el.closest(".patchbay")!).backgroundColor };
      });
    const out = await colours("#patchbay .pb-name.out");
    const inp = await colours("#patchbay .pb-name.in");
    expect(out.fg).toBe(out.bayBg);
    expect(out.bg).not.toBe(inp.bg);
    if (vp.name === "phone") {
      const b = (await jack(page, "in_vco1").boundingBox())!;
      expect(Math.min(b.width, b.height)).toBeGreaterThanOrEqual(44);
    }
  });
}

test("cables and dummy plugs are saved in a program: export, import", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./colander/");
  await jack(page, "out_vcf_eg").click();
  await jack(page, "in_vco1_pwm").click();
  await jack(page, "none").click();
  await jack(page, "in_cutoff").click();
  expect(await cables(page)).toEqual({ in_cutoff: "none", in_vco1_pwm: "out_vcf_eg" });
  await openPrograms(page);
  const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("button", { name: "Export" }).click()]);
  const data = JSON.parse(readFileSync(await download.path(), "utf-8"));
  expect(data.format).toBe("colander-patch");
  expect(data.cables).toEqual({ in_cutoff: "none", in_vco1_pwm: "out_vcf_eg" });
  data.name = "Imported plugs";
  data.cables = { in_vca: "out_seq1", in_rhythm1: "none" };
  await page.locator("#program-import").setInputFiles({ name: "x.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(data)) });
  await expect(page.locator("#program-name")).toHaveText("Imported plugs");
  expect(await cables(page)).toEqual({ in_vca: "out_seq1", in_rhythm1: "none" });
  await expect(page.locator("path.pb-dummy-stub[data-cable=in_rhythm1]")).toHaveCount(1);
});

test("the desk's Colander has the same bay", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./desk/");
  await page.locator(".desk-add summary").click();
  await page.getByRole("button", { name: "Add Colander" }).click();
  const s = page.locator('.slot[data-slot="0"]');
  await expect(s).toHaveAttribute("data-module", "colander");
  await expect(s.locator('[data-jack]:not([data-jack="none"])')).toHaveCount(31);
  await expect(s.locator(".pb-name.out")).toHaveCount(outs);
});
