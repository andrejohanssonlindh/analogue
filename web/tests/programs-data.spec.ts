// J5a: the Programs view keeps an instrument's data blocks: save reads them from the page's
// data host, select hands them back, export/import keep them, and a change to them marks
// the program edited. Toy instrument on the kit test page (web/dev/kit.html).
import { expect, test, type Page } from "@playwright/test";

type Data = Record<string, number[]>;
const data = (page: Page) => page.evaluate(() => (window as unknown as { kitData: { get(): Data } }).kitData.get());
const setData = (page: Page, d: Data) =>
  page.evaluate((d) => (window as unknown as { kitData: { change(d: Data): void } }).kitData.change(d), d);

test("a program saves, reloads and exports its data blocks", async ({ page }) => {
  await page.goto("./dev/kit.html");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await expect(page.locator("#ready")).toHaveText("ready");
  const progs = page.locator("#programs-kit");
  expect(await data(page)).toEqual({ steps: [0, 0, 0, 0], flags: [1, 1] });
  await setData(page, { steps: [1, -2, 3, 5], flags: [7, 0] });
  await progs.getByLabel("Program name").fill("Mine");
  await progs.getByRole("button", { name: "Save as" }).click();
  await expect(progs.locator(".prog-edited")).toBeHidden();
  // A data change marks the program edited.
  await setData(page, { steps: [0, 0, 0, 0], flags: [1, 1] });
  await expect(progs.locator(".prog-edited")).toBeVisible();
  // Stored across a reload; selecting it hands the blocks back to the page.
  await page.reload();
  await expect(page.locator("#ready")).toHaveText("ready");
  await progs.getByRole("option", { name: /Mine/ }).click();
  expect(await data(page)).toEqual({ steps: [1, -2, 3, 5], flags: [7, 0] });
  await expect(progs.locator(".prog-edited")).toBeHidden();
  // Export writes them (format 3); import reads them back.
  const [download] = await Promise.all([page.waitForEvent("download"), progs.getByRole("button", { name: "Export" }).click()]);
  const text = await (await download.createReadStream()).toArray().then((c) => Buffer.concat(c).toString("utf8"));
  const file = JSON.parse(text);
  expect(file.version).toBe(3);
  expect(file.data).toEqual({ steps: [1, -2, 3, 5], flags: [7, 0] });
  await setData(page, { steps: [0, 0, 0, 0], flags: [1, 1] });
  await progs.locator('input[type="file"]').setInputFiles({ name: "x.json", mimeType: "application/json", buffer: Buffer.from(text) });
  expect(await data(page)).toEqual({ steps: [1, -2, 3, 5], flags: [7, 0] });
});
