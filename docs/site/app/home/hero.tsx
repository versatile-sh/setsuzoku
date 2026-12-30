import { Button, Command, FirstWords, Lines } from '@/kit';
import { prefix, type Lang } from '@/lib/i18n';
import { installWays } from '@/lib/install';
import { Path } from './path';
import type { HomeWords } from './words';

/** The first screen: what it does, how to get it, and the plug that shows it. */
export function Hero({ lang, words }: { lang: Lang; words: HomeWords }) {
  const { copy, copied, where } = words.install;
  return (
    <section className="sz-hero k-wide">
      <FirstWords>{words.first}</FirstWords>
      <h1 className="k-hero-title">
        <Lines of={words.title} stroke />
      </h1>
      <p className="k-lead">{words.lead}</p>
      <div className="sz-ways">
        <Button main size="large" href={`${prefix(lang)}/docs/getting-started`}>
          {words.start}
        </Button>
        <Command text={installWays[0]!.command} copy={copy} copied={copied} />
        <span>{where}</span>
      </div>
      <Path lang={lang} words={words.path} />
    </section>
  );
}
