import type { ClayPiece } from '@/kit';
import { clay } from '@/kit/clay-pieces';

/** By slug. A piece means something on its page; add its name to kit.config.json and sync before using it here. */
const pieces: Record<string, ClayPiece> = {
  '': clay.leavesTiny,
  'getting-started': clay.keyTiny,
  paste: clay.clipboardTiny,
  today: clay.scaleTiny,
  limits: clay.coneTiny,
  'how-it-decides': clay.gearsTiny,
  units: clay.toolboxTiny,
};

/** The clay object that opens a page of the docs. */
export const clayOf = (slug: string) => {
  const piece = pieces[slug];
  return piece && { piece, size: '6rem' };
};
