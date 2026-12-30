import { site } from './site';

/** Whether the address of the site answers a command line with the install script. The switch is here and nowhere else. */
export const scriptIsLive = true;

/** Where the server sends a command line that asks for `/`. */
export const scriptSource = 'https://raw.githubusercontent.com/versatile-sh/setsuzoku/main/install.sh';

const script = { id: 'script', label: 'curl', command: `curl -fsSL ${site.url} | sh` };

const others = [
  { id: 'claude', label: 'Claude Code', command: 'claude plugin marketplace add versatile-sh/setsuzoku && claude plugin install setsuzoku@setsuzoku' },
  { id: 'brew', label: 'Homebrew', command: 'brew install versatile-sh/tap/setsuzoku' },
];

/** The ways to install a page may show: the script stands first once its address answers. */
export const waysFor = (live: boolean) => (live ? [script, ...others] : others);

/** The ways to install that a page shows today. */
export const installWays = waysFor(scriptIsLive);
