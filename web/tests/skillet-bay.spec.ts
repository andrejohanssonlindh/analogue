// S4.5: Skillet's patch bay on its page and on the desk: the original's 8 × 4 grid in its
// order, outputs with inverted legends, gate inputs circled; cables and dummy plugs are
// part of a program (export and import round trip). Desktop and phone.
import { readFileSync } from "node:fs";
import { openPrograms } from "./support/programs";
import { JACKS } from "../src/instruments/skillet/controls.generated";
import { expect, test, type Page } from "@playwright/test";

const jack = (page: Page, id: string) => page.locator(`#patchbay [data-jack="${id}"]`);
const cables = (page: Page) => page.evaluate(() => window.skilletBay.get());

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => localStorage.clear());
});

for (const vp of [
  { name: "desktop", width: 1440, height: 900 },
  { name: "phone", width: 390, height: 844 },
]) {
  test(`${vp.name}: the 8 × 4 grid in the original's order, outputs inverted, gates circled`, async ({ page }) => {
    await page.setViewportSize({ width: vp.width, height: vp.height });
    await page.goto("./skillet/");
    await expect(page.locator('#patchbay [data-jack]:not([data-jack="none"])')).toHaveCount(32);
    expect(Math.max(...JACKS.map((j) => j.pos![0]))).toBe(8);
    expect(Math.max(...JACKS.map((j) => j.pos![1]))).toBe(4);
    // Row by row, left to right: each row's jacks sit level and in column order.
    for (let r = 1; r <= 8; r++) {
      const row = JACKS.filter((j) => j.pos![0] === r).sort((a, b) => a.pos![1] - b.pos![1]);
      const boxes = await Promise.all(row.map(async (j) => (await jack(page, j.id).boundingBox())!));
      for (let k = 1; k < boxes.length; k++) {
        expect(Math.abs(boxes[k].y - boxes[0].y)).toBeLessThan(2);
        expect(boxes[k].x).toBeGreaterThan(boxes[k - 1].x);
      }
    }
    await expect(page.locator("#patchbay .pb-name.out")).toHaveCount(JACKS.filter((j) => j.direction === "out").length);
    // Outputs inverted (S4.6b): the legend's colours swapped against an input's, the
    // background the bay's legend colour and the text the bay's background.
    const colours = (sel: string) =>
      page.locator(sel).first().evaluate((el) => {
        const c = getComputedStyle(el);
        const bay = getComputedStyle(el.closest(".patchbay")!);
        return { bg: c.backgroundColor, fg: c.color, bayBg: bay.backgroundColor, bayFg: bay.getPropertyValue("--pb-legend").trim() };
      });
    const out = await colours("#patchbay .pb-name.out");
    const inp = await colours("#patchbay .pb-name:not(.out)");
    expect(out.fg).toBe(out.bayBg);
    expect(out.bg).not.toBe(inp.bg);
    expect(out.fg).not.toBe(inp.fg);
    expect(inp.bg).toMatch(/rgba\(0, 0, 0, 0\)|transparent/);
    const gates = page.locator("#patchbay .pb-name.gate");
    await expect(gates).toHaveText(["GATE", "RUN/STOP", "RESET", "HOLD"].map((t) => new RegExp(t.replace("/", "\\/"), "i")));
    const ring = await gates.first().evaluate((el) => getComputedStyle(el).boxShadow);
    expect(ring).toMatch(/1\.5px/);
    // 44 px targets on phones (P11.5).
    if (vp.name === "phone") {
      const b = (await jack(page, "in_gate").boundingBox())!;
      expect(Math.min(b.width, b.height)).toBeGreaterThanOrEqual(44);
    }
  });
}

test("cables and dummy plugs are saved in a program: export, import", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./skillet/");
  await jack(page, "out_lfo_sq").click();
  await jack(page, "in_vco_lin_fm").click();
  await jack(page, "none").click();
  await jack(page, "in_ext_audio").click();
  expect(await cables(page)).toEqual({ in_ext_audio: "none", in_vco_lin_fm: "out_lfo_sq" });
  await openPrograms(page);
  const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("button", { name: "Export" }).click()]);
  const data = JSON.parse(readFileSync(await download.path(), "utf-8"));
  expect(data.format).toBe("skillet-patch");
  expect(data.cables).toEqual({ in_ext_audio: "none", in_vco_lin_fm: "out_lfo_sq" });
  data.name = "Imported plugs";
  data.cables = { in_mix_cv: "out_eg", in_vcf_cutoff: "none" };
  await page.locator("#program-import").setInputFiles({ name: "x.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(data)) });
  await expect(page.locator("#program-name")).toHaveText("Imported plugs");
  expect(await cables(page)).toEqual({ in_mix_cv: "out_eg", in_vcf_cutoff: "none" });
  await expect(page.locator("path.pb-dummy-stub[data-cable=in_vcf_cutoff]")).toHaveCount(1);
});

test("the desk's Skillet has the same bay: grid, legends, circled gates", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./desk/");
  await page.locator(".desk-add summary").click();
  await page.getByRole("button", { name: "Add Skillet" }).click();
  const s = page.locator('.slot[data-slot="0"]');
  await expect(s).toHaveAttribute("data-module", "skillet");
  await expect(s.locator(".pb-name.gate")).toHaveCount(4);
  await expect(s.locator('[data-jack]:not([data-jack="none"])')).toHaveCount(32);
  await expect(s.locator(".pb-name.out")).toHaveCount(JACKS.filter((j) => j.direction === "out").length);
});
