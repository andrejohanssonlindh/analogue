// S5.2: Skillet's pattern memory survives a reload (localStorage, stored after each save
// in the engine), exports and imports as a whole as a file, and refuses bad files. A
// program carries the active pattern, not the memory (D-113).
import { readFileSync } from "node:fs";
import { openPrograms } from "./support/programs";
import { expect, test, type Page } from "@playwright/test";

const KEY = "skillet.memory.v1";
/** Step 1's note in the pattern layout (crates/skillet pattern.rs): header 4, then 7 per step. */
const NOTE1 = 4;
const PATTERN_LEN = 228;

async function start(page: Page) {
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
}
const press = (page: Page, id: string, v: number) => page.evaluate(([i, x]) => window.skilletPanel.set(i as string, x as number, true), [id, v]);
async function combo(page: Page, ids: string[]) {
  for (const id of ids) await press(page, id, 1);
  for (const id of [...ids].reverse()) await press(page, id, 0);
}
const getData = (page: Page, k: number) => page.evaluate((i) => window.skilletRuntime.synth!.getData(i), k);
const setData = (page: Page, k: number, v: number[]) => page.evaluate(([i, x]) => window.skilletRuntime.synth!.setData(i as number, x as number[]), [k, v] as const);

test("a save to bank 2 pattern 5 is there after a reload", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./skillet/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await start(page);
  const pat = await getData(page, 0);
  pat[NOTE1] = 1.5; // step 1 at +0.5 V
  await setData(page, 0, pat);
  // SHIFT + RUN/STOP held a second: save; BANK + step 2, SHIFT + step 5; SHIFT + RUN/STOP.
  await press(page, "shift", 1);
  await press(page, "run_stop", 1);
  await page.waitForTimeout(1300);
  await press(page, "run_stop", 0);
  await press(page, "shift", 0);
  await combo(page, ["pattern_bank", "step_2"]);
  await combo(page, ["shift", "step_5"]);
  await combo(page, ["shift", "run_stop"]);
  await expect
    .poll(() => page.evaluate((k) => JSON.parse(localStorage.getItem(k) ?? "null")?.data?.bank_2?.[4 * 228 + 4], KEY))
    .toBe(1.5);
  await page.reload();
  await start(page);
  // The page puts the memory back just after the engine starts: wait for it (CI's WebKit
  // read it before it arrived).
  await expect.poll(async () => (await getData(page, 2))[4 * PATTERN_LEN + NOTE1], { message: "bank 2 back in the engine" }).toBe(1.5);
  expect((await getData(page, 0))[NOTE1], "the active pattern is the program's").toBe(0);
  // SHIFT + PATTERN + step 2: bank 2; PATTERN + step 5: pattern 5. Same steps.
  await combo(page, ["shift", "pattern_bank", "step_2"]);
  await combo(page, ["pattern_bank", "step_5"]);
  await expect.poll(async () => (await getData(page, 0))[NOTE1]).toBe(1.5);
});

