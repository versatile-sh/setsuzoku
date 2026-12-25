// Draws the pictures of the screen from screen-*.ans, the screen as the program prints it. A test of the screen holds those files.
import { createRequire } from "node:module";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { FACES, TOKENS, leaf } from "./leaves.mjs";

const require = createRequire(import.meta.url);
const opentype = require("opentype.js");
const here = dirname(fileURLToPath(import.meta.url));
const out = process.argv[2] ? resolve(process.argv[2]) : join(here, "..");
const font = ([pkg, file]) => {
  const buf = readFileSync(require.resolve(`@fontsource/${pkg}/files/${file}`));
  return opentype.parse(buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.byteLength));
};
const code = font(FACES.code);

const CELL = { w: 8.4, h: 17, pad: 18 };
const RESULTS = { dark: { 2: "#7ee787", 3: "#e3b341", 1: "#ff7b72" }, light: { 2: "#1a7f37", 3: "#8a6100", 1: "#cf222e" } };
const ALT = "The screen of Setsuzoku in a terminal: every way in groups by on, asks you first, waits for a last proof and off, and the chosen one with what you run, what runs in its place and how much less there is to read.";

/** Splits the printed lines into cells with their style. A style holds until the next one. */
const cells = (text) => {
  let style = {};
  return text.replace(/\n$/, "").split("\n").map((line) => {
    const row = [];
    for (const [, params, plain] of line.matchAll(/\x1b\[([0-9;]*)m|([^\x1b])/g)) {
      if (plain !== undefined) {
        row.push({ ch: plain, ...style });
        continue;
      }
      const codes = params.split(";").map(Number);
      for (let i = 0; i < codes.length; i++) {
        const c = codes[i];
        if (c === 0) style = {};
        else if (c === 1) style = { ...style, bold: true };
        else if (c === 2) style = { ...style, dim: true };
        else if (c === 7) style = { ...style, reverse: true };
        else if (c === 22) style = { ...style, bold: false, dim: false };
        else if (c === 27) style = { ...style, reverse: false };
        else if (c === 39) style = { ...style, fg: undefined };
        else if (c === 49) style = { ...style, bg: undefined };
        else if (c === 38 || c === 48) {
          const key = c === 38 ? "fg" : "bg";
          const rgb = codes.slice(i + 2, i + 5).join(",");
          const colour = codes[i + 1] === 2 ? (rgb === "255,109,155" ? "pink" : `rgb(${rgb})`) : codes[i + 2];
          style = { ...style, [key]: colour };
          i += codes[i + 1] === 2 ? 4 : 2;
        }
      }
    }
    return row;
  });
};

const r = (n) => Math.round(n * 100) / 100;

const draw = (rows, theme) => {
  const t = TOKENS[theme];
  const paint = (colour) => (colour === "pink" ? t.accent : String(colour).startsWith("rgb") ? colour : (RESULTS[theme][colour] ?? t.ink));
  const glyphs = new Map();
  const columns = Math.max(...rows.map((row) => row.length));
  const width = columns * CELL.w + 2 * CELL.pad;
  const height = rows.length * CELL.h + 2 * CELL.pad;
  const body = [];
  const colours = (cell) => {
    let fg = cell.fg === undefined ? t.ink : paint(cell.fg);
    let bg = cell.bg === undefined ? undefined : paint(cell.bg);
    if (cell.reverse) [fg, bg] = [bg ?? t.box, fg];
    return { fg, bg: cell.ch === "█" ? fg : bg };
  };
  rows.forEach((row, y) => {
    const runs = [];
    row.forEach((cell, x) => {
      const { bg } = colours(cell);
      const last = runs.at(-1);
      if (bg && last?.bg === bg && last.to === x) last.to++;
      else if (bg) runs.push({ bg, from: x, to: x + 1 });
    });
    for (const run of runs) body.push(`<rect x="${r(CELL.pad + run.from * CELL.w)}" y="${r(CELL.pad + y * CELL.h)}" width="${r((run.to - run.from) * CELL.w)}" height="${CELL.h + 0.3}" fill="${run.bg}"/>`);
    row.forEach((cell, x) => {
      const left = r(CELL.pad + x * CELL.w);
      const top = r(CELL.pad + y * CELL.h);
      const { fg } = colours(cell);
      const faint = cell.dim && !cell.reverse ? ' opacity="0.62"' : "";
      const rect = (dx, dy, w, h, fill, more = "") => body.push(`<rect x="${r(left + dx)}" y="${r(top + dy)}" width="${r(w)}" height="${r(h)}" fill="${fill}"${more}/>`);
      const half = CELL.h / 2;
      const shapes = {
        " ": () => {},
        "█": () => {},
        "▀": () => rect(0, 0, CELL.w + 0.3, half + 0.3, fg),
        "▄": () => rect(0, half, CELL.w + 0.3, half + 0.3, fg),
        "░": () => rect(0, 3, CELL.w, CELL.h - 6, fg, ' opacity="0.25"'),
        "▒": () => rect(0, 0, CELL.w, CELL.h, fg, ' opacity="0.5"'),
        "│": () => rect(CELL.w / 2 - 0.5, 0, 1, CELL.h + 0.3, fg, ' opacity="0.45"'),
        "─": () => rect(0, half - 0.5, CELL.w + 0.3, 1, fg),
        "●": () => body.push(`<circle cx="${r(left + CELL.w / 2)}" cy="${r(top + half)}" r="3.6" fill="${fg}"/>`),
        "○": () => body.push(`<circle cx="${r(left + CELL.w / 2)}" cy="${r(top + half)}" r="3" fill="none" stroke="${fg}" stroke-width="1.2"/>`),
        "◐": () => body.push(`<circle cx="${r(left + CELL.w / 2)}" cy="${r(top + half)}" r="3" fill="none" stroke="${fg}" stroke-width="1.2"/><path d="M${r(left + CELL.w / 2)} ${r(top + half - 3.4)}a3.4 3.4 0 0 0 0 6.8Z" fill="${fg}"/>`),
      };
      if (shapes[cell.ch]) return shapes[cell.ch]();
      const size = CELL.w / 0.6;
      const glyph = code.charToGlyph(cell.ch);
      if (glyph.index === 0) throw new Error(`screen: the font has no "${cell.ch}"`);
      if (!glyphs.has(glyph.index)) glyphs.set(glyph.index, { id: `g${glyphs.size}`, d: glyph.getPath(0, 0, size).toPathData(1) });
      const weight = cell.bold ? ` stroke="${fg}" stroke-width="0.5"` : "";
      body.push(`<use href="#${glyphs.get(glyph.index).id}" x="${left}" y="${r(top + 12.6)}" fill="${fg}"${weight}${faint}/>`);
    });
  });
  const defs = [...glyphs.values()].map((g) => `<path id="${g.id}" d="${g.d}"/>`).join("");
  const card = leaf(1, 1, width - 2, height - 2, 16, `fill="${t.box}" stroke="${t.line}" stroke-width="1.5"`);
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${r(width)}" height="${r(height)}" viewBox="0 0 ${r(width)} ${r(height)}" role="img" aria-label="${ALT}"><title>${ALT}</title><defs>${defs}</defs>${card}${body.join("")}</svg>\n`;
};

let written = 0;
for (const [name, file] of [["screen", "screen-wide.ans"], ["screen-phone", "screen-phone.ans"]]) {
  const rows = cells(readFileSync(join(here, file), "utf8"));
  for (const theme of ["light", "dark"]) {
    writeFileSync(join(out, `${name}-${theme}.svg`), draw(rows, theme));
    written++;
  }
}
console.log(`wrote ${written} pictures to ${out}`);
