import { Button, Clay, Lines, playOnce } from '@/kit';
import { clay } from '@/kit/clay-pieces';
import { prefix, type Lang } from '@/lib/i18n';
import { Connector } from './connector';
import { Install } from './install';
import type { HomeWords } from './words';

/** The last screen: the platypus pushes the last plug in, and the command stands there again. */
export function Close({ lang, words }: { lang: Lang; words: HomeWords }) {
  return (
    <section className="sz-close">
      <div className="sz-ending" ref={playOnce}>
        <span className="sz-pushes">
          <Clay piece={clay.platypus} />
        </span>
        <Connector />
      </div>
      <h2>
        <Lines of={words.close.title} />
      </h2>
      <Install words={words.install} />
      <Button main size="large" href={`${prefix(lang)}/docs/getting-started`}>
        {words.start}
      </Button>
    </section>
  );
}
