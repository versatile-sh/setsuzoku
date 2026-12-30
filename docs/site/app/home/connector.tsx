import { Clay, vars } from '@/kit';
import plug from './clay/plug.webp';
import socket from './clay/socket.webp';

const PLUG = { src: plug, width: 268, height: 464 };
const SOCKET = { src: socket, width: 200, height: 464 };
const CABLE = [
  [409, 306],
  [409, 332],
  [406, 358],
  [397, 383],
  [377, 405],
  [353, 423],
  [331, 438],
  [309, 424],
  [288, 406],
  [275, 386],
  [271, 362],
  [274, 336],
  [277, 312],
];

/** The plug of a tool and the socket of the agent. Once the plug is in, a pulse runs along the cable from the agent to the tool. */
export function Connector({ first = false, onMoved }: { first?: boolean; onMoved?: () => void }) {
  return (
    <span className="sz-pair" aria-hidden="true">
      <Clay className="sz-socket" piece={SOCKET} first={first} lies />
      <span className="sz-mouth">
        <span className="sz-plug" onTransitionEnd={onMoved}>
          <Clay piece={PLUG} first={first} lies />
        </span>
      </span>
      <span className="sz-pulse">
        {CABLE.map(([x, y], index) => (
          <span key={index} className="k-bead" style={vars({ '--x': x!, '--y': y!, '--i': index })} />
        ))}
      </span>
    </span>
  );
}
