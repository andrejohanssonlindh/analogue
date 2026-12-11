// P5.13a listening guide: one block per pair (clean next to defect, or two natural
// wobbles) from the manifest tools/guide_audition.py writes to public/audition/guide/.

interface GuideClip {
  id: string;
  label: string;
  audio: string;
  image: string;
  seconds: number;
}

interface Pair {
  id: string;
  title: string;
  natural: boolean;
  listen: string;
  clips: GuideClip[];
}

interface Manifest {
  sample_rate: number;
  normalisation: string;
  pairs: Pair[];
}

const base = `${import.meta.env.BASE_URL}audition/guide/`;

function el<K extends keyof HTMLElementTagNameMap>(tag: K, text?: string): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (text !== undefined) e.textContent = text;
  return e;
}

async function main(): Promise<void> {
  const status = document.getElementById("status")!;
  const list = document.getElementById("pairs")!;
  const res = await fetch(`${base}manifest.json`);
  if (!res.ok) {
    status.textContent = `Could not load the clip list (${res.status}).`;
    return;
  }
  const m = (await res.json()) as Manifest;
  for (const p of m.pairs) {
    const sec = el("section");
    sec.className = "clip";
    sec.id = p.id;
    const h = el("h2", p.title);
    const tag = el("span", p.natural ? "natural, wanted" : "defect");
    tag.className = "tag";
    h.append(tag);
    sec.append(h, el("p", p.listen));
    const grid = el("div");
    grid.className = "pair-clips";
    for (const c of p.clips) {
      const cell = el("div");
      const audio = el("audio");
      audio.controls = true;
      audio.preload = "none";
      audio.src = `${base}${c.audio}`;
      audio.dataset.clip = c.id;
      const img = el("img");
      img.src = `${base}${c.image}`;
      img.alt = `Spectrogram of ${p.title}: ${c.label}`;
      img.loading = "lazy";
      img.width = 640;
      img.height = 240;
      cell.append(el("h3", c.label), audio, img);
      grid.append(cell);
    }
    sec.append(grid);
    list.append(sec);
  }
  status.textContent = `${m.pairs.length} pairs, ${m.sample_rate / 1000} kHz mono. Levels: ${m.normalisation}.`;
}

void main();
