// R2c: cables between the rack's slots (D-085). A drag from a jack to a jack in another
// slot makes one; it is listed in the top bar, drawn across the middle, kept across
// reloads, and sent to the engine host; an input takes one plug (rack or own cable).
import { expect, test, type Locator, type Page } from "@playwright/test";

const slot = (page: Page, i: number) => page.locator(`.slot[data-slot="${i}"]`);
const jack = (page: Page, i: number, id: string) => slot(page, i).locator(`[data-jack="${id}"]`);

async function drag(page: Page, a: Locator, b: Locator): Promise<void> {
  const p = (await a.boundingBox())!;
  const q = (await b.boundingBox())!;
  await page.mouse.move(p.x + p.width / 2, p.y + p.height / 2);
  await page.mouse.down();
  await page.mouse.move(p.x + p.width / 2 + 20, p.y + p.height / 2 + 20, { steps: 4 });
  await page.mouse.move(q.x + q.width / 2, q.y + q.height / 2, { steps: 8 });
  await page.mouse.up();
}

async function start(page: Page, slots: (string | null)[]): Promise<void> {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./rack/");
  await page.evaluate((v) => {
    localStorage.clear();
    localStorage.setItem("rack.slots.v1", JSON.stringify(v));
  }, slots);
  await page.reload();
}

test("a drag between two Kettles makes a rack cable: listed, drawn, kept, and removed", async ({ page }) => {
  await start(page, ["kettle", "kettle", null, null]);
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "in_trigger"));
  const items = page.locator(".rack-cables li[data-rack-cable]");
  await expect(items).toHaveCount(1);
  await expect(items.first()).toContainText(/Slot 1 .* → Slot 2 /);
  await expect(page.locator(".rack-cable-layer path")).toHaveCount(1);
  await expect(jack(page, 1, "in_trigger")).toHaveAttribute("data-rack-cable", "true");
  // Not a cable inside slot 1's own bay (same jack id there).
  expect(await page.evaluate(() => window.rack.slots[0]!.bay.get())).toEqual({});
  // Either way round: from an input to another slot's output.
  await drag(page, jack(page, 0, "in_velocity"), jack(page, 1, "out_vca_eg"));
  await expect(items).toHaveCount(2);
  await page.reload();
  await expect(items).toHaveCount(2);
  await expect(page.locator(".rack-cable-layer path")).toHaveCount(2);
  // An own cable into a rack-patched input replaces the rack cable.
  await drag(page, jack(page, 1, "out_vco1"), jack(page, 1, "in_trigger"));
  await expect(items).toHaveCount(1);
  expect(await page.evaluate(() => window.rack.slots[1]!.bay.get())).toHaveProperty("in_trigger");
  // And a rack cable into it replaces the own cable.
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "in_trigger"));
  await expect(items).toHaveCount(2);
  expect(await page.evaluate(() => window.rack.slots[1]!.bay.get())).not.toHaveProperty("in_trigger");
  // Remove from the list.
  await page.locator(".rack-cables summary").click();
  await page.getByRole("button", { name: /Remove rack cable Slot 1 .*→ Slot 2 / }).first().click();
  await expect(items).toHaveCount(1);
  // Emptying a slot drops its cables.
  await page.getByRole("button", { name: "Remove Kettle from slot 2" }).click();
  await expect(items).toHaveCount(0);
  await expect(page.locator(".rack-cable-layer path")).toHaveCount(0);
});

test("output to output and an input without a cable are refused", async ({ page }) => {
  await start(page, ["kettle", "kettle", null, null]);
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "out_trigger"));
  await expect(page.locator(".rack-cables li[data-rack-cable]")).toHaveCount(0);
});

test("R5: a cable being dragged to another slot is drawn above that slot, not behind it", async ({ page }) => {
  await start(page, ["kettle", "kettle", null, null]);
  const p = (await jack(page, 0, "out_trigger").boundingBox())!;
  const q = (await jack(page, 1, "in_trigger").boundingBox())!;
  await page.mouse.move(p.x + p.width / 2, p.y + p.height / 2);
  await page.mouse.down();
  await page.mouse.move(p.x + p.width / 2 + 20, p.y + p.height / 2 + 20, { steps: 4 });
  await page.mouse.move(q.x + q.width / 2, q.y + q.height / 2, { steps: 8 });
  await expect(slot(page, 0).locator(".pb-dragging")).toHaveCount(1);
  const z = (i: number) => slot(page, i).evaluate((el) => getComputedStyle(el).zIndex);
  // The source slot paints over every other slot and the rack's cable layer while the drag lasts.
  const layer = await page.locator(".rack-cable-layer").evaluate((el) => Number(getComputedStyle(el).zIndex));
  expect(Number(await z(0))).toBeGreaterThan(layer);
  for (const i of [1, 2, 3]) expect(await z(i)).toBe("auto");
  await page.mouse.up();
  await expect(page.locator(".rack-cable-layer path")).toHaveCount(1);
  expect(await z(0)).toBe("auto");
});

test("a rack cable shows in both slots' cable lists; tapping its input removes it", async ({ page }) => {
  await start(page, ["kettle", "whisk", null, null]);
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "in_trigger"));
  const rack = page.locator(".rack-cables li[data-rack-cable]");
  await expect(rack).toHaveCount(1);
  // Each slot's own list names it, with a Remove button; both sockets read as patched.
  for (const i of [0, 1]) {
    await expect(slot(page, i).locator(".pb-list li.pb-external")).toHaveCount(1);
    await expect(slot(page, i).locator(".pb-list li.pb-external")).toContainText(/Slot 1 .* → Slot 2 /);
  }
  await expect(jack(page, 1, "in_trigger")).toHaveAttribute("data-patched", "true");
  await expect(jack(page, 0, "out_trigger")).toHaveAttribute("data-patched", "true");
  // Tapping the receiving input removes it, as for a slot's own cable.
  await jack(page, 1, "in_trigger").click();
  await expect(rack).toHaveCount(0);
  await expect(slot(page, 1).locator(".pb-list li.pb-external")).toHaveCount(0);
  await expect(jack(page, 1, "in_trigger")).toHaveAttribute("data-patched", "false");
  // Again, removed from the sending slot's list.
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "in_trigger"));
  await expect(rack).toHaveCount(1);
  await slot(page, 0).locator(".pb-menu summary").click();
  await expect(slot(page, 0).locator(".pb-menu summary")).toHaveText("Cables: 1");
  await slot(page, 0).locator(".pb-list li.pb-external").getByRole("button", { name: /Remove/ }).click();
  await expect(rack).toHaveCount(0);
  // Tapping the sending output does not remove it (an output feeds many cables): it selects.
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "in_trigger"));
  await jack(page, 0, "out_trigger").click();
  await expect(rack).toHaveCount(1);
});
