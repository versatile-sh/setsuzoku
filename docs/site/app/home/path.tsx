import { useState, type ReactNode } from 'react';
import { Clay, Count, Fold, Output, Swap, vars } from '@/kit';
import { clay } from '@/kit/clay-pieces';
import { Switch } from '@/kit/form';
import { Segmented } from '@/kit/segmented';
import { hreflang, type Lang } from '@/lib/i18n';
import { site } from '@/lib/site';
import { Coded } from './code';
import { Connector } from './connector';
import { shareOf, shorterBy, shots, type Choice, type Shot } from './shots';
import { tour } from './tour';
import type { HomeWords } from './words';

type Words = HomeWords['path'];
type Shown = Choice | 'accepted';
type At = { shown: Shown; less: number; start?: 'fresh' | 'leaving' | undefined };

const CHOICES: Choice[] = ['json', 'page', 'log', 'diff', 'npm'];
const SHOWN: Shown[] = ['json', 'page', 'accepted', 'log', 'diff', 'npm'];
const DIGITS = 6;

const choiceOf = (shown: Shown): Choice => (shown === 'accepted' ? 'page' : shown);
const resultOf = (test: string) => `${site.bench}/blob/main/results/${test}.md`;
const moves = () => !matchMedia('(prefers-reduced-motion: reduce)').matches;

const to =
  (shown: Shown) =>
  (now: At): At => {
    const goesIn = shots[shown].plug === 'in';
    const wasIn = shots[now.shown].plug === 'in' && now.start !== 'leaving';
    return { shown, less: goesIn ? shorterBy(shots[shown]) : now.less, start: goesIn && wasIn && moves() ? 'leaving' : undefined };
  };

const onwards = (now: At) => to(SHOWN[(SHOWN.indexOf(now.shown) + 1) % SHOWN.length]!)(now);

function Size({ bytes, lang, words, said }: { bytes: number | undefined; lang: Lang; words: Words; said: string }) {
  const count = (bytes ?? shots.json.bytes[0]!).toLocaleString(hreflang[lang]).padStart(DIGITS, '\u2007');
  return (
    <Swap
      className="sz-size"
      value={bytes ? 'bytes' : 'said'}
      of={[
        {
          value: 'bytes',
          show: (
            <>
              <Count>{count}</Count> <small>{words.bytes}</small>
            </>
          ),
        },
        { value: 'said', show: said },
      ]}
    />
  );
}

function Lane({ name, ours, rolls, children, size }: { name: string; ours?: boolean; rolls: ReactNode; children?: ReactNode; size: ReactNode }) {
  return (
    <div className={ours ? 'sz-ours' : undefined}>
      <dt>{name}</dt>
      <dd>
        <span className="sz-pipe">
          <span className="k-groove">{rolls}</span>
          {children}
        </span>
        {size}
      </dd>
    </div>
  );
}

function Verdict({ choice, words, accepted, onAccept }: { choice: Choice; words: Words; accepted: boolean; onAccept: (yes: boolean) => void }) {
  const { said, say } = words.cases[choice];
  const { test }: Shot = shots[choice];
  const waits = choice === 'page';
  return (
    <>
      {waits ? (
        <Swap
          className="sz-said"
          value={accepted ? 'yes' : 'no'}
          of={[
            { value: 'no', show: said },
            { value: 'yes', show: words.accepted },
          ]}
        />
      ) : (
        <p className="sz-said">{said}</p>
      )}
      <p>
        {say} {test ? <a href={resultOf(test)}>{words.test}</a> : null}
      </p>
      {waits ? <Switch checked={accepted} onChange={onAccept} label={words.yes} /> : null}
    </>
  );
}

function Printed({ shown, words }: { shown: Shown; words: Words }) {
  const { command, printed }: Shot = shots[shown];
  const { note } = words.cases[choiceOf(shown)];
  return (
    <>
      <Output command={command} lines={printed ?? []} />
      {note ? (
        <p>
          <Coded text={note} /> {shown === 'json' ? <a href={resultOf('work-toon')}>{words.earlier}</a> : null}
        </p>
      ) : null}
    </>
  );
}

/** The scene of the first screen. Where a tool is proven its plug goes into the socket, a pulse calls it, the long text goes in and a shorter one comes out. It walks through the examples until somebody picks one. */
export function Path({ lang, words }: { lang: Lang; words: Words }) {
  const [{ shown, less, start }, setAt] = useState<At>({ shown: 'json', less: shorterBy(shots.json), start: 'fresh' });
  const [walks] = useState(() => tour(() => setAt(onwards)));
  const shot: Shot = shots[shown];
  const choice = choiceOf(shown);
  const leaving = start === 'leaving';
  const plugged = shot.plug === 'in' && !leaving;
  const [before, after] = shot.bytes;
  const pick = (next: Shown) => setAt(to(next));
  const comesBack = () => setAt((now) => (now.start === 'leaving' ? { ...now, start: undefined } : now));
  return (
    <section className="sz-path" aria-labelledby="path" ref={walks}>
      <h2 id="path" className="k-hidden">
        {words.title}
      </h2>
      <Clay className="sz-leaves" piece={clay.leaves} first arrives />
      <div className="sz-pick">
        <span>{words.pick}</span>
        <Segmented label={words.pick} value={choice} onChange={pick} choices={CHOICES.map((value) => ({ value, label: words.choices[value] }))} />
      </div>
      <div className="k-stage sz-board" data-plug={leaving ? 'waits' : shot.plug} data-case={choice} data-start={start} style={vars({ '--share': shareOf(shot) })}>
        <Swap className="sz-tool" value={choice} of={CHOICES.map((value) => ({ value, show: <code className="k-slab">{words.tools[value]}</code> }))} />
        <dl className="sz-lanes">
          <Lane name={words.without} rolls={<span className="k-roll" />} size={<Size bytes={before} lang={lang} words={words} said={words.asIs} />} />
          <Lane
            ours
            name={words.with}
            size={<Size bytes={plugged ? after : before} lang={lang} words={words} said={words.same} />}
            rolls={
              <>
                <span className="sz-less" aria-hidden={!plugged}>
                  <Count>{`${less}%`}</Count> <span>{words.less}</span>
                </span>
                <span className="k-roll sz-raw" />
                <span className="k-roll sz-short" data-tone="pigment" />
              </>
            }
          >
            <Connector first onMoved={comesBack} />
          </Lane>
        </dl>
        <Swap className="sz-verdict" value={choice} of={CHOICES.map((value) => ({ value, show: <Verdict choice={value} words={words} accepted={shown === 'accepted'} onAccept={(yes) => pick(yes ? 'accepted' : 'page')} /> }))} />
      </div>
      <Fold title={words.record}>
        <Swap className="sz-printed" value={shown} of={SHOWN.map((value) => ({ value, show: <Printed shown={value} words={words} /> }))} />
      </Fold>
    </section>
  );
}
