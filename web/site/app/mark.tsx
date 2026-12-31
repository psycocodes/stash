// the stash arrow drawn as squares: column, row
export const ARROW = [[2, 0], [2, 1], [2, 2], [0, 3], [2, 3], [4, 3], [1, 4], [2, 4], [3, 4], [2, 5]];
export const Mark = () => (
  <span data-mark="">
    <svg viewBox="0 0 22 26" aria-hidden="true">
      {ARROW.map(([x, y]) => (
        <rect key={`${x}-${y}`} x={1 + x * 4} y={1 + y * 4} width="3.4" height="3.4" fill="currentColor" />
      ))}
    </svg>
  </span>
);
