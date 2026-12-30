import { Clay, KitLink, Part, playOnce, vars, type ClayPiece } from '@/kit';
import { prefix, type Lang } from '@/lib/i18n';
import box from './clay/box.webp';
import hourglass from './clay/hourglass.webp';
import lock from './clay/lock.webp';
import magnifier from './clay/magnifier.webp';
import server from './clay/server.webp';
import shackle from './clay/shackle.webp';
import type { HomeWords } from './words';

const SHACKLE: ClayPiece = { src: shackle, width: 212, height: 138 };
const ACTS: { act: string; piece: ClayPiece }[] = [
  { act: 'starts', piece: { src: server, width: 219, height: 280 } },
  { act: 'turns', piece: { src: hourglass, width: 166, height: 280 } },
  { act: 'drops', piece: { src: box, width: 254, height: 260 } },
  { act: 'opens', piece: { src: lock, width: 212, height: 264 } },
  { act: 'looks', piece: { src: magnifier, width: 212, height: 280 } },
];

/** Where it does not run and what is not proven: one object for each limit, and each one does something of its own. */
export function Limits({ lang, words }: { lang: Lang; words: HomeWords['limits'] }) {
  return (
    <Part id="limits" title={words.title} className="sz-limits">
      <dl className="k-stage" ref={playOnce}>
        {words.rows.map(([name, say], index) => {
          const { act, piece } = ACTS[index]!;
          return (
            <div key={name} data-act={act} style={vars({ '--i': index, '--wide': piece.width / piece.height })}>
              <dt>
                <span className="sz-object" aria-hidden="true">
                  <Clay piece={piece} />
                  {act === 'opens' ? (
                    <span className="sz-shackle">
                      <Clay piece={SHACKLE} lies />
                    </span>
                  ) : null}
                </span>
                {name}
              </dt>
              <dd>{say}</dd>
            </div>
          );
        })}
      </dl>
      <p className="sz-after">
        <KitLink href={`${prefix(lang)}/docs/limits`}>{words.more}</KitLink>
      </p>
    </Part>
  );
}
