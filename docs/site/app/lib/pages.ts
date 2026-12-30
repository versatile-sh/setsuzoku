import { prefix, type Lang } from './i18n';
import { words } from './site';

/** The pages the header leads to: a few docs pages, under short names. */
export function waysOf(lang: Lang) {
  const w = words[lang];
  const docs = `${prefix(lang)}/docs`;
  return [
    { href: docs, label: w.docs },
    { href: `${docs}/today`, label: w.today },
    { href: `${docs}/limits`, label: w.limits },
  ];
}

/** The first page of the site in this language. */
export const homeOf = (lang: Lang) => prefix(lang) || '/';
