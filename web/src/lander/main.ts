// The site's front page: pick an instrument (src/lander/instruments.ts).

import { INSTRUMENTS } from "./instruments";
import "./lander.css";

const base = import.meta.env.BASE_URL;
const root = document.querySelector<HTMLElement>("#lander")!;

const h1 = document.createElement("h1");
h1.textContent = "Analogue";
const intro = document.createElement("p");
intro.className = "lander-intro";
intro.textContent = "Analog instruments in the browser. Pick one to play.";
const list = document.createElement("ul");
list.className = "lander-list";
list.setAttribute("aria-label", "Instruments");

for (const inst of INSTRUMENTS) {
  const li = document.createElement("li");
  li.className = "lander-card";
  li.dataset.instrument = inst.id;
  const a = document.createElement("a");
  a.className = "lander-open";
  a.href = `${base}${inst.path}`;
  a.innerHTML = `<span class="lander-name"></span><span class="lander-kind"></span>`;
  a.querySelector(".lander-name")!.textContent = inst.name;
  a.querySelector(".lander-kind")!.textContent = inst.kind;
  const p = document.createElement("p");
  p.textContent = inst.blurb;
  li.append(a, p);
  // Each instrument's manual (MAN.2), then its other pages.
  const links = [{ label: "Manual", path: `manual/?m=${inst.id}` }, ...(inst.links ?? [])];
  {
    const more = document.createElement("p");
    more.className = "lander-links";
    for (const l of links) {
      const la = document.createElement("a");
      la.href = `${base}${l.path}`;
      la.textContent = l.label;
      more.append(la);
    }
    li.append(more);
  }
  list.append(li);
}

// The desk (DK1, D-075): several instruments on one surface.
const deskIntro = document.createElement("p");
deskIntro.className = "lander-intro";
deskIntro.innerHTML = `Play several instruments together on the <a href="${base}desk/">desk</a>: place them anywhere, patch between them, zoom around, and play them from its sequencers. Every instrument and sequencer has a <a href="${base}manual/">manual</a>.`;
root.append(h1, intro, list, deskIntro);
