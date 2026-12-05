/** Stable artwork/pin selection and shared capture gestures for single or group geometry. */
import { type EditorGridContext } from '../../shared/drawing/grid';
import { editorGridPoint, type GridCapture } from '../../shared/drawing/grid-pointer';
import type { SymbolEditorRow, SymbolArtwork } from '../../bridge/types';
import type { SymbolArtworkSnap } from './symbol-artwork-snap';
import { vertexSelection } from '../../shared/drawing/vertex-selection';
import { vertexHandles } from '../../shared/drawing/vertex-handles';
import { DragTool } from '../../shared/tools/drag-tool';
import {
  ellipseHandles,
  resizeEllipse,
  rectangleBounds,
  rectangleHandles,
  resizeRectangle,
  type Grip,
} from '../../shared/drawing/rectangle';
export const symbolGridContext: EditorGridContext = {
  id: 'symbol',
  label: 'Symbol',
  spacing: '1000',
  snap: true,
};
export type SymbolSelection =
  | { kind: 'pin'; id: string }
  | { kind: 'path'; index: number; id?: string }
  | { kind: 'artwork'; id: string };
export const selectionKey = (s: SymbolSelection) =>
  s.kind === 'pin' ? `pin:${s.id}` : `artwork:${s.id}`;
export function artworkFor(view: SymbolEditorRow, s: SymbolSelection) {
  return s.kind === 'pin'
    ? undefined
    : s.id
      ? view.artwork.find((a) => a.id === s.id)
      : view.artwork.filter((a) => a.shape.kind === 'path')[s.kind === 'path' ? s.index : 0];
}
export function reconcile(view: SymbolEditorRow, s: SymbolSelection): SymbolSelection | null {
  if (s.kind === 'pin') return view.pins.some((p) => p.id === s.id) ? s : null;
  const a = artworkFor(view, s);
  if (!a) return null;
  return a.shape.kind === 'path'
    ? {
        kind: 'path',
        id: a.id,
        index: view.artwork.filter((a) => a.shape.kind === 'path').findIndex((p) => p.id === a.id),
      }
    : { kind: 'artwork', id: a.id };
}
type Point = [string, string] & { grid?: GridCapture };

