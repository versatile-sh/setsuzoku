import type { ComponentProps, ReactNode } from 'react';
import { useLocation } from 'react-router';
import { useSearchContext } from 'fumadocs-ui/contexts/search';
import { Logo } from '@/components/logo';
import { KitLink, RoundButton, SiteHeader as Header } from '@/kit';
import { prefix } from '@/lib/i18n';
import { homeOf, waysOf } from '@/lib/pages';
import { repoUrl } from '@/lib/shared';
import { words } from '@/lib/site';
import { useLang } from '@/lib/use-lang';

/** The header of every page, in the docs and outside them. */
export function SiteHeader({ leading, ...rest }: ComponentProps<'header'> & { leading?: ReactNode }) {
  const lang = useLang();
  const here = useLocation().pathname.replace(/^\/pt(?=\/|$)/, '').replace(/\/+$/, '') || '/';
  const { setOpenSearch } = useSearchContext();
  const w = words[lang];
  const at = `${prefix(lang)}${here}`;
  return (
    <Header
      {...rest}
      leading={leading}
      brand={
        <KitLink className="k-brand" href={homeOf(lang)} aria-label="setsuzoku">
          <Logo />
        </KitLink>
      }
      ways={waysOf(lang).map((way) => ({ ...way, current: way.href === at }))}
      words={w}
      tools={<RoundButton icon="magnifying-glass" label={w.search} onClick={() => setOpenSearch(true)} />}
      tongues={[
        { href: here, tag: 'en', name: 'English', short: 'EN', current: lang === 'en' },
        { href: `/pt${here === '/' ? '' : here}`, tag: 'pt-BR', name: 'Português', short: 'PT', current: lang === 'pt' },
      ]}
      code={repoUrl}
      action={{ href: `${prefix(lang)}/docs/getting-started`, label: w.install }}
    />
  );
}
