// DK9.7: CRUMB's face. The selector ring's 11 effects and USER, the A–D lights and the
// preset selector (arrow keys walk the 44 effect presets; pressing it plays backwards);
// SELECT taps SUBDIV / TEMPO and, held, latches SHIFT, which shows each knob's second
// function in its place (so does the computer's Shift key over the pedal); TIME's is the
// loop speed, with the looper on; the footswitches are TAP, BYPASS and HOLD, or with the
// looper REC/PLAY/DUB, BYPASS and STOP/ERASE; the looper's options.
import { expect, test, type Page } from "@playwright/test";

type Mod = { panel: { set(id: string, v: number | boolean, notify?: boolean): void; get(id: string): number | boolean } };
type W = { desk: { view: { set(v: object): void }; slots: (Mod | undefined)[] } };

const EFFECTS = ["Mosaic", "Seq", "Glide", "Haze", "Tunnel", "Strum", "Blocks", "Interrupt", "Arp", "Pattern", "Warp"];

async function open(page: Page) {
  await page.setViewportSize({ width: 1600, height: 1100 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    localStorage.setItem("desk.v1", JSON.stringify({ items: [{ slot: 0, kind: "crumb", x: 0, y: 0, midi: "off", theme: "desk" }], theme: "black" }));
  });
  await page.reload();
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: 10, zoom: 1 }));
  return page.locator(".panel.look-pedal");
}

const get = (page: Page, ids: string[]) => page.evaluate((ids) => ids.map((id) => Number((window as unknown as W).desk.slots[0]!.panel.get(id))), ids);

test("every effect and variation by mouse; the selector by keys", async ({ page }) => {
  const panel = await open(page);
  const ring = panel.getByRole("group", { name: "Effects" });
  await expect(ring.getByRole("button")).toHaveText([...EFFECTS.map((e) => e.toUpperCase()), "USER", "", "A", "B", "C", "D"]);
  await ring.getByRole("button", { name: "Warp", exact: true }).click(); // so that Mosaic is not the one it is on
  for (const [k, name] of EFFECTS.entries()) {
    await ring.getByRole("button", { name, exact: true }).click();
    expect(await get(page, ["effect", "variation"])).toEqual([k, 0]);
    await expect(ring.getByRole("button", { name, exact: true })).toHaveAttribute("aria-pressed", "true");
    for (const [v, L] of ["A", "B", "C", "D"].entries()) {
      await panel.getByRole("button", { name: `Variation ${L}` }).click();
      expect(await get(page, ["effect", "variation"])).toEqual([k, v]);
    }
  }
  // Clicking the effect it is on steps its variation.
  await ring.getByRole("button", { name: "Glide", exact: true }).click();
  await ring.getByRole("button", { name: "Glide", exact: true }).click();
  expect(await get(page, ["effect", "variation"])).toEqual([2, 1]);
  await expect(panel.getByRole("group", { name: "Crumb display" })).toContainText("GLIDE B  FWD ▶");
  // The selector: arrows walk the presets, across effects; pressing it reverses.
  const sel = panel.getByRole("button", { name: /^Preset selector/ });
  await sel.focus();
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  expect(await get(page, ["effect", "variation"])).toEqual([3, 0]);
  await page.keyboard.press("ArrowLeft");
  await expect(sel).toHaveAttribute("aria-label", "Preset selector: Glide D");
  await page.keyboard.press("Enter");
  expect(await get(page, ["reverse"])).toEqual([1]);
  await expect(sel).toHaveAttribute("aria-label", "Preset selector: Glide D, reverse");
  // Back from the first preset: past the user presets to Warp D.
  await ring.getByRole("button", { name: "Mosaic", exact: true }).click();
  await sel.focus();
  for (let i = 0; i < 17; i++) await page.keyboard.press("ArrowLeft");
  expect(await get(page, ["effect", "variation"])).toEqual([10, 3]);
});

