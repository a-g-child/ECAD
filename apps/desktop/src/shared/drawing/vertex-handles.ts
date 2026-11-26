/** Canvas-scale vertex grips. Closed paths expose one grip at their shared start/end. */
export function vertexHandles(svg: SVGSVGElement, points: [number, number][]) {
  const radius = 5 / Math.max(0.000001, Math.abs(svg.getScreenCTM()?.a ?? 1));
  const closed = points.length > 1 && points[0].every((v, i) => v === points.at(-1)![i]);
  return (closed ? points.slice(0, -1) : points).map(([x, y]) => {
    const handle = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
    handle.setAttribute('cx', String(x));
    handle.setAttribute('cy', String(y));
    handle.setAttribute('r', String(radius));
    return handle;
  });
}
