/** Canvas gestures own transient navigation/selection; all movement delegates to the move tool. */
import type { SceneRow, Target } from './bridge/types';
import { wheelCamera } from './shared/drawing/canvas-navigation';
import { pickRouteSection } from './editors/sheet/route-section-selection';
import { keyOf } from './bridge/types';
import { paintMarquee, marqueeTargets, type Point } from './marquee';
export interface PointerPosition {
  freeLabel?: string;
  suppressed?: boolean;
  artworkVertex?: number;
  rectangleGrip?: import('./shared/drawing/rectangle').Grip;
  routeReference?: string;
  routeVertex?: number;
  routeEnd?: 'A' | 'B';
  x: string;
  y: string;
  tolerance: number;
}
export interface DragPlacement {
  point: (point: PointerPosition) => void;
  finish: (point: PointerPosition) => Promise<void>;
  cancel: () => void;
}
interface InputHost {
  svg: SVGSVGElement;
  canvas: HTMLElement;
  rows: () => SceneRow[];
  selected: () => Set<string>;
  box: () => number[];
  setBox: (box: number[]) => void;
  choose: (target: Target | null, add: boolean) => void;
  selectSection: (target: Target, position: PointerPosition, add?: boolean) => void;
  selectMany: (targets: Target[], add: boolean) => void;
  startMove: (target: Target, position: PointerPosition) => Promise<DragPlacement | null>;
  movement: () => {
    point: (x: string, y: string, tolerance: number) => void;
    commit: () => void;
  } | null;
}
interface Gesture {
  id: number;
  kind: 'pan' | 'marquee' | 'object';
  x: number;
  y: number;
  from: Point;
  box: number[];
  add: boolean;
  moved: boolean;
  target?: Target;
  placement?: Promise<DragPlacement | null>;
  cancelled: boolean;
  artworkVertex?: number;
  rectangleGrip?: import('./shared/drawing/rectangle').Grip;
  routeVertex?: number;
  routeEnd?: 'A' | 'B';
  sectionClick: boolean;
  altSection: boolean;
}
export class CanvasInput {
  private gesture: Gesture | null = null;
  get active() {
    return this.gesture !== null;
  }
  private overlay: SVGRectElement | null = null;
  private lastClient: Point | null = null;
  constructor(private host: InputHost) {
    host.svg.addEventListener('pointerdown', (e) => this.down(e));
    host.svg.addEventListener('pointermove', (e) => this.move(e));
    host.svg.addEventListener('pointerup', (e) => this.up(e));
    host.svg.addEventListener('pointercancel', () => this.cancel());
    host.svg.addEventListener('lostpointercapture', () => this.cancel());
    host.svg.addEventListener('wheel', (e) => this.wheel(e), { passive: false });
    window.addEventListener('blur', () => this.cancel());
  }
  private world(x: number, y: number): Point {
    const matrix = this.host.svg.getScreenCTM();
    const p = matrix ? new DOMPoint(x, y).matrixTransform(matrix.inverse()) : new DOMPoint();
    return [p.x, p.y];
  }
  position(x: number, y: number, suppressed = false): PointerPosition | null {
    const p = this.world(x, y).map((v) => Math.round(v * 1000));
    if (!p.every(Number.isSafeInteger)) return null;
    return {
      suppressed,
      x: String(p[0]),
      y: String(p[1]),
      tolerance: Math.min(
        4294967295,
        Math.round(
          (this.host.box()[2] * 10000) / Math.max(1, this.host.svg.getBoundingClientRect().width),
        ),
      ),
    };
  }
  /** Keep a deliberately selected route when a second wire covers the same stroke. */
  routeStrokeTarget(hit: SceneRow, point: PointerPosition): SceneRow {
    const selection = this.host.selected();
    if (hit.target.kind !== 'route' || selection.size !== 1 || selection.has(keyOf(hit.target)))
      return hit;
    const selected = this.host.rows().find((row) => selection.has(keyOf(row.target)));
    if (!selected || selected.target.kind !== 'route') return hit;
    const position: Point = [Number(point.x) / 1000, Number(point.y) / 1000];
    const first = pickRouteSection(hit, position, point.tolerance / 1000);
    const second = pickRouteSection(selected, position, point.tolerance / 1000);
    if (!first || !second) return hit;
    return Math.hypot(first.closest[0] - second.closest[0], first.closest[1] - second.closest[1]) <
      0.001
      ? selected
      : hit;
  }
  private down(e: PointerEvent) {
    if ((e.button !== 0 && e.button !== 1) || this.gesture) return;
    if (e.button === 0 && this.host.movement()) {
      e.preventDefault();
      const point = this.position(e.clientX, e.clientY, e.altKey);
      if (point) this.host.movement()!.point(point.x, point.y, point.tolerance);
      this.host.movement()!.commit();
      this.host.canvas.focus();
      return;
    }
    const hit = (e.target as Element).closest<SVGElement>('[data-object]');
    let row = this.host.rows().find((r) => keyOf(r.target) === hit?.dataset.object);
    if (
      row?.target.kind === 'route' &&
      e.button === 0 &&
      !e.shiftKey &&
      !e.altKey &&
      (e.target as Element).closest('.hit-path')
    ) {
      const point = this.position(e.clientX, e.clientY);
      if (point) row = this.routeStrokeTarget(row, point);
    }
    const altSection =
      e.button === 0 &&
      e.altKey &&
      !e.shiftKey &&
      (row?.target.kind === 'route' || (row?.target.kind === 'cable' && !!row.cable_symbols));
    const sectionClick =
      e.button === 0 &&
      !e.shiftKey &&
      !e.altKey &&
      row?.target.kind === 'route' &&
      this.host.selected().size === 1 &&
      this.host.selected().has(keyOf(row.target));
    const routeEnd = (e.target as Element).closest<SVGElement>('[data-route-end]')?.dataset
      .routeEnd as 'A' | 'B' | undefined;
    if (row && e.button === 0 && !altSection) {
      if (e.shiftKey || !this.host.selected().has(keyOf(row.target)))
        this.host.choose(row.target, e.shiftKey);
    }
    this.gesture = {
      id: e.pointerId,
      kind: e.button === 1 ? 'pan' : row ? 'object' : 'marquee',
      x: e.clientX,
      y: e.clientY,
      from: this.world(e.clientX, e.clientY),
      box: [...this.host.box()],
      add: e.shiftKey,
      moved: false,
      target: row?.target,
      artworkVertex:
        (e.target as SVGElement).dataset.artworkVertex === undefined
          ? undefined
          : Number((e.target as SVGElement).dataset.artworkVertex),
      rectangleGrip: (e.target as SVGElement).dataset
        .rectangleGrip as PointerPosition['rectangleGrip'],
      routeVertex:
        (e.target as Element).closest<SVGElement>('[data-route-vertex]')?.dataset.routeVertex !==
        undefined
          ? Number(
              (e.target as Element).closest<SVGElement>('[data-route-vertex]')!.dataset.routeVertex,
            )
          : undefined,
      routeEnd,
      cancelled: false,
      sectionClick,
      altSection,
    };
    this.host.svg.setPointerCapture(e.pointerId);
    e.preventDefault();
    this.host.canvas.focus();
  }
  private move(e: PointerEvent) {
    this.lastClient = [e.clientX, e.clientY];
    const g = this.gesture;
    const point = this.position(e.clientX, e.clientY, e.altKey);
    if (!g) {
      if (point) this.host.movement()?.point(point.x, point.y, point.tolerance);
      return;
    }
    if (e.pointerId !== g.id) return;
    if (!g.moved && Math.hypot(e.clientX - g.x, e.clientY - g.y) < 4) return;
    g.moved = true;
    if (g.kind === 'pan') {
      const b = this.host.svg.getBoundingClientRect();
      this.host.setBox([
        g.box[0] - ((e.clientX - g.x) * g.box[2]) / b.width,
        g.box[1] - ((e.clientY - g.y) * g.box[3]) / b.height,
        g.box[2],
        g.box[3],
      ]);
    } else if (g.kind === 'marquee') this.drawMarquee(g.from, this.world(e.clientX, e.clientY));
    else if (!g.add && g.target && point) {
      if (g.routeEnd) point.freeLabel = this.freeLabelUnder(e);
      if (!g.placement) {
        const start = this.position(g.x, g.y);
        if (!start) return;
        start.artworkVertex = g.artworkVertex;
        start.rectangleGrip = g.rectangleGrip;
        start.routeVertex = g.routeVertex;
        start.routeEnd = g.routeEnd;
        g.placement = this.host.startMove(g.target, start);
      }
      void g.placement.then((handle) => {
        if (!g.cancelled) handle?.point(point);
      });
    }
  }
  private up(e: PointerEvent) {
    const g = this.gesture;
    if (!g || e.pointerId !== g.id) return;
    this.gesture = null;
    this.removeOverlay();
    if (this.host.svg.hasPointerCapture(g.id)) this.host.svg.releasePointerCapture(g.id);
    if (g.kind === 'marquee') {
      if (g.moved)
        this.host.selectMany(
          marqueeTargets(this.host.svg, this.host.rows(), g.from, this.world(e.clientX, e.clientY)),
          g.add,
        );
      else this.host.choose(null, g.add);
    }
    const point = this.position(e.clientX, e.clientY, e.altKey);
    if (!g.moved && g.altSection && g.target && point) {
      this.host.selectSection(g.target, point, true);
      return;
    }
    if (!g.moved && !g.add && g.target?.kind === 'route' && this.host.selected().size > 1)
      this.host.choose(g.target, false);
    if (!g.moved && g.sectionClick && g.target && point) this.host.selectSection(g.target, point);
    if (g.routeEnd && point) point.freeLabel = this.freeLabelUnder(e);
    if (g.placement)
      void g.placement.then((handle) => {
        if (g.cancelled || !point) handle?.cancel();
        else void handle?.finish(point);
      });
  }
  private freeLabelUnder(event: PointerEvent) {
    // The SVG owns pointer capture while a wire end is being dragged.
    return document
      .elementFromPoint(event.clientX, event.clientY)
      ?.closest<SVGElement>('[data-free-label]')?.dataset.globalLabel;
  }
  /** Escape, pointer loss and focus loss drop gestures without a partial edit. */
  cancel(): boolean {
    const g = this.gesture;
    if (!g) return false;
    g.cancelled = true;
    this.gesture = null;
    this.removeOverlay();
    if (this.host.svg.hasPointerCapture(g.id)) this.host.svg.releasePointerCapture(g.id);
    if (g.placement) void g.placement.then((handle) => handle?.cancel());
    return true;
  }
  private removeOverlay() {
    this.overlay?.remove();
    this.overlay = null;
  }
  private drawMarquee(a: Point, b: Point) {
    this.overlay = paintMarquee(this.host.svg, this.overlay, a, b);
  }
  private wheel(e: WheelEvent) {
    e.preventDefault();
    // Avoid mixing navigation with an unresolved drag or a window in old coordinates.
    if (this.gesture) return;
    const next = wheelCamera(this.host.svg, this.host.box(), e);
    if (next) this.host.setBox(next);
    // The point under the cursor changes when panning/zooming during placement.
    if (this.lastClient) {
      const point = this.position(...this.lastClient);
      if (point) this.host.movement()?.point(point.x, point.y, point.tolerance);
    }
  }
}
