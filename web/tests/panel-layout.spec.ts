// D-077 (L5, L6): panels drawn at the original's places. Every control with a measured
// place (controls.json `at`, mm from the panel's top left) has its knob, lever or cap
// centred there, to scale; faces and labels do not overlap; phones keep swipe pages.
import { expect, test, type Page } from "@playwright/test";
import * as kettle from "../src/instruments/kettle/controls.generated";
import * as skillet from "../src/instruments/skillet/controls.generated";
import * as colander from "../src/instruments/colander/controls.generated";
import * as whisk from "../src/instruments/whisk/controls.generated";
import { deskJson } from "./support/desk";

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
  await page.evaluate((v) => localStorage.setItem("desk.v1", v), deskJson(["kettle", "skillet", "colander", "whisk"]));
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

/** Each placed face on the page: its width and scale, and the legends (labels, lever
 * legends, LED rows) that reach outside it or over another control's face, in px. */
async function legends(page: Page) {
  return page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>(".panel.placed .panel-face")].map((face) => {
      const fb = face.getBoundingClientRect();
      const mm = fb.width / Number(getComputedStyle(face).getPropertyValue("--pw"));
      const id = (e: Element) => {
        const c = e.closest<HTMLElement>(".ctl");
        return (c?.matches("[data-control]") ? c : c?.querySelector<HTMLElement>("[data-control]"))?.dataset.control ?? "?";
      };
      const faces = [...face.querySelectorAll<HTMLElement>(".ctl")].map((c) => ({
        id: id(c),
        r: (c.querySelector(".lever-body, .push-cap, svg") ?? c).getBoundingClientRect(),
      }));
      const out: string[] = [];
      const over: string[] = [];
      for (const el of face.querySelectorAll<HTMLElement>(".ctl-label, .lever-legend, .led-row")) {
        const r = el.getBoundingClientRect();
        if (!r.width || !r.height) continue;
        const o = Math.max(fb.left - r.left, r.right - fb.right, fb.top - r.top, r.bottom - fb.bottom);
        if (o > 0.5) out.push(`${id(el)} ${el.className} ${o.toFixed(1)} px`);
        for (const f of faces) {
          if (f.id === id(el)) continue;
          const x = Math.min(r.right, f.r.right) - Math.max(r.left, f.r.left);
          const y = Math.min(r.bottom, f.r.bottom) - Math.max(r.top, f.r.top);
          if (x > 1 && y > 1) over.push(`${id(el)} ${el.className} over ${f.id}`);
        }
      }
      // A button's legend under its cap: the gap between them, px (DK8.6).
      const gaps = [...face.querySelectorAll<HTMLElement>(".ctl.push")].flatMap((c) => {
        const cap = c.querySelector(".push-cap")?.getBoundingClientRect();
        const l = c.querySelector(".ctl-label")?.getBoundingClientRect();
        return cap && l && l.height ? [{ id: id(c), gap: l.top - cap.bottom }] : [];
      });
      // Printed frames (DK8.7): where each is drawn against its measured box (mm), and the
      // legends that cross one of its lines.
      const frames = [...face.querySelectorAll<HTMLElement>(".panel-frame")].map((e) => {
        const r = e.getBoundingClientRect();
        const s = e.style;
        const want = ["--fx", "--fy", "--fw", "--fh"].map((k) => Number(s.getPropertyValue(k)));
        const got = [(r.left - fb.left) / mm, (r.top - fb.top) / mm, r.width / mm, r.height / mm];
        return { name: e.textContent ?? "", off: Math.max(...got.map((g, i) => Math.abs(g - want[i]))), r };
      });
      const crossing: string[] = [];
      for (const el of face.querySelectorAll<HTMLElement>(".ctl-label, .lever-legend")) {
        const r = el.getBoundingClientRect();
        if (!r.width || !r.height) continue;
        for (const f of frames) {
          const inside = r.left >= f.r.left && r.right <= f.r.right && r.top >= f.r.top && r.bottom <= f.r.bottom;
          const apart = r.right <= f.r.left || r.left >= f.r.right || r.bottom <= f.r.top || r.top >= f.r.bottom;
          if (!inside && !apart) crossing.push(`${id(el)} ${el.className} across ${f.name}`);
        }
      }
      return {
        module: face.closest<HTMLElement>(".desk-item")?.dataset.module ?? document.title,
        width: fb.width,
        mm,
        out,
        over,
        gaps,
        frames: frames.map((f) => ({ name: f.name, off: f.off })),
        crossing,
      };
    }),
  );
}

/** DK8.6: every button's legend clear of its cap by 0.6 mm and at least 2 px. */
function gapsOk(f: { module: string; mm: number; gaps: { id: string; gap: number }[] }): void {
  expect(f.gaps.length, `${f.module}: buttons measured`).toBeGreaterThan(0);
  const close = f.gaps.filter((g) => g.gap < Math.max(2, 0.6 * f.mm)).map((g) => `${g.id} ${g.gap.toFixed(1)} px`);
  expect(close, `${f.module}: button legends too close to their caps`).toEqual([]);
}

/** DK8.7: no legend over another control's face or across a frame line; frames drawn
 * where they were measured (to 0.3 mm), so the ones that meet share a line. */
function clearOk(f: { module: string; over: string[]; crossing: string[]; frames: { name: string; off: number }[] }): void {
  expect(f.over, `${f.module}: legends over other controls`).toEqual([]);
  expect(f.crossing, `${f.module}: legends across frame lines`).toEqual([]);
  for (const fr of f.frames) expect(fr.off, `${f.module}: frame ${fr.name} as measured`).toBeLessThan(0.3);
}

test("DK8.5: on the desk a placed panel has one scale at any window size, and its legends stay on it", async ({ page }) => {
  const at = async (w: number, h: number) => {
    await page.setViewportSize({ width: w, height: h });
    await page.goto("./desk/");
    await page.evaluate(() => {
      localStorage.clear();
      const it = (slot: number, kind: string, x: number, y: number) => ({ slot, kind, x, y, midi: "off", theme: "desk" });
      localStorage.setItem("desk.v1", JSON.stringify({ items: [it(0, "kettle", 0, 0), it(1, "skillet", 0, 800), it(2, "colander", 1800, 0), it(3, "whisk", 1800, 800)], theme: "black" }));
    });
    await page.reload();
    await page.getByRole("button", { name: "Zoom to 100 %" }).click();
    return legends(page);
  };
  const small = await at(1280, 720);
  const big = await at(3440, 1392);
  expect(small.map((f) => f.module).sort()).toEqual(["colander", "kettle", "skillet", "whisk"]);
  for (const [i, f] of small.entries()) {
    expect(f.mm, `${f.module} scale`).toBeCloseTo(4.2, 2);
    expect(Math.abs(f.width - big[i].width), `${f.module} width at both sizes`).toBeLessThan(0.5);
    expect(f.out, `${f.module}: legends outside the face`).toEqual([]);
    gapsOk(f);
    clearOk(f);
  }
});

test("DK8.5: on each instrument's page the legends stay on the face", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  for (const id of ["kettle", "skillet", "colander", "whisk"]) {
    await page.goto(`./${id}/`);
    const [f] = await legends(page);
    expect(f.out, `${id}: legends outside the face`).toEqual([]);
    gapsOk(f);
    clearOk(f);
  }
});

