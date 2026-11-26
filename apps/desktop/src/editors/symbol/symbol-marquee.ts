/** Select retained symbol artwork and pin markers in the editor's unsnapped local coordinates. */
import {
  ellipseTouches,
  paintMarquee,
  polygonTouches,
  strokeTouches,
  type Point,
  type Rect,
} from '../../marquee';
import { DragTool } from '../../shared/tools/drag-tool';
import type { SymbolSelection } from './symbol-geometry';

function matches(node: SVGGraphicsElement, box: Rect, enclosed: boolean) {
  const b = node.getBBox();
  const r = Number(node.getAttribute('stroke-width')) / 2;
  const left = b.x - r,
    top = b.y - r,
    right = b.x + b.width + r,
    bottom = b.y + b.height + r;
  if (enclosed) return left >= box[0] && top >= box[1] && right <= box[2] && bottom <= box[3];
  if (right < box[0] || left > box[2] || bottom < box[1] || top > box[3]) return false;
  if (node instanceof SVGPolylineElement || node instanceof SVGPolygonElement) {
    const points: Point[] = Array.from(node.points, (p) => [p.x, p.y]);
    if (node instanceof SVGPolygonElement) {
      if (polygonTouches(points, box)) return true;
      points.push(points[0]);
    }
    return points.some((p, i) => i > 0 && strokeTouches(points[i - 1], p, box, r));
  }
  if (node instanceof SVGRectElement && node.rx.baseVal.value > 0) {
    // A pill is a filled capsule with a horizontal or vertical centre line.
    const radius = Math.min(b.width, b.height) / 2;
    return strokeTouches(
      [b.x + radius, b.y + radius],
      [b.x + b.width - radius, b.y + b.height - radius],
      box,
      radius + r,
    );
  }
  if (node instanceof SVGEllipseElement || node instanceof SVGCircleElement) {
    return ellipseTouches(b, box, r, node.getAttribute('fill') !== 'none');
  }
  return true;
}

export class SymbolMarquee {
  private drag: DragTool<Point>;
  private overlay: SVGRectElement | null = null;
  get active() {
    return this.drag.active;
  }
  constructor(
    svg: SVGSVGElement,
    options: {
      ready: () => boolean;
      focus: () => void;
      select: (hits: SymbolSelection[], add: boolean) => Promise<void>;
      error: (error: unknown) => void;
    },
  ) {
    let add = false;
    let from: Point, to: Point;
    this.drag = new DragTool(svg, {
      point: (event) => {
        if (
          !this.active &&
          (!options.ready() ||
            (event.target as Element).closest('[data-symbol-artwork],[data-pin],[data-pin-label]'))
        )
          return null;
        const matrix = svg.getScreenCTM();
        if (!matrix) return null;
        const p = new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix.inverse());
        return [p.x, p.y];
      },
      begin: async (event) => {
        add = event.shiftKey;
        options.focus();
        return true;
      },
      preview: (a, b) => {
        from = a;
        to = b;
        this.overlay = paintMarquee(svg, this.overlay, a, b);
      },
      finish: async (moved) => {
        const hits: SymbolSelection[] = [];
        if (moved) {
          const box: Rect = [
            Math.min(from[0], to[0]),
            Math.min(from[1], to[1]),
            Math.max(from[0], to[0]),
            Math.max(from[1], to[1]),
          ];
          for (const node of svg.querySelectorAll<SVGGraphicsElement>(
            '.symbol-stroke[data-symbol-artwork],.symbol-artwork-text,[data-pin]',
          )) {
            if (matches(node, box, to[0] >= from[0]))
              hits.push(
                node.dataset.pin
                  ? { kind: 'pin', id: node.dataset.pin }
                  : { kind: 'artwork', id: node.dataset.symbolArtwork! },
              );
          }
        }
        this.cancel();
        await options.select(hits, add);
      },
      cancel: () => this.cancel(),
      error: options.error,
    });
  }
  cancel() {
    this.overlay?.remove();
    this.overlay = null;
    this.drag.reset();
  }
}
