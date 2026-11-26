/** Screen-sized drafting glyphs centred on the accepted document coordinate. */
const ring = 'M -5 0 A 5 5 0 1 0 5 0 A 5 5 0 1 0 -5 0';
const shapes = new Map([
  ['Terminal', ring + ' M -7 0 H 7 M 0 -7 V 7'],
  ['Endpoint', 'M -5 -5 H 5 V 5 H -5 Z'],
  ['Midpoint', 'M 0 -6 L 6 5 H -6 Z'],
  ['Centre', ring + ' M -1 0 H 1'],
  ['Quadrant', 'M 0 -6 L 6 0 L 0 6 L -6 0 Z'],
  ['Intersection', 'M -5 -5 L 5 5 M 5 -5 L -5 5'],
  ['Perpendicular', 'M -6 5 H 6 M 0 5 V -6 M 0 0 H 5 V 5'],
  ['Tangent', ring + ' M -7 -5 H 7'],
  ['Nearest', 'M -5 -5 H 5 L -5 5 H 5 Z'],
  ['Grid', 'M -4 0 H 4 M 0 -4 V 4'],
]);

export function positionSnapMarker(
  marker: SVGPathElement,
  matrix: DOMMatrix | null,
  x: number,
  y: number,
  kind?: string,
) {
  const scale = matrix ? Math.hypot(matrix.a, matrix.b) : 0;
  if (!scale || !Number.isFinite(scale)) return false;
  marker.dataset.snapKind = kind ?? 'Point';
  marker.setAttribute('d', shapes.get(kind ?? '') ?? ring);
  marker.setAttribute('transform', `translate(${x} ${y}) scale(${1 / scale})`);
  marker.setAttribute('aria-hidden', 'true');
  return true;
}
