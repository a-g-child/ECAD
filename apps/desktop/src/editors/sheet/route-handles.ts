/** Interior-only route handles. Their indices address the captured source path, never electrical ends. */
import type { SceneRow } from '../../bridge/types';
import { keyOf } from '../../bridge/types';
export function renderRouteHandles(
  svg: SVGSVGElement,
  rows: SceneRow[],
  selected: Set<string>,
  width: number,
) {
  svg.querySelector('.route-handles')?.remove();
  if (selected.size !== 1) return;
  const row = rows.find(
    (r) =>
      selected.has(keyOf(r.target)) &&
      (r.target.kind === 'route' || (r.target.kind === 'cable' && !!r.cable_symbols)) &&
      r.route_mode === 'orthogonal',
  );
  if (!row) return;
  const ns = 'http://www.w3.org/2000/svg';
  const group = document.createElementNS(ns, 'g');
  group.classList.add('route-handles');
  group.dataset.object = keyOf(row.target);
  const radius = (width * 5) / Math.max(1, svg.getBoundingClientRect().width);
  row.points.slice(1, -1).forEach(([x, y], offset) => {
    const handle = document.createElementNS(ns, 'circle');
    handle.setAttribute('cx', String(x));
    handle.setAttribute('cy', String(y));
    handle.setAttribute('r', String(radius));
    handle.setAttribute('class', 'route-vertex-handle');
    handle.dataset.routeVertex = String(offset + 1);
    handle.setAttribute('aria-label', `Drag to move bend ${offset + 1}`);
    group.append(handle);
  });
  svg.append(group);
}

/** Free endpoints are hover targets even before the path is selected. They are not junctions. */
export function renderFreeWireEnds(svg: SVGSVGElement, rows: SceneRow[], width: number) {
  svg.querySelector('.route-free-ends')?.remove();
  const ns = 'http://www.w3.org/2000/svg';
  const overlay = document.createElementNS(ns, 'g');
  overlay.classList.add('route-free-ends');
  const radius = (width * 6) / Math.max(1, svg.getBoundingClientRect().width);
  for (const row of rows) {
    if (row.target.kind !== 'route') continue;
    row.route_free_ends?.forEach((free, index) => {
      if (!free) return;
      const group = document.createElementNS(ns, 'g');
      group.dataset.object = keyOf(row.target);
      const handle = document.createElementNS(ns, 'circle');
      const point = index === 0 ? row.points[0] : row.points.at(-1)!;
      handle.setAttribute('cx', String(point[0]));
      handle.setAttribute('cy', String(point[1]));
      handle.setAttribute('r', String(radius));
      handle.setAttribute('class', 'route-free-end');
      handle.dataset.routeEnd = index === 0 ? 'A' : 'B';
      handle.setAttribute(
        'aria-label',
        `Free end ${handle.dataset.routeEnd} · drag to continue wiring`,
      );
      group.append(handle);
      overlay.append(group);
    });
  }
  svg.append(overlay);
}
