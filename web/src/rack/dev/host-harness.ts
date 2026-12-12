// R2b test page (web/dev/host.html): two Kettles in one engine host, offline. Engine 0
// runs its sequencer; engine 1 is stopped and only heard. A cable from engine 0's TRIGGER
// out to engine 1's TRIGGER in makes engine 1 play.
import { KETTLE } from "../../instruments/kettle/instrument"; // registers Kettle: first
import { EngineHost } from "../../kit/audio/host";

const outs = (KETTLE.jacks ?? []).filter((j) => j.direction === "out").map((j) => j.id);
const ins = (KETTLE.jacks ?? []).filter((j) => j.direction === "in").map((j) => j.id);

export interface HostRun {
  rms: number;
  run: [number, number];
}

async function render(cable: "none" | "on" | "removed"): Promise<HostRun> {
  const rate = 48_000;
  const ctx = new OfflineAudioContext(2, rate, rate);
  const host = await EngineHost.create(ctx, 2);
  const a = await host.engine(0, { settleSeconds: 0.1 });
  const b = await host.engine(1, { settleSeconds: 0.1 });
  b.connect(ctx.destination);
  a.set("tempo", 8);
  a.set("run", true);
  const c = { from: 0, out: outs.indexOf("out_trigger"), to: 1, inp: ins.indexOf("in_trigger") };
  if (cable !== "none") await host.setCables([c]);
  if (cable === "removed") await host.setCables([]);
  await Promise.all([a.flush(), b.flush()]);
  const buf = await ctx.startRendering();
  // Events reach the engines as they render (the ring drains in process()).
  const [da, db] = await Promise.all([a.debug(), b.debug()]);
  const y = buf.getChannelData(0);
  let s = 0;
  for (const v of y) s += v * v;
  return { rms: Math.sqrt(s / y.length), run: [da.values.run, db.values.run] };
}

Object.assign(window, { hostRender: render });
document.getElementById("ready")!.textContent = "ready";
