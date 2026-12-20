// U1.1 (temporary): a "To check" dropdown on the desk. It lists the open [HUMAN] tasks of
// TASKS.md, read when the page is built, each with a tick and a note kept in this
// browser, and copies them as text to paste back to Claude. Remove with its task.
import tasksText from "../../../TASKS.md?raw";

const KEY = "desk.todo.v1";

export interface Check {
  id: string;
  title: string;
  /** What to do, as the task line says it. */
  how: string;
}

/** The open [HUMAN] tasks of a TASKS.md text, in file order. */
export function humanTasks(text: string): Check[] {
  const out: Check[] = [];
  for (const line of text.split("\n")) {
    const m = /^- \[ \] (\S+) (.*)$/.exec(line.trimEnd());
    // The task's own marker: next to its deps (either side), not a mention in its text.
    if (!m || !/(\)\s*\[HUMAN\])|(\[HUMAN\]\s*\(deps)/.test(m[2])) continue;
    const rest = m[2];
    const cut = Math.min(...[" (deps:", " [HUMAN]"].map((k) => (rest.includes(k) ? rest.indexOf(k) : rest.length)));
    const title = rest.slice(0, cut).trim();
    const how = rest
      .slice(cut)
      .replace(/\(deps:[^)]*\)/, "")
      .replace("[HUMAN]", "")
      .replace(/^[\s—-]+/, "")
      .replace(/^user'?s? notes in PROGRESS[.;]?\s*(—\s*)?/i, "")
      .replace(/^ready:\s*/i, "")
      .trim();
    out.push({ id: m[1], title, how });
  }
  return out;
}

type Saved = Record<string, { done?: boolean; note?: string }>;
function load(): Saved {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? "{}") as unknown;
    return v && typeof v === "object" ? (v as Saved) : {};
  } catch {
    return {};
  }
}

/** Text with the site's pages (/desk/, /kettle/listen/ …) and full URLs as links. */
function linked(text: string): DocumentFragment {
  const frag = document.createDocumentFragment();
  const re = /(https?:\/\/\S+[^\s.,;)])|(?<![\w/])(\/(?:desk|kettle|skillet|colander|whisk|curdle|fivefold)\/(?:listen\/)?)/g;
  let at = 0;
  for (const m of text.matchAll(re)) {
    frag.append(text.slice(at, m.index));
    const a = document.createElement("a");
    a.textContent = m[0];
    a.href = m[1] ?? `${import.meta.env.BASE_URL}${m[2].slice(1)}`;
    a.target = "_blank";
    a.rel = "noopener";
    frag.append(a);
    at = m.index! + m[0].length;
  }
  frag.append(text.slice(at));
  return frag;
}

/** The dropdown: a <details> for the desk's top bar. */
export function todoMenu(): HTMLElement {
  const checks = humanTasks(tasksText);
  const saved = load();
  const store = () => localStorage.setItem(KEY, JSON.stringify(saved));
  const root = document.createElement("details");
  root.className = "desk-todo";
  const summary = document.createElement("summary");
  const count = () => {
    summary.textContent = `To check: ${checks.filter((c) => !saved[c.id]?.done).length}`;
  };
  const panel = document.createElement("div");
  panel.className = "desk-todo-panel";
  const intro = document.createElement("p");
  intro.textContent = "Things waiting for you (from TASKS.md). Tick what you have done, note what you found, then Copy for Claude.";
  const list = document.createElement("ul");
  list.setAttribute("aria-label", "Things to check");
  for (const c of checks) {
    const li = document.createElement("li");
    li.dataset.id = c.id;
    const label = document.createElement("label");
    const box = document.createElement("input");
    box.type = "checkbox";
    box.checked = !!saved[c.id]?.done;
    box.addEventListener("change", () => {
      saved[c.id] = { ...saved[c.id], done: box.checked };
      store();
      count();
    });
    const name = document.createElement("span");
    name.textContent = `${c.id} ${c.title}`;
    label.append(box, name);
    const how = document.createElement("p");
    how.className = "desk-todo-how";
    how.append(linked(c.how));
    const note = document.createElement("textarea");
    note.rows = 2;
    note.placeholder = "Notes…";
    note.setAttribute("aria-label", `Note for ${c.id}`);
    note.value = saved[c.id]?.note ?? "";
    note.addEventListener("input", () => {
      saved[c.id] = { ...saved[c.id], note: note.value };
      store();
    });
    li.append(label);
    if (c.how) li.append(how);
    li.append(note);
    list.append(li);
  }
  const copy = document.createElement("button");
  copy.type = "button";
  copy.textContent = "Copy for Claude";
  const msg = document.createElement("span");
  msg.className = "desk-todo-msg";
  msg.setAttribute("role", "status");
  copy.addEventListener("click", () => {
    const done = checks.filter((c) => saved[c.id]?.done).map((c) => `Done: ${c.id} ${c.title}`);
    const notes = checks.filter((c) => saved[c.id]?.note?.trim()).map((c) => `${c.id} ${c.title}: ${saved[c.id]!.note!.trim()}`);
    const text = [...done, ...(notes.length ? ["", "Notes:", ...notes] : [])].join("\n") || "Nothing ticked or noted yet.";
    navigator.clipboard.writeText(text).then(
      () => (msg.textContent = "Copied: paste it to Claude."),
      () => (msg.textContent = "Could not copy: select the list's notes by hand."),
    );
  });
  const foot = document.createElement("div");
  foot.className = "desk-todo-foot";
  foot.append(copy, msg);
  panel.append(intro, list, foot);
  root.append(summary, panel);
  count();
  return root;
}
