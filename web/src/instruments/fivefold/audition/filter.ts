// P5.10 filter audition: builds one player per clip from the rendered manifest
// (tools/filter_audition.py writes public/audition/filter/manifest.json).

interface Clip {
  id: string;
  group: string | null;
  title: string;
  listen: string;
  audio: string;
  image: string;
  seconds: number;
  gain_db: number;
}

interface Manifest {
  sample_rate: number;
  normalisation: string;
  clips: Clip[];
}

const base = `${import.meta.env.BASE_URL}audition/filter/`;

function el<K extends keyof HTMLElementTagNameMap>(tag: K, text?: string): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (text !== undefined) e.textContent = text;
  return e;
}

async function main(): Promise<void> {
  const status = document.getElementById("status")!;
  const list = document.getElementById("clips")!;
  const res = await fetch(`${base}manifest.json`);
  if (!res.ok) {
    status.textContent = `Could not load the clip list (${res.status}).`;
    return;
  }
  const m = (await res.json()) as Manifest;
  for (const c of m.clips) {
    const sec = el("section");
    sec.className = "clip";
    sec.id = c.id;
    sec.append(el("h2", c.title), el("p", c.listen));
    const audio = el("audio");
    audio.controls = true;
    audio.preload = "none";
    audio.src = `${base}${c.audio}`;
    audio.dataset.clip = c.id;
    const img = el("img");
    img.src = `${base}${c.image}`;
    img.alt = `Spectrogram of ${c.title}, 20 Hz to 20 kHz, ${c.seconds.toFixed(1)} s`;
    img.loading = "lazy";
    img.width = 640;
    img.height = 240;
    const meta = el("p", `id ${c.id} · ${c.seconds.toFixed(1)} s · gain ${c.gain_db.toFixed(1)} dB`);
    meta.className = "meta";
    sec.append(audio, img, meta);
    list.append(sec);
  }
  status.textContent = `${m.clips.length} clips, ${m.sample_rate / 1000} kHz mono. Levels: ${m.normalisation}.`;
}

void main();
