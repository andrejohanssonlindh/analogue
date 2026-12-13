// K4.2: the patch bay (web/src/kit/ui/patchbay.ts) on the Kettle page. Cables by drag,
// by tap or click (select, then target) and by keyboard; tap or Delete removes one; a
// new cable into a patched input replaces it. Desktop and phone sizes. Cables are part of
// a program: saved, restored after a reload, exported and imported (format version 2).
// No audio needed: the engine side is in kettle-audio.spec.ts. Phones: tap is tested in
// every browser, touch drag in Chromium (CDP touch events).
import { readFileSync } from "node:fs";
import { openPrograms } from "./support/programs";
import { expect, test, type Page } from "@playwright/test";

const jack = (page: Page, id: string) => page.locator(`[data-jack="${id}"]`);
const cables = (page: Page) => page.evaluate(() => window.kettleBay.get());
const listed = (page: Page) => page.locator(".pb-list li[data-cable]");
/** The cable list is a dropdown (D-077): open it. */
async function openList(page: Page): Promise<void> {
  const menu = page.locator(".pb-menu");
  if ((await menu.count()) && (await menu.getAttribute("open")) === null) await menu.locator("summary").click();
}

async function drag(page: Page, from: string, to: string) {
  await jack(page, from).scrollIntoViewIfNeeded();
  const a = (await jack(page, from).boundingBox())!;
  const b = (await jack(page, to).boundingBox())!;
  await page.mouse.move(a.x + a.width / 2, a.y + a.height / 2);
  await page.mouse.down();
  await page.mouse.move(a.x + a.width / 2 + 20, a.y + a.height / 2 + 10, { steps: 3 });
  await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2, { steps: 8 });
  await page.mouse.up();
}

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./kettle/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
});

test("every jack is there, labelled, with no cables at first", async ({ page }) => {
  await expect(page.locator('[data-jack][data-direction="in"]')).toHaveCount(15);
  await expect(page.locator('[data-jack][data-direction="out"]')).toHaveCount(9);
  await expect(page.getByRole("button", { name: "VCF Mod input" })).toBeVisible();
  await expect(page.getByRole("button", { name: "VCO 2 output" })).toBeVisible();
  await expect(page.locator(".pb-list")).toContainText("No cables");
  expect(await cables(page)).toEqual({});
});

test("drag from an output to an input connects; dragging back from an input works too", async ({ page }) => {
  await drag(page, "out_vco2", "in_vcf_mod");
  expect(await cables(page)).toEqual({ in_vcf_mod: "out_vco2" });
  await expect(listed(page)).toHaveText(["VCO 2 → VCF ModRemove"]);
  await expect(page.locator("path.pb-cable[data-cable=in_vcf_mod]")).toHaveCount(1);
  await expect(jack(page, "in_vcf_mod")).toHaveAttribute("data-patched", "true");
  await expect(jack(page, "out_vco2")).toHaveAttribute("data-patched", "true");
  await drag(page, "in_vco1_cv", "out_vcf_eg");
  expect(await cables(page)).toEqual({ in_vcf_mod: "out_vco2", in_vco1_cv: "out_vcf_eg" });
  // A drop on a jack of the same direction, or on nothing, changes nothing.
  await drag(page, "out_vca", "out_pitch");
  await drag(page, "in_tempo", "in_trigger");
  expect(Object.keys(await cables(page))).toHaveLength(2);
});

