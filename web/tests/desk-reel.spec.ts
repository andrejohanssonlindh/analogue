// DK7.3: REEL on the desk, its own face: the display, the channels (each its own IN jack, a
// name, an arm switch, a meter, ×), + for more up to eight, REC. A cable into a channel is
// listed by the channel's name (a blank name takes the name of what is patched in); × takes
// the channel's cables with it. The channels are the face's state (D-168): kept over a
// reload and in scenes; a scene with a broken channel list, or a cable into an in REEL
// does not have, is refused.
import { expect, test, type Page } from "@playwright/test";

type W = { desk: { view: { set(v: object): void } } };

async function open(page: Page, cables: object[] = [], tape = false) {
  await page.setViewportSize({ width: 1600, height: 1000 });
  // From the lander: a desk page saves its items' sounds when it is left.
  await page.goto("./");
  await page.evaluate(
    ([cables, tape]) => {
      localStorage.clear();
      const it = (slot: number, kind: string, x: number, y = 0) => ({ slot, kind, x, y, midi: "off", theme: "desk" });
      const items = [it(0, "probe", 480), it(1, "reel", 0), ...(tape ? [it(2, "tape", 480, 400)] : [])];
      localStorage.setItem("desk.v1", JSON.stringify({ v: 3, items, theme: "black" }));
      localStorage.setItem("desk.audio.v1", JSON.stringify(cables));
    },
    [cables, tape] as const,
  );
  await page.goto("./desk/");
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: 10, zoom: 0.8 }));
  return page.locator(".panel.look-pedal").filter({ hasText: "multitrack recorder" });
}
const rows = (panel: ReturnType<Page["locator"]>) => panel.getByRole("group", { name: "Reel channels" }).locator(".reel-ch");

test("REEL's face: two channels to start, + adds up to eight, × takes one away, names and arms kept", async ({ page }) => {
  const panel = await open(page);
  await expect(panel.locator(".pedal-name")).toHaveText("Reel");
  const item = page.locator(".desk-item").filter({ has: panel });
  // The header has only an OUT: the ins are the channels'.
  await expect(item.locator(".slot-head .desk-audio-jack")).toHaveCount(1);
  await expect(item.getByRole("button", { name: "Audio out of Reel 2" })).toBeVisible();
  await expect(rows(panel)).toHaveCount(2);
  await expect(panel.getByRole("button", { name: "Audio in of Reel 2, channel 1" })).toBeVisible();
  await expect(panel.getByRole("textbox", { name: "Channel 1 name" })).toHaveAttribute("placeholder", "Channel 1");
  await expect(panel.getByRole("button", { name: "Arm channel 2" })).toHaveAttribute("aria-pressed", "true");
  const lines = panel.getByRole("group", { name: "Reel display" }).locator(".tape-line");
  await expect(lines.first()).toHaveText("STOPPED · 2 of 2 armed");
  await expect(panel.getByRole("button", { name: "Download take (ZIP)" })).toBeDisabled();
  await expect(panel.getByRole("button", { name: /^Reel Rec/ })).toBeVisible();
  for (const c of ["Reel Sync", "Reel Bars"]) await expect(panel.locator(`[aria-label="${c}"]`)).toBeVisible();
  const add = panel.getByRole("button", { name: "Add a channel" });
  for (let k = 0; k < 6; k++) await add.click();
  await expect(rows(panel)).toHaveCount(8);
  await expect(add).toBeDisabled();
  // The new channel's name takes the focus.
  await expect(panel.getByRole("textbox", { name: "Channel 8 name" })).toBeFocused();
  await panel.getByRole("button", { name: "Remove channel 3" }).click();
  await expect(rows(panel)).toHaveCount(7);
  await expect(panel.getByRole("button", { name: "Audio in of Reel 2, channel 3" })).toHaveCount(0);
  await expect(add).toBeEnabled();
  await add.click();
  await expect(panel.getByRole("button", { name: "Audio in of Reel 2, channel 3" })).toBeVisible();
  // A name (typing it plays no notes), an arm switch off: kept over a reload.
  await panel.getByRole("textbox", { name: "Channel 2 name" }).fill("Bass");
  await panel.getByRole("button", { name: "Arm channel 1" }).click();
  await expect(lines.first()).toHaveText("STOPPED · 7 of 8 armed");
  await page.reload();
  await expect(rows(panel)).toHaveCount(8);
  await expect(panel.getByRole("textbox", { name: "Channel 2 name" })).toHaveValue("Bass");
  await expect(panel.getByRole("button", { name: "Arm channel 1" })).toHaveAttribute("aria-pressed", "false");
  // Nothing spills out.
  expect(await panel.evaluate((el) => [el.scrollWidth <= el.clientWidth, el.scrollHeight <= el.clientHeight])).toEqual([true, true]);
});

