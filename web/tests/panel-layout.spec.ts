// D-077 (L5, L6): panels drawn at the original's places. Every control with a measured
// place (controls.json `at`, mm from the panel's top left) has its knob, lever or cap
// centred there, to scale; faces and labels do not overlap; phones keep swipe pages.
import { expect, test, type Page } from "@playwright/test";
import * as kettle from "../src/instruments/kettle/controls.generated";
import * as skillet from "../src/instruments/skillet/controls.generated";
import * as colander from "../src/instruments/colander/controls.generated";
import * as whisk from "../src/instruments/whisk/controls.generated";

const TABLES = { kettle, skillet, colander, whisk };

interface Placed {
  id: string;
  x: number;
  y: number;
  face: { l: number; t: number; r: number; b: number };
  label?: { l: number; t: number; r: number; b: number };
}

/** Each placed control's face centre in mm from the panel face's top left. */
async function measure(page: Page, scope: string): Promise<{ ratio: number; strip: number; ctl: Placed[] }> {
  return page.evaluate((scope) => {
    const face = document.querySelector<HTMLElement>(`${scope} .panel.placed .panel-face`);
    if (!face) throw new Error(`no placed panel in ${scope}`);
    const fr = face.getBoundingClientRect();
    const pw = Number(getComputedStyle(face).getPropertyValue("--pw"));
    const mm = fr.width / pw;
    const box = (r: DOMRect) => ({ l: r.left, t: r.top, r: r.right, b: r.bottom });
    const ctl: Placed[] = [];
    for (const el of face.querySelectorAll<HTMLElement>("[data-control]")) {
      const c = el.closest<HTMLElement>(".ctl")!;
      if (!c.style.getPropertyValue("--x") || c.classList.contains("extra")) continue;
      const part = c.classList.contains("lever")
        ? c.querySelector(".lever-body")!
        : c.classList.contains("push")
          ? c.querySelector(".push-cap")!
          : c.querySelector("svg")!;
      const r = part.getBoundingClientRect();
      const label = c.querySelector(".ctl-label")?.getBoundingClientRect();
      ctl.push({
        id: el.dataset.control!,
        x: (r.left + r.width / 2 - fr.left) / mm,
        y: (r.top + r.height / 2 - fr.top) / mm,
        face: box(r),
        label: label && label.width > 0 ? box(label) : undefined,
      });
    }
    const strip = Number(face.style.getPropertyValue("--strip") || 0);
    return { ratio: fr.height / fr.width, strip, ctl };
  }, scope);
}

const overlap = (a: Placed["face"], b: Placed["face"], slack = 0) =>
  a.l < b.r - slack && b.l < a.r - slack && a.t < b.b - slack && b.t < a.b - slack;

function check(id: keyof typeof TABLES, got: { ratio: number; strip: number; ctl: Placed[] }): void {
  const t = TABLES[id];
  const L = t.LAYOUT!;
  // The original's face, plus a strip under it for controls it lacks (clone extras).
  expect(got.strip > 0).toBe(t.CONTROLS.some((c) => !c.at));
  expect(got.ratio).toBeCloseTo((L.height_mm + got.strip) / L.bay_x_mm, 2);
  const want = t.CONTROLS.filter((c) => c.at);
  expect(got.ctl.map((c) => c.id).sort(), `${id}: placed controls`).toEqual(want.map((c) => c.id).sort());
  for (const c of want) {
    const g = got.ctl.find((p) => p.id === c.id)!;
    expect(Math.abs(g.x - c.at![0]), `${id} ${c.id} x`).toBeLessThan(0.5);
    expect(Math.abs(g.y - c.at![1]), `${id} ${c.id} y`).toBeLessThan(0.5);
  }
  for (const a of got.ctl)
    for (const b of got.ctl) {
      if (a.id >= b.id) continue;
      expect(overlap(a.face, b.face), `${id}: ${a.id} and ${b.id} faces overlap`).toBe(false);
      if (a.label && b.label)
        expect(overlap(a.label, b.label, 1.5), `${id}: ${a.id} and ${b.id} labels overlap`).toBe(false);
    }
}

test("Kettle's page draws the panel at the original's places on desktop", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./kettle/");
  check("kettle", await measure(page, "body"));
  await expect(page.locator(".panel-face")).not.toHaveAttribute("style", /--strip/); // no extras strip (D-078)
  // The step lights sit over their pitch knobs.
  const lights = await page
    .locator(".step-light")
    .evaluateAll((ls) => ls.map((l) => l.getBoundingClientRect().x + l.getBoundingClientRect().width / 2));
  const knobs = await page
    .locator('[data-control^="pitch_"] svg')
    .evaluateAll((ks) => ks.map((k) => k.getBoundingClientRect().x + k.getBoundingClientRect().width / 2));
  expect(lights).toHaveLength(8);
  lights.forEach((x, i) => expect(Math.abs(x - knobs[i])).toBeLessThan(6));
});

test("phones keep the swipe pages (no placed panel)", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("./kettle/");
  await expect(page.locator(".panel")).not.toHaveClass(/placed/);
  await expect(page.locator(".panel-section").first()).toBeVisible();
});

test("the desk draws all four modules at their places", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./desk/");
  await page.evaluate(() => localStorage.setItem("rack.slots.v1", JSON.stringify(["kettle", "skillet", "colander", "whisk"])));
  await page.reload();
  // At 100 %, so the label tolerances are in screen pixels as on the instruments' pages.
  await page.getByRole("button", { name: "Zoom to 100 %" }).click();
  for (const [i, id] of (["kettle", "skillet", "colander", "whisk"] as const).entries()) {
    check(id, await measure(page, `.slot[data-slot="${i}"]`));
  }
  // The page itself never scrolls: the desk pans instead.
  const h = await page.evaluate(() => document.documentElement.scrollHeight);
  expect(h).toBeLessThanOrEqual(1392);
});
