import { expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { readToday } from '../app/home/today-data';
import { shareOf, shorterBy, shots, type Plug, type Shot } from '../app/home/shots';
import { homeWords } from '../app/home/words';
import { installWays, scriptIsLive, waysFor } from '../app/lib/install';
import { readPages } from '../src/pages';

const root = join(import.meta.dir, '..');
const repo = (file: string) => readFileSync(join(root, '../..', file), 'utf8');
const readme = repo('README.md');

test('every line of paste on the first screen is in the README', () => {
  for (const shot of [shots.json, shots.page, shots.accepted]) expect(readme).toContain(shot.printed);
});

test('the roll of the first screen gets as short as the program prints', () => {
  for (const shot of [shots.json, shots.accepted]) expect(shot.printed).toContain(`${shorterBy(shot)}% shorter, ${shot.bytes.join(' to ')} bytes`);
  for (const shot of [shots.page, shots.log, shots.diff, shots.npm]) expect(shareOf(shot)).toBe(1);
});

test('the plug of the first screen stands where the table puts its way', () => {
  const plugs: Record<string, Plug> = { on: 'in', asks: 'waits', waits: 'out', off: 'out' };
  const withTool: Shot[] = [shots.json, shots.page, shots.log, shots.diff];
  for (const { way, plug } of withTool) {
    const group = readToday().find(({ rows }) => rows.some((row) => row.id === way));
    expect(plug, way).toBe(plugs[group?.id ?? '']!);
  }
});

test('the set of one command is the one the README names', () => {
  expect(readme).toContain('17 ways are on');
  expect(readme).toContain('**Four are proven, each by itself:**');
  expect(readme).toContain('**Eleven are on because the whole set was measured together:**');
});

test('every way of the table lands in one group', () => {
  const counted = readToday().reduce((sum, group) => sum + group.rows.length + group.reasons.reduce((n, reason) => n + reason.names.length, 0), 0);
  expect(counted).toBe(readToday().reduce((sum, group) => sum + group.count, 0));
  for (const group of readToday()) for (const row of group.rows) expect(row.number, row.id).toBeDefined();
});

test('jq on pasted JSON leads with the larger test', () => {
  const row = readToday().flatMap((group) => group.rows).find((one) => one.id === 'jq.pasted-json');
  expect(row?.number).toEqual({ value: '4.9%', kind: 'job', test: 'work-flavors-confirm' });
  expect(row?.typical).toBe('4.1%');
});

test('every reason of a way that is left alone has words in both languages', () => {
  for (const { why } of readToday().flatMap((group) => group.reasons)) {
    expect(homeWords.en.today.reasons[why], why).toBeDefined();
    expect(homeWords.pt.today.reasons[why], why).toBeDefined();
  }
});

test('the install ways are the two of the README while the script is off', () => {
  expect(waysFor(false).map((way) => way.id)).toEqual(['claude', 'brew']);
  for (const way of waysFor(false)) expect(readme).toContain(way.command);
});

test('the script stands first once its address answers', () => {
  expect(waysFor(true).map((way) => way.id)).toEqual(['script', 'claude', 'brew']);
  expect(waysFor(true)[0]?.command).toBe('curl -fsSL https://setsuzoku.versatile.sh | sh');
  expect(installWays).toEqual(waysFor(scriptIsLive));
});

test('every link from one page of the docs to another leads to a page', () => {
  const pages = readPages(root);
  const urls = new Set(pages.map((page) => page.url));
  for (const page of pages) for (const [, to = ''] of page.body.matchAll(/\]\((\/docs[^)#]*)/g)) expect(urls.has(to), `${page.url} -> ${to}`).toBe(true);
});
