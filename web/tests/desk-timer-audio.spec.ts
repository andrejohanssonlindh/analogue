// DK13.2: TIMER with audio running, on a real Kettle. In REVERSE the Kettle's own step light
// walks backwards and its voice fires each step, while its own RUN is held off; at STOP its
// RUN comes back. A RECIPE track into TIMER picks a step. Chromium (WebKit in CI).
import { expect, test, type Page } from "@playwright/test";

type Ind = number[];
type Mod = { synth?: { indicators: Ind; indexOf(id: string): number; set(id: string, v: number): void }; program(): { slot: number; advance: number; trigger: number } };
type W = {
  desk: {
    slots: (Mod | undefined)[];
    view: { set(v: object): void };
  };
  trail?: number[];
  hits?: () => number;
};
const T = 18;
const R = 19;
const RUNNING = 1;
const HITS = 2;
const item = (slot: number, kind: string, x: number, y: number) => ({ slot, kind, x, y, midi: "off", theme: "desk" });
const timer = (page: Page) => page.locator('[data-module="timer"]');
const ind = (page: Page) => page.evaluate(() => [...(window as unknown as W).desk.slots[0]!.synth!.indicators]);

async function open(page: Page, extra: ReturnType<typeof item>[] = []): Promise<void> {
  await page.setViewportSize({ width: 1800, height: 1400 });
  await page.goto("./desk/");
  await page.evaluate(
    ([items]) => {
      localStorage.clear();
      localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items, theme: "black" }));
    },
    [[item(0, "kettle", 0, 0), item(T, "timer", 0, 900), ...extra]] as const,
  );
  await page.reload();
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: -650, zoom: 1 }));
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => !!(window as unknown as W).desk.slots[0]?.synth), { timeout: 10_000 }).toBe(true);
  await timer(page).getByRole("combobox", { name: "Timer plays" }).selectOption({ label: "Kettle 1" });
  await expect.poll(() => page.evaluate((t) => (window as unknown as W).desk.slots[t]!.program().slot, T)).toBe(0);
  // The Kettle's step light, each time it changes (60 reports a second, 8 steps a second).
  await page.evaluate(() => {
    const w = window as unknown as W;
    w.trail = [];
    setInterval(() => {
      const s = w.desk.slots[0]!.synth!.indicators[0];
      if (w.trail!.length === 0 || w.trail![w.trail!.length - 1] !== s) w.trail!.push(s);
    }, 5);
  });
}
const play = (page: Page) => page.getByRole("button", { name: "Play", exact: true }).click();
const stop = (page: Page) => page.getByRole("button", { name: "Stop", exact: true }).click();
const trail = (page: Page) => page.evaluate(() => [...((window as unknown as W).trail ?? [])]);

test("REVERSE on a real Kettle: its step light walks backwards, its voice fires each step, its RUN is held off and comes back at STOP", async ({ page }) => {
  await open(page);
  // The Kettle running on its own first: TIMER takes it over at PLAY.
  await page.locator('[data-module="kettle"]').getByRole("button", { name: "Sequencer Run" }).dispatchEvent("click");
  await expect.poll(async () => (await ind(page))[RUNNING], { timeout: 3000 }).toBe(1);
  const pattern = timer(page).getByRole("slider", { name: "Play Pattern" });
  await pattern.focus();
  await pattern.press("Home");
  await pattern.press("ArrowUp");
  await expect.poll(() => page.evaluate((t) => ((window as unknown as W).desk.slots[t]!.program() as unknown as { pattern: number }).pattern, T)).toBe(1);
  await play(page);
  await expect.poll(async () => (await ind(page))[RUNNING], { timeout: 3000 }).toBe(0);
  const hits0 = (await ind(page))[HITS];
  await page.evaluate(() => ((window as unknown as W).trail = []));
  await page.waitForTimeout(2500);
  const t = await trail(page);
  // About 20 steps in 2.5 s; every move is one step back (8 → 7 … 1 → 8).
  expect(t.length).toBeGreaterThan(12);
  for (let i = 1; i < t.length; i++) expect(t[i]).toBe((t[i - 1] + 7) % 8);
  const hits = (await ind(page))[HITS] - hits0;
  expect(hits).toBeGreaterThan(15);
  expect((await ind(page))[RUNNING]).toBe(0);
  await expect(timer(page).locator(".timer-step.now")).toHaveCount(1);
  await stop(page);
  // Its own RUN back: the Kettle runs on its own again.
  await expect.poll(async () => (await ind(page))[RUNNING], { timeout: 3000 }).toBe(1);
});

test("a RECIPE track into TIMER: its E picks step 3 on the step it plays", async ({ page }) => {
  await open(page, [item(R, "recipe", 0, 1700)]);
  const recipe = page.locator('[data-module="recipe"]');
  await recipe.getByRole("combobox", { name: "Track 1 plays" }).selectOption({ label: "Timer 1" });
  await recipe.locator('.recipe-step[data-track="0"][data-step="0"]').click();
  const notes = recipe.locator(".recipe-editor").getByRole("textbox", { name: /Notes/ });
  await notes.fill("E4");
  await notes.press("Enter");
  await expect.poll(() => page.evaluate((r) => (window as unknown as { desk: { slots: { program(): { patterns: { tracks: { slot: number; steps: ({ notes: number[] } | null)[] }[] }[] } }[] } }).desk.slots[r].program().patterns[0].tracks[0], R).then((x) => ({ slot: x.slot, notes: x.steps[0]?.notes }))).toEqual({ slot: T, notes: [64] });
  await play(page);
  await page.waitForTimeout(4500);
  await stop(page);
  const t = await trail(page);
  // NORMAL over 8 steps, 16 a bar (2 s): each bar starts on step 3 (index 2), picked by the
  // note, then the pattern goes on from where it was. So step 3 comes after something other
  // than step 2 once a bar; every other move, not from or to step 3, is one step on.
  const picked = t.filter((s, i) => i > 0 && s === 2 && t[i - 1] !== 1).length;
  expect(picked).toBeGreaterThanOrEqual(2);
  for (let i = 1; i < t.length; i++) if (t[i] !== 2 && t[i - 1] !== 2) expect(t[i]).toBe((t[i - 1] + 1) % 8);
});