export class SymbolGeometry {
  private drag: DragTool<Point>;
  private target: SymbolSelection | null = null;
  private original: SymbolEditorRow | null = null;
  private vertex: number | null = null;
  private grip?: Grip;
  private shift = false;
  private labelDrag = false;
  get active() {
    return this.drag.active;
  }
  constructor(
    svg: SVGSVGElement,
    private options: {
      model: () => SymbolEditorRow | null;
      selection: () => SymbolSelection[];
      canStart: () => boolean;
      artworkSnap: SymbolArtworkSnap;
      pinGrid: (suppressed: boolean) => GridCapture | undefined;
      begin: (s: SymbolSelection, add: boolean) => Promise<boolean>;
      preview: (edit: object) => void;
      finish: (moved: boolean) => Promise<void>;
      cancel: () => void;
      error: (e: unknown) => void;
    },
  ) {
    this.drag = new DragTool(svg, {
      point: (event) => {
        if (!this.active && (!options.canStart() || !this.hit(event.target))) return null;
        const p = editorGridPoint(svg, event, symbolGridContext, true);
        if (!p) return null;
        const point: Point = [String(p.x), String(p.y)];
        const movingPin =
          this.active &&
          this.target?.kind === 'pin' &&
          !this.labelDrag &&
          options.selection().length === 1;
        point.grid = (movingPin ? options.pinGrid(event.altKey) : undefined) ?? p.grid;
        return point;
      },
      begin: async (event) => {
        this.labelDrag = !!(event.target as Element).closest('[data-pin-label]');
        this.target = this.hit(event.target);
        this.original = options.model();
        this.shift = event.shiftKey;
        const h = (event.target as Element).closest<SVGElement>('[data-symbol-vertex]');
        this.grip = (event.target as SVGElement).dataset.rectangleGrip as Grip | undefined;
        this.vertex = h ? Number(h.dataset.symbolVertex) : null;
        return !!this.target && (await options.begin(this.target, event.shiftKey));
      },
      preview: (a, b) => {
        if (!this.shift) this.preview(a, b);
      },
      finish: (m) => options.finish(m && !this.shift),
      cancel: options.cancel,
      error: options.error,
    });
  }
  reset() {
    this.drag.reset();
  }
  private hit(target: EventTarget | null): SymbolSelection | null {
    const n =
      target instanceof Element
        ? target.closest<SVGElement>('[data-symbol-artwork],[data-pin],[data-pin-label]')
        : null;
    if (n?.dataset.pin || n?.dataset.pinLabel)
      return { kind: 'pin', id: (n.dataset.pin ?? n.dataset.pinLabel)! };
    const v = this.options.model(),
      id = n?.dataset.symbolArtwork,
      a = v?.artwork.find((a) => a.id === id);
    if (!v || !a) return null;
    return a.shape.kind === 'path'
      ? {
          kind: 'path',
          id: a.id,
          index: v.artwork.filter((a) => a.shape.kind === 'path').findIndex((p) => p.id === a.id),
        }
      : { kind: 'artwork', id: a.id };
  }
  private preview(start: Point, end: Point) {
    if (!this.original || !this.target) return;
    const offset = (p: [string, string]): Point =>
      p.map((v, i) => String(BigInt(v) + BigInt(end[i]) - BigInt(start[i]))) as Point;
    if (this.labelDrag && this.target.kind === 'pin') {
      const pin = this.original.pins.find((p) => p.id === this.target!.id)!;
      const label = pin.position.map((v, i) =>
        String(BigInt(v) + BigInt(pin.label_offset?.[i] ?? (i ? '6000' : '0'))),
      ) as Point;
      this.options.preview({
        kind: 'pin_label_position',
        pin: pin.id,
        position: offset(label),
        pointer_grid: end.grid ? [{ field: 'position', capture: end.grid }] : [],
      });
      return;
    }
    const group = this.options.selection();
    const resolveOffset = (origin: Point) => {
      const proposed = offset(origin);
      proposed.grid = end.grid;
      if (group.some((s) => s.kind === 'pin')) return proposed;
      const excluded = group.map((s) => artworkFor(this.original!, s)?.id ?? '');
      return this.options.artworkSnap.resolve(proposed, this.original, excluded);
    };
    if (this.grip && group.length === 1 && this.target.kind === 'artwork') {
      const item = artworkFor(this.original, this.target);
      if (item?.shape.kind === 'ellipse') {
        this.options.preview({
          kind: 'artwork',
          id: item.id,
          shape: resizeEllipse(item.shape.a, item.shape.b, this.grip, start, end, end.grid),
        });
        return;
      }
    }
    if (group.length > 1 || this.target.kind === 'artwork') {
      const a = artworkFor(this.original, this.target);
      const origin =
        this.target.kind === 'pin'
          ? this.original.pins.find((p) => p.id === this.target!.id)!.position
          : a?.shape.kind === 'path'
            ? a.shape.points[0]
            : a?.shape.kind === 'ellipse'
              ? a.shape.a
              : a?.shape.kind === 'text'
                ? a.shape.anchor
                : null;
      if (origin) {
        const position = resolveOffset(origin);
        this.options.preview({
          kind: 'move_selection',
          origin,
          position,
          pointer_grid: position.grid ? [{ field: 'position', capture: position.grid }] : [],
        });
      }
      return;
    }
    if (this.target.kind === 'pin') {
      const p = this.original.pins.find((p) => p.id === this.target!.id)!;
      this.options.preview({
        kind: 'pin_position',
        pin: p.id,
        position: offset(p.position),
        pointer_grid: end.grid ? [{ field: 'position', capture: end.grid }] : [],
      });
      return;
    }
    const item = artworkFor(this.original, this.target);
    if (item?.shape.kind !== 'path') return;
    if (this.grip) {
      this.options.preview({
        kind: 'identified_path',
        id: item.id,
        points: resizeRectangle(item.shape.points, this.grip, start, end, end.grid),
      });
      return;
    }
    const original = item.shape.points,
      closed = original[0].every((v, i) => v === original.at(-1)![i]);
    const index = this.vertex ?? 0;
    const position = resolveOffset(original[index]);
    const delta = position.map((v, i) => BigInt(v) - BigInt(original[index][i]));
    const points = original.map((p, i) =>
      this.vertex === null || i === index || (closed && index === 0 && i === original.length - 1)
        ? p.map((v, axis) => String(BigInt(v) + delta[axis]))
        : p,
    );
    // Keep grid-plan fields flat until the core has resolved them into retained artwork.
    this.options.preview({
      kind: 'identified_path',
      id: item.id,
      points,
      pointer_grid: position.grid
        ? this.vertex === null
          ? [{ field: 'points', index: 0, capture: position.grid, translate: true }]
          : [
              { field: 'points', index: this.vertex, capture: position.grid },
              ...(closed && this.vertex === 0
                ? [{ field: 'points', index: points.length - 1, capture: position.grid }]
                : []),
            ]
        : [],
    });
  }
  decorate(svg: SVGSVGElement, view: SymbolEditorRow, selection: SymbolSelection[]) {
    const selected = new Set(selection.map(selectionKey));
    let pathIndex = 0;
    svg.querySelectorAll<SVGElement>('[data-symbol-artwork]').forEach((node) => {
      const id = node.dataset.symbolArtwork!,
        item = view.artwork.find((a) => a.id === id);
      if (!item) return;
      const chosen = selected.has(`artwork:${id}`);
      node.classList.toggle('symbol-artwork-selected', chosen);
      if (item.shape.kind === 'path') node.dataset.symbolPath = String(pathIndex++);
      // Keep authored hues recognisable on the editor surround. The saved drawing colour
      // is supplied afresh by the renderer every time the canvas is painted.
      if (!chosen && item.shape.kind === 'text') {
        const authored = node.getAttribute('fill');
        if (authored) node.setAttribute('fill', `color-mix(in srgb, var(--text) 75%, ${authored})`);
      }
      if (chosen) {
        if (item.shape.kind === 'text') node.setAttribute('fill', 'var(--symbol-selected)');
        else node.setAttribute('stroke', 'var(--symbol-selected)');
      }
      if (item.shape.kind === 'text') return;
      const hit = node.cloneNode() as SVGElement;
      hit.classList.remove('symbol-stroke');
      hit.classList.add('symbol-path-hit');
      hit.setAttribute('stroke', 'transparent');
      hit.setAttribute('stroke-width', '12');
      hit.setAttribute('stroke-dasharray', 'none');
      hit.setAttribute('vector-effect', 'non-scaling-stroke');
      hit.setAttribute('pointer-events', 'stroke');
      node.classList.add('drafting-vector');
      node.after(hit);
    });
    if (selection.length !== 1) return;
    const selectedPath = selection[0],
      item = artworkFor(view, selectedPath);
    if (item?.shape.kind === 'ellipse') {
      const handles = ellipseHandles(svg, item.shape.a, item.shape.b);
      handles.dataset.symbolArtwork = item.id;
      svg.append(handles);
      return;
    }
    if (item?.shape.kind !== 'path' || selectedPath.kind !== 'path') return;
    const points = item.shape.points;
    if (rectangleBounds(points)) {
      const handles = rectangleHandles(svg, points, item.id);
      handles.dataset.symbolArtwork = item.id;
      svg.append(handles);
      return;
    }
    vertexHandles(
      svg,
      points.map(([x, y]) => [Number(x) / 1000, Number(y) / 1000]),
    ).forEach((h, index) => {
      h.dataset.symbolArtwork = item.id;
      h.dataset.symbolPath = String(selectedPath.index);
      h.dataset.symbolVertex = String(index);
      vertexSelection(svg).bind(h, item.id, index);
      h.classList.add('symbol-vertex');
      svg.append(h);
    });
  }
}
