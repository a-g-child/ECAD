/** Transient Alt-click span selection; source indices and geometry stay bound to one revision. */
import type { SceneRow, Target } from '../../bridge/types';
import { keyOf } from '../../bridge/types';
import { pickRouteSection, type RouteSection } from './route-section-selection';
export class RouteSegmentGroupSelection {
  sections: RouteSection[] = [];
  previewing = false;
  get context(): Record<string, number[]> {
    const result: Record<string, number[]> = {};
    for (const span of this.sections.filter((s) => s.route.startsWith('route:')))
      (result[span.route.slice('route:'.length)] ??= []).push(span.index);
    return result;
  }
  get cableContext(): Record<string, number[]> {
    const result: Record<string, number[]> = {};
    for (const span of this.sections.filter((s) => s.route.startsWith('cable:')))
      (result[span.route.slice('cable:'.length)] ??= []).push(span.index);
    return result;
  }
  toggle(row: SceneRow, point: [number, number], tolerance: number) {
    const section = pickRouteSection(row, point, tolerance);
    if (!section || row.route_mode !== 'orthogonal') return null;
    const exists = this.sections.some(
      (s) => s.route === section.route && s.index === section.index,
    );
    return exists
      ? this.sections.filter((s) => s.route !== section.route || s.index !== section.index)
      : [...this.sections, section];
  }
  reconcile(rows: SceneRow[], targets: Target[], retain: boolean) {
    if (!this.sections.length) return;
    const owners = new Set(this.sections.map((s) => s.route));
    if (
      !retain ||
      owners.size !== targets.length ||
      targets.some((t) => !owners.has(keyOf(t))) ||
      (!this.previewing &&
        this.sections.some((s) => {
          const row = rows.find((r) => keyOf(r.target) === s.route);
          return (
            row?.points.length !== s.segmentCount + 1 ||
            JSON.stringify(row?.points.slice(s.index, s.index + 2)) !== JSON.stringify(s.points)
          );
        }))
    )
      this.sections = [];
  }
  paint(svg: SVGSVGElement) {
    svg.querySelector('.route-multi-section-overlay')?.remove();
    if (!this.sections.length || this.previewing) return;
    const overlay = document.createElementNS(svg.namespaceURI!, 'g');
    overlay.setAttribute('class', 'route-section-overlay route-multi-section-overlay');
    for (const section of this.sections) {
      const marker = document.createElementNS('http://www.w3.org/2000/svg', 'polyline');
      marker.setAttribute('points', section.points.map((p) => p.join(',')).join(' '));
      marker.setAttribute('class', 'route-section-selected');
      marker.setAttribute(
        'aria-label',
        `Selected ${section.route.startsWith('cable:') ? 'cable' : 'wire'} segment ${section.index + 1}`,
      );
      marker.dataset.routeSegment = String(section.index);
      marker.dataset.segmentRoute = section.route;
      overlay.append(marker);
      for (const parent of svg.querySelectorAll<SVGElement>('g[data-object]'))
        if (parent.dataset.object === section.route) parent.classList.add('route-section-parent');
    }
    svg.append(overlay);
  }
}