test("SELECT taps SUBDIV / TEMPO and, held, SHIFT: the second functions in place", async ({ page }) => {
  const panel = await open(page);
  const select = panel.getByRole("button", { name: /^Select/ });
  await select.click();
  expect(await get(page, ["time_mode"])).toEqual([1]);
  await select.click();
  expect(await get(page, ["time_mode"])).toEqual([0]);
  const knob = (label: string) => panel.locator(".ctl.knob").filter({ has: page.locator(".ctl-label", { hasText: new RegExp(`^${label}$`) }) });
  await expect(knob("Repeats")).toBeVisible();
  await expect(knob("Mod depth")).toBeHidden();
  // Held: latched until SELECT is tapped again (the mode untouched).
  await select.hover();
  await page.mouse.down();
  await page.waitForTimeout(700);
  await page.mouse.up();
  for (const l of ["Mod depth", "Mod rate", "Resonance", "Effect volume", "Reverb mode", "Fade time", "Activity", "Time"]) await expect(knob(l)).toBeVisible();
  for (const l of ["Repeats", "Shape", "Filter", "Mix", "Space", "Loop level", "Loop speed"]) await expect(knob(l)).toBeHidden();
  await select.click();
  expect(await get(page, ["time_mode"])).toEqual([0]);
  await expect(knob("Repeats")).toBeVisible();
  // The looper on: TIME's second function is the loop speed.
  await panel.getByRole("button", { name: /^Phrase looper/ }).click();
  expect(await get(page, ["looper"])).toEqual([1]);
  // The computer's Shift key, over the pedal.
  await panel.hover();
  await page.keyboard.down("Shift");
  await expect(knob("Loop speed")).toBeVisible();
  await expect(knob("Time")).toBeHidden();
  await expect(knob("Mod depth")).toBeVisible();
  await page.keyboard.up("Shift");
  await expect(knob("Time")).toBeVisible();
  await expect(knob("Mod depth")).toBeHidden();
});

test("the footswitches' roles follow the looper; its options and REVERSE", async ({ page }) => {
  const panel = await open(page);
  const foot = panel.locator(".pedal-foot");
  await expect(foot.getByRole("button")).toHaveText(["Tap", "Bypass", "Hold"]);
  await foot.getByRole("button", { name: "Hold (off)" }).click();
  expect(await get(page, ["hold"])).toEqual([1]);
  await expect(foot.getByRole("button", { name: "Hold (on)" })).toBeVisible();
  await foot.getByRole("button", { name: "Hold (on)" }).click();
  expect(await get(page, ["hold"])).toEqual([0]);
  await panel.getByRole("button", { name: /^Phrase looper/ }).click();
  await expect(foot.getByRole("button")).toHaveText(["Rec/Play/Dub", "Bypass", "Stop/Erase"]);
  await expect(foot.getByRole("button", { name: "Rec, play, dub (hold: undo the overdubs)" })).toBeVisible();
  await expect(foot.getByRole("button", { name: "Stop (hold: erase the loop)" })).toBeVisible();
  // STOP with the looper on leaves HOLD alone.
  await foot.getByRole("button", { name: /^Stop/ }).click();
  expect(await get(page, ["hold"])).toEqual([0]);
  await expect(panel.getByRole("group", { name: "Crumb display" })).toContainText("LOOP empty");
  // Options: hidden until asked for.
  const opts = panel.getByRole("group", { name: "Looper options" });
  await expect(opts).toBeHidden();
  await panel.getByRole("button", { name: "Looper options" }).click();
  await expect(opts).toBeVisible();
  for (const [name, id] of [
    ["Pre-FX", "loop_pre"],
    ["Quantize", "loop_quantize"],
    ["Looper only", "loop_only"],
    ["Burst", "loop_burst"],
    ["Rec > dub > play", "loop_order"],
  ]) {
    await opts.getByRole("checkbox", { name: new RegExp(`^${name.replace(/[>]/g, "\\$&")}`) }).check();
    expect(await get(page, [id])).toEqual([1]);
  }
  await opts.getByRole("combobox").selectOption("Fade out only");
  expect(await get(page, ["loop_shape"])).toEqual([2]);
  await expect(foot.getByRole("button", { name: "Rec (burst: while held)" })).toBeVisible();
  await panel.getByRole("button", { name: "Loop reverse" }).click();
  expect(await get(page, ["loop_reverse"])).toEqual([1]);
  // Holding PHRASE LOOPER also opens and closes them; tapping it turns the looper off.
  const looper = panel.getByRole("button", { name: /^Phrase looper/ });
  await looper.hover();
  await page.mouse.down();
  await page.waitForTimeout(700);
  await page.mouse.up();
  await expect(opts).toBeHidden();
  expect(await get(page, ["looper"])).toEqual([1]);
  await looper.click();
  expect(await get(page, ["looper"])).toEqual([0]);
  await expect(foot.getByRole("button")).toHaveText(["Tap", "Bypass", "Hold"]);
});

