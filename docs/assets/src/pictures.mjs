// Draws the two pictures that show how Setsuzoku works and where things are, from "pictures" in readme.assets.json.
import { createRequire } from "node:module";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { FACES, TOKENS, first, leaf, lifted, second } from "./leaves.mjs";

const require = createRequire(import.meta.url);
const opentype = require("opentype.js");
const here = dirname(fileURLToPath(import.meta.url));
const out = process.argv[2] ? resolve(process.argv[2]) : join(here, "..");
const { pictures } = JSON.parse(readFileSync(join(here, "readme.assets.json"), "utf8"));
const font = ([pkg, file]) => {
  const buf = readFileSync(require.resolve(`@fontsource/${pkg}/files/${file}`));
  return opentype.parse(buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.byteLength));
};
const F = Object.fromEntries(Object.entries(FACES).map(([name, face]) => [name, font(face)]));

const r = (n) => Math.round(n * 10) / 10;
const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
let glyphs = new Map();
const text = (f, s, x, y, size, fill) => {
  const uses = [];
  f.forEachGlyph(s, x, y, size, { kerning: true }, (glyph, gx, gy) => {
    if (glyph.index === 0) throw new Error(`"${s}" has a letter that the font does not have`);
    const key = `${f.names.fullName.en}|${size}|${glyph.index}`;
    if (!glyphs.has(key)) glyphs.set(key, { id: `g${glyphs.size}`, d: glyph.getPath(0, 0, size).toPathData(size >= 30 ? 0 : 1) });
    const { id, d } = glyphs.get(key);
    if (d) uses.push(`<use href="#${id}" x="${r(gx)}" y="${r(gy)}"/>`);
  });
  return `<g fill="${fill}">${uses.join("")}</g>`;
};
const width = (f, s, size) => f.getAdvanceWidth(s, size);
const fit = (f, s, size, max, what) => {
  if (width(f, s, size) > max) throw new Error(`${what}: "${s}" is too wide (${r(width(f, s, size))} > ${r(max)})`);
  return s;
};
const centered = (f, s, cx, y, size, fill, max = Infinity) => text(f, fit(f, s, size, max, "picture"), cx - width(f, s, size) / 2, y, size, fill);
const wrap = (f, s, size, max) => {
  const lines = [];
  for (const word of s.split(" ")) {
    fit(f, word, size, max, "picture");
    const last = lines.at(-1);
    if (last !== undefined && width(f, `${last} ${word}`, size) <= max) lines[lines.length - 1] = `${last} ${word}`;
    else lines.push(word);
  }
  return lines;
};
const paragraph = (f, s, cx, y, size, fill, max, lead = 1.4) => wrap(f, s, size, max).map((line, i) => centered(f, line, cx, y + i * size * lead, size, fill)).join("");
const svg = (w, h, label, body) => `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${r(h)}" viewBox="0 0 ${w} ${r(h)}" role="img" aria-label="${esc(label)}"><title>${esc(label)}</title><defs>${[...glyphs.values()].filter((g) => g.d).map((g) => `<path id="${g.id}" d="${g.d}"/>`).join("")}</defs>${body}</svg>\n`;

// One case: the two leaves, joined when a tool wins and apart when your own command stays.
const pair = (t, d, one, x, y, scale, size) => {
  const joined = Boolean(one.tool);
  const left = x - 14 * scale;
  const apart = joined ? 0 : 1.6 * scale;
  const ax = left - apart;
  const ay = y - apart / 2;
  const bx = left + apart;
  const by = y + apart / 2;
  return [
    first(ax, ay, scale, `fill="${t.ink}"`),
    second(bx, by, scale, joined ? `fill="${t.accent}"` : `fill="none" stroke="${t.muted}" stroke-width="${r(2 / scale)}" stroke-dasharray="${r(7 / scale)} ${r(6 / scale)}"`),
    centered(F.words, one.runs ?? d.runs, ax + 9 * scale, ay + 2.5 * scale, size.small, t.bg, 15 * scale),
    centered(F.code, one.command, ax + 9 * scale, ay + 5.6 * scale, size.code, t.bg, 16 * scale),
    centered(F.code, one.tool ?? d.none, bx + 19 * scale, by + 17.9 * scale, one.tool ? size.code : size.small, joined ? t.onAccent : t.muted, 16 * scale),
    joined ? centered(F.strong, d.wins, bx + 19 * scale, by + 20.1 * scale, size.wins, t.onAccent, 13.6 * scale) : "",
  ].join("");
};

