// R3, DK1.3: MIDI in per desk item (a channel per playable item, kept across reloads) and a
// floating on-screen keyboard that plays the item marked Keys.
import { expect, test, type Page } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import { deskJson } from "./support/desk";

const slot = (page: Page, i: number) => page.locator(`.slot[data-slot="${i}"]`);
type RackT = { midiIn(d: number[]): void; slots: ({ router?: { held(): number[] } } | undefined)[]; keys: { held(): number[] } };
const held = (page: Page, i: number) => page.evaluate((i) => (window as unknown as { desk: RackT }).desk.slots[i]!.router!.held(), i);

async function start(page: Page, slots: (string | null)[]): Promise<void> {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./desk/");
  await page.evaluate((v) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", v);
  }, deskJson(slots));
  await page.reload();
}

test("each playable item listens to its own MIDI channel", async ({ page }) => {
  await start(page, ["kettle", "kettle", "whisk", null]);
  const names = ["Kettle 1", "Kettle 2", "Whisk 3", "Item 4"];
  const sel = (i: number) => page.getByLabel(`MIDI channel for ${names[i]}`);
  await expect(sel(0)).toHaveValue("off");
  await expect(sel(2)).toHaveValue("off"); // Whisk plays too (W5.1)
  await expect(sel(3)).toHaveCount(0); // no item there
  await sel(0).selectOption("1");
  await sel(1).selectOption("2");
  const midiIn = (d: number[]) => page.evaluate((d) => (window as unknown as { desk: RackT }).desk.midiIn(d), d);
  await midiIn([0x91, 60, 100]); // note on, channel 2
  expect(await held(page, 0)).toEqual([]);
  expect(await held(page, 1)).toEqual([60]);
  await midiIn([0x90, 64, 100]); // channel 1
  expect(await held(page, 0)).toEqual([64]);
  await midiIn([0x81, 60, 0]);
  expect(await held(page, 1)).toEqual([]);
  // All channels: both channels reach it.
  await sel(1).selectOption("all");
  await midiIn([0x9f, 50, 90]);
  expect(await held(page, 1)).toEqual([50]);
  expect(await held(page, 0)).toEqual([64]);
  // Kept across a reload.
  await page.reload();
  await expect(sel(0)).toHaveValue("1");
  await expect(sel(1)).toHaveValue("all");
});

test("the floating keyboard plays the item marked Keys", async ({ page }) => {
  await start(page, ["kettle", "kettle", null, null]);
  const toggle = page.getByRole("button", { name: "Keyboard" });
  await expect(toggle).toHaveAttribute("aria-pressed", "false");
  await toggle.click();
  await expect(toggle).toHaveAttribute("aria-pressed", "true");
  const kbd = page.locator(".desk-kbd");
  await expect(kbd).toBeVisible();
  await expect(kbd.locator(".desk-kbd-target")).toHaveText("Plays Kettle 1");
  const axe = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]).include(".desk-kbd").include(".slot-head").analyze();
  expect(axe.violations.map((v) => v.id)).toEqual([]);
  await slot(page, 1).locator(".panel").click({ position: { x: 5, y: 5 } });
  await expect(kbd.locator(".desk-kbd-target")).toHaveText("Plays Kettle 2");
  const key = kbd.locator(".osk-key.white").first();
  const box = (await key.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height - 10);
  await page.mouse.down();
  const n = await page.evaluate(() => (window as unknown as { desk: RackT }).desk.keys.held());
  expect(n.length).toBe(1);
  await page.mouse.up();
  await toggle.click();
  await expect(kbd).toBeHidden();
  // Its state is kept.
  await toggle.click();
  await page.reload();
  await expect(page.locator(".desk-kbd")).toBeVisible();
});