// DK9.8: CRUMB's MIDI on its item's channel: the CC map and program changes 1–60 (GL
// pp. 20–21). It takes no notes: it gets a MIDI channel, not the computer keys.
test("MIDI: the CC map and program changes on CRUMB's channel", async ({ page }) => {
  const panel = await open(page);
  const midiIn = (d: number[]) => page.evaluate((d) => (window as unknown as { desk: { midiIn(d: number[]): void } }).desk.midiIn(d), d);
  await expect(page.locator(".rack-kbd-target")).toHaveText("Nothing to play");
  // Off by default: nothing reaches it.
  await midiIn([0xb0, 6, 127]);
  expect(await get(page, ["activity"])).toEqual([0.5]);
  await page.getByLabel("MIDI channel for Crumb 1").selectOption("2");
  await midiIn([0xb0, 6, 127]); // channel 1: not its channel
  expect(await get(page, ["activity"])).toEqual([0.5]);
  await midiIn([0xb1, 6, 127]);
  expect(await get(page, ["activity"])).toEqual([1]);
  await midiIn([0xb1, 11, 0]);
  await midiIn([0xb1, 19, 127]);
  await midiIn([0xb1, 20, 70]);
  expect(await get(page, ["repeats", "mod_depth", "reverb_mode"])).toEqual([0, 1, 2]);
  // SUBDIV steps: (2) TAP is the quarter note.
  await midiIn([0xb1, 5, 2]);
  expect(await get(page, ["time_mode", "time"])).toEqual([0, 0.4]);
  await midiIn([0xb1, 18, 4]);
  expect(await get(page, ["loop_speed"])).toEqual([2]);
  for (const [cc, id] of [
    [22, "looper"],
    [23, "loop_reverse"],
    [24, "loop_pre"],
    [25, "loop_only"],
    [26, "loop_burst"],
    [27, "loop_quantize"],
    [48, "hold"],
  ] as const) {
    await midiIn([0xb1, cc, 100]);
    expect(await get(page, [id])).toEqual([1]);
    await midiIn([0xb1, cc, 10]);
    expect(await get(page, [id])).toEqual([0]);
  }
  // CC 102: 0–63 bypasses, 64–127 engages.
  await midiIn([0xb1, 102, 0]);
  expect(await get(page, ["bypass"])).toEqual([1]);
  await midiIn([0xb1, 102, 127]);
  expect(await get(page, ["bypass"])).toEqual([0]);
  await midiIn([0xb1, 47, 0]);
  expect(await get(page, ["reverse"])).toEqual([1]);
  // Program changes (the byte is PC − 1): PC 21 MOSAIC A, PC 1 ARP A, PC 44 WARP D, PC 15 GLIDE C.
  for (const [pc, want] of [
    [21, [0, 0]],
    [1, [8, 0]],
    [44, [10, 3]],
    [15, [2, 2]],
    [8, [7, 3]],
  ] as const) {
    await midiIn([0xc1, pc - 1]);
    expect(await get(page, ["effect", "variation"])).toEqual(want);
  }
  // PC 45–60: the user presets.
  await midiIn([0xc1, 49]); // PC 50
  await expect(panel.getByRole("button", { name: /^Preset selector/ })).toHaveAttribute("aria-label", "Preset selector: User Yellow B, reverse");
  await expect(panel.getByRole("status")).toHaveText(/^Yellow B: empty/);
  // CC 46 saves to the user preset the selector is on.
  await midiIn([0xb1, 46, 127]);
  await expect(panel.getByRole("status")).toHaveText("saved to Yellow B: Interrupt D");
  await midiIn([0xc1, 20]);
  expect(await get(page, ["effect"])).toEqual([0]);
  await midiIn([0xc1, 49]); // PC 50
  expect(await get(page, ["effect", "variation"])).toEqual([7, 3]);
});
