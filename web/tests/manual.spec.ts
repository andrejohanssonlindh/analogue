// MAN.2: the manuals on the site. The Markdown renderer's pieces (Node); /manual/ lists every
// manual and shows one; links between manuals stay on the site; the lander and the desk's
// items link to their manual.
import { expect, test } from "@playwright/test";
import { inline, render } from "../src/manual/md";

test.describe("MAN.2 the Markdown renderer", () => {
  test("headings, lists (nested), tables, bold, code, links; text is escaped", () => {
    const h = render(
      [
        "# Kettle: user manual",
        "",
        "## 2. Quick start",
        "",
        "Turn **VCO DECAY** and see `kettle.md` or [Recipe](recipe.md#3-the-face).",
        "A <script> stays text.",
        "",
        "1. One",
        "2. Two",
        "   - nested",
        "3. Three",
        "",
        "| Knob | What |",
        "| --- | --- |",
        "| **CUTOFF** | the filter |",
      ].join("\n"),
      (href) => href.replace(/^(\w+)\.md/, "?m=$1"),
    );
    expect(h).toContain('<h1 id="kettle-user-manual">Kettle: user manual</h1>');
    expect(h).toContain('<h2 id="2-quick-start">');
    expect(h).toContain("<strong>VCO DECAY</strong>");
    expect(h).toContain("<code>kettle.md</code>");
    expect(h).toContain('<a href="?m=recipe#3-the-face">Recipe</a>');
    expect(h).toContain("A &lt;script&gt; stays text.");
    expect(h).not.toContain("<script>");
    expect(h.replace(/\s+/g, "")).toContain("<ol><li>One</li><li>Two<ul><li>nested</li></ul></li><li>Three</li></ol>");
    expect(h).toContain("<thead><tr><th>Knob</th><th>What</th></tr></thead>");
    expect(h).toContain("<td><strong>CUTOFF</strong></td>");
  });

  test("a link that is not a page or a web address is dropped", () => {
    expect(inline("[x](javascript:alert(1))")).toContain('href="#"');
    expect(inline("*soft* and **hard**")).toBe("<em>soft</em> and <strong>hard</strong>");
  });
});

test("MAN.2 /manual/ lists every manual and shows one", async ({ page }) => {
  await page.goto("./manual/");
  const nav = page.getByRole("navigation", { name: "Manuals" });
  await expect(nav.getByRole("link")).toHaveText(["← Analogue", "Fivefold", "Kettle", "Skillet", "Colander", "Whisk", "Curdle", "Recipe", "Ferment", "Timer", "Supper", "MIDI device"]);
  await nav.getByRole("link", { name: "Kettle" }).click();
  await expect(page).toHaveURL(/manual\/\?m=kettle$/);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Kettle: user manual");
  await expect(page.getByRole("heading", { name: "2. Quick start" })).toBeVisible();
  await expect(nav.getByRole("link", { name: "Kettle" })).toHaveAttribute("aria-current", "page");
  await expect(page).toHaveTitle("Kettle — manual");
  // The bold panel labels are there. A name that is no manual: the list.
  await expect(page.locator("article strong", { hasText: "VCO DECAY" }).first()).toBeVisible();
  await page.goto("./manual/?m=nope");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Manuals");
  await expect(page.getByText("There is no manual called “nope”.")).toBeVisible();
});

test("MAN.2 the lander and each desk instrument and sequencer link to their manual", async ({ page }) => {
  await page.goto("./");
  for (const id of ["fivefold", "kettle", "skillet", "colander", "whisk", "curdle"])
    await expect(page.locator(`[data-instrument="${id}"]`).getByRole("link", { name: "Manual" })).toHaveAttribute("href", new RegExp(`manual/\\?m=${id}$`));
  await page.setViewportSize({ width: 1800, height: 1200 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    const item = (slot: number, kind: string, y: number) => ({ slot, kind, x: 0, y, midi: "off", theme: "desk" });
    localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items: [item(0, "kettle", 0), item(18, "ferment", 900)], theme: "black" }));
  });
  await page.reload();
  await expect(page.getByRole("link", { name: "Kettle 1: manual" })).toHaveAttribute("href", /manual\/\?m=kettle$/);
  await expect(page.getByRole("link", { name: "Ferment 1: manual" })).toHaveAttribute("href", /manual\/\?m=ferment$/);
});

test("DK12.7 the MIDI device manual: on the list after the sequencers, linked from the device item and from Recipe's and Ferment's manuals", async ({ page }) => {
  await page.goto("./manual/?m=mididevice");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("MIDI device: user manual");
  const names = await page.getByRole("navigation", { name: "Manuals" }).getByRole("listitem").allTextContents();
  expect(names.slice(-5)).toEqual(["Recipe", "Ferment", "Timer", "Supper", "MIDI device"]);
  for (const m of ["recipe", "ferment"]) {
    await page.goto(`./manual/?m=${m}`);
    await expect(page.locator(".manual-text").getByRole("link", { name: /MIDI device manual/ }).first()).toHaveAttribute("href", /^\?m=mididevice(#.*)?$/);
  }
  await page.setViewportSize({ width: 1800, height: 1200 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    const item = (slot: number, kind: string, y: number) => ({ slot, kind, x: 0, y, midi: "off", theme: "desk" });
    localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items: [item(22, "mididevice", 0)], theme: "black" }));
  });
  await page.reload();
  await expect(page.getByRole("link", { name: /: manual$/ })).toHaveAttribute("href", /manual\/\?m=mididevice$/);
});

test("DK13.3 the Timer manual: on the list after Ferment, linked from the Timer item and from Kettle's manual", async ({ page }) => {
  await page.goto("./manual/?m=timer");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Timer: user manual");
  await expect(page.getByRole("heading", { name: "4. The patterns" })).toBeVisible();
  await page.goto("./manual/?m=kettle");
  await expect(page.locator(".manual-text").getByRole("link", { name: "the Timer manual" })).toHaveAttribute("href", /^\?m=timer$/);
  await page.setViewportSize({ width: 1800, height: 1200 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    const item = (slot: number, kind: string, y: number) => ({ slot, kind, x: 0, y, midi: "off", theme: "desk" });
    localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items: [item(18, "timer", 0)], theme: "black" }));
  });
  await page.reload();
  await expect(page.getByRole("link", { name: "Timer 1: manual" })).toHaveAttribute("href", /manual\/\?m=timer$/);
});

test("DK14.6 the Supper manual: on the list after Timer, linked from the Supper item and from Recipe's manual", async ({ page }) => {
  await page.goto("./manual/?m=supper");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Supper: user manual");
  await expect(page.getByRole("heading", { name: "7. Scenes in a song" })).toBeVisible();
  await page.goto("./manual/?m=recipe");
  await expect(page.locator(".manual-text").getByRole("link", { name: "the Supper manual" })).toHaveAttribute("href", /^\?m=supper$/);
  await page.setViewportSize({ width: 1800, height: 1200 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    const item = (slot: number, kind: string, y: number) => ({ slot, kind, x: 0, y, midi: "off", theme: "desk" });
    localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items: [item(30, "supper", 0)], theme: "black" }));
  });
  await page.reload();
  await expect(page.getByRole("link", { name: "Supper: manual" })).toHaveAttribute("href", /manual\/\?m=supper$/);
});
