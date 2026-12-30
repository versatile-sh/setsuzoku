const PACE = 6800;

/** A `ref` for a scene that goes on by itself: `next` runs at a calm pace while the scene is on screen. It waits while somebody points at it or has the focus in it, and it ends when somebody chooses. */
export const tour = (next: () => void) => (node: HTMLElement | null) => {
  if (!node || matchMedia('(prefers-reduced-motion: reduce)').matches) return undefined;
  const over = new AbortController();
  let timer: ReturnType<typeof setInterval> | undefined;
  let seen = false;
  const turn = () => {
    clearInterval(timer);
    timer = seen && !over.signal.aborted && !node.matches(':hover, :focus-within') ? setInterval(next, PACE) : undefined;
  };
  const observer = new IntersectionObserver(
    ([entry]) => {
      seen = !!entry?.isIntersecting;
      turn();
    },
    { threshold: 0.6 },
  );
  const end = () => {
    over.abort();
    observer.disconnect();
    turn();
  };
  for (const kind of ['pointerenter', 'pointerleave', 'focusin', 'focusout']) node.addEventListener(kind, () => requestAnimationFrame(turn), { signal: over.signal });
  node.addEventListener('change', end, { signal: over.signal });
  observer.observe(node);
  return end;
};
