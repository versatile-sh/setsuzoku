// Writes tables/start.tsv, the set that `setsuzoku start` turns on, from the test that measured it, and keeps the script
// that installed it there beside the tests. Usage: node tables/start.mjs PATH/ai-tool-bench/results
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";

const TEST = "overall-usual-start";
const root = new URL("..", import.meta.url).pathname;
const results = process.argv[2];
if (!results) throw new Error("name the folder results of ai-tool-bench");

const side = `sessions/${TEST}-side/install.sh`;
const script = readFileSync(`${results}/../${side}`);
const sum = createHash("sha256").update(script).digest("hex");
const frozen = readFileSync(`${results}/../sessions/${TEST}/FROZEN.txt`, "utf8");
if (!frozen.includes(sum)) throw new Error(`${side} is not the one that the test froze`);
const ways = script.toString().match(/^test "\$on" = "([^"]+)"$/m)[1].trim().split(" ");

const best = JSON.parse(readFileSync(`${results}/best.json`, "utf8"));
const row = [...best.choices, ...best.plain].find((one) => one.test === TEST && one.side === "setsuzoku");
if (!(row.total_change_pct < 0 && row.ci95_pct.every((end) => end < 0))) throw new Error("the test proves no saving any more");
const lines = [
  "start-set\t1",
  `test\t${TEST}`,
  `price\t${row.total_change_pct.toFixed(1)}\t${row.change_pct.toFixed(1)}`,
  `right\t${row.right.with}\t${row.right.without}\t${row.right.of}`,
  ...ways.map((way) => `way\t${way}`),
  `end\t${ways.length}`,
];
writeFileSync(`${root}tables/start.tsv`, `${lines.join("\n")}\n`);
mkdirSync(`${root}tests/measured`, { recursive: true });
writeFileSync(`${root}tests/measured/${TEST}.sh`, script);
writeFileSync(`${root}tests/measured/${TEST}.sha256`, `${sum}  ${side}\n`);
