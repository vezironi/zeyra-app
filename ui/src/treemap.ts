export type Rect = { x: number; y: number; w: number; h: number };

/** Squarified treemap: alanlar `values` ile orantılı, kutular kareye yakın. Sonuç yüzde cinsinden.
 *  `values` büyükten küçüğe olmalı; `aspect` çizim alanının en/boy oranıdır. */
export function treemap(values: number[], aspect: number): Rect[] {
  const total = values.reduce((s, v) => s + v, 0);
  if (total <= 0) return [];
  const W = 100 * aspect;
  const areas = values.map((v) => (v / total) * W * 100);
  const out: Rect[] = [];
  let x = 0;
  let y = 0;
  let w = W;
  let h = 100;
  const worst = (row: number[], side: number) => {
    const sum = row.reduce((s, v) => s + v, 0);
    return Math.max((side * side * row[0]!) / (sum * sum), (sum * sum) / (side * side * row[row.length - 1]!));
  };
  for (let i = 0; i < areas.length; ) {
    const side = Math.min(w, h);
    const row = [areas[i++]!];
    while (i < areas.length && worst([...row, areas[i]!], side) <= worst(row, side)) row.push(areas[i++]!);
    const depth = row.reduce((s, v) => s + v, 0) / side;
    let at = 0;
    for (const a of row) {
      const length = a / depth;
      const r = w >= h ? { x, y: y + at, w: depth, h: length } : { x: x + at, y, w: length, h: depth };
      out.push({ x: r.x / aspect, y: r.y, w: r.w / aspect, h: r.h });
      at += length;
    }
    if (w >= h) {
      x += depth;
      w -= depth;
    } else {
      y += depth;
      h -= depth;
    }
  }
  return out;
}
