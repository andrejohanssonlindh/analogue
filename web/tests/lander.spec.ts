// The front page: one card per instrument (src/lander/instruments.ts), each a link to
// its page; no protected names.
import { expect, test } from "@playwright/test";
import { INSTRUMENTS } from "../src/lander/instruments";

test("the lander lists every instrument with a working link", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto("./");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Analogue");
  const cards = page.getByRole("list", { name: "Instruments" }).getByRole("listitem");
  await expect(cards).toHaveCount(INSTRUMENTS.length);
  for (const href of await cards.getByRole("link").evaluateAll((as) => as.map((a) => (a as HTMLAnchorElement).href))) {
    expect((await page.request.get(href)).status(), href).toBe(200);
  }
  for (const inst of INSTRUMENTS) {
    await page.goto("./");
    await cards.getByRole("link", { name: new RegExp(inst.name) }).first().click();
    await expect(page).toHaveURL(new RegExp(`/${inst.path}$`));
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(inst.name);
    await expect(page.getByRole("button", { name: "Settings" })).toBeVisible();
  }
  expect(errors).toEqual([]);
});

test("no protected names on the lander", async ({ page }) => {
  await page.goto("./");
  const text = (await page.locator("body").innerText()).toLowerCase();
  for (const word of ["prophet", "sequential", "moog", "behringer", "dfam"]) expect(text).not.toContain(word);
});