test("tap: select one jack, then the other; tap a patched input to remove; a new cable replaces", async ({ page }) => {
  await jack(page, "out_trigger").click();
  await expect(jack(page, "out_trigger")).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator(".pb-status")).toContainText("now choose an input");
  await jack(page, "in_adv_clock").click();
  expect(await cables(page)).toEqual({ in_adv_clock: "out_trigger" });
  await expect(jack(page, "out_trigger")).toHaveAttribute("aria-pressed", "false");
  // Input first works as well; it replaces the old cable.
  await jack(page, "in_adv_clock").click(); // patched: removes
  expect(await cables(page)).toEqual({});
  await jack(page, "in_adv_clock").click(); // unpatched: selects
  await jack(page, "out_vco1").click();
  expect(await cables(page)).toEqual({ in_adv_clock: "out_vco1" });
  await jack(page, "out_pitch").click();
  await jack(page, "in_adv_clock").click();
  expect(await cables(page)).toEqual({ in_adv_clock: "out_pitch" });
  // The list's Remove button.
  await openList(page);
  await page.getByRole("button", { name: "Remove cable Pitch → Adv/Clock" }).click();
  expect(await cables(page)).toEqual({});
});

test("keyboard: Enter selects and connects, Escape cancels, Delete removes", async ({ page }) => {
  await jack(page, "out_velocity").focus();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Escape");
  await expect(jack(page, "out_velocity")).toHaveAttribute("aria-pressed", "false");
  await page.keyboard.press("Space"); // selects it again
  await jack(page, "in_vca_cv").focus();
  await page.keyboard.press("Enter");
  expect(await cables(page)).toEqual({ in_vca_cv: "out_velocity" });
  await expect(page.locator(".pb-status")).toHaveText("Patched Velocity output to VCA CV input.");
  await page.keyboard.press("Delete");
  expect(await cables(page)).toEqual({});
  await expect(page.locator(".pb-status")).toHaveText("Removed the cable from Velocity output to VCA CV input.");
});

test("phone: tap to patch, cables listed, remove from the list; targets are 44 px", async ({ browser }) => {
  const ctx = await browser.newContext({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true });
  const page = await ctx.newPage();
  await page.goto("./kettle/");
  for (const s of await page.locator("[data-jack]").all()) {
    const b = (await s.boundingBox())!;
    expect(Math.min(b.width, b.height)).toBeGreaterThanOrEqual(44);
  }
  await jack(page, "out_vco2").tap();
  await jack(page, "in_fm_amount").tap();
  await jack(page, "out_vcf_eg").tap();
  await jack(page, "in_vcf_mod").tap();
  expect(await cables(page)).toEqual({ in_vcf_mod: "out_vcf_eg", in_fm_amount: "out_vco2" });
  await expect(listed(page)).toHaveCount(2);
  await openList(page);
  const rm = page.getByRole("button", { name: "Remove cable VCO 2 → 1→2 FM Amt" });
  expect((await rm.boundingBox())!.height).toBeGreaterThanOrEqual(44);
  await rm.tap();
  expect(await cables(page)).toEqual({ in_vcf_mod: "out_vcf_eg" });
  await ctx.close();
});

test("cables are part of a program: edited flag, save, reload, export, import", async ({ page }) => {
  await expect(page.locator("#program-edited")).toBeHidden();
  await drag(page, "out_vco2", "in_vco1_cv");
  await jack(page, "out_trigger").click();
  await jack(page, "in_tempo").click();
  await openPrograms(page);
  await page.getByLabel("Program name").fill("Cable test");
  await openPrograms(page);
  await page.getByRole("button", { name: "Save as" }).click();
  await expect(page.locator("#program-edited")).toBeHidden();
  // Changing only a cable marks the program edited.
  await openList(page);
  await page.getByRole("button", { name: "Remove cable Trigger → Tempo" }).click();
  await expect(page.locator("#program-edited")).toBeVisible();
  await page.reload();
  expect(await cables(page)).toEqual({});
  await openPrograms(page);
  await page.locator("#programs [role=option]").filter({ hasText: /^Cable test/ }).click();
  expect(await cables(page)).toEqual({ in_vco1_cv: "out_vco2", in_tempo: "out_trigger" });
  await expect(page.locator("path.pb-cable")).toHaveCount(2);
  await expect(page.locator("#program-edited")).toBeHidden();

  await openPrograms(page);

  const [download] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "Export" }).click(),
  ]);
  const data = JSON.parse(readFileSync(await download.path(), "utf-8"));
  expect(data.format).toBe("kettle-patch");
  expect(data.version).toBe(2);
  expect(data.cables).toEqual({ in_vco1_cv: "out_vco2", in_tempo: "out_trigger" });

  data.name = "Imported cables";
  data.cables = { in_run_stop: "out_vca_eg" };
  await page.locator("#program-import").setInputFiles({
    name: "x.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify(data)),
  });
  await expect(page.locator("#program-name")).toHaveText("Imported cables");
  expect(await cables(page)).toEqual({ in_run_stop: "out_vca_eg" });
  // A bad jack id is refused with the reason.
  data.cables = { in_nope: "out_vca" };
  await page.locator("#program-import").setInputFiles({
    name: "bad.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify(data)),
  });
  await expect(page.locator("#program-status")).toContainText("unknown input jack");
  // "cables": null is refused, as the Python and Rust models do (K4.4).
  data.cables = null;
  await page.locator("#program-import").setInputFiles({
    name: "null.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify(data)),
  });
  await expect(page.locator("#program-status")).toContainText("cables must be an object");
});

