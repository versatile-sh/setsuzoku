import { KitLink, Part, playOnce, vars } from '@/kit';
import { clay } from '@/kit/clay-pieces';
import { site } from '@/lib/site';
import beam from './clay/beam.webp';
import pan from './clay/pan.webp';
import post from './clay/post.webp';
import type { HomeWords } from './words';

const sources = [`${site.repo}/blob/main/units/jq.toml`, site.bench, `${site.repo}/blob/main/tables/today.tsv`, `${site.repo}#readme`];
const still = { alt: '', draggable: false, loading: 'lazy', decoding: 'async' } as const;

function Pan({ side, holds }: { side: 'saving' | 'rule'; holds: { src: string; width: number; height: number } }) {
  return (
    <span className="sz-pan" data-side={side}>
      <img {...still} src={pan} width={163} height={218} />
      <img {...still} className="sz-weight" src={holds.src} width={holds.width} height={holds.height} />
      <img {...still} className="sz-rim" src={pan} width={163} height={218} />
    </span>
  );
}

function Scale() {
  return (
    <span className="sz-scale" aria-hidden="true">
      <img {...still} src={post} width={425} height={440} />
      <span className="sz-beam">
        <img {...still} src={beam} width={425} height={440} />
        <Pan side="saving" holds={clay.coins} />
        <Pan side="rule" holds={clay.clipboard} />
      </span>
    </span>
  );
}

/** The scale of the benchmark, where a saving has to outweigh the rule, and the road of a tool from a text file to a switch. */
export function Earn({ words }: { words: HomeWords['earn'] }) {
  return (
    <Part id="earn" title={words.title} say={words.say} className="sz-earn">
      <div className="k-stage sz-weigh" ref={playOnce}>
        <p>
          <b>{words.saving[0]}</b>
          {words.saving[1]}
        </p>
        <Scale />
        <p>
          <b>{words.rule[0]}</b>
          {words.rule[1]}
        </p>
      </div>
      <ol ref={playOnce}>
        {words.steps.map((step, index) => (
          <li key={step.name} style={vars({ '--i': index })}>
            <span className="k-bead" data-tone="pigment" aria-hidden="true" />
            <h3>{step.name}</h3>
            <p>{step.say}</p>
            <KitLink href={sources[index] ?? site.repo}>
              <code>{step.show}</code>
            </KitLink>
          </li>
        ))}
      </ol>
      <p className="sz-after">
        <a href={site.bench}>{words.bench}</a>
      </p>
    </Part>
  );
}
