/** What each choice of the first screen shows. Every printed line is the program's own. */
export type Choice = 'json' | 'page' | 'log' | 'diff' | 'npm';

/** Where the plug stands: in its socket, before it until you say yes, or out of it. Without a tool there is no plug. */
export type Plug = 'in' | 'waits' | 'out' | 'none';

export type Shot = { command: string; plug: Plug; way?: string; test?: string; bytes: number[]; printed?: string };

const passes = 'No installed function was made for this command.\nPasses through unchanged.';

export const loss = '12 of 568 link addresses and 8 of 1,002 paragraph starts are missing';

export const shots = {
  json: {
    command: 'setsuzoku paste data.json > short.json',
    plug: 'in',
    way: 'jq.pasted-json',
    test: 'work-flavors-confirm',
    bytes: [13863, 8739],
    printed: 'setsuzoku: JSON, by jq.pasted-json: 37% shorter, 13863 to 8739 bytes. Our tests: nothing of the text is lost.',
  },
  page: {
    command: 'setsuzoku paste page.html > page.md',
    plug: 'waits',
    way: 'html-to-markdown.pasted-page',
    test: 'work-html-to-markdown',
    bytes: [63245, 63245],
    printed: `setsuzoku: unchanged: this is HTML, and html-to-markdown.pasted-page waits for your yes. Whole jobs cost 45% less with it, a typical one 42% less, and in our tests 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing. If you want it: setsuzoku accept 'html-to-markdown.pasted-page: ${loss}'`,
  },
  accepted: {
    command: 'setsuzoku paste page.html > page.md',
    plug: 'in',
    way: 'html-to-markdown.pasted-page',
    test: 'work-html-to-markdown',
    bytes: [63245, 19447],
    printed: 'setsuzoku: HTML, by html-to-markdown.pasted-page: 69% shorter, 63245 to 19447 bytes. In our tests of this way 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing.',
  },
  log: { command: 'setsuzoku paste server.log', plug: 'waits', way: 'log.pasted-log', test: 'work-pasted-log', bytes: [] },
  diff: { command: 'setsuzoku explain -- git diff', plug: 'out', way: 'changes.diff', bytes: [], printed: passes },
  npm: { command: 'setsuzoku explain -- npm test', plug: 'none', bytes: [], printed: passes },
} satisfies Record<Choice | 'accepted', Shot>;

/** What is left to read, from 0 to 1. */
export const shareOf = ({ bytes: [before, after] }: Shot) => (before && after ? after / before : 1);

/** How much shorter the text got, as the program rounds it. */
export const shorterBy = (shot: Shot) => Math.round((1 - shareOf(shot)) * 100);