test("memory export and import; bad files are refused", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./skillet/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await start(page);
  const bank = await getData(page, 8);
  bank[7 * PATTERN_LEN + NOTE1] = 2;
  await setData(page, 8, bank);
  await page.locator(".settings-open").click();
  const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("button", { name: "Export memory" }).click()]);
  const file = JSON.parse(readFileSync(await download.path(), "utf-8"));
  expect(file.format).toBe("skillet-memory");
  expect(Object.keys(file.data)).toEqual(["bank_1", "bank_2", "bank_3", "bank_4", "bank_5", "bank_6", "bank_7", "bank_8"]);
  expect(file.data.bank_8[7 * PATTERN_LEN + NOTE1]).toBe(2);
  // Import into a fresh engine state.
  file.data.bank_3[NOTE1] = -0.5;
  const input = page.locator("#memory-import");
  await input.setInputFiles({ name: "m.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(file)) });
  await expect(page.locator("#memory-status")).toHaveText("Imported m.json: 64 locations.");
  expect((await getData(page, 3))[NOTE1]).toBe(-0.5);
  expect(JSON.parse((await page.evaluate((k) => localStorage.getItem(k), KEY))!).data.bank_3[NOTE1]).toBe(-0.5);
  for (const [bad, why] of [
    [{ ...file, format: "kettle-memory" }, 'format must be "skillet-memory"'],
    [{ ...file, data: { ...file.data, bank_1: [1, 2] } }, "length must be 1824"],
    [{ ...file, data: { ...file.data, bank_1: file.data.bank_1.map(() => 99) } }, "outside"],
    [{ ...file, data: { pattern: [] } }, "unknown data blocks pattern"],
  ] as const) {
    await input.setInputFiles({ name: "bad.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(bad)) });
    await expect(page.locator("#memory-status")).toContainText(`Refused bad.json: `);
    await expect(page.locator("#memory-status")).toContainText(why);
  }
  expect((await getData(page, 3))[NOTE1], "a refused file changes nothing").toBe(-0.5);
});

test("a program carries the active pattern, not the memory", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./skillet/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await start(page);
  const pat = await getData(page, 0);
  pat[NOTE1] = 0.75;
  pat[1] = 3; // the division, part of the pattern's timing
  await setData(page, 0, pat);
  await page.waitForTimeout(800); // the page follows the engine's pattern
  await openPrograms(page);
  const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("button", { name: "Export" }).click()]);
  const prog = JSON.parse(readFileSync(await download.path(), "utf-8"));
  expect(Object.keys(prog.data)).toEqual(["pattern"]);
  expect(prog.data.pattern[NOTE1]).toBe(0.75);
  expect(prog.data.pattern[1]).toBe(3);
  // Loading a program sends its pattern to the engine.
  prog.name = "Loaded";
  prog.data.pattern[NOTE1] = -0.25;
  await page.locator("#program-import").setInputFiles({ name: "p.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(prog)) });
  await expect(page.locator("#program-name")).toHaveText("Loaded");
  await expect.poll(async () => (await getData(page, 0))[NOTE1]).toBe(-0.25);
});

test("listening page: Play live loads the program with its cables and pattern and runs it", async ({ page }) => {
  await page.goto("./skillet/listen/");
  await expect(page.locator(".aud-preset")).toHaveCount(12);
  const row = page.locator(".aud-preset").filter({ has: page.locator(".aud-name", { hasText: /^Step Bass$/ }) });
  await row.getByRole("button", { name: "Play live" }).click();
  await expect(page.locator("#aud-status")).toContainText("Step Bass", { timeout: 15_000 });
  const synth = () => page.evaluate(async () => {
    const s = window.skilletAudition.runtime.synth!;
    return { cables: (await s.debug()).cables, pattern: await s.getData(0) };
  });
  await expect.poll(async () => (await synth()).cables).toEqual({ in_vcf_cutoff: "out_kb" });
  // Step 3 of the program's pattern: 5 semitones under 0 V, stored relative to -1 V.
  await expect.poll(async () => Math.round((await synth()).pattern[NOTE1 + 14] * 1e3) / 1e3).toBe(0.583);
  expect((await synth()).pattern[0], "8 steps").toBe(7);
  let peak = 0;
  for (let i = 0; i < 30; i++) {
    peak = Math.max(peak, await page.evaluate(() => window.skilletAudition.runtime.level()));
    await page.waitForTimeout(25);
  }
  expect(peak).toBeGreaterThan(0.005);
});

// J15: a combination with one mouse. Alt-click PATTERN holds it while step 5 is clicked:
// pattern 5 loads, as with both buttons held.
test("Alt-click PATTERN then click step 5 loads pattern 5", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./skillet/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await start(page);
  const pat = await getData(page, 0);
  pat[NOTE1] = 1.5;
  await setData(page, 0, pat);
  // Saved as bank 1 pattern 5, then the active pattern changed.
  await press(page, "shift", 1);
  await press(page, "run_stop", 1);
  await page.waitForTimeout(1300);
  await press(page, "run_stop", 0);
  await press(page, "shift", 0);
  await combo(page, ["pattern_bank", "step_1"]);
  await combo(page, ["shift", "step_5"]);
  await combo(page, ["shift", "run_stop"]);
  await expect.poll(() => page.evaluate((k) => JSON.parse(localStorage.getItem(k) ?? "null")?.data?.bank_1?.[4 * 228 + 4], KEY)).toBe(1.5);
  pat[NOTE1] = 0;
  await setData(page, 0, pat);
  await page.locator('[data-control="pattern_bank"]').click({ modifiers: ["Alt"] });
  await page.locator('[data-control="step_5"]').click();
  await expect.poll(async () => (await getData(page, 0))[NOTE1]).toBe(1.5);
  await expect(page.locator('[data-control="pattern_bank"]')).toHaveAttribute("aria-pressed", "false");
});