test("a cable into a channel is listed by its name; × unplugs it; a cable into a channel not shown brings it back", async ({ page }) => {
  const panel = await open(page);
  await page.getByRole("button", { name: "Audio out of Test pass-through 1" }).click();
  await panel.getByRole("button", { name: "Audio in of Reel 2, channel 2" }).click();
  const list = page.locator(".desk-audio-cables ul");
  await expect(list).toContainText("Test pass-through 1 → Reel 2 · Test pass-through 1");
  await expect(panel.getByRole("textbox", { name: "Channel 2 name" })).toHaveAttribute("placeholder", "Test pass-through 1");
  await expect(panel.getByRole("button", { name: "Audio in of Reel 2, channel 2" })).toHaveAttribute("data-patched", "true");
  await expect(panel.getByRole("button", { name: "Audio in of Reel 2, channel 1" })).toHaveAttribute("data-patched", "false");
  expect(await page.evaluate(() => JSON.parse(localStorage.getItem("desk.audio.v1")!))).toEqual([{ from: 0, to: 1, gain: 1, port: 1 }]);
  await expect(page.locator(".desk-audio-cable")).toHaveCount(1);
  // The same out into the same channel again is refused; into channel 1 it is a second cable.
  await page.getByRole("button", { name: "Audio out of Test pass-through 1" }).click();
  await panel.getByRole("button", { name: "Audio in of Reel 2, channel 2" }).click();
  await expect(page.locator(".desk-audio-msg")).toHaveText("Test pass-through 1 → Reel 2 · Test pass-through 1 is already patched.");
  await page.getByRole("button", { name: "Audio out of Test pass-through 1" }).click();
  await panel.getByRole("button", { name: "Audio in of Reel 2, channel 1" }).click();
  await expect(page.locator(".desk-audio-cable")).toHaveCount(2);
  // A name relabels its cable.
  await panel.getByRole("textbox", { name: "Channel 2 name" }).fill("Bass");
  await expect(list).toContainText("Test pass-through 1 → Reel 2 · Bass");
  await expect(page.getByRole("slider", { name: "Send level, Test pass-through 1 → Reel 2 · Bass" })).toBeVisible();
  // × takes the channel and its cable away; the other stays.
  await panel.getByRole("button", { name: "Remove channel 2" }).click();
  await expect(page.locator(".desk-audio-cable")).toHaveCount(1);
  expect(await page.evaluate(() => JSON.parse(localStorage.getItem("desk.audio.v1")!))).toEqual([{ from: 0, to: 1, gain: 1 }]);
  // Cables saved into channel 6 (no channel list saved): channel 6 is there to see them. A
  // saved cable into an in its item lacks (TAPE has one) is dropped at load, the rest kept.
  const again = await open(page, [{ from: 0, to: 1, gain: 1, port: 5 }, { from: 0, to: 2, gain: 1, port: 3 }], true);
  await expect(rows(again)).toHaveCount(3);
  await expect(again.getByRole("button", { name: "Audio in of Reel 2, channel 6" })).toHaveAttribute("data-patched", "true");
  await expect(page.locator(".desk-audio-cable")).toHaveCount(1);
  expect(await page.evaluate(() => JSON.parse(localStorage.getItem("desk.audio.v1")!))).toEqual([{ from: 0, to: 1, gain: 1, port: 5 }]);
});

test("a scene keeps REEL's channels; a broken channel list or a cable into an in REEL lacks is refused", async ({ page }) => {
  const panel = await open(page, [{ from: 0, to: 1, gain: 1, port: 1 }]);
  await panel.getByRole("textbox", { name: "Channel 2 name" }).fill("Keys");
  const scenes = page.getByRole("group", { name: "Scenes" });
  await page.getByRole("button", { name: /^Scene:/ }).click();
  await scenes.getByRole("textbox", { name: "Scene name" }).fill("Reels");
  await scenes.getByRole("button", { name: "Save as", exact: true }).click();
  const [dl] = await Promise.all([page.waitForEvent("download"), scenes.getByRole("button", { name: "Export", exact: true }).click()]);
  type File = { states: Record<string, { face?: unknown }>; audio: object[] };
  const file = JSON.parse(await (await dl.createReadStream()).toArray().then((b) => Buffer.concat(b).toString("utf8"))) as File;
  expect(file.states["1"].face).toEqual({ channels: [{ port: 0, name: "", arm: true }, { port: 1, name: "Keys", arm: true }] });
  expect(file.audio).toEqual([{ from: 0, to: 1, gain: 1, port: 1 }]);
  for (const [face, audio, msg] of [
    [{ channels: [{ port: 9, name: "", arm: true }] }, file.audio, /^Not a desk scene: .*bad input number/],
    [{ channels: [{ port: 0, name: "", arm: "yes" }] }, file.audio, /^Not a desk scene: .*arm switch/],
    [file.states["1"].face, [{ from: 0, to: 1, gain: 1, port: 8 }], /^Not a desk scene: .*ends on no audio in 8/],
    [file.states["1"].face, [{ from: 1, to: 0, gain: 1, port: 1 }], /^Not a desk scene: .*ends on no audio in 1/],
  ] as const) {
    const bad = structuredClone(file);
    bad.states["1"].face = face;
    bad.audio = audio as object[];
    await page.locator("#desk-scene-import").setInputFiles({ name: "Bad.desk.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify({ ...bad, name: "Bad" })) });
    await expect(page.locator(".desk-scene-msg")).toHaveText(msg);
  }
  // The good one loads: the name and the cable come back after a change.
  await panel.getByRole("button", { name: "Remove channel 2" }).click();
  await expect(rows(panel)).toHaveCount(1);
  await page.locator("#desk-scene-import").setInputFiles({ name: "Reels.desk.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(file)) });
  await expect(rows(panel)).toHaveCount(2);
  await expect(panel.getByRole("textbox", { name: "Channel 2 name" })).toHaveValue("Keys");
  await expect(page.locator(".desk-audio-cables ul")).toContainText("Test pass-through 1 → Reel 2 · Keys");
});
