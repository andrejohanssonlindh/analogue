// R2c, DK1.3: the desk sends its CV cables between items to the engine host once audio
// runs (D-085). Audio: Chromium locally, WebKit in CI (playwright.config.ts).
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
  await page.goto("./desk/");
  await page.evaluate((v) => {
    localStorage.clear();
    localStorage.setItem("rack.slots.v1", JSON.stringify(v));
  }, slots);
  await page.reload();
}

test("the engine host gets the cables as jack indices once audio runs", async ({ page }) => {
  await start(page, ["kettle", "whisk", "kettle", null]);
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 2, "in_trigger"));
  // A cable into Whisk (playable since W5.1): one of its inputs.
  const wk = await slot(page, 1).locator("[data-jack]:not([data-fixed-jack])").evaluateAll((els) =>
    els.map((e) => (e as HTMLElement).dataset.jack!),
  );
  const wkIn = wk.find((id) => id.startsWith("in_"))!;
  await drag(page, jack(page, 0, "out_vco1"), jack(page, 1, wkIn));
  await expect(page.locator(".rack-cables li[data-rack-cable]")).toHaveCount(2);
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => window.desk.hostCables().length)).toBe(2);
  const cables = await page.evaluate(() => window.desk.hostCables());
  expect(cables.map((c) => `${c.from}->${c.to}`).sort()).toEqual(["0->1", "0->2"]);
  for (const c of cables) {
    expect(c.out).toBeGreaterThanOrEqual(0);
    expect(c.inp).toBeGreaterThanOrEqual(0);
  }
});

test("each engine maps its own bay's cables by its own jack table, beside other instruments", async ({ page }) => {
  // Kettle and Skillet side by side: the page has several instruments, so an engine must
  // not take the cable order (or settings) of whichever instrument the page loaded last.
  await start(page, ["kettle", "skillet", "whisk", null]);
  for (const [i, out, inp] of [
    [0, "out_vco1", "in_trigger"],
    [1, "out_vca", "in_vca_cv"],
  ] as const) {
    await slot(page, i).locator(`[data-jack="${out}"]`).click();
    await slot(page, i).locator(`[data-jack="${inp}"]`).click();
  }
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  type S = { synth?: { debug(): Promise<{ cables: Record<string, string> }> }; bay: { get(): Record<string, string> } };
  for (const i of [0, 1, 2]) {
    await expect.poll(() => page.evaluate((i) => !!(window.desk.slots[i] as unknown as S).synth, i), { timeout: 10_000 }).toBe(true);
    const [engine, bay] = await page.evaluate(async (i) => {
      const s = window.desk.slots[i] as unknown as S;
      return [(await s.synth!.debug()).cables, s.bay.get()];
    }, i);
    expect(engine, `item ${i + 1}`).toEqual(bay);
  }
  expect(await page.evaluate(() => (window.desk.slots[0] as unknown as S).bay.get())).toHaveProperty("in_trigger", "out_vco1");
});
