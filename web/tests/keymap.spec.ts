// P14.6: the computer keyboard's keys are a setting. Learned in the settings sheet by
// pressing keys (stored by KeyboardEvent.code), applied at once, kept across reloads and
// used by the listening page too. No audio needed: notes are read from the note router.
import { expect, test, type Page } from "@playwright/test";

const held = (page: Page) => page.evaluate(() => window.fivefoldInput.router.held());
const sheet = (page: Page) => page.getByRole("dialog", { name: "Settings" });
const slot = (page: Page, i: number) => sheet(page).locator(`.keymap-key[data-slot="${i}"]`);

/** Accessible name "Note: key" (flex layout may add a space before the colon). */
const named = (note: string, key: string) =>
  new RegExp(`^${note.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}\\s?: ${key.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}$`);

async function openSheet(page: Page) {
  await page.getByRole("button", { name: "Settings" }).click();
  await expect(sheet(page)).toBeVisible();
}

async function closeSheet(page: Page) {
  await sheet(page).getByRole("button", { name: "Done" }).click();
  await expect(sheet(page)).toBeHidden();
}

/** Press and release a key on the page body, returning the notes held while it was down. */
async function play(page: Page, key: string): Promise<number[]> {
  await page.keyboard.down(key);
  const h = await held(page);
  await page.keyboard.up(key);
  return h;
}

test.beforeEach(async ({ page }) => {
  await page.goto("./fivefold/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
});

test("the default keys are listed and play", async ({ page }) => {
  await openSheet(page);
  const keys = sheet(page).locator(".keymap-key");
  await expect(keys).toHaveCount(19);
  await expect(slot(page, 0)).toHaveAccessibleName(named("C", "A"));
  await expect(slot(page, 1)).toHaveAccessibleName(named("C♯", "W"));
  await expect(slot(page, 16)).toHaveAccessibleName(named("E′", ";"));
  await expect(slot(page, 17)).toHaveAccessibleName(named("Octave down", "Z"));
  await expect(slot(page, 18)).toHaveAccessibleName(named("Octave up", "X"));
  await closeSheet(page);
  expect(await play(page, "a")).toEqual([48]);
  await expect(page.locator(".help")).toHaveText("Computer keyboard: A W S E D F T G Y H U J K … play, Z / X octave down / up.");
});

test("a learned key plays its note at once and after a reload", async ({ page }) => {
  await openSheet(page);
  await slot(page, 0).click();
  await expect(slot(page, 0)).toHaveAccessibleName(named("C", "…"));
  await expect(sheet(page).locator(".keymap-prompt")).toHaveText("Press the key for C. Esc stops.");
  await page.keyboard.down("q");
  expect(await held(page)).toEqual([]); // a key being learned plays nothing
  await page.keyboard.up("q");
  await expect(slot(page, 0)).toHaveAccessibleName(named("C", "Q"));
  await expect(sheet(page).locator(".keymap-prompt")).toHaveText("");
  await closeSheet(page);
  expect(await play(page, "q")).toEqual([48]);
  expect(await play(page, "a")).toEqual([]); // A is free now
  await expect(page.locator(".help")).toContainText("Computer keyboard: Q W S");
  await page.reload();
  expect(await play(page, "q")).toEqual([48]);
  await openSheet(page);
  await expect(slot(page, 0)).toHaveAccessibleName(named("C", "Q"));
});

test("a key already in use swaps places", async ({ page }) => {
  await openSheet(page);
  await slot(page, 0).click();
  await page.keyboard.press("w"); // C♯'s key
  await expect(slot(page, 0)).toHaveAccessibleName(named("C", "W"));
  await expect(slot(page, 1)).toHaveAccessibleName(named("C♯", "A"));
  await closeSheet(page);
  expect(await play(page, "w")).toEqual([48]);
  expect(await play(page, "a")).toEqual([49]);
});

test("learn all in order, including the octave keys", async ({ page }) => {
  // A different row for every slot: digits, then the top letter row, then two more.
  const keys = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "q", "w", "e", "r", "t", "y", "u", "n", "m"];
  await openSheet(page);
  await sheet(page).getByRole("button", { name: "Learn all in order" }).click();
  for (const [i, k] of keys.entries()) {
    await expect(slot(page, i)).toHaveClass(/listening/);
    await page.keyboard.press(k);
  }
  await expect(sheet(page).locator(".keymap-key.listening")).toHaveCount(0);
  await expect(slot(page, 17)).toHaveAccessibleName(named("Octave down", "N"));
  await expect(slot(page, 18)).toHaveAccessibleName(named("Octave up", "M"));
  await closeSheet(page);
  expect(await play(page, "1")).toEqual([48]);
  expect(await play(page, "u")).toEqual([64]);
  await page.keyboard.press("m");
  expect(await play(page, "1")).toEqual([60]);
  await page.keyboard.press("n");
  await page.keyboard.press("n");
  expect(await play(page, "2")).toEqual([37]);
  expect(await play(page, "a")).toEqual([]);
  await page.keyboard.press("x"); // no longer an octave key
  expect(await play(page, "1")).toEqual([36]);
});

