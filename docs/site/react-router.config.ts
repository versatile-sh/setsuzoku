import type { Config } from '@react-router/dev/config';
import { docsPaths } from './src/pages';

export default {
  ssr: false,
  prerender({ getStaticPaths }) {
    const docs = docsPaths(process.cwd());
    return [...new Set([...getStaticPaths(), '/pt', ...docs, ...docs.map((path) => `/pt${path}`)])];
  },
} satisfies Config;
