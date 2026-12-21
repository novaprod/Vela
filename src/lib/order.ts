// The order of the games on Home: the ones the player placed stay where they were put,
// the others keep their own order (most recent first) in the places left.

/** Puts each game with a place (from 1) there, the rest fill the gaps in their order. */
export function arrange<T>(list: T[], place: (item: T) => number): T[] {
  const placed = list.filter((g) => place(g) > 0).sort((a, b) => place(a) - place(b));
  const out = list.filter((g) => !(place(g) > 0));
  for (const g of placed) out.splice(Math.min(place(g) - 1, out.length), 0, g);
  return out;
}

/** Moves the item at `from` to `to`. */
export function shift<T>(list: T[], from: number, to: number): T[] {
  const out = [...list];
  const [item] = out.splice(from, 1);
  out.splice(to, 0, item);
  return out;
}

// Checked when the page starts in development, so a mistake shows up at once.
if (import.meta.env.DEV) {
  const at = (s: string) => (s.match(/\d/) ? Number(s.slice(1)) : 0);
  const check = (got: string[], want: string) => console.assert(got.join() === want, 'order', got.join(), want);
  check(arrange(['a', 'b', 'c', 'd'], () => 0), 'a,b,c,d');
  check(arrange(['a', 'b', 'x3', 'c'], at), 'a,b,x3,c');
  check(arrange(['x1', 'a', 'b'], at), 'x1,a,b');
  check(arrange(['a', 'b', 'x1'], at), 'x1,a,b');
  check(arrange(['a', 'x9'], at), 'a,x9');
  check(arrange(['a', 'y2', 'x1', 'b'], at), 'x1,y2,a,b');
  check(shift(['a', 'b', 'c'], 0, 2), 'b,c,a');
}
