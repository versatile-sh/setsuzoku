import { readFileSync } from "node:fs";

const [what, ...rest] = process.argv.slice(2);
const usage = { input: 1, output: 1 };

if (what === "script") {
  const turns = rest.map((command) => ({
    usage,
    blocks: [{ type: "tool_use", name: "Bash", input: { command, description: "work" } }],
  }));
  turns.push({ usage, blocks: [{ type: "text", text: "done" }] });
  console.log(JSON.stringify({ turns }));
} else {
  const seen = readFileSync(rest[0], "utf8").trim().split("\n").map((line) => JSON.parse(line)).filter((s) => s.main);
  if (what === "start") {
    const { system, tools } = seen[0].body;
    const text = JSON.stringify({ system, tools });
    console.log(text.replace(/cch=[0-9a-f]+/g, "").replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, "SESSION"));
  } else if (what === "tools") {
    console.log(seen[0].body.tools.map((tool) => tool.name).join("\n"));
  } else if (what === "skill") {
    const text = JSON.stringify(seen[0].body.messages);
    console.log(!text.includes(`\\n- ${rest[1]}`) ? "gone" : text.includes(`\\n- ${rest[1]}: `) ? "described" : "named");
  } else if (what === "size") {
    const { system, tools, messages } = seen[0].body;
    console.log(JSON.stringify({ system, tools, messages }).length);
  } else if (what === "heard") {
    console.log(JSON.stringify(seen.at(-1).body.messages).split(rest[1]).length - 1);
  } else {
    const results = seen.at(-1).body.messages.flatMap((m) => (Array.isArray(m.content) ? m.content : [])).filter((b) => b.type === "tool_result");
    const content = results[Number(rest[1])]?.content;
    console.log(typeof content === "string" ? content : (content ?? []).map((b) => b.text).join(""));
  }
}
