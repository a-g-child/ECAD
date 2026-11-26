/** Direct manipulation of closed, axis-aligned artwork in exact document units. */
import { vertexSelection } from './vertex-selection';
import type { GridCapture } from './grid-pointer';

export type ExactPoint = [string, string];
export const grips = ['nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w'] as const;
export type Grip = (typeof grips)[number];

export function rectangleBounds(points: ExactPoint[]) {
  if (points.length !== 5) return null;
  const [a, b, c, d, end] = points;
  if (a[0] !== end[0] || a[1] !== end[1] || a[0] === c[0] || a[1] === c[1]) return null;
  const corner = (p: ExactPoint, x: string, y: string) => p[0] === x && p[1] === y;
  if (
    !(corner(b, a[0], c[1]) && corner(d, c[0], a[1])) &&
    !(corner(d, a[0], c[1]) && corner(b, c[0], a[1]))
  )
    return null;
  return cornerBounds(a, c);
}

export function cornerBounds(a: ExactPoint, c: ExactPoint) {
  const [x, y] = a.map(BigInt),
    [u, v] = c.map(BigInt);
  return { w: x < u ? x : u, e: x < u ? u : x, n: y < v ? y : v, s: y < v ? v : y };
}

/** Replace each corner with two points set back along its incident edges, in authored order. */
export function chamferRectangle(points: ExactPoint[], setback: bigint): ExactPoint[] {
  if (setback === 0n) return points;
  const bounds = rectangleBounds(points);
  if (
    !bounds ||
    setback < 0n ||
    2n * setback >= bounds.e - bounds.w ||
    2n * setback >= bounds.s - bounds.n
  )
    throw new Error('Chamfer setback must be nonnegative and less than half the shortest side.');

  const corners = points.slice(0, 4);
  const outline: ExactPoint[] = [];
  for (const [i, corner] of corners.entries()) {
    for (const neighbour of [corners[(i + 3) % 4], corners[(i + 1) % 4]]) {
      const inset = (axis: number) => {
        const value = BigInt(corner[axis]);
        const other = BigInt(neighbour[axis]);
        return String(value + (other < value ? -setback : other > value ? setback : 0n));
      };
      outline.push([inset(0), inset(1)]);
    }
  }
  return [...outline, outline[0]];
}

export function resizeRectangle(
  points: ExactPoint[],
  grip: Grip,
  start: ExactPoint,
  end: ExactPoint,
  capture?: GridCapture,
) {
  const bounds = rectangleBounds(points);
  if (!bounds) return points;
  return resizeBounds(points, bounds, grip, start, end, capture);
}

/** Resize the two defining corners of an ellipse without changing their authored order. */
export function resizeEllipse(
  a: ExactPoint,
  b: ExactPoint,
  grip: Grip,
  start: ExactPoint,
  end: ExactPoint,
  capture?: GridCapture,
) {
  const [nextA, nextB] = resizeBounds([a, b], cornerBounds(a, b), grip, start, end, capture);
  return { kind: 'ellipse' as const, a: nextA, b: nextB };
}

function resizeBounds(
  points: ExactPoint[],
  bounds: ReturnType<typeof cornerBounds>,
  grip: Grip,
  start: ExactPoint,
  end: ExactPoint,
  capture?: GridCapture,
) {
  const horizontal = grip.includes('w') ? 'w' : grip.includes('e') ? 'e' : null;
  const vertical = grip.includes('n') ? 'n' : grip.includes('s') ? 's' : null;
  let x = horizontal ? bounds[horizontal] + BigInt(end[0]) - BigInt(start[0]) : 0n;
  let y = vertical ? bounds[vertical] + BigInt(end[1]) - BigInt(start[1]) : 0n;
  [x, y] = snapArtworkPoint(x, y, capture);
  if (
    (horizontal && x === bounds[horizontal === 'w' ? 'e' : 'w']) ||
    (vertical && y === bounds[vertical === 'n' ? 's' : 'n'])
  )
    return points;
  return points.map(([u, v]): ExactPoint => [
    horizontal && BigInt(u) === bounds[horizontal] ? String(x) : u,
    vertical && BigInt(v) === bounds[vertical] ? String(y) : v,
  ]);
}

/** Resolve a handle position against the captured artwork grid. */
export function snapArtworkPoint(x: bigint, y: bigint, capture?: GridCapture): [bigint, bigint] {
  if (capture?.grid.enabled && !capture.suppressed) {
    const step = BigInt(capture.grid.spacing);
    const nearest = (value: bigint) => {
      const remainder = ((value % step) + step) % step;
      return value - remainder + (2n * remainder > step ? step : 0n);
    };
    const u = nearest(x),
      v = nearest(y);
    if ((u - x) ** 2n + (v - y) ** 2n <= BigInt(capture.tolerance_um) ** 2n) {
      return [u, v];
    }
  }
  return [x, y];
}

export function rectangleHandles(svg: SVGSVGElement, points: ExactPoint[], owner: string) {
  const bounds = rectangleBounds(points)!;
  const handles = boundsHandles(svg, bounds, grips);
  points.slice(0, 4).forEach(([x, y], index) => {
    const grip = (BigInt(y) === bounds.n ? 'n' : 's') + (BigInt(x) === bounds.w ? 'w' : 'e');
    const corner = handles.querySelector<SVGElement>(`[data-rectangle-grip="${grip}"]`)!;
    vertexSelection(svg).bind(corner, owner, index);
  });
  return handles;
}

export function ellipseHandles(svg: SVGSVGElement, a: ExactPoint, b: ExactPoint) {
  return boundsHandles(svg, cornerBounds(a, b), ['n', 'e', 's', 'w']);
}

function boundsHandles(
  svg: SVGSVGElement,
  bounds: ReturnType<typeof cornerBounds>,
  visible: readonly Grip[],
) {
  const ns = 'http://www.w3.org/2000/svg';
  const group = document.createElementNS(ns, 'g');
  group.classList.add('rectangle-handles');
  const size = 8 / Math.max(0.000001, Math.abs(svg.getScreenCTM()?.a ?? 1));
  for (const grip of visible) {
    const x = grip.includes('w')
      ? Number(bounds.w)
      : grip.includes('e')
        ? Number(bounds.e)
        : (Number(bounds.w) + Number(bounds.e)) / 2;
    const y = grip.includes('n')
      ? Number(bounds.n)
      : grip.includes('s')
        ? Number(bounds.s)
        : (Number(bounds.n) + Number(bounds.s)) / 2;
    const h = document.createElementNS(ns, 'rect');
    h.dataset.rectangleGrip = grip;
    h.style.cursor = grip + '-resize';
    h.setAttribute('x', String(x / 1000 - size / 2));
    h.setAttribute('y', String(y / 1000 - size / 2));
    h.setAttribute('width', String(size));
    h.setAttribute('height', String(size));
    const tooltip = document.createElementNS(ns, 'title');
    tooltip.textContent =
      grip.length === 2
        ? 'Drag to resize width and height'
        : grip === 'n' || grip === 's'
          ? 'Drag to resize height'
          : 'Drag to resize width';
    h.append(tooltip);
    group.append(h);
  }
  return group;
}