const how = (t, d, phone) => {
  glyphs = new Map();
  const g = phone
    ? { w: 600, says: 32, head: 28, result: 30, note: 23, scale: 14, size: { code: 40, small: 23, wins: 26 }, card: 548, tall: 500, cols: 1 }
    : { w: 1200, says: 34, head: 28, result: 31, note: 21, scale: 14, size: { code: 40, small: 21, wins: 26 }, card: 570, tall: 500, cols: 2 };
  const said = wrap(F.title, d.says, g.says, g.w - 40);
  const top = 30 + said.length * g.says * 1.3 + 10;
  const parts = said.map((line, i) => centered(F.title, line, g.w / 2, 36 + i * g.says * 1.3, g.says, t.ink));
  d.cases.forEach((one, i) => {
    const x = g.cols === 2 ? 12 + i * (g.card + 36) : (g.w - g.card) / 2;
    const y = top + (g.cols === 2 ? 0 : i * (g.tall + 28));
    const cx = x + g.card / 2;
    parts.push(
      one.tool ? lifted(x, y, g.card, g.tall, 48, 8, t) : leaf(x, y, g.card, g.tall, 48, `fill="${t.box}" stroke="${t.line}" stroke-width="1.5"`, true),
      centered(F.strong, one.head, cx, y + 52, g.head, t.ink, g.card - 40),
      pair(t, d, one, cx, y + 90, g.scale, g.size),
      centered(F.strong, one.reads, cx, y + g.tall - 66, g.result, one.tool ? t.accentText : t.ink, g.card - 40),
      centered(F.words, one.note, cx, y + g.tall - 28, g.note, t.muted, g.card - 40),
    );
  });
  const h = top + (g.cols === 2 ? g.tall : d.cases.length * (g.tall + 28) - 28) + 14;
  return svg(g.w, h, d.label, parts.join(""));
};

const node = (t, n, w, g) => {
  const inner = w - 2 * g.pad;
  const title = wrap(n.code ? F.code : F.strong, n.title, g.title, inner);
  const sub = n.sub ? wrap(F.words, n.sub, g.sub, inner) : [];
  const h = 2 * g.pad + title.length * g.title * 1.3 + sub.length * g.sub * 1.4;
  const ink = n.accent ? t.onAccent : t.ink;
  const draw = (x, y) =>
    [
      leaf(x, y, w, h, 26, n.accent ? `fill="${t.accent}"` : `fill="${t.box}" stroke="${t.line}" stroke-width="1.5"`),
      ...title.map((line, i) => centered(n.code ? F.code : F.strong, line, x + w / 2, y + g.pad + g.title * (0.95 + i * 1.3), g.title, ink)),
      ...sub.map((line, i) => centered(F.words, line, x + w / 2, y + g.pad + title.length * g.title * 1.3 + g.sub * (1 + i * 1.4), g.sub, n.accent ? t.onAccent : t.muted)),
    ].join("");
  return { h, draw };
};
const arrow = (t, x1, y1, x2, y2) => {
  const down = x1 === x2;
  const tip = down ? `M${x2 - 6} ${y2 - 9}L${x2} ${y2}L${x2 + 6} ${y2 - 9}` : `M${x2 - 9} ${y2 - 6}L${x2} ${y2}L${x2 - 9} ${y2 + 6}`;
  return `<path d="M${r(x1)} ${r(y1)}L${r(x2)} ${r(y2)}${tip}" fill="none" stroke="${t.accent}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>`;
};

const structure = (t, d, phone) => {
  glyphs = new Map();
  const g = phone
    ? { w: 600, says: 32, head: 26, title: 27, sub: 23, pad: 22, gap: 16, gutter: 56, node: 520 }
    : { w: 1200, says: 34, head: 21, title: 21, sub: 18, pad: 18, gap: 16, gutter: 46, node: (1200 - 24 - 3 * 46) / 4 };
  const said = wrap(F.title, d.says, g.says, g.w - 40);
  const parts = said.map((line, i) => centered(F.title, line, g.w / 2, 36 + i * g.says * 1.3, g.says, t.ink));
  const top = 36 + said.length * g.says * 1.3 + 14;
  const cols = d.columns.map((c) => ({ ...c, boxes: c.nodes.map((n) => node(t, n, g.node, g)) }));
  const stack = (boxes) => boxes.reduce((sum, b) => sum + b.h, 0) + g.gap * (boxes.length - 1);
  let h;
  if (phone) {
    let y = top;
    cols.forEach((c, i) => {
      if (i) {
        parts.push(arrow(t, g.w / 2, y + 6, g.w / 2, y + g.gutter - 14));
        y += g.gutter;
      }
      parts.push(centered(F.words, c.head, g.w / 2, y + g.head, g.head, t.muted, g.w - 40));
      y += g.head * 1.7;
      for (const b of c.boxes) {
        parts.push(b.draw((g.w - g.node) / 2, y));
        y += b.h + g.gap;
      }
      y -= g.gap;
    });
    h = y + 16;
  } else {
    const tall = Math.max(...cols.map((c) => stack(c.boxes)));
    const body = top + g.head * 2;
    cols.forEach((c, i) => {
      const x = 12 + i * (g.node + g.gutter);
      parts.push(centered(F.words, c.head, x + g.node / 2, top + g.head, g.head, t.muted, g.node));
      let y = body + (tall - stack(c.boxes)) / 2;
      for (const b of c.boxes) {
        parts.push(b.draw(x, y));
        y += b.h + g.gap;
      }
      if (i) parts.push(arrow(t, x - g.gutter + 8, body + tall / 2, x - 8, body + tall / 2));
    });
    h = body + tall + 16;
  }
  return svg(g.w, h, d.label, parts.join(""));
};

let count = 0;
for (const [variant, t] of Object.entries(TOKENS)) {
  for (const [slug, draw] of Object.entries({ how, structure })) {
    writeFileSync(join(out, `diagram-${slug}-${variant}.svg`), draw(t, pictures[slug], false));
    writeFileSync(join(out, `diagram-${slug}-phone-${variant}.svg`), draw(t, pictures[slug], true));
    count += 2;
  }
}
console.log(`wrote ${count} pictures to ${out}`);
