// DK3.1: pedals on the desk. A pedal is an item with an audio IN and OUT, drawn in the
// kit panel's pedal look: its enclosure colour, screws, a name plate with its tagline, its
// big knobs, and a footswitch whose red lamp is lit while the pedal is in. The test pedal
// (Thru) is not in the Add menu; tests add it. Its sound (knobs and footswitch) is kept
// over a reload and in scenes like any item's.
import { expect, test, type Page } from "@playwright/test";

type W = { desk: { add(kind: string): number; view: { set(v: object): void } } };

async function open(page: Page): Promise<number> {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    localStorage.setItem("desk.v1", JSON.stringify({ items: [{ slot: 16, kind: "output", x: 600, y: 0, midi: "off", theme: "desk" }], theme: "black" }));
  });
  await page.reload();
  const slot = await page.evaluate(() => (window as unknown as W).desk.add("thru"));
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: 10, zoom: 1 }));
  return slot;
}

test("the test pedal: its face, footswitch and lamp; not offered in the Add menu", async ({ page }) => {
  const slot = await open(page);
  expect(slot).toBe(0);
  const item = page.locator('.desk-item[data-slot="0"]');
  await expect(item.getByRole("heading", { name: "Thru 1" })).toBeVisible();
  const panel = item.locator(".panel.look-pedal");
  await expect(panel).toBeVisible();
  await expect(panel.locator(".pedal-name")).toHaveText("Thru");
  await expect(panel.locator(".pedal-tagline")).toHaveText("test pass-through");
  await expect(panel.locator(".pedal-screw")).toHaveCount(4);
  expect(await panel.evaluate((el) => getComputedStyle(el).getPropertyValue("--body").trim())).toBe("#5e6e78");
  // Painted in it (the desk's themes and the rack's panel background leave a pedal alone).
  expect(await panel.evaluate((el) => getComputedStyle(el).backgroundColor)).toBe("rgb(94, 110, 120)");
  await expect(item.getByRole("combobox", { name: /^Theme for/ })).toHaveCount(0);
  await page.getByRole("combobox", { name: "Desk theme" }).selectOption({ index: 2 });
  expect(await panel.evaluate((el) => getComputedStyle(el).backgroundColor)).toBe("rgb(94, 110, 120)");
  // The header fits on the enclosure: Remove is inside the item.
  const ib = (await item.boundingBox())!;
  const rb = (await item.getByRole("button", { name: /^Remove/ }).boundingBox())!;
  expect(rb.x + rb.width).toBeLessThanOrEqual(ib.x + ib.width + 0.5);
  // A big knob, in the pedal's row.
  const level = panel.locator('[data-control="level"]');
  await expect(level).toHaveClass(/\bbig\b/);
  expect((await level.locator("svg").boundingBox())!.width).toBeGreaterThan(60);
  // The footswitch: at the foot, with its lamp lit while the pedal is in.
  const stomp = panel.getByRole("button", { name: "Thru Bypass" });
  const lamp = panel.locator(".pedal-lamp");
  await expect(panel.locator(".pedal-foot [data-control=bypass]")).toHaveCount(1);
  await expect(stomp).toHaveAttribute("aria-pressed", "false");
  await expect(lamp).toHaveAttribute("data-lit", "true");
  await stomp.click();
  await expect(stomp).toHaveAttribute("aria-pressed", "true");
  await expect(lamp).toHaveAttribute("data-lit", "false");
  await stomp.focus();
  await page.keyboard.press("Enter");
  await expect(lamp).toHaveAttribute("data-lit", "true");
  // Audio jacks: an IN and an OUT, patched like any item's.
  await item.getByRole("button", { name: "Audio out of Thru 1", exact: true }).click();
  await page.getByRole("button", { name: "Audio in of Output", exact: true }).click();
  await expect(page.locator(".desk-audio-msg")).toHaveText("Thru 1 → Output patched.");
  await expect(item.getByRole("button", { name: "Audio in of Thru 1", exact: true })).toBeVisible();
  // The Add menu does not offer the test pedal.
  await page.locator("details.desk-add > summary").click();
  await expect(page.locator('[data-add="thru"]')).toHaveCount(0);
});

