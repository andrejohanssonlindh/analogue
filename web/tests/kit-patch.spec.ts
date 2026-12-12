// J5: the web patch model with data blocks (format v3), on the kit test page's toy
// instrument; the same rules as tools/patch_model.py and crates/render/src/patch.rs.
import { expect, test } from "@playwright/test";

test.beforeEach(async ({ page }) => {
  await page.goto("./dev/kit.html");
  await expect(page.locator("#ready")).toHaveText("ready");
});

type Api = {
  fromDict(d: unknown): { data: Record<string, number[]>; missing: string[] };
  toDict(name: string, params: object, cables?: object, data?: object): Record<string, unknown>;
  defaultData(): Record<string, number[]>;
};

test("data blocks round trip; older versions and missing blocks take the defaults", async ({ page }) => {
  const r = await page.evaluate(() => {
    const k = (window as unknown as { kitPatch: Api }).kitPatch;
    const d = k.toDict("x", {}, {}, { steps: [1.25, -5, 5, 0.123456], flags: [1, 2] });
    const back = k.fromDict(JSON.parse(JSON.stringify(d)));
    const v2 = k.fromDict({ format: "toy-patch", version: 2, name: "", params: {} });
    const partial = k.fromDict({ ...d, data: { steps: [0, 0, 0, 0] } });
    return { d, back, v2, partial, init: k.defaultData() };
  });
  expect(r.d.version).toBe(3);
  expect(r.d.data).toEqual({ steps: [1.25, -5, 5, 0.1235], flags: [1, 2] });
  expect(r.back.data).toEqual(r.d.data);
  expect(r.back.missing).toEqual([]);
  expect(r.v2.data).toEqual({ steps: [0, 0, 0, 0], flags: [1, 1] });
  expect(r.v2.missing).toEqual(["level", "data:steps", "data:flags"]);
  expect(r.partial.data.flags).toEqual([1, 1]);
  expect(r.partial.missing).toEqual(["data:flags"]);
  expect(r.init).toEqual(r.v2.data);
});

test("bad data is refused", async ({ page }) => {
  const errors = await page.evaluate(() => {
    const k = (window as unknown as { kitPatch: Api }).kitPatch;
    const d = k.toDict("x", {});
    const bad = [
      { steps: [0, 0, 0] },
      { steps: [0, 0, 0, 9] },
      { steps: [0, 0, 0, "x"] },
      { steps: [0, 0, 0, null] },
      { nope: [0] },
      [1, 2],
    ];
    const out = bad.map((data) => {
      try {
        k.fromDict({ ...d, data });
        return "accepted";
      } catch (e) {
        return String(e);
      }
    });
    try {
      k.fromDict({ ...d, version: 2 });
      out.push("accepted");
    } catch (e) {
      out.push(String(e));
    }
    return out;
  });
  expect(errors[0]).toContain("length");
  expect(errors[1]).toContain("outside");
  expect(errors[2]).toContain("number");
  expect(errors[3]).toContain("number");
  expect(errors[4]).toContain("unknown data");
  expect(errors[5]).toContain("object");
  expect(errors[6]).toContain("unknown keys");
});
