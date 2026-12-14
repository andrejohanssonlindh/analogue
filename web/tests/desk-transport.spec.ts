// DK0.3: the desk transport. The host's clock (web/src/kit/audio/transport.ts) follows the
// rules of kit::transport::Clock; these are the Rust tests' cases. The host gives every
// engine the transport each block (a probe engine reports what it was told).
import { expect, test } from "@playwright/test";

type State = { bpm: number; beat: number; running: boolean };

test.beforeEach(async ({ page }) => {
  await page.goto("./dev/host.html");
  await expect(page.locator("#ready")).toHaveText("ready");
});

test("the clock: 120 BPM exact to a sample, START, STOP, CONTINUE, tempo range", async ({ page }) => {
  const r = await page.evaluate(() => {
    const C = (window as unknown as { DeskClock: new (rate: number) => any }).DeskClock;
    const c = new C(48_000);
    c.setBpm(120);
    c.realtime(0xfa);
    let n = 0;
    let worst = 0;
    for (let i = 0; i < 20_000; i++) {
      const block = 1 + ((i * 37) % 128);
      c.advance(block);
      n += block;
      worst = Math.max(worst, Math.abs(c.state().beat * 24_000 - n));
    }
    const d = new C(48_000);
    d.advance(48_000);
    const stopped = d.state().beat;
    d.realtime(0xfa);
    d.advance(24_000);
    d.realtime(0xfc);
    d.advance(24_000);
    const afterStop = d.state().beat;
    d.realtime(0xfb);
    d.advance(12_000);
    const afterContinue = d.state().beat;
    d.setBpm(3000);
    const mid = d.state().bpm;
    d.setBpm(20_000);
    const hi = d.state().bpm;
    d.setBpm(1);
    return { n, worst, stopped, afterStop, afterContinue, mid, hi, lo: d.state().bpm };
  });
  expect(r.n).toBeGreaterThan(1_000_000);
  expect(r.worst).toBeLessThan(1);
  expect(r).toMatchObject({ stopped: 0, afterStop: 1, afterContinue: 1.5, mid: 3000, hi: 10_000, lo: 20 });
});

test("the clock follows MIDI clock: beats, tempo, START and SONG POSITION", async ({ page }) => {
  const r = await page.evaluate(() => {
    const C = (window as unknown as { DeskClock: new (rate: number) => any }).DeskClock;
    const c = new C(48_000);
    c.setSource("midi");
    for (let i = 0; i < 30; i++) {
      c.realtime(0xf8);
      c.advance(1000);
    }
    const before = c.state();
    c.realtime(0xfa);
    const atTicks: number[] = [];
    let backwards = false;
    let last = 0;
    for (let k = 0; k <= 48; k++) {
      c.realtime(0xf8);
      const b = c.state().beat;
      atTicks.push(b);
      if (b < last) backwards = true;
      for (let j = 0; j < 4; j++) {
        c.advance(250);
        if (c.state().beat < b || c.state().beat >= b + 1 / 24) backwards = true;
        last = c.state().beat;
      }
    }
    c.advance(5000);
    const late = c.state().beat;
    for (let i = 0; i < 25; i++) {
      c.realtime(0xf8);
      c.advance(500);
    }
    const fast = c.state().bpm;
    c.realtime(0xfa);
    const start = c.state().beat;
    c.realtime(0xf8);
    const downbeat = c.state().beat;
    c.realtime(0xf8);
    c.realtime(0xfc);
    c.songPosition(16);
    const spp = c.state().beat;
    c.realtime(0xfb);
    c.realtime(0xf8);
    const firstAfterContinue = c.state().beat;
    return { before, atTicks, backwards, late, fast, start, downbeat, spp, firstAfterContinue };
  });
  expect(r.before.beat).toBe(0);
  expect(r.before.running).toBe(false);
  expect(Math.abs(r.before.bpm - 120)).toBeLessThan(1e-3);
  expect(r.atTicks).toEqual(Array.from({ length: 49 }, (_, k) => k / 24));
  expect(r.backwards).toBe(false);
  expect(r.late).toBeLessThan(2 + 1 / 24);
  expect(Math.abs(r.fast - 240)).toBeLessThan(1e-3);
  expect([r.start, r.downbeat]).toEqual([0, 0]);
  expect([r.spp, r.firstAfterContinue]).toEqual([4, 4]);
});

test("DK0.5: a source change while running never steps back; tick gaps leave the tempo", async ({ page }) => {
  const r = await page.evaluate(() => {
    const C = (window as unknown as { DeskClock: new (rate: number) => any }).DeskClock;
    const c = new C(48_000);
    c.realtime(0xfa);
    c.advance(10_500);
    const before = c.state().beat;
    c.setSource("midi");
    c.realtime(0xf8);
    const after = c.state().beat;
    const g = new C(48_000);
    g.setSource("midi");
    const ticks = (n: number) => {
      for (let i = 0; i < n; i++) {
        g.realtime(0xf8);
        g.advance(1000);
      }
    };
    ticks(30);
    g.advance(48_000 * 5);
    ticks(3);
    const afterPause = g.state().bpm;
    g.advance(3000);
    g.realtime(0xfa);
    ticks(3);
    return { before, after, afterPause, afterStart: g.state().bpm };
  });
  expect(r.after).toBeGreaterThanOrEqual(r.before);
  expect(r.after).toBeLessThanOrEqual(r.before + 1 / 24);
  expect(Math.abs(r.afterPause - 120)).toBeLessThan(1e-3);
  expect(Math.abs(r.afterStart - 120)).toBeLessThan(1e-3);
});

test("the host gives every engine the transport and keeps time while rendering", async ({ page }) => {
  const r = await page.evaluate(() =>
    (window as unknown as { transportRender(bpm: number, s: number): Promise<{ host: State; probe: number[] }> }).transportRender(120, 1),
  );
  // 1 s at 120 BPM: beat 2, to within a sample (1/24000 beat).
  expect(Math.abs(r.host.beat - 2)).toBeLessThan(1 / 24_000);
  expect(r.host).toMatchObject({ bpm: 120, running: true });
  // The probe's last report (indicators go out at most every 1/60 s): near beat 2.
  const [, beat, bpm, running] = r.probe;
  expect(bpm).toBe(120);
  expect(running).toBe(1);
  expect(beat).toBeGreaterThan(2 - 2 / 30);
  expect(beat).toBeLessThan(2);
});
