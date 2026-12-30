import { installWays } from '../app/lib/install';
import { site } from '../app/lib/site';
import { member } from './family';
import type { Guide } from './find';

const about: Record<string, string> = {
  script: 'downloads the newest release, checks its SHA-256 and needs no sudo',
  claude: 'adds it to Claude Code together with its hooks',
  brew: 'installs the program with Homebrew on Linux',
};

/** What llms.txt says of Setsuzoku before its pages. Each line is a fact of the README. */
export const guide: Omit<Guide, 'sections'> = {
  id: site.id,
  repo: site.repo,
  good: [
    'Claude Code on Linux, where a few kinds of text and output have made whole jobs cheaper in tests with the answers as good.',
    'JSON, web pages, logs and scripts that you paste: `setsuzoku paste` makes them shorter and says what is left out.',
    'Knowing why a tool is on or off: `setsuzoku list` gives the reason for each one, and a tool that lost its proof goes off with the next table.',
  ],
  not: [
    'macOS and Windows: it runs on Linux only, on x86-64 and, with fewer ways, on arm64.',
    'Making everything shorter: a command without a proven tool runs as if nothing were installed.',
    'A sandbox: the tools run with your rights, and nobody has checked their code for you.',
    'npm: nothing is published there, and a package with this name is not ours.',
  ],
  install: [...installWays.map(({ id, command }) => `\`${command}\` ${about[id]}.`), 'Then `setsuzoku start` shows the whole list and downloads after your yes.'],
  notes: [`The results behind each switch, also the bad ones: ${member('bench').url}`],
};
