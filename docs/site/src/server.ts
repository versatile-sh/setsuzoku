import { scriptSource } from '../app/lib/install';
import { site } from '../app/lib/site';
import { createFiles, read } from './files';
import { twinHeaders } from './find';

const commandLine = /^(curl|wget|fetch|libfetch|aria2|httpie|xh)\b/i;
const isCommandLine = ({ headers }: Request) => commandLine.test(headers.get('user-agent') ?? '') && !headers.get('accept')?.includes('text/html');

/**
 * Serves the built site from `root`. `/` has two answers, so no shared cache may keep it: `curl | sh` is sent to the
 * install script, and everybody else gets the page, also the crawlers that accept anything.
 */
export function createHandler(root: string) {
  const twins = twinHeaders(site.url);
  const answer = createFiles(root, { headers: (served) => (served.path === '/' ? { 'cloudflare-cdn-cache-control': 'no-store' } : twins(served)) });

  return async function handle(req: Request): Promise<Response> {
    const asked = read(req);
    if (asked instanceof Response) return asked;
    if (asked.path !== '/') return answer(req, asked.path);
    const vary = 'user-agent, accept';
    if (isCommandLine(req)) return new Response(null, { status: 302, headers: { location: scriptSource, 'cache-control': 'no-store', vary } });
    const page = await answer(req, asked.path);
    page.headers.append('vary', vary);
    return page;
  };
}
