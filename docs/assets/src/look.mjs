// The look of the mark: black, white and its one pink, and its leaf shape for every card and banner.
import { FACES, TOKENS, lifted, mark } from "./leaves.mjs";

export default {
  why: "The mark of Setsuzoku: two leaves that hold each other, in black or white and one pink. Every card takes the shape of a leaf.",
  faces: FACES,
  tokens: TOKENS,
  hero(kit, t, phone) {
    kit.reset();
    const { F, centered, wrap, spec, frame } = kit;
    const g = phone
      ? { w: 640, h: 650, scale: 11, top: 56, name: [400, 96], pitch: [470, 32], sub: [532, 26] }
      : { w: 1200, h: 600, scale: 11, top: 52, name: [400, 104], pitch: [468, 42], sub: [524, 27] };
    const cx = g.w / 2;
    const body = [
      lifted(4, 4, g.w - 8, g.h - 18, 64, 10, t),
      mark(cx - 14 * g.scale, g.top, g.scale, t),
      centered(F.title, spec.name, cx, g.name[0], g.name[1], t.ink),
      centered(F.title, spec.pitch.join(""), cx, g.pitch[0], g.pitch[1], t.ink),
      ...wrap(F.words, spec.sub, g.sub[1], g.w - 100, "hero sub").map((line, i) => centered(F.words, line, cx, g.sub[0] + i * g.sub[1] * 1.45, g.sub[1], t.muted)),
    ].join("");
    return frame(t, g.w, g.h, `The mark of ${spec.name}: two leaves, one black or white and one pink, that hold each other. ${spec.name}: ${spec.pitch.join("")} ${spec.sub}`, body, undefined, null, true);
  },
  section(kit, t, { title, kicker }) {
    kit.reset();
    const { F, text, width, shrink, r, frame } = kit;
    const small = kicker === "sub";
    const g = small ? { h: 66, card: 52, size: 30, scale: 1.1, pad: 22, round: 22, lift: 4 } : { h: 102, card: 78, size: 40, scale: 1.75, pad: 30, round: 32, lift: 6 };
    const gap = 16;
    const icon = 28 * g.scale;
    const size = shrink(F.title, title, g.size, 24, 760 - 8 - 2 * g.pad - icon - gap, "section title");
    const w = icon + gap + width(F.title, title, size) + 2 * g.pad;
    const x = (760 - w) / 2;
    const body = [
      lifted(r(x), 8, r(w), g.card, g.round, g.lift, t),
      mark(r(x + g.pad), 8 + (g.card - 22 * g.scale) / 2, g.scale, t),
      text(F.title, title, x + g.pad + icon + gap, 8 + g.card / 2 + size * 0.34, size, t.ink),
    ].join("");
    return frame(t, 760, g.h, title, body, undefined, null, true);
  },
};
