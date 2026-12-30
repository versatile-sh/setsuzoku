import { useState } from 'react';
import { Command, Swap } from '@/kit';
import { Segmented } from '@/kit/segmented';
import { installWays } from '@/lib/install';
import type { HomeWords } from './words';

/** The ways to install, one command at a time, and the command that sets everything up after it. */
export function Install({ words }: { words: HomeWords['install'] }) {
  const [id, setId] = useState<string>(installWays[0]!.id);
  return (
    <div className="sz-install">
      <Segmented quiet label={words.label} value={id} onChange={setId} choices={installWays.map((one) => ({ value: one.id, label: one.label }))} />
      <Swap value={id} of={installWays.map((one) => ({ value: one.id, show: <Command text={one.command} copy={words.copy} copied={words.copied} /> }))} />
      <p>{words.then}</p>
      <Command text="setsuzoku start" copy={words.copy} copied={words.copied} />
    </div>
  );
}
