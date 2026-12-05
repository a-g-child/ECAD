/** Transient display-space section picking. Exact edits still use captured core route indices. */
import type { SceneRow, Snapshot } from '../../bridge/types';
import { keyOf } from '../../bridge/types';
export interface RouteSection {
  route: string;
  index: number;
  segmentCount: number;
  points: [number, number][];
  closest: [number, number];
}
/** Nearest finite segment within the display tolerance; elbow ties retain source order. */
export function pickRouteSection(
  row: SceneRow,
  point: [number, number],
  tolerance: number,
): RouteSection | null {
  if (
    (row.target.kind !== 'route' && !(row.target.kind === 'cable' && row.cable_symbols)) ||
    !point.every(Number.isFinite) ||
    !Number.isFinite(tolerance) ||
    tolerance < 0
  )
    return null;
  let nearest = tolerance * tolerance;
  let found: RouteSection | null = null;
  for (let index = 0; index + 1 < row.points.length; index++) {
    const a = row.points[index],
      b = row.points[index + 1];
    const dx = b[0] - a[0],
      dy = b[1] - a[1];
    const length = dx * dx + dy * dy;
    if (!length || !Number.isFinite(length)) continue;
    const t = Math.max(0, Math.min(1, ((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / length));
    const closest: [number, number] = [a[0] + t * dx, a[1] + t * dy];
    const distance = (point[0] - closest[0]) ** 2 + (point[1] - closest[1]) ** 2;
    if (distance <= nearest && (!found || distance < nearest)) {
      nearest = distance;
      found = {
        route: keyOf(row.target),
        index,
        segmentCount: row.points.length - 1,
        points: [a, b],
        closest,
      };
    }
  }
  return found;
}
/** Each surviving side of the gap exposes one end on this sheet. */
export function cutEndPositions(section: RouteSection) {
  return section.points.filter((_, end) =>
    end === 0 ? section.index > 0 : section.index < section.segmentCount - 1,
  );
}
export function sectionStatus(
  section: RouteSection,
  row?: Pick<
    SceneRow,
    | 'route_terminals'
    | 'route_junctions'
    | 'route_cable'
    | 'route_conductor'
    | 'route_wire_number'
    | 'route_core_mark'
    | 'view'
  > | null,
  snapshot?: Snapshot | null,
) {
  const count = cutEndPositions(section).length;
  const effect =
    count === 0
      ? 'Cut removes drawn path'
      : `Cut exposes ${count} free ${count === 1 ? 'end' : 'ends'}`;
  const touchesEnd = (end: number) =>
    end === 0 ? section.index === 0 : section.index === section.segmentCount - 1;
  const detached = row?.route_terminals?.filter((name, end) => name && touchesEnd(end));
  const detail = detached?.length ? ` · Detaches wire from ${detached.join(' and ')}` : '';
  let crossView = '';
  if (snapshot && row?.route_conductor) {
    const affected = new Set<string>();
    for (const other of snapshot.scene) {
      if (other.route_conductor === row.route_conductor && other.view !== row.view)
        affected.add(other.view);
    }
    const names = snapshot.views.filter((v) => affected.has(v.id)).map((v) => v.name);
    if (names.length) crossView = ` · Removes the entire wire path from ${names.join(', ')}`;
  }
  let status = `Wire segment ${section.index + 1} selected${crossView} · ${effect}${detail}`;
  const junctions = new Map<string, { name: string; remaining: number }>();
  row?.route_junctions?.forEach((junction, end) => {
    const name = row.route_terminals?.[end];
    if (!junction || !name || !touchesEnd(end)) return;
    const remaining = junctions.get(junction.terminal)?.remaining ?? junction.attached_ends;
    junctions.set(junction.terminal, { name, remaining: remaining - 1 });
  });
  for (const { name, remaining } of junctions.values()) {
    status += ` · ${name} will have ${remaining} connected wire ${remaining === 1 ? 'end' : 'ends'}`;
  }
  const cable = row?.route_cable;
  const markings = [
    row?.route_wire_number && `wire number ${row.route_wire_number}`,
    row?.route_core_mark && `core mark ${row.route_core_mark}`,
  ]
    .filter(Boolean)
    .join(' and ');
  if (markings) {
    const action = count === 2 ? 'Only A-side keeps' : count || cable ? 'Retains' : 'Removes';
    status += ` · ${action} ${markings}`;
  }
  if (!cable) return status;
  if (!count) return `${status} · Core stays in ${cable} as an unplaced spare`;
  if (count === 1) return `${status} · Core stays in ${cable}`;
  const endB = row?.route_terminals?.[1];
  return `${status} · A-side stays in ${cable} · B-side${endB ? ` (${endB})` : ''} becomes a standalone wire`;
}
/** Paint a single section over the original path, with no new pointer or topology targets. */
export function paintRouteSection(svg: SVGSVGElement, section: RouteSection | null) {
  svg.querySelector('.route-section-overlay')?.remove();
  for (const group of svg.querySelectorAll<SVGElement>('[data-object]')) {
    group.classList.toggle('route-section-parent', group.dataset.object === section?.route);
  }
  if (!section) return;
  const marker = document.createElementNS('http://www.w3.org/2000/svg', 'polyline');
  marker.setAttribute('points', section.points.map((p) => p.join(',')).join(' '));
  marker.setAttribute('class', 'route-section-selected');
  marker.setAttribute('role', 'img');
  marker.setAttribute('aria-label', `Selected wire segment ${section.index + 1}`);
  marker.dataset.routeSegment = String(section.index);
  const overlay = document.createElementNS(svg.namespaceURI!, 'g');
  overlay.setAttribute('class', 'route-section-overlay');
  overlay.append(marker);
  const scale = svg.getScreenCTM()?.a;
  if (scale && Number.isFinite(scale)) {
    const ends = cutEndPositions(section);
    for (const [index, [x, y]] of ends.entries()) {
      const ring = document.createElementNS(svg.namespaceURI!, 'circle');
      ring.setAttribute('class', 'route-cut-end');
      ring.setAttribute('cx', String(x));
      ring.setAttribute('cy', String(y));
      ring.setAttribute('r', String(6 / Math.abs(scale)));
      ring.setAttribute('aria-hidden', 'true');
      overlay.append(ring);
      if (ends.length === 2) {
        const [otherX, otherY] = ends[1 - index];
        const horizontal = Math.abs(x - otherX) >= Math.abs(y - otherY);
        const label = document.createElementNS('http://www.w3.org/2000/svg', 'text');
        label.setAttribute('class', 'route-cut-side');
        label.setAttribute('x', String(x));
        label.setAttribute('y', String(y));
        label.setAttribute('font-size', String(12 / Math.abs(scale)));
        label.setAttribute('text-anchor', horizontal ? (x < otherX ? 'end' : 'start') : 'middle');
        label.setAttribute('dx', horizontal ? `${Math.sign(x - otherX)}em` : '0');
        label.setAttribute('dy', horizontal ? '-0.55em' : y < otherY ? '-1em' : '1.8em');
        label.textContent = index === 0 ? 'A-side' : 'B-side';
        overlay.append(label);
      }
    }
  }
  svg.append(overlay);
}
