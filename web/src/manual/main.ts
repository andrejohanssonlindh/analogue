// The manuals on the site (MAN.2, D-187): /manual/?m=<id> shows docs/manuals/<id>.md, with
// the list of manuals beside it. The Markdown is bundled at build time (no fetch, no new
// dependency); `md.ts` turns it into HTML.

import { render } from "./md";
import "./manual.css";

const files = import.meta.glob("../../../docs/manuals/*.md", { query: "?raw", import: "default", eager: true }) as Record<string, string>;
/** Each manual by its id (the file name), in the index's order. */
export const MANUALS: { id: string; title: string; text: string }[] = [];
const ORDER = ["fivefold", "kettle", "skillet", "colander", "whisk", "curdle", "recipe", "ferment", "timer", "supper", "mididevice"];
for (const [path, text] of Object.entries(files)) {
  const id = /([\w-]+)\.md$/.exec(path)![1];
  if (id === "README") continue;
  const title = /^#\s+(.*?)(:\s*user manual)?\s*$/im.exec(text)?.[1] ?? id;
  MANUALS.push({ id, title, text });
}
MANUALS.sort((a, b) => (ORDER.indexOf(a.id) + 1 || 99) - (ORDER.indexOf(b.id) + 1 || 99));

const base = import.meta.env.BASE_URL;
const root = document.querySelector<HTMLElement>("#manual")!;
const link = (href: string): string => {
  const m = /^([\w-]+)\.md(#.*)?$/.exec(href);
  return m ? `?m=${m[1]}${m[2] ?? ""}` : href;
};

function show(): void {
  const id = new URLSearchParams(location.search).get("m") ?? "";
  const man = MANUALS.find((x) => x.id === id);
  const nav = document.createElement("nav");
  nav.className = "manual-nav";
  nav.setAttribute("aria-label", "Manuals");
  const home = document.createElement("a");
  home.href = base;
  home.textContent = "← Analogue";
  home.className = "manual-home";
  const ul = document.createElement("ul");
  for (const x of MANUALS) {
    const li = document.createElement("li");
    const a = document.createElement("a");
    a.href = `?m=${x.id}`;
    a.textContent = x.title;
    if (x === man) a.setAttribute("aria-current", "page");
    li.append(a);
    ul.append(li);
  }
  nav.append(home, ul);
  const article = document.createElement("article");
  article.className = "manual-text";
  if (man) {
    article.innerHTML = render(man.text, link);
    document.title = `${man.title} — manual`;
  } else {
    article.innerHTML = `<h1>Manuals</h1><p>${id ? `There is no manual called “${id.replace(/[<>&"]/g, "")}”. ` : ""}Pick one from the list.</p>`;
    document.title = "Manuals — Analogue";
  }
  root.replaceChildren(nav, article);
  if (location.hash) document.getElementById(decodeURIComponent(location.hash.slice(1)))?.scrollIntoView();
}
show();
