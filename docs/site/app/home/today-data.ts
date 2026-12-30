import today from '../../../../tables/today.json';
import table from '../../../../tables/today.tsv?raw';

export type GroupId = 'on' | 'asks' | 'waits' | 'off';

export type Row = {
  id: string;
  name: string;
  number?: { value: string; kind: 'job' | 'read' | 'right'; test?: string | undefined };
  typical?: string | undefined;
  missing?: string | undefined;
  answers?: { with: number; without: number; of: number } | undefined;
};

export type Group = { id: GroupId; count: number; rows: Row[]; reasons: { why: string; names: string[] }[] };

const lines = table.split('\n').map((line) => line.split('\t'));
const reasonOf = new Map(lines.filter(([kind]) => kind === 'switch').map((f) => [f[1], f.at(-1) ?? '']));
const testOf = new Map(lines.filter(([kind]) => kind === 'switch').map((f) => [f[1], f[6]]));
const lossOf = new Map(lines.filter(([kind]) => kind === 'loss').map((f) => [f[1], f[3]]));

type Entry = { id: string; name: string; why: string; measured?: string; right?: { with: number; without: number; of: number } };

const fromLargerTest: Record<string, Pick<Row, 'number' | 'typical' | 'answers'>> = {
  'jq.pasted-json': { number: { value: '4.9%', kind: 'job', test: 'work-flavors-confirm' }, typical: '4.1%', answers: { with: 297, without: 297, of: 299 } },
};

function rowOf({ id, name, measured, right }: Entry): Row {
  const reason = reasonOf.get(id) ?? '';
  const text = measured ?? reason;
  const job = /Whole jobs cost (\d+)% less(?:, a typical one (\d+)% less)?/.exec(text);
  const read = /(\d+)% less to read/.exec(text);
  const short = /Right answers from the short form: `[^`]+` (\d+) of (\d+)/.exec(reason);
  const number: Row['number'] = job
    ? { value: `${job[1]}%`, kind: 'job', test: testOf.get(id) }
    : read
      ? { value: `${read[1]}%`, kind: 'read' }
      : short
        ? { value: `${short[1]}/${short[2]}`, kind: 'right' }
        : undefined;
  return { id, name, ...(number ? { number } : {}), typical: job?.[2] ? `${job[2]}%` : undefined, missing: lossOf.get(id), answers: right, ...fromLargerTest[id] };
}

const ids: Record<string, GroupId> = { On: 'on', 'Asks you first': 'asks', 'Waits for a last proof': 'waits', 'Left alone': 'off' };

/** The four groups of the program, from the tables of the repository at build time. */
export function readToday(): Group[] {
  return today.states.map(({ state, entries }) => {
    const id = ids[state];
    if (!id) throw new Error(`tables/today.json has a group this page does not know: ${state}`);
    const all = entries as Entry[];
    const reasons = id === 'off' ? [...Map.groupBy(all, (entry) => entry.why)].map(([why, list]) => ({ why, names: list.map((entry) => entry.name) })) : [];
    return { id, count: all.length, rows: id === 'off' ? [] : all.map(rowOf), reasons };
  });
}
