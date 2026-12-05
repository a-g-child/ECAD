/** Exact authored corner order is retained through mirroring and resizing. SVG uses display units. */
export type CornerRadii = [string, string, string, string];
export function roundedOutline(points: [number, number][], radii?: CornerRadii): string | null {
  if (points.length !== 5 || !radii?.some((r) => Number(r) > 0)) return null;
  const segments = points.slice(0, 4).map(([x, y], i) => {
    const previous = points[(i + 3) % 4],
      next = points[(i + 1) % 4];
    const ax = Math.sign(previous[0] - x),
      ay = Math.sign(previous[1] - y);
    const bx = Math.sign(next[0] - x),
      by = Math.sign(next[1] - y);
    const r = Number(radii[i]) / 1000;
    const start = [x + ax * r, y + ay * r];
    const end = [x + bx * r, y + by * r];
    const sweep = bx * ay - by * ax > 0 ? 1 : 0;
    return { start, arc: r ? ` A ${r} ${r} 0 0 ${sweep} ${end.join(' ')}` : '' };
  });
  return (
    segments.map(({ start, arc }, i) => (i ? 'L ' : 'M ') + start.join(' ') + arc).join(' ') + ' Z'
  );
}
