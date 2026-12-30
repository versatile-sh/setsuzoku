import { afterAll, expect, test } from 'bun:test';
import { mkdtempSync, rmdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createHandler } from '../src/server';

const root = mkdtempSync(join(tmpdir(), 'setsuzoku-site-'));
writeFileSync(join(root, 'index.html'), '<!DOCTYPE html><title>page</title>');
const handle = createHandler(root);
const ask = (headers: Record<string, string>) => handle(new Request('http://site/', { headers }));
const gptBot = 'Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko); compatible; GPTBot/1.4; +https://openai.com/gptbot';

afterAll(() => {
  rmSync(join(root, 'index.html'));
  rmdirSync(root);
});

test('sends a command line to the install script', async () => {
  for (const agent of ['curl/8.17.0', 'Wget/1.25.0', 'fetch libfetch/2.0', 'aria2/1.37.0', 'HTTPie/3.2.4']) {
    const answer = await ask({ 'user-agent': agent, accept: '*/*' });
    expect(answer.status).toBe(302);
    expect(answer.headers.get('location')).toBe('https://raw.githubusercontent.com/versatile-sh/setsuzoku/main/install.sh');
    expect(answer.headers.get('cache-control')).toBe('no-store');
    expect(answer.headers.get('vary')).toBe('user-agent, accept');
  }
});

test('gives a crawler that accepts anything the page, not the script', async () => {
  for (const headers of [{ 'user-agent': gptBot, accept: '*/*' }, { 'user-agent': gptBot }, {}] as Record<string, string>[]) {
    const answer = await ask(headers);
    expect([answer.status, await answer.text()]).toEqual([200, '<!DOCTYPE html><title>page</title>']);
  }
});

test('keeps the page out of a shared cache, which would hand it to a command line', async () => {
  const answer = await ask({ 'user-agent': gptBot });
  expect(answer.headers.get('cloudflare-cdn-cache-control')).toBe('no-store');
});

test('gives a browser the page', async () => {
  const answer = await ask({ accept: 'text/html,application/xhtml+xml,*/*;q=0.8' });
  expect(answer.status).toBe(200);
  expect(await answer.text()).toContain('<title>page</title>');
  expect(answer.headers.get('vary')).toContain('accept');
});
