import { linePattern } from './line-pattern';
import type { SceneRow } from '../../bridge/types';

/** Render an analytic sheet ellipse from its two opposite bounding corners. */
export function sheetEllipse(row: SceneRow) {
  const [[x, y], [u, v]] = row.points;
  const ink = document.createElementNS('http://www.w3.org/2000/svg', 'ellipse');
  for (const [key, value] of Object.entries({
    cx: (x + u) / 2,
    cy: (y + v) / 2,
    rx: Math.abs(x - u) / 2,
    ry: Math.abs(y - v) / 2,
    fill: 'none',
    stroke: row.colour,
    'stroke-width': row.width,
    ...linePattern(row.line_pattern, row.width),
  }))
    ink.setAttribute(key, String(value));
  return ink;
}
