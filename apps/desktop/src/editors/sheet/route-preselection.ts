/** Show the selectable wire span or handle beneath the pointer. */
import type { SceneRow } from '../../bridge/types';
import type { PointerPosition } from '../../canvas-input';
import { createTargetHint, showTargetHint } from '../../shared/tools/canvas-target-hint';
import { pickRouteSection } from './route-section-selection';

export class RoutePreselection {
  private hint: HTMLElement;
  private handle: SVGElement | null = null;
  private extent = document.createElementNS('http://www.w3.org/2000/svg', 'polyline');

  constructor(private svg: SVGSVGElement) {
    this.hint = createTargetHint(svg, 'wire-selection-hint');
    this.extent.classList.add('route-preselection');
    this.extent.setAttribute('aria-hidden', 'true');
    for (const event of ['pointerdown', 'pointerleave', 'wheel', 'contextmenu'])
      svg.addEventListener(event, () => this.clear(), true);
    window.addEventListener('blur', () => this.clear());
    window.addEventListener('keydown', () => this.clear(), true);
  }
  clear() {
    this.handle?.classList.remove('wire-handle-preselection');
    this.handle = null;
    this.extent.remove();
    this.hint.hidden = true;
  }
  showHandle(event: PointerEvent, handle: SVGElement) {
    const label = handle.getAttribute('aria-label');
    if (!label) return this.clear();
    if (this.handle !== handle) {
      this.clear();
      this.handle = handle;
      handle.classList.add('wire-handle-preselection');
    }
    showTargetHint(this.svg, this.hint, label, { x: event.clientX, y: event.clientY }, 14);
  }
  show(
    event: PointerEvent,
    row: SceneRow,
    point: PointerPosition,
    isolate: boolean,
    selected: number | null,
  ) {
    this.handle?.classList.remove('wire-handle-preselection');
    this.handle = null;
    const section = isolate
      ? pickRouteSection(
          row,
          [Number(point.x) / 1000, Number(point.y) / 1000],
          point.tolerance / 1000,
        )
      : null;
    if (isolate && (!section || section.index === selected)) {
      this.clear();
      return;
    }
    this.extent.setAttribute(
      'points',
      (section?.points ?? row.points).map((p) => p.join(',')).join(' '),
    );
    if (!this.extent.isConnected) this.svg.append(this.extent);
    showTargetHint(
      this.svg,
      this.hint,
      section
        ? `${row.target.kind === 'cable' ? 'Drag cable' : 'Select wire'} segment ${section.index + 1}`
        : `Select whole ${row.target.kind === 'cable' ? 'cable' : 'wire'}`,
      { x: event.clientX, y: event.clientY },
      14,
    );
  }
}
