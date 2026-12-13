// W5.1: the Whisk page with audio. Eight bit lights per sequencer on the panel; RUN moves
// the play head; TRIGGER on the initialized panel sounds (above −40 dBFS); MIDI data lights
// the MIDI IN socket; a saved program keeps the sequencer state the bit buttons changed.
// Web MIDI is a fake access object (as colander-page.spec.ts).
import { expect, test, type Page } from "@playwright/test";
import { openPrograms } from "./support/programs";

async function start(page: Page) {
  await page.addInitScript(() => {
    if (!sessionStorage.getItem("kept")) localStorage.clear();
    const listeners: ((e: { data: Uint8Array }) => void)[] = [];
    const input = {
      id: "fake-1",
      name: "Test MIDI input",
      set onmidimessage(f: (e: { data: Uint8Array }) => void) {
        listeners.length = 0;
        if (f) listeners.push(f);
      },
    };
    const access = { inputs: new Map([["fake-1", input]]), outputs: new Map(), onstatechange: null };
    Object.defineProperty(navigator, "requestMIDIAccess", { value: async () => access, configurable: true });
    (window as unknown as { midiSend: (b: number[]) => void }).midiSend = (b) =>
      listeners.forEach((f) => f({ data: new Uint8Array(b) }));
  });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./whisk/");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  await expect(page.locator("#midi-status")).toHaveText("MIDI: Test MIDI input");
}

const midi = (page: Page, bytes: number[]) =>
  page.evaluate((b) => (window as unknown as { midiSend: (b: number[]) => void }).midiSend(b), bytes);
type W = { whiskRuntime: { level(): number; synth: { getData(k: number): Promise<number[]> } } };
const heads = (page: Page) => page.locator("#current-step").getAttribute("data-heads");

test("eight bit lights per sequencer sit on the panel; the play head shows", async ({ page }) => {
  await start(page);
  await expect(page.locator(".seq1-bits .kit-led")).toHaveCount(8);
  await expect(page.locator(".seq2-bits .kit-led")).toHaveCount(8);
  await expect.poll(() => heads(page)).toBe("0,0");
  await expect(page.locator(".seq1-bits .kit-led").first()).toHaveClass(/\bc2\b/);
});

test("RUN moves the play-head light; RUN off stops it", async ({ page }) => {
  await start(page);
  await page.locator('[data-control="run"]').click();
  const seen = new Set<string | null>();
  for (let i = 0; i < 60 && seen.size < 3; i++) {
    seen.add(await heads(page));
    await page.waitForTimeout(50);
  }
  expect(seen.size).toBeGreaterThanOrEqual(3);
  await page.locator('[data-control="run"]').click();
  await page.waitForTimeout(300);
  const held = await heads(page);
  await page.waitForTimeout(600);
  expect(await heads(page)).toBe(held);
});

test("TRIGGER on the initialized panel sounds above −40 dBFS", async ({ page }) => {
  await start(page);
  let best = 0;
  for (let i = 0; i < 10 && best <= 0.01; i++) {
    await page.locator('[data-control="trigger"]').click();
    for (let j = 0; j < 10; j++) {
      best = Math.max(best, await page.evaluate(() => (window as unknown as W).whiskRuntime.level()));
      await page.waitForTimeout(15);
    }
  }
  expect(20 * Math.log10(best)).toBeGreaterThan(-40);
});

test("MIDI data lights the MIDI IN socket for a moment", async ({ page }) => {
  await start(page);
  const socket = page.locator('#patchbay [data-fixed-jack="in_midi"] .pb-light');
  await expect(socket).not.toHaveClass(/\bon\b/);
  await midi(page, [0x94, 60, 100]);
  expect(await socket.evaluate((el) => el.classList.contains("on"))).toBe(true);
  await expect(socket).not.toHaveClass(/\bon\b/);
});

test("a saved program keeps the sequencer state the bit buttons changed", async ({ page }) => {
  await start(page);
  // Programs keep the state at 1e-4 (as Skillet's pattern).
  const seq = () =>
    page.evaluate(async () => (await (window as unknown as W).whiskRuntime.synth.getData(0)).map((x) => Math.round(x * 1e4) / 1e4).join(","));
  const before = await seq();
  await page.locator('[data-control="bit_flip_1"]').click();
  await expect.poll(seq).not.toBe(before);
  const flipped = await seq();
  // The page reads the state back and marks the program edited.
  await expect(page.locator("#program-edited")).toBeVisible();
  await openPrograms(page);
  await page.getByLabel("Program name").fill("Flipped");
  await page.getByRole("button", { name: "Save as" }).click();
  await expect(page.locator("#program-name")).toHaveText("Flipped");
  await expect(page.locator("#program-edited")).toBeHidden();
  await page.evaluate(() => sessionStorage.setItem("kept", "1"));
  await page.reload();
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  await expect.poll(seq).toBe(before); // a reload starts from the power-on state
  await openPrograms(page);
  await page.locator(".prog-list").getByText("Flipped", { exact: true }).click();
  await expect.poll(seq).toBe(flipped);
});
