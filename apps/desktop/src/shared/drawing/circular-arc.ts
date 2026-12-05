/** SVG circular arc through start, radius grip and end, in directed drawing order. */
export function arcOutline(points: [number, number][]) {
  const [a, b, c] = points;
  const bx = b[0] - a[0],
    by = b[1] - a[1],
    cx = c[0] - a[0],
    cy = c[1] - a[1];
  const cross = bx * cy - by * cx;
  // A collinear drag is a transient invalid proposal; the document rejects its commit.
  if (!cross) return `M ${a} L ${c}`;
  const radius =
    (Math.hypot(bx, by) * Math.hypot(cx, cy) * Math.hypot(cx - bx, cy - by)) /
    (2 * Math.abs(cross));
  const large = bx * (cx - bx) + by * (cy - by) < 0;
  return `M ${a} A ${radius} ${radius} 0 ${Number(large)} ${Number(cross > 0)} ${c}`;
}

/** Check the drawn arc against a stroke-expanded crossing box. The chord separates its two possible sweeps. */
export function arcTouches(
  points: [number, number][],
  rect: [number, number, number, number],
  width: number,
) {
  const [a, b, c] = points;
  const bx = b[0] - a[0],
    by = b[1] - a[1],
    ex = c[0] - a[0],
    ey = c[1] - a[1];
  const cross = bx * ey - by * ex;
  if (!cross) return false;
  const m = bx * bx + by * by,
    n = ex * ex + ey * ey;
  const cx = (m * ey - n * by) / (2 * cross),
    cy = (bx * n - ex * m) / (2 * cross);
  const r2 = cx * cx + cy * cy;
  const left = rect[0] - width - a[0],
    right = rect[2] + width - a[0],
    top = rect[1] - width - a[1],
    bottom = rect[3] + width - a[1];
  const inside = (x: number, y: number) => left <= x && x <= right && top <= y && y <= bottom;
  if (inside(0, 0) || inside(ex, ey)) return true;
  const onSweep = (x: number, y: number) => (ey * x - ex * y) * cross >= 0;
  for (const x of [left, right]) {
    const h = Math.sqrt(r2 - (x - cx) ** 2);
    for (const y of [cy - h, cy + h]) if (y >= top && y <= bottom && onSweep(x, y)) return true;
  }
  for (const y of [top, bottom]) {
    const h = Math.sqrt(r2 - (y - cy) ** 2);
    for (const x of [cx - h, cx + h]) if (x >= left && x <= right && onSweep(x, y)) return true;
  }
  return false;
}
