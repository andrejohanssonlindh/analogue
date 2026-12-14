// WAV files for the sample library (DK4.2). Export writes 32-bit float stereo (format 3,
// with the fmt extension and fact chunk the format asks for), the library's own format,
// so a sample leaves exactly as it is kept. Import reads PCM at 8, 16, 24 or 32 bits and
// float at 32 or 64 bits, plain or WAVE_FORMAT_EXTENSIBLE; mono becomes both sides, and
// of more channels the first two are kept.

/** Stereo audio at a rate: what the library keeps. */
export interface Audio {
  rate: number;
  l: Float32Array;
  r: Float32Array;
}

/** A file that is not a WAV this reads, and why. */
export class WavError extends Error {}

/** `a` as a 32-bit float stereo WAV file. */
export function encodeWav(a: Audio): ArrayBuffer {
  const n = a.l.length;
  if (a.r.length !== n) throw new WavError("the two sides differ in length");
  const data = n * 2 * 4;
  const buf = new ArrayBuffer(12 + 26 + 12 + 8 + data);
  const v = new DataView(buf);
  const tag = (o: number, s: string) => [...s].forEach((c, i) => v.setUint8(o + i, c.charCodeAt(0)));
  tag(0, "RIFF");
  v.setUint32(4, buf.byteLength - 8, true);
  tag(8, "WAVE");
  tag(12, "fmt ");
  v.setUint32(16, 18, true);
  v.setUint16(20, 3, true); // IEEE float
  v.setUint16(22, 2, true);
  v.setUint32(24, a.rate, true);
  v.setUint32(28, a.rate * 8, true);
  v.setUint16(32, 8, true);
  v.setUint16(34, 32, true);
  v.setUint16(36, 0, true); // no more format bytes
  tag(38, "fact");
  v.setUint32(42, 4, true);
  v.setUint32(46, n, true);
  tag(50, "data");
  v.setUint32(54, data, true);
  // The data starts at byte 58, not a multiple of 4: write through the DataView.
  for (let i = 0, o = 58; i < n; i++, o += 8) {
    v.setFloat32(o, a.l[i], true);
    v.setFloat32(o + 4, a.r[i], true);
  }
  return buf;
}

/** The audio in a WAV file. */
export function decodeWav(bytes: ArrayBuffer): Audio {
  const v = new DataView(bytes);
  const str = (o: number) => String.fromCharCode(v.getUint8(o), v.getUint8(o + 1), v.getUint8(o + 2), v.getUint8(o + 3));
  if (bytes.byteLength < 12 || str(0) !== "RIFF" || str(8) !== "WAVE") throw new WavError("not a WAV file");
  let fmt: { format: number; channels: number; rate: number; bits: number; align: number } | undefined;
  let data: { start: number; size: number } | undefined;
  for (let o = 12; o + 8 <= bytes.byteLength; ) {
    const id = str(o);
    const size = v.getUint32(o + 4, true);
    const body = o + 8;
    if (id === "fmt ") {
      if (size < 16) throw new WavError("its format chunk is too short");
      let format = v.getUint16(body, true);
      if (format === 0xfffe && size >= 40) format = v.getUint16(body + 24, true); // the sub-format GUID's first two bytes
      fmt = {
        format,
        channels: v.getUint16(body + 2, true),
        rate: v.getUint32(body + 4, true),
        align: v.getUint16(body + 12, true),
        bits: v.getUint16(body + 14, true),
      };
    } else if (id === "data") {
      data = { start: body, size: Math.min(size, bytes.byteLength - body) };
    }
    o = body + size + (size & 1);
  }
  if (!fmt) throw new WavError("it has no format chunk");
  if (!data) throw new WavError("it has no audio data");
  const { format, channels, rate, bits, align } = fmt;
  if (channels < 1) throw new WavError("it has no channels");
  if (!(rate >= 1000 && rate <= 384_000)) throw new WavError(`its sample rate (${rate} Hz) is out of range`);
  const read = reader(v, format, bits);
  if (!read) throw new WavError(`${format === 3 ? "float" : format === 1 ? "PCM" : `format ${format}`} at ${bits} bits is not read here`);
  const width = bits / 8;
  if (align < channels * width) throw new WavError("its block size does not fit its channels");
  const n = Math.floor(data.size / align);
  const l = new Float32Array(n);
  const r = new Float32Array(n);
  for (let i = 0, o = data.start; i < n; i++, o += align) {
    l[i] = read(o);
    r[i] = channels > 1 ? read(o + width) : l[i];
  }
  if (!l.every(Number.isFinite) || !r.every(Number.isFinite)) throw new WavError("it holds values that are not numbers");
  return { rate, l, r };
}

function reader(v: DataView, format: number, bits: number): ((o: number) => number) | undefined {
  if (format === 3 && bits === 32) return (o) => v.getFloat32(o, true);
  if (format === 3 && bits === 64) return (o) => v.getFloat64(o, true);
  if (format !== 1) return undefined;
  switch (bits) {
    case 8:
      return (o) => (v.getUint8(o) - 128) / 128;
    case 16:
      return (o) => v.getInt16(o, true) / 32768;
    case 24:
      return (o) => ((v.getUint8(o) | (v.getUint8(o + 1) << 8) | (v.getInt8(o + 2) << 16)) / 8388608);
    case 32:
      return (o) => v.getInt32(o, true) / 2147483648;
  }
  return undefined;
}
