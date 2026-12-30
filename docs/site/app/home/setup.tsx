import { useState } from 'react';
import { Command, Count, Part, playOnce, Swap, vars } from '@/kit';
import { Segmented } from '@/kit/segmented';
import { site } from '@/lib/site';
import type { HomeWords } from './words';

type Way = 'start' | 'back';

const WAYS: Way[] = ['start', 'back'];
const SET = [
  { kind: 'proven', count: 4 },
  { kind: 'together', count: 11 },
  { kind: 'asks', count: 2 },
];
const TILES = SET.flatMap(({ kind, count }) => Array.from({ length: count }, () => kind));
const SAVED = [11, 22];

const toneOf = (kind: string) => (kind === 'proven' ? 'pigment' : undefined);

/** What one command turns on, what whole jobs cost then, and the command that takes it all back. */
export function Setup({ words, install }: { words: HomeWords['set']; install: HomeWords['install'] }) {
  const [way, setWay] = useState<Way>('start');
  return (
    <Part id="setup" title={words.title} say={words.say} className="sz-setup">
      <div className="k-stage sz-set" data-way={way} ref={playOnce}>
        <div className="sz-do">
          <Segmented label={words.pick} value={way} onChange={setWay} choices={WAYS.map((value) => ({ value, label: words[value] }))} />
          <Swap value={way} of={WAYS.map((value) => ({ value, show: <Command text={`setsuzoku ${value}`} copy={install.copy} copied={install.copied} /> }))} />
        </div>
        <div className="sz-tray">
          <Swap
            className="sz-on"
            value={way}
            of={[
              { value: 'start', show: words.ways },
              { value: 'back', show: words.none },
            ]}
          />
          <span className="k-groove sz-tiles" aria-hidden="true">
            {TILES.map((kind, index) => (
              <span key={index} className="k-tile" data-kind={kind} data-tone={toneOf(kind)} style={vars({ '--i': index })} />
            ))}
          </span>
          <ul className="sz-legend">
            {SET.map(({ kind }, index) => (
              <li key={kind}>
                <span className="k-tile" data-kind={kind} data-tone={toneOf(kind)} aria-hidden="true" />
                {words.parts[index]}
              </li>
            ))}
          </ul>
        </div>
        <div className="sz-costs">
          <p className="sz-on">{words.cost}</p>
          <dl>
            {SAVED.map((saved, index) => (
              <div key={saved}>
                <dt>{index ? words.soon : words.first}</dt>
                <dd>
                  <span className="k-groove">
                    <span className="k-roll" data-tone="pigment" style={vars({ '--saved': saved / 100, '--i': index })} />
                  </span>
                  <Swap
                    value={way}
                    of={[
                      {
                        value: 'start',
                        show: (
                          <>
                            <b>
                              <Count>{`${saved}%`}</Count> {words.less}
                            </b>
                            <small>{words.typical[index]}</small>
                          </>
                        ),
                      },
                      { value: 'back', show: <b>{words.before}</b> },
                    ]}
                  />
                </dd>
              </div>
            ))}
          </dl>
          <p>{words.quality}</p>
        </div>
      </div>
      <p className="sz-after">
        {words.measured} <a href={`${site.bench}/blob/main/results/overall-usual-start.md`}>{words.test}</a>
      </p>
      <p className="sz-after">{words.offers}</p>
    </Part>
  );
}
