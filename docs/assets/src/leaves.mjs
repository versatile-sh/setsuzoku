// The mark of Setsuzoku and the leaf shape, used by every picture of these pages.
const FIRST = "M20 12H19.5A7.5 7.5 0 0 0 12 19.5V20H4A2 2 0 0 1 2 18V12.5A7.5 7.5 0 0 1 9.5 5H12.5A7.5 7.5 0 0 1 20 12Z";
const SECOND = "M20 12H28A2 2 0 0 1 30 14V19.5A7.5 7.5 0 0 1 22.5 27H19.5A7.5 7.5 0 0 1 12 20H12.5A7.5 7.5 0 0 0 20 12.5Z";

export const FACES = {
  title: ["space-grotesk", "space-grotesk-latin-400-normal.woff"],
  strong: ["noto-sans", "noto-sans-latin-600-normal.woff"],
  words: ["noto-sans", "noto-sans-latin-400-normal.woff"],
  code: ["jetbrains-mono", "jetbrains-mono-latin-500-normal.woff"],
};

export const TOKENS = {
  dark: { bg: "#010101", ink: "#fafafb", muted: "#a9aab1", accent: "#ff7ca4", accentText: "#ff7ca4", onAccent: "#0a0a0a", box: "#101012", line: "#2c2c31", grid: 0, glow: 0 },
  light: { bg: "#ffffff", ink: "#111113", muted: "#55565e", accent: "#ff6d9b", accentText: "#c4175a", onAccent: "#0a0a0a", box: "#ffffff", line: "#dcdce2", grid: 0, glow: 0 },
};

const at = (path, x, y, scale, paint) => `<path d="${path}" transform="translate(${x - 2 * scale} ${y - 5 * scale}) scale(${scale})" ${paint}/>`;

/** The first leaf, placed by the top left corner of the joined mark. */
export const first = (x, y, scale, paint) => at(FIRST, x, y, scale, paint);
/** The second leaf, placed by the top left corner of the joined mark. */
export const second = (x, y, scale, paint) => at(SECOND, x, y, scale, paint);
/** Both leaves joined: 28 by 22 times the scale. */
export const mark = (x, y, scale, t) => first(x, y, scale, `fill="${t.ink}"`) + second(x, y, scale, `fill="${t.accent}"`);

/** A card in the shape of a leaf: three round corners and a small one, bottom left or, flipped, top right. */
export const leaf = (x, y, w, h, round, paint, flip = false) => {
  const small = round * 0.28;
  const [tl, tr, br, bl] = flip ? [round, small, round, round] : [round, round, round, small];
  return `<path d="M${x + tl} ${y}H${x + w - tr}A${tr} ${tr} 0 0 1 ${x + w} ${y + tr}V${y + h - br}A${br} ${br} 0 0 1 ${x + w - br} ${y + h}H${x + bl}A${bl} ${bl} 0 0 1 ${x} ${y + h - bl}V${y + tl}A${tl} ${tl} 0 0 1 ${x + tl} ${y}Z" ${paint}/>`;
};

/** A leaf card that stands on a pink edge, like the button of the site. */
export const lifted = (x, y, w, h, round, lift, t, flip = false) =>
  leaf(x, y + lift, w, h, round, `fill="${t.accent}"`, flip) + leaf(x, y, w, h, round, `fill="${t.box}" stroke="${t.line}" stroke-width="1.5"`, flip);