test("phone: a touch drag from an output to an input connects (Chromium touch events)", async ({ browser, browserName }) => {
  test.skip(browserName !== "chromium", "touch input is sent through the Chrome DevTools Protocol");
  const ctx = await browser.newContext({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true });
  const page = await ctx.newPage();
  await page.goto("./kettle/");
  await jack(page, "in_vco2_cv").scrollIntoViewIfNeeded();
  const a = (await jack(page, "out_vcf_eg").boundingBox())!;
  const b = (await jack(page, "in_vco2_cv").boundingBox())!;
  const cdp = await ctx.newCDPSession(page);
  const touch = (type: "touchStart" | "touchMove" | "touchEnd", x: number, y: number) =>
    cdp.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchEnd" ? [] : [{ x, y }] });
  const [x0, y0, x1, y1] = [a.x + a.width / 2, a.y + a.height / 2, b.x + b.width / 2, b.y + b.height / 2];
  await touch("touchStart", x0, y0);
  for (let k = 1; k <= 10; k++) await touch("touchMove", x0 + ((x1 - x0) * k) / 10, y0 + ((y1 - y0) * k) / 10);
  await touch("touchEnd", x1, y1);
  await expect.poll(() => cables(page)).toEqual({ in_vco2_cv: "out_vcf_eg" });
  await ctx.close();
});

test("a dummy plug breaks a normal: plugged, listed, saved as none, removed (S4.3)", async ({ page }) => {
  await expect(jack(page, "none")).toHaveAccessibleName("Dummy plug");
  await drag(page, "none", "in_vcf_mod");
  expect(await cables(page)).toEqual({ in_vcf_mod: "none" });
  await expect(jack(page, "in_vcf_mod")).toHaveAttribute("data-patched", "true");
  await expect(page.locator("path.pb-dummy-stub[data-cable=in_vcf_mod]")).toHaveCount(1);
  await openList(page);
  await expect(listed(page)).toHaveText(["Dummy plug → VCF ModRemove"]);
  // Tap: the plug, then an input; the engine gets it (debug reads it back as "none").
  await jack(page, "none").click();
  await jack(page, "in_tempo").click();
  expect(await cables(page)).toEqual({ in_tempo: "none", in_vcf_mod: "none" });
  // Saved in a program as "none".
  await openPrograms(page);
  const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("button", { name: "Export" }).click()]);
  const data = JSON.parse(readFileSync(await download.path(), "utf-8"));
  expect(data.cables).toEqual({ in_tempo: "none", in_vcf_mod: "none" });
  await page.keyboard.press("Escape");
  // Tap a plugged input to pull the plug.
  await jack(page, "in_vcf_mod").click();
  expect(await cables(page)).toEqual({ in_tempo: "none" });
  // A drag from an input to the dummy socket plugs it too.
  await drag(page, "in_vco1_cv", "none");
  expect(await cables(page)).toEqual({ in_tempo: "none", in_vco1_cv: "none" });
});
