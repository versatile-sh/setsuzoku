import { join } from 'node:path';
import { createHandler } from './server';

/** Answers one request with a file of the build, the page not found or the install script. */
export const handle = createHandler(join(import.meta.dir, '../build/client'));

if (import.meta.main) {
  const server = Bun.serve({ port: Number(process.env.PORT || 3000), fetch: handle });
  console.log(`setsuzoku site on :${server.port}`);
}