test("Esc stops learning without closing the sheet; reserved keys are refused", async ({ page }) => {
  await openSheet(page);
  await slot(page, 3).click();
  await page.keyboard.press("Control");
  await expect(sheet(page).locator(".keymap-prompt")).toContainText("can't be used");
  await expect(slot(page, 3)).toHaveClass(/listening/);
  await page.keyboard.press("Escape");
  await expect(sheet(page)).toBeVisible();
  await expect(sheet(page).locator(".keymap-key.listening")).toHaveCount(0);
  await expect(slot(page, 3)).toHaveAccessibleName(named("D♯", "E"));
  await page.keyboard.press("Escape"); // not learning: closes the sheet as before
  await expect(sheet(page)).toBeHidden();
});

test("Default keys restores the standard map", async ({ page }) => {
  await openSheet(page);
  await slot(page, 0).click();
  await page.keyboard.press("q");
  await sheet(page).getByRole("button", { name: "Default keys" }).click();
  await expect(slot(page, 0)).toHaveAccessibleName(named("C", "A"));
  await closeSheet(page);
  expect(await play(page, "a")).toEqual([48]);
  await page.reload();
  expect(await play(page, "a")).toEqual([48]);
  expect(await page.evaluate(() => localStorage.getItem("kit.keymap.v1"))).toBeNull();
});

test("a map stored under the old key loads and moves to the kit key", async ({ page }) => {
  await page.evaluate(() => {
    const notes = ["KeyQ", "KeyW", "KeyS", "KeyE", "KeyD", "KeyF", "KeyT", "KeyG", "KeyY", "KeyH", "KeyU", "KeyJ",
      "KeyK", "KeyO", "KeyL", "KeyP", "Semicolon"];
    localStorage.setItem("fivefold.keymap.v1", JSON.stringify({ notes, octaveDown: "KeyZ", octaveUp: "KeyX", labels: {} }));
  });
  await page.reload();
  expect(await play(page, "q")).toEqual([48]);
  expect(await page.evaluate(() => localStorage.getItem("fivefold.keymap.v1"))).toBeNull();
  expect(await page.evaluate(() => JSON.parse(localStorage.getItem("kit.keymap.v1") ?? "null")?.notes?.[0])).toBe("KeyQ");
});

test("a damaged stored map falls back to the defaults", async ({ page }) => {
  await page.evaluate(() =>
    localStorage.setItem("kit.keymap.v1", JSON.stringify({ notes: ["KeyA", "KeyA"], octaveDown: "KeyZ", octaveUp: "KeyX" })),
  );
  await page.reload();
  expect(await play(page, "a")).toEqual([48]);
  expect(await play(page, "w")).toEqual([49]);
});

test("the listening page uses the learned keys", async ({ page }) => {
  await openSheet(page);
  await slot(page, 0).click();
  await page.keyboard.press("q");
  await page.goto("./audition/");
  await expect(page.locator("#aud-list")).toBeVisible();
  await page.keyboard.down("q");
  expect(await page.evaluate(() => window.fivefoldAudition.router.held())).toEqual([48]);
  await page.keyboard.up("q");
});

// P14.8: one octave for the computer keys and the on-screen strip.
const firstShown = (page: Page) => page.locator(".osk-key").first().getAttribute("data-note").then(Number);

test("the computer keys play the keys shown on the strip", async ({ page }) => {
  expect(await firstShown(page)).toBe(48);
  await expect(page.locator('.osk-key[data-note="48"]')).toHaveAccessibleName("C3, key A");
  await expect(page.locator('.osk-key[data-note="48"] .osk-label')).toHaveText("A");
  await expect(page.locator('.osk-key[data-note="49"]')).toHaveAccessibleName("C♯3, key W");
  await page.getByRole("button", { name: "Octave up" }).click();
  expect(await firstShown(page)).toBe(60);
  expect(await play(page, "a")).toEqual([60]);
  await expect(page.locator('.osk-key[data-note="60"]')).toHaveAccessibleName("C4, key A");
  await expect(page.locator('.osk-key[data-note="48"]')).toHaveCount(0);
  // Z / X move the strip too.
  await page.locator("body").click({ position: { x: 1, y: 1 } });
  await page.keyboard.press("z");
  await page.keyboard.press("z");
  expect(await firstShown(page)).toBe(36);
  await expect(page.locator(".kbd-range")).toHaveText(/^C2–/);
  expect(await play(page, "a")).toEqual([36]);
  await expect(page.locator('.osk-key[data-note="36"]')).toHaveAccessibleName("C2, key A");
  await expect(page.locator('.osk-key[data-note="48"]')).toHaveAccessibleName("C3, key K");
  await page.keyboard.press("x");
  expect(await firstShown(page)).toBe(48);
  expect(await play(page, "a")).toEqual([48]);
});

test("the strip labels follow a learned key map", async ({ page }) => {
  await openSheet(page);
  await slot(page, 0).click();
  await page.keyboard.press("q");
  await closeSheet(page);
  await expect(page.locator('.osk-key[data-note="48"]')).toHaveAccessibleName("C3, key Q");
  await expect(page.locator('.osk-key[data-note="48"] .osk-label')).toHaveText("Q");
});
