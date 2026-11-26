/** Renderer-only sample points for keyboard overlap picking; no model coordinates or connectivity. */
export interface PickPoint {
  clientX: number;
  clientY: number;
}
/** Bounded samples of actual rendered geometry, followed by bounds for text/images.
 * Consumers must verify the selected identity is present in the actual hit stack.
 * A bounding rectangle alone never establishes a candidate.
 */
export function* selectionPickPoints(group: SVGGraphicsElement): Generator<PickPoint> {
  for (const node of [
    ...group.querySelectorAll<SVGGeometryElement>(
      'path, polyline, polygon, line, rect, circle, ellipse',
    ),
  ].slice(0, 24)) {
    if (typeof node.getTotalLength !== 'function' || typeof node.getPointAtLength !== 'function')
      continue;
    try {
      const length = node.getTotalLength();
      const matrix = node.getScreenCTM();
      if (!matrix || !Number.isFinite(length)) continue;
      for (const fraction of [0.5, 0.25, 0.75, 0, 1]) {
        const point = node.getPointAtLength(length * fraction);
        const clientX = matrix.a * point.x + matrix.c * point.y + matrix.e;
        const clientY = matrix.b * point.x + matrix.d * point.y + matrix.f;
        if (Number.isFinite(clientX) && Number.isFinite(clientY)) yield { clientX, clientY };
      }
    } catch {
      /* Unmounted/unsupported geometry is not an eligible keyboard anchor. */
    }
  }
  const bounds = group.getBoundingClientRect();
  if (bounds.width <= 0 || bounds.height <= 0) return;
  for (const [x, y] of [
    [0.5, 0.5],
    [0.25, 0.5],
    [0.75, 0.5],
    [0.5, 0.25],
    [0.5, 0.75],
    [0.25, 0.25],
    [0.75, 0.25],
    [0.25, 0.75],
    [0.75, 0.75],
  ])
    yield { clientX: bounds.x + bounds.width * x, clientY: bounds.y + bounds.height * y };
}
