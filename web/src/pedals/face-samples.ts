// What the sampler pedals' faces share (TANGLE, SPOOL): samples from the desk's library
// resampled to the engine's rate, and the time of day for names and history lines.

const two = (n: number) => String(n).padStart(2, "0");
/** HH:MM:SS of a Unix ms time. */
export const hms = (t: number) => {
  const d = new Date(t);
  return `${two(d.getHours())}:${two(d.getMinutes())}:${two(d.getSeconds())}`;
};

/** Linear resampling to the engine's rate (samples come from anywhere), at most `max` frames. */
export function resample(x: Float32Array, from: number, to: number, max: number): Float32Array {
  if (from === to) return x.slice(0, Math.min(x.length, max));
  const n = Math.min(max, Math.floor((x.length * to) / from));
  const y = new Float32Array(n);
  const k = from / to;
  for (let i = 0; i < n; i++) {
    const p = i * k;
    const j = Math.floor(p);
    const t = p - j;
    y[i] = (x[j] ?? 0) * (1 - t) + (x[Math.min(j + 1, x.length - 1)] ?? 0) * t;
  }
  return y;
}
