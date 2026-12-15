// DK8.14: which instruments follow the desk clock: the top bar's Clock menu (each, All,
// None) and a toggle on each instrument that can; kept over a reload. Only instruments
// with a clock to follow are listed. (The clock itself: desk-transport.spec.ts and
// desk-clock-audio.spec.ts.)
import { expect, test, type Page } from "@playwright/test";
import { deskJson } from "./support/desk";

const slot = (page: Page, i: number) => page.locator(`.slot[data-slot="${i}"]`);
const toggle = (page: Page, i: number) => slot(page, i).locator(".desk-clock-toggle");
const menu = (page: Page) => page.locator(".desk-clock-menu");

test("the Clock menu and the items' toggles agree; All, None; kept; Fivefold is not listed", async ({ page }) => {
  await page.setViewportSize({ width: 2400, height: 1300 });
  await page.goto("./desk/");
  await page.evaluate((v) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", v);
  }, deskJson(["kettle", "colander", "skillet", "fivefold"]));
  await page.reload();
  await expect(menu(page).locator("summary")).toHaveText("Clock: 0 of 3");
  await expect(slot(page, 3).locator(".desk-clock-toggle")).toHaveCount(0);
  await menu(page).locator("summary").click();
  await expect(menu(page).getByRole("checkbox")).toHaveCount(3);
  await menu(page).getByRole("button", { name: "Every instrument follows the desk clock" }).click();
  await expect(menu(page).locator("summary")).toHaveText("Clock: 3 of 3");
  for (const i of [0, 1, 2]) await expect(toggle(page, i)).toHaveAttribute("aria-pressed", "true");
  await page.reload();
  await expect(menu(page).locator("summary")).toHaveText("Clock: 3 of 3");
  // An item's own toggle.
  await toggle(page, 1).click();
  await expect(toggle(page, 1)).toHaveAttribute("aria-pressed", "false");
  await expect(menu(page).locator("summary")).toHaveText("Clock: 2 of 3");
  await menu(page).locator("summary").click();
  await expect(menu(page).getByRole("checkbox", { name: "Colander 2" })).not.toBeChecked();
  await menu(page).getByRole("checkbox", { name: "Colander 2" }).check();
  await expect(toggle(page, 1)).toHaveAttribute("aria-pressed", "true");
  await menu(page).getByRole("button", { name: "Every instrument keeps its own clock" }).click();
  await expect(menu(page).locator("summary")).toHaveText("Clock: 0 of 3");
  expect(await page.evaluate(() => window.desk.items().filter((it) => "clock" in it).length)).toBe(0);
});
