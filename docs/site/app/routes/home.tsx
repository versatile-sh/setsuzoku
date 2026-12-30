import type { Route } from './+types/home';
import { PageShell } from '@/components/page-shell';
import { Close } from '@/home/close';
import { Earn } from '@/home/earn';
import { Hero } from '@/home/hero';
import '@/home/connector.css';
import '@/home/hero.css';
import '@/home/home.css';
import { Limits } from '@/home/limits';
import { Setup } from '@/home/setup';
import { Today } from '@/home/today';
import { readToday } from '@/home/today-data';
import { homeWords } from '@/home/words';
import { langOf } from '@/lib/i18n';
import { homeSeo } from '@/lib/seo';

export function loader({ params }: Pick<Route.LoaderArgs, 'params'>) {
  if (params.lang && params.lang !== 'pt') throw new Response('Not found', { status: 404 });
  return { lang: langOf(params.lang), groups: readToday() };
}

export function meta({ loaderData }: Route.MetaArgs) {
  return homeSeo(loaderData?.lang ?? 'en');
}

export default function Home({ loaderData: { lang, groups } }: Pick<Route.ComponentProps, 'loaderData'>) {
  const words = homeWords[lang];
  return (
    <PageShell>
      <Hero lang={lang} words={words} />
      <div className="k-wide">
        <Today groups={groups} words={words.today} />
        <Setup words={words.set} install={words.install} />
        <Earn words={words.earn} />
        <Limits lang={lang} words={words.limits} />
        <Close lang={lang} words={words} />
      </div>
    </PageShell>
  );
}
