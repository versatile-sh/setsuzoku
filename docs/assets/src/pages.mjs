// Writes tables/today.json, and the numbers of tables/today.tsv into the README, docs/TABLES.md, docs/DESIGN.md and the description of the pictures.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const root = new URL("../../../", import.meta.url).pathname;
const read = (file) => readFileSync(root + file, "utf8");
const table = "tables/today.tsv";
const say = (what, ...more) => execFileSync("cargo", ["run", "--quiet", "--locked", "--", "table", what, table, ...more], { cwd: root, encoding: "utf8" }).trimEnd();
const lines = read(table).split("\n").map((line) => line.split("\t"));

const NAMES = { "On today": "on", "Text that you paste": "waiting", Command: "commands", "What stays untouched": "untouched", "Tested, but this program cannot call it": "tested" };
const made = { on: "Nothing.", waiting: "None.", commands: "None.", untouched: "Nothing.", tested: "None." };
for (const part of say("page").split("\n\n")) {
  const name = NAMES[part.split("|")[1].trim()];
  if (!name) throw new Error(`no page has a place for this table:\n${part}`);
  made[name] = part;
}
[made.counts, made.short] = say("short").split("\n\n");
writeFileSync(`${root}tables/today.json`, `${say("short", "--json")}\n`);
const most = Number(lines.find(([kind]) => kind === "whole")[1]);
if (!(most > 0)) throw new Error("the share of a whole job is missing: give the folder results inside a copy of ai-tool-bench");
const map = lines.find(([kind, id]) => kind === "switch" && id === "graphify.what-breaks")?.[9].match(/^Whole jobs cost (\d+%) less/)?.[1];
if (!map) throw new Error("the reason of the map does not start with its saving");
const inline = { today: say("today"), most: `${most}%`, map };

const pictures = "docs/assets/src/readme.assets.json";
const { proven, runs, less, typical } = JSON.parse(read(pictures)).example;
const [, , , , ...changes] = lines.find(([kind, , command, call]) => kind === "win" && command === proven && call === runs) ?? [];
if (changes.length !== 2) throw new Error(`${runs} has no win for ${proven} any more: choose another example in ${pictures}`);
const [typicalNow, lessNow] = changes.map((change) => Math.round(-Number(change)));
const now = { [`${less}%`]: `${lessNow}%`, [`${typical}%`]: `${typicalNow}%` };
const percent = (text) => text.replace(/\b\d+%/g, (number) => now[number] ?? number);

for (const file of ["README.md", "docs/TABLES.md", "docs/DESIGN.md"]) {
  const text = read(file)
    .replace(/<!-- made: (\w+) -->[\s\S]*?<!-- \/made -->/g, (all, name) => {
      if (name in inline) return `<!-- made: ${name} -->${inline[name]}<!-- /made -->`;
      if (name in made) return `<!-- made: ${name} -->\n${made[name]}\n<!-- /made -->`;
      throw new Error(`${file} asks for "${name}", which nothing makes`);
    })
    .replace(/ alt="[^"]*"/g, percent);
  writeFileSync(root + file, text);
}
writeFileSync(root + pictures, percent(read(pictures)).replace(`"less": ${less},`, `"less": ${lessNow},`).replace(`"typical": ${typical}`, `"typical": ${typicalNow}`));
console.log("the pages say what tables/today.tsv says");
