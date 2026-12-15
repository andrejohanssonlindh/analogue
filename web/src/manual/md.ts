// MAN.2: the small Markdown the manuals use, as HTML: headings, paragraphs, lists (one level
// nested), tables, bold, italic, inline code and links. Everything is escaped first; a link
// to another manual (`kettle.md`) becomes that manual's page.

const esc = (s: string): string => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/** A heading's id: its words, lower case, joined by dashes. */
export function slug(s: string): string {
  return s
    .toLowerCase()
    .replace(/<[^>]+>/g, "")
    .replace(/&[a-z]+;/g, "")
    .replace(/[^\p{L}\p{N}]+/gu, "-")
    .replace(/^-+|-+$/g, "");
}

/** Inline marks over one line of (unescaped) text. */
export function inline(s: string, link: (href: string) => string = (h) => h): string {
  const code: string[] = [];
  let t = s.replace(/`([^`]+)`/g, (_, c: string) => {
    code.push(`<code>${esc(c)}</code>`);
    return `\u0000${code.length - 1}\u0000`;
  });
  t = esc(t);
  t = t.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, text: string, href: string) => {
    const h = link(href.replace(/&amp;/g, "&"));
    const safe = /^(https?:|\.{0,2}\/|\?|#|[\w-]+(\.html)?([?#].*)?$)/.test(h) ? h : "#";
    return `<a href="${esc(safe)}">${text}</a>`;
  });
  t = t.replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>");
  t = t.replace(/(^|[^\w*])\*([^*\s][^*]*)\*(?!\w)/g, "$1<em>$2</em>");
  return t.replace(/\u0000(\d+)\u0000/g, (_, i: string) => code[Number(i)]);
}

const LIST = /^(\s*)([-*]|\d+\.)\s+(.*)$/;

/** The whole document. */
export function render(md: string, link?: (href: string) => string): string {
  const lines = md.replace(/\r\n?/g, "\n").split("\n");
  const out: string[] = [];
  let i = 0;
  const para: string[] = [];
  const flush = () => {
    if (para.length) out.push(`<p>${inline(para.join(" "), link)}</p>`);
    para.length = 0;
  };
  while (i < lines.length) {
    const line = lines[i];
    const h = /^(#{1,4})\s+(.*)$/.exec(line);
    if (h) {
      flush();
      const n = h[1].length;
      const body = inline(h[2], link);
      out.push(`<h${n} id="${slug(h[2])}">${body}</h${n}>`);
      i++;
      continue;
    }
    if (/^\s*\|/.test(line)) {
      flush();
      const rows: string[][] = [];
      while (i < lines.length && /^\s*\|/.test(lines[i])) {
        rows.push(
          lines[i]
            .trim()
            .replace(/^\||\|$/g, "")
            .split("|")
            .map((c) => c.trim()),
        );
        i++;
      }
      const sep = rows.length > 1 && rows[1].every((c) => /^:?-{2,}:?$/.test(c));
      const head = sep ? rows[0] : null;
      const body = sep ? rows.slice(2) : rows;
      out.push(
        "<table>" +
          (head ? `<thead><tr>${head.map((c) => `<th>${inline(c, link)}</th>`).join("")}</tr></thead>` : "") +
          `<tbody>${body.map((r) => `<tr>${r.map((c) => `<td>${inline(c, link)}</td>`).join("")}</tr>`).join("")}</tbody></table>`,
      );
      continue;
    }
    if (LIST.test(line)) {
      flush();
      // A list, its items' continuation lines and one nested level.
      const stack: { indent: number; tag: string }[] = [];
      let open = false;
      while (i < lines.length) {
        const l = lines[i];
        const m = LIST.exec(l);
        if (m) {
          const indent = m[1].length;
          const tag = /\d/.test(m[2]) ? "ol" : "ul";
          if (!stack.length || indent > stack[stack.length - 1].indent) {
            out.push(`<${tag}>`);
            stack.push({ indent, tag });
          } else {
            while (stack.length > 1 && indent < stack[stack.length - 1].indent) {
              out.push(`</li></${stack.pop()!.tag}>`);
            }
            if (open) out.push("</li>");
          }
          out.push(`<li>${inline(m[3], link)}`);
          open = true;
          i++;
        } else if (l.trim() !== "" && /^\s+/.test(l)) {
          out.push(" " + inline(l.trim(), link));
          i++;
        } else break;
      }
      while (stack.length) out.push(`</li></${stack.pop()!.tag}>`);
      continue;
    }
    if (line.trim() === "") {
      flush();
      i++;
      continue;
    }
    para.push(line.trim());
    i++;
  }
  flush();
  return out.join("\n");
}
