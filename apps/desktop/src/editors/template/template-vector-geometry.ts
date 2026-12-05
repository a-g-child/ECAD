import { rectangleCorners } from '../../shared/controls/rectangle-corners';
/** Adapt retained template bounds and local vertices to the shared paper-space geometry tools. */
import type { TemplateGraphic } from '../../bridge/types';
import { ellipseGeometry, pathGeometry } from '../../shared/controls/path-geometry';
import {
  cornerBounds,
  rectangleBounds,
  rectangleHandles,
  ellipseHandles,
  resizeEllipse,
  resizeRectangle,
  snapArtworkPoint,
  type ExactPoint,
  type Grip,
} from '../../shared/drawing/rectangle';
import { vertexSelection } from '../../shared/drawing/vertex-selection';
import { vertexHandles } from '../../shared/drawing/vertex-handles';
import type { EditorPointer } from '../../shared/drawing/grid-pointer';

function vectorPoints(graphic: TemplateGraphic): ExactPoint[] {
  const [x, y, w, h] = graphic.bounds.map(BigInt);
  const pt = (a: bigint, b: bigint): ExactPoint => [String(a), String(b)];
  if (graphic.kind === 'polyline')
    return graphic.points.map(([a, b]) => pt(x + BigInt(a), y + BigInt(b)));
  if (graphic.kind === 'ellipse') return [pt(x, y), pt(x + w, y + h)];
  if (graphic.kind === 'rectangle')
    return [pt(x, y), pt(x + w, y), pt(x + w, y + h), pt(x, y + h), pt(x, y)];
  return [];
}

export function templateGeometryEditor(graphic: TemplateGraphic, svg: SVGSVGElement) {
  const original = vectorPoints(graphic);
  if (!original.length) return null;
  const selection = vertexSelection(svg).inspect(graphic.id);
  const editor =
    graphic.kind === 'ellipse'
      ? ellipseGeometry(original[0], original[1])
      : pathGeometry(original, selection);
  const corners =
    graphic.kind === 'rectangle' ? rectangleCorners(original, graphic.corner_radii) : null;
  const root = document.createElement('div');
  root.append(editor.root);
  if (corners) root.append(corners.root);
  return {
    root,
    read(): TemplateGraphic {
      const points = editor.read();
      const radii = corners?.read(points);
      if (
        JSON.stringify(radii) === JSON.stringify(graphic.corner_radii) &&
        points.length === original.length &&
        points.every(([x, y], i) => x === original[i][0] && y === original[i][1])
      )
        return graphic;
      if (
        points.length < 2 ||
        points.some((pair) => pair.some((value) => !/^[+-]?\d+$/.test(value)))
      )
        throw new Error('Enter a valid coordinate for each vertex.');
      const rect = graphic.kind === 'rectangle' ? rectangleBounds(points) : null;
      const bounds = rect ?? cornerBounds(points[0], points[1]);
      for (const [a, b] of points) {
        const x = BigInt(a),
          y = BigInt(b);
        if (x < bounds.w) bounds.w = x;
        if (x > bounds.e) bounds.e = x;
        if (y < bounds.n) bounds.n = y;
        if (y > bounds.s) bounds.s = y;
      }
      const kind = graphic.kind === 'ellipse' ? 'ellipse' : rect ? 'rectangle' : 'polyline';
      const updatedBounds = [bounds.w, bounds.n, bounds.e - bounds.w, bounds.s - bounds.n].map(
        String,
      );
      // Template rectangles store corners clockwise from the upper left, even after reversing vertices.
      const canonicalRadii =
        radii &&
        (vectorPoints({ ...graphic, bounds: updatedBounds })
          .slice(0, 4)
          .map(
            ([x, y]) => radii[points.findIndex(([px, py]) => x === px && y === py)],
          ) as TemplateGraphic['corner_radii']);
      return {
        ...graphic,
        corner_radii: canonicalRadii,
        kind,
        bounds: updatedBounds,
        points:
          kind === 'polyline'
            ? points.map(([x, y]) => [String(BigInt(x) - bounds.w), String(BigInt(y) - bounds.n)])
            : [],
      };
    },
  };
}

export function templateGrips(svg: SVGSVGElement, graphic: TemplateGraphic) {
  const points = vectorPoints(graphic);
  if (!points.length) return null;
  if (graphic.kind === 'ellipse') return ellipseHandles(svg, points[0], points[1]);
  if (rectangleBounds(points)) return rectangleHandles(svg, points, graphic.id);
  const group = document.createElementNS(svg.namespaceURI!, 'g');
  group.classList.add('artwork-vertex-handles');
  vertexHandles(
    svg,
    points.map(([x, y]) => [Number(x) / 1000, Number(y) / 1000]),
  ).forEach((handle, i) => {
    vertexSelection(svg).bind(handle, graphic.id, i);
    group.append(handle);
  });
  return group;
}

export function reshapeTemplate(
  graphic: TemplateGraphic,
  grip: Grip | number,
  a: EditorPointer,
  b: EditorPointer,
) {
  const points = vectorPoints(graphic);
  const start: ExactPoint = [String(a.x), String(a.y)],
    end: ExactPoint = [String(b.x), String(b.y)];
  if (typeof grip === 'number') {
    const p = points[grip];
    const closed = points.length > 2 && points[0].every((v, i) => v === points.at(-1)![i]);
    const [x, y] = snapArtworkPoint(
      BigInt(p[0]) + BigInt(b.x - a.x),
      BigInt(p[1]) + BigInt(b.y - a.y),
      b.grid,
    );
    points[grip] = [String(x), String(y)];
    if (grip === 0 && closed) points[points.length - 1] = points[0];
    return points;
  }
  if (graphic.kind === 'ellipse') {
    const shape = resizeEllipse(points[0], points[1], grip, start, end, b.grid);
    return [shape.a, shape.b];
  }
  const outline = resizeRectangle(points, grip, start, end, b.grid);
  return graphic.kind === 'rectangle' ? [outline[0], outline[2]] : outline;
}
