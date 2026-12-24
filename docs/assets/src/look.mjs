// The look of the site: white or black ground, letters of Space Grotesk, one pink. Lines are commands, and one of them gets a tool.
const ICONS = ["scissors", "markdown-logo", "brackets-curly", "magnifying-glass", "arrows-in-line-horizontal", "swap", "git-diff", "stack", "wrench", "graph", "feather", "chat-dots"];
const icons = (kit) => JSON.parse(kit.read("art/icons.json"));
const icon = (kit, name, x, y, size, fill) =>
  `<path d="${icons(kit)[name]}" transform="translate(${kit.r(x)} ${kit.r(y)}) scale(${size / 256})" fill="${fill}"/>`;
const line = (x1, x2, y, color, width) => `<path d="M${x1} ${y}H${x2}" stroke="${color}" stroke-width="${width}" stroke-linecap="round"/>`;

export default {
  why: "The site: white or black ground, letters of Space Grotesk and one pink. Every line is a command, and only the one with a proven tool changes.",
  faces: {
    title: ["space-grotesk", "space-grotesk-latin-700-normal.woff"],
    strong: ["noto-sans", "noto-sans-latin-600-normal.woff"],
    words: ["noto-sans", "noto-sans-latin-400-normal.woff"],
    code: ["jetbrains-mono", "jetbrains-mono-latin-500-normal.woff"],
  },
  tokens: {
    dark: { bg: "#010101", ink: "#fafafb", muted: "#95969d", accent: "#ffb3c7", accentText: "#ff7ca4", onAccent: "#0a0a0a", quiet: "#36363a", box: "#0b0b0d", line: "#fafafb", grid: 0, glow: 0 },
    light: { bg: "#ffffff", ink: "#111113", muted: "#63646c", accent: "#ffc4d4", accentText: "#ff6d9b", onAccent: "#0a0a0a", quiet: "#c6c6cd", box: "#ffffff", line: "#111113", grid: 0, glow: 0 },
  },
  hero(kit, t, phone) {
    kit.reset();
    const { F, centered, text, width, wrap, r, spec, frame } = kit;
    const { commands, proven, tool, icon: drawing, shorter } = spec.example;
    const g = phone
      ? { w: 640, h: 640, top: 56, step: 50, left: 36, start: 222, gate: 246, end: 604, code: 22, says: 20, pill: 44, name: [424, 104], pitch: [482, 36], sub: [532, 25] }
      : { w: 1200, h: 600, top: 58, step: 52, left: 90, start: 300, gate: 470, end: 1110, code: 24, says: 24, pill: 48, name: [430, 128], pitch: [496, 42], sub: [546, 26] };
    const cx = g.w / 2;
    const pillW = g.pill + 14 + width(F.code, tool, g.code) + 18;
    const out = g.gate + pillW;
    const rows = commands.map((command, i) => {
      const y = g.top + i * g.step;
      const words = text(F.code, command, g.left, y + g.code * 0.34, g.code, command === proven ? t.ink : t.muted);
      if (command !== proven) return words + line(g.start, g.end, y, t.quiet, 3);
      const stop = out + (g.end - out) * (1 - shorter / 100);
      const says = `${shorter}% shorter`;
      return [
        words,
        line(g.start, g.gate, y, t.ink, 3),
        line(out, stop, y, t.accentText, 7),
        `<rect x="${g.gate}" y="${r(y - g.pill / 2)}" width="${r(pillW)}" height="${g.pill}" rx="${g.pill / 2}" fill="${t.accent}"/>`,
        icon(kit, drawing, g.gate + 14, y - 14, 28, t.onAccent),
        text(F.code, tool, g.gate + 50, y + g.code * 0.34, g.code, t.onAccent),
        text(F.strong, says, stop + (phone ? 14 : 22), y + g.says * 0.34, g.says, t.ink),
      ].join("");
    });
    const body = [
      ...rows,
      centered(F.title, spec.name, cx, g.name[0], g.name[1], t.ink),
      centered(F.title, spec.pitch.join(""), cx, g.pitch[0], g.pitch[1], t.ink),
      ...wrap(F.words, spec.sub, g.sub[1], g.w - 80, "hero sub").map((s, i) => centered(F.words, s, cx, g.sub[0] + i * g.sub[1] * 1.36, g.sub[1], t.muted)),
    ].join("");
    const label = `${spec.name}: ${spec.pitch.join("")} ${spec.sub} The picture shows ${commands.length} commands as lines. Only ${proven} gets a tool, ${tool}, and its line comes out ${shorter}% shorter. The others run straight through.`;
    return frame(t, g.w, g.h, label, body);
  },
  section(kit, t, { title, at, of }) {
    kit.reset();
    const { F, centered, r, frame } = kit;
    const w = 760;
    const h = 126;
    const y = 96;
    const radius = 22;
    const x = 40 + ((w - 80) * (at + 0.5)) / of;
    const body = [
      line(4, r(x - radius), y, t.accentText, 4),
      line(r(x + radius), w - 4, y, t.quiet, 3),
      `<circle cx="${r(x)}" cy="${y}" r="${radius}" fill="${t.accent}"/>`,
      icon(kit, ICONS[at % ICONS.length], x - 13, y - 13, 26, t.onAccent),
      centered(F.title, title, w / 2, 44, 42, t.ink),
    ].join("");
    return frame(t, w, h, title, body, undefined, null, true);
  },
};