test("DK3.2–DK3.4: SIEVE, BITCRUSH, CHORUS, REVERB and DELAY come from the Add menu with FXboard's controls", async ({ page }) => {
  await open(page);
  for (const [, name, tagline, color, big, ctls] of [
    ["sieve", "Sieve", "resonant filter", "rgb(122, 38, 48)", "cutoff", ["Reso", "Drive", "Mix", "Mode"]],
    ["bitcrush", "Bitcrush", "bits and aliasing", "rgb(143, 154, 60)", "bits", ["Rate", "Mix"]],
    ["chorus", "Chorus", "swirl and widen", "rgb(79, 127, 134)", "depth", ["Rate", "Mix", "Width"]],
    ["reverb", "Reverb", "room to hall", "rgb(59, 58, 94)", "decay", ["Size", "Damping", "Mix"]],
    ["delay", "Delay", "stereo echo", "rgb(168, 104, 58)", "time", ["Div", "Feedback", "Mix", "Tone"]],
  ] as const) {
    await page.locator("details.desk-add > summary").click();
    await page.getByRole("button", { name: `Add ${name}` }).click();
    const item = page.locator(".desk-item").filter({ has: page.getByRole("heading", { name: new RegExp(`^${name} \\d+$`) }) });
    const panel = item.locator(".panel.look-pedal");
    await expect(panel.locator(".pedal-name")).toHaveText(name);
    await expect(panel.locator(".pedal-tagline")).toHaveText(tagline);
    expect(await panel.evaluate((el) => getComputedStyle(el).backgroundColor)).toBe(color);
    await expect(panel.locator(`[data-control="${big}"]`)).toHaveClass(/\bbig\b/);
    for (const c of ctls) await expect(panel.getByRole("slider", { name: new RegExp(`${c}$`) })).toBeVisible();
    await expect(panel.getByRole("button", { name: /Bypass$/ })).toHaveAttribute("aria-pressed", "false");
  }
  // Readouts in the pedal's units: SIEVE's CUTOFF in Hz (1.2 kHz by default), its MODE by
  // name; BITCRUSH's RATE in kHz, RAW a switch.
  const sieve = page.locator(".panel.look-pedal").filter({ hasText: "Sieve" });
  await expect(sieve.locator('[data-control="cutoff"] .ctl-value')).toHaveText(/^1\.20? kHz$/);
  await expect(sieve.locator('[data-control="mode"] .ctl-value')).toHaveText("LP");
  await sieve.locator('[data-control="mode"]').focus();
  await page.keyboard.press("End");
  await expect(sieve.locator('[data-control="mode"] .ctl-value')).toHaveText("HP");
  const crush = page.locator(".panel.look-pedal").filter({ hasText: "Bitcrush" });
  await expect(crush.locator('[data-control="rate"] .ctl-value')).toHaveText(/^8\.00? kHz$/);
  await expect(crush.locator('[data-control="raw"]')).toBeVisible();
  // CHORUS's RATE in Hz, REVERB's DECAY in seconds (FXboard's defaults).
  await expect(page.locator(".panel.look-pedal").filter({ hasText: "Chorus" }).locator('[data-control="rate"] .ctl-value')).toHaveText(/^0\.60? Hz$/);
  await expect(page.locator(".panel.look-pedal").filter({ hasText: "Reverb" }).locator('[data-control="decay"] .ctl-value')).toHaveText(/^2\.50? s$/);
  // DELAY: DIV by name, SYNC (on: the desk's tempo) and PING-PONG as switches.
  const delay = page.locator(".panel.look-pedal").filter({ hasText: "Delay" });
  await expect(delay.locator('[data-control="div"] .ctl-value')).toHaveText("1/8.");
  await expect(delay.getByRole("button", { name: "Delay Sync" })).toHaveAttribute("aria-pressed", "true");
  await expect(delay.getByRole("button", { name: "Delay Ping-pong" })).toHaveAttribute("aria-pressed", "false");
  // RAW's legend is legible on the switch's own face (WCAG contrast ≥ 4.5), on a light
  // enclosure whose other legends are dark.
  const ratio = await crush.locator('[data-control="raw"] .ctl-label').evaluate((el) => {
    const rgb = (s: string) => s.match(/\d+(\.\d+)?/g)!.slice(0, 3).map(Number);
    const lum = (c: number[]) => {
      const [r, g, b] = c.map((v) => v / 255).map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
      return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    const fg = lum(rgb(getComputedStyle(el).color));
    const bg = lum(rgb(getComputedStyle(el.parentElement!).backgroundColor));
    return (Math.max(fg, bg) + 0.05) / (Math.min(fg, bg) + 0.05);
  });
  expect(ratio).toBeGreaterThanOrEqual(4.5);
});

test("the pedal's knobs and footswitch are kept over a reload and in a scene", async ({ page }) => {
  await open(page);
  const panel = () => page.locator('.desk-item[data-slot="0"] .panel.look-pedal');
  await panel().locator('[data-control="level"]').focus();
  await page.keyboard.press("Home");
  await panel().getByRole("button", { name: "Thru Bypass" }).click();
  await page.reload();
  await expect(panel().locator('[data-control="level"]')).toHaveAttribute("aria-valuenow", "0");
  await expect(panel().locator(".pedal-lamp")).toHaveAttribute("data-lit", "false");
  // A scene keeps them too (as control values).
  await page.getByRole("button", { name: /^Scene:/ }).click();
  const group = page.getByRole("group", { name: "Scenes" });
  await group.getByRole("textbox", { name: "Scene name" }).fill("Pedal");
  await group.getByRole("button", { name: "Save as", exact: true }).click();
  await group.getByRole("button", { name: "Clear desk", exact: true }).click();
  await expect(page.locator(".desk-item")).toHaveCount(0);
  await group.getByRole("combobox", { name: "Scenes" }).selectOption({ label: "Pedal" });
  await group.getByRole("button", { name: "Load", exact: true }).click();
  await expect(panel().locator('[data-control="level"]')).toHaveAttribute("aria-valuenow", "0");
  await expect(panel().locator(".pedal-lamp")).toHaveAttribute("data-lit", "false");
});
