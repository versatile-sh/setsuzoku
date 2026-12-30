import { Count, Fold, Part, playOnce, vars } from '@/kit';
import { site } from '@/lib/site';
import { Coded } from './code';
import type { Group, Row } from './today-data';
import type { HomeWords } from './words';

type Words = HomeWords['today'];

function Way({ row, words }: { row: Row; words: Words }) {
  return (
    <li>
      <span className="sz-name" lang="en">
        <Coded text={row.name} />
      </span>
      {row.number ? (
        <span className="sz-number">
          <b>{row.number.value.replace('.', words.decimal)}</b>
          <small>
            {words.captions[row.number.kind]}
            {row.number.test ? (
              <>
                , <a href={`${site.bench}/blob/main/results/${row.number.test}.md`}>{`${words.test} ${row.number.test}`}</a>
              </>
            ) : null}
          </small>
        </span>
      ) : null}
      <details>
        <summary>{words.proof}</summary>
        <dl>
          <dt>{words.id}</dt>
          <dd>
            <code>{row.id}</code>
          </dd>
          {row.typical ? (
            <>
              <dt>{words.typical}</dt>
              <dd>{row.typical.replace('.', words.decimal)}</dd>
            </>
          ) : null}
          {row.answers ? (
            <>
              <dt>{words.answers}</dt>
              <dd>
                {row.answers.with} / {row.answers.without} {words.of} {row.answers.of}
              </dd>
            </>
          ) : null}
          {row.missing ? (
            <>
              <dt>{words.missing}</dt>
              <dd lang="en">{row.missing}</dd>
            </>
          ) : null}
        </dl>
      </details>
    </li>
  );
}

function Beads({ group: { id, count }, columns }: { group: Group; columns: number }) {
  return (
    <span className="k-groove sz-beads" data-group={id} aria-hidden="true" style={vars({ '--columns': columns })}>
      {Array.from({ length: count }, (_, index) => (
        <span key={index} className="k-bead" data-tone={id === 'on' ? 'pigment' : undefined} style={vars({ '--i': index })} />
      ))}
    </span>
  );
}

/** The four groups of the program, one bead for each way to call a tool, one group open at a time. */
export function Today({ groups, words }: { groups: Group[]; words: Words }) {
  const columns = Math.ceil(Math.max(...groups.map((group) => group.count)) / 2);
  return (
    <Part id="today" title={words.title} say={words.say} className="sz-today">
      <div className="k-stage">
        {groups.map((group) => (
          <Fold
            key={group.id}
            name="today"
            title={
              <span className="sz-group" ref={playOnce}>
                <b>
                  <Count>{String(group.count)}</Count>
                </b>
                <span>
                  {words.groups[group.id].name}
                  <small>{words.groups[group.id].say}</small>
                </span>
                <Beads group={group} columns={columns} />
              </span>
            }
          >
            <ul className="sz-rows">
              {group.rows.map((row) => (
                <Way key={row.id} row={row} words={words} />
              ))}
              {group.reasons.map(({ why, names }) => (
                <li key={why}>
                  <span className="sz-name">{words.reasons[why] ?? why}</span>
                  <span className="sz-number">
                    <b>{names.length}</b>
                  </span>
                  <details>
                    <summary>{words.proof}</summary>
                    <ul lang="en">
                      {names.map((name, index) => (
                        <li key={index}>
                          <Coded text={name} />
                        </li>
                      ))}
                    </ul>
                  </details>
                </li>
              ))}
            </ul>
          </Fold>
        ))}
      </div>
      <p className="sz-after">
        {words.date} <a href={`${site.repo}/blob/main/docs/TABLES.md`}>{words.all}</a>
      </p>
    </Part>
  );
}
