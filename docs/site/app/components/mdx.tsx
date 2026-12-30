import defaultMdxComponents from 'fumadocs-ui/mdx';
import type { MDXComponents } from 'mdx/types';
import { useParams } from 'react-router';
import { i18n } from '@/lib/i18n';

/**
 * A link to another page is written once, as /docs/name. On a page in another language it leads to that
 * language's version, so the translation never has to rewrite an address.
 */
function PageLink(props: React.ComponentProps<'a'>) {
  const { lang } = useParams();
  const Link = defaultMdxComponents.a;
  const local = lang && lang !== i18n.defaultLanguage && props.href?.startsWith('/docs');
  return <Link {...props} href={local ? `/${lang}${props.href}` : props.href} />;
}

export function getMDXComponents(components?: MDXComponents) {
  return {
    ...defaultMdxComponents,
    a: PageLink,
    ...components,
  } satisfies MDXComponents;
}

export const useMDXComponents = getMDXComponents;

declare global {
  type MDXProvidedComponents = ReturnType<typeof getMDXComponents>;
}
