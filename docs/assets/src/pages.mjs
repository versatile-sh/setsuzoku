// Writes the numbers of tables/today.tsv into the README, docs/TABLES.md, docs/DESIGN.md and the description of the pictures.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const root = new URL("../../../", import.meta.url).pathname;
const read = (file) => readFileSync(root + file, "utf8");
const table = "tables/today.tsv";
const say = (what) => execFileSync("cargo", ["run", "--quiet", "--locked", "--", "table", what, table], { cwd: root, encoding: "utf8" }).trimEnd();
const lines = read(table).split("\n").map((line) => line.split("\t"));

const NAMES = { "On today": "on", "Text that you paste": "waiting", Command: "commands", "What stays untouched": "untouched", "Tested, but this program cannot call it": "tested" };
const made = { on: "Nothing.", waiting: "None.", commands: "None.", untouched: "Nothing.", tested: "None." };
for (const part of say("page").split("\n\n")) {
  const name = NAMES[part.split("|")[1].trim()];
  if (!name) throw new Error(`no page has a place for this table:\n${part}`);
  made[name] = part;
}
const most = Number(lines.find(([kind]) => kind === "whole")[1]);
if (!(most > 0)) throw new Error("the share of a whole job is missing: give the folder results inside a copy of ai-tool-bench");
const inline = { today: say("today"), most: `${most}%` };

const pictures = "docs/assets/src/readme.assets.json";
const { proven, tool, shorter } = JSON.parse(read(pictures)).example;
const [, , , , change] = lines.find(([kind, , command, call]) => kind === "win" && command === proven && call === `${tool} ${proven}`) ?? [];
if (!change) throw new Error(`${tool} has no win for ${proven} any more: choose another example in ${pictures}`);
const now = change.replace("-", "");
const percent = (text) => text.replaceAll(`${shorter}%`, `${now}%`);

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
writeFileSync(root + pictures, percent(read(pictures)).replace(`"shorter": ${shorter}`, `"shorter": ${Number(now)}`));
console.log("the pages say what tables/today.tsv says");
