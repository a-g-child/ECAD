import { rememberShape } from './shared/controls/shape-repeat';
import {
  dimensionGridPoint,
  editorGridPoint,
  type EditorPointer,
} from './shared/drawing/grid-pointer';
/** One-shot pointer artwork tools; authoritative previews and closed commits stay in Rust. */
import type { Context, Reply, TemplateGraphic, TemplateVariant } from './bridge/types';
import { templateGridContext, TemplatePreview } from './template-preview';
import { TemplatePathPlacement } from './template-path-placement';
import { TemplateTextPlacement } from './template-text-placement';
import { TemplateGesture } from './template-gesture';
import { polygonSidesControl } from './shared/controls/primitive-dimensions';
import { TwoPointTool } from './shared/tools/two-point-tool';
import { reshapeTemplate, templateGrips } from './editors/template/template-vector-geometry';
import type { Grip } from './shared/drawing/rectangle';
import { vertexSelection } from './shared/drawing/vertex-selection';
type Point = EditorPointer;
type Kind = 'text' | 'polyline' | 'line' | 'rectangle' | 'ellipse' | 'circle' | 'polygon' | 'move';
export class TemplateArtworkInteraction {
  private model: TemplateVariant | null = null;

  private tool: { kind: Kind; id: string; original: TemplateGraphic | null } | null = null;
  private drag: { start: Point; pointer: number | null } | null = null;
  private grip: Grip | number | null = null;
  paintGrips() {
    const svg = this.preview.svg;
    svg.querySelector('[data-template-grips]')?.remove();
    const id = this.selection();
    if (!id || (this.active && this.grip === null)) return;
    const graphic = this.preview.graphic(id);
    const handles = graphic && templateGrips(svg, graphic);
    if (handles) {
      handles.setAttribute('data-template-grips', id);
      svg.append(handles);
    }
  }
  private ending = false;
  private stopAfterCommit = false;
  private polygonSides = polygonSidesControl();
  private shape: TwoPointTool<Point> | null = null;
  private path: TemplatePathPlacement | null = null;
  private textPlacement: TemplateTextPlacement | null = null;
  private gesture: TemplateGesture;
  get actionId() {
    const kind = this.tool?.kind;
    if (!kind) return null;
    return kind === 'move' ? 'template.artwork.move' : 'template.draw.' + kind;
  }
  get active() {
    return this.tool !== null || this.gesture.active;
  }
  constructor(
    private preview: TemplatePreview,
    context: () => Context,
    apply: (r: Reply) => Promise<void>,
    private canStart: () => boolean,
    private changed: () => void,
    private status: (s: string, error?: boolean) => void,
    private select: (id: string, focus?: boolean) => void,
    private selection: () => string | null,
  ) {
    this.gesture = new TemplateGesture(
      context,
      (_tables, invalid, _snapped, graphics) => {
        if (this.model)
          this.preview.render({ ...this.model, graphics: graphics ?? this.model.graphics }, false);
        this.preview.svg.classList.toggle('artwork-invalid', invalid);
        this.paintAnchor();
        this.path?.paint();
      },
      apply,
      () => {
        this.preview.locked = this.active;
        this.changed();
      },
      status,
      true,
    );
    const svg = preview.svg;
    // Capture precedes table hit-testing: visible artwork receives whole-object dragging.
    svg.addEventListener(
      'contextmenu',
      (e) => {
        const target = (e.target as Element).closest<SVGElement>(
          '[data-template-graphic],[data-template-grips]',
        );
        const id = target?.dataset.templateGraphic ?? target?.dataset.templateGrips;
        if (id && !this.active && this.canStart()) {
          e.preventDefault();
          e.stopImmediatePropagation();
          this.select(id, true);
          this.preview.objectMenu(e);
        }
      },
      true,
    );
    svg.addEventListener('pointerdown', (e) => this.down(e), true);
    svg.addEventListener(
      'pointermove',
      (e) => {
        if (this.path && !this.ending) {
          const p = editorGridPoint(svg, e, templateGridContext);
          if (p) this.path.hover(p);
          return;
        }
        if (
          this.drag &&
          !this.ending &&
          !this.textPlacement &&
          (this.drag.pointer === null || this.drag.pointer === e.pointerId)
        ) {
          const p = editorGridPoint(svg, e, templateGridContext);
          if (p) this.propose(p);
        }
      },
      true,
    );
    svg.addEventListener('pointerup', (e) => void this.up(e), true);
    svg.addEventListener('pointercancel', () => void this.cancel());
    svg.addEventListener('lostpointercapture', (e) => {
      if (this.drag?.pointer === e.pointerId && !this.ending) void this.cancel();
    });
  }
  update(model: TemplateVariant) {
    this.model = model;
  }
  start(kind: Kind) {
    if (!this.model || this.active) return;
    const original =
      kind === 'move' ? (this.model.graphics.find((g) => g.id === this.selection()) ?? null) : null;
    if (kind === 'move' && !original) {
      this.status('Select artwork in the preview before choosing Move.');
      return;
    }
    const id = original?.id ?? crypto.randomUUID().replaceAll('-', '');
    this.arm(kind, id, original);
    this.gesture.propose({ start: null, end: null });
    if (kind === 'polyline') {
      this.path = new TemplatePathPlacement(
        this.preview.svg,
        (edit) => this.gesture.propose(edit),
        async () => {
          if (!(await this.gesture.ready())) return false;
          await this.finish(true);
          return true;
        },
        () => this.cancel(),
        this.status,
      );
      this.preview.svg.focus();
      return;
    }
    if (
      kind === 'line' ||
      kind === 'rectangle' ||
      kind === 'circle' ||
      kind === 'polygon' ||
      kind === 'ellipse'
    ) {
      this.shape = new TwoPointTool(this.preview.svg, {
        parameter: kind === 'polygon' ? this.polygonSides : undefined,
        dimensionShape: kind,
        dimensionPoint: (p) => dimensionGridPoint(String(p.x), String(p.y), p.grid),
        point: (event) => editorGridPoint(this.preview.svg, event, templateGridContext),
        begin: () => this.paintAnchor(),
        preview: (start, end, offsets) =>
          this.gesture.propose({
            start: [String(start.x), String(start.y)],
            end: [String(end.x), String(end.y)],
            ...(kind === 'polygon' ? { sides: Number(this.polygonSides.value) } : {}),
            ...(offsets
              ? {
                  [kind === 'line' || kind === 'polygon' ? 'line_dimensions' : 'axis_offsets']:
                    offsets,
                }
              : {}),
            pointer_grid: [
              ...(start.grid ? [{ field: 'start', capture: start.grid }] : []),
              ...(end.grid ? [{ field: 'end', capture: end.grid }] : []),
            ],
          }),
        finish: async () => {
          if (!(await this.gesture.ready())) return false;
          await this.finish(true);
          return true;
        },
        cancel: () => void this.cancel(),
        phase: () => {
          this.preview.svg.dataset.artworkPhase = 'finish';
          this.status(
            kind === 'circle'
              ? 'Click the rim or type radius · Tab for diameter · Enter places'
              : kind === 'polygon'
                ? 'Click the first vertex or type radius · Tab for angle · Enter places'
                : 'Click the finish point · Escape cancels',
          );
        },
      });
    }
    this.status(
      kind === 'move'
        ? 'Drag the selected artwork · Escape cancels'
        : kind === 'text'
          ? 'Click a text anchor · Escape cancels'
          : `Click start, then finish ${kind} · Drag also works · Escape cancels`,
    );
    this.preview.svg.focus();
  }
  private arm(kind: Kind, id: string, original: TemplateGraphic | null) {
    this.tool = { kind, id, original };
    this.gesture.begin(
      this.model!.id,
      id,
      kind === 'move' ? 'template.artwork.move' : `template.draw.${kind}`,
    );
    this.preview.svg.dataset.artworkTool = kind;
    this.preview.locked = true;
    this.changed();
  }
  private down(e: PointerEvent) {
    if (this.shape) return;
    if (
      e.button !== 0 ||
      this.drag?.pointer != null ||
      this.ending ||
      this.textPlacement ||
      !this.model
    )
      return;
    const p = editorGridPoint(this.preview.svg, e, templateGridContext);
    if (!p) return;
    if (this.path) {
      e.preventDefault();
      e.stopImmediatePropagation();
      this.preview.svg.focus();
      this.path.add(p);
      return;
    }
    const target = e.target as SVGElement;
    const handles = target.closest('[data-template-grips]');
    const hit =
      handles?.getAttribute('data-template-grips') ??
      target.closest<SVGElement>('[data-template-graphic]')?.dataset.templateGraphic;
    if (!this.tool) {
      if (!hit || !this.canStart()) return;
      const g = this.model.graphics.find((g) => g.id === hit);
      if (!g) return;
      if (handles) {
        this.grip = (target.dataset.rectangleGrip as Grip) ?? Number(target.dataset.vertexSource);
        if (target.dataset.vertexSource !== undefined)
          vertexSelection(this.preview.svg).selectRow?.(Number(target.dataset.vertexSource));
      } else this.select(g.id);
      this.arm('move', g.id, g);
    } else if (this.tool.kind === 'move' && hit !== this.tool.id) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    this.drag = { start: p, pointer: e.pointerId };
    this.paintAnchor();
    this.preview.svg.focus();
    this.preview.svg.setPointerCapture(e.pointerId);
    if (this.tool?.kind === 'move') this.propose(p);
  }
  private propose(p: Point) {
    if (!this.drag || !this.tool) return;
    const a = this.drag.start;
    if (this.grip !== null && this.tool.original) {
      if (p.x === a.x && p.y === a.y) {
        this.gesture.propose({ start: null, end: null });
        return;
      }
      this.gesture.propose({ reshape: reshapeTemplate(this.tool.original, this.grip, a, p) });
      return;
    }
    const end = this.tool.original
      ? {
          x: Number(this.tool.original.bounds[0]) + p.x - a.x,
          y: Number(this.tool.original.bounds[1]) + p.y - a.y,
        }
      : p;
    this.gesture.propose({
      start: [String(a.x), String(a.y)],
      end: [String(end.x), String(end.y)],
      pointer_grid: p.grid ? [{ field: 'end', capture: p.grid }] : [],
    });
  }
  private async up(e: PointerEvent) {
    if (!this.drag || this.drag.pointer !== e.pointerId || this.ending) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    if (this.tool?.kind === 'text') {
      const a = this.drag.start;
      const p = editorGridPoint(this.preview.svg, e, templateGridContext);
      if (
        !p ||
        !this.model ||
        a.x < 0 ||
        a.y < 0 ||
        a.x >= Number(this.model.paper[0]) ||
        a.y >= Number(this.model.paper[1])
      ) {
        await this.finish(false);
        return;
      }
      // A tiny retained extent keeps older files/readers structurally compatible.
      // Actual text bounds are derived from its rendered content, never this hint.
      const b = { x: a.x + 1, y: a.y + 1 };
      this.drag.pointer = null;
      if (this.preview.svg.hasPointerCapture(e.pointerId))
        this.preview.svg.releasePointerCapture(e.pointerId);
      this.preview.svg.dataset.artworkPhase = 'text';
      this.textPlacement = new TemplateTextPlacement(
        this.preview.svg.parentElement!,
        this.preview.svg,
        [Math.min(a.x, b.x), Math.min(a.y, b.y)],
        (contents) =>
          this.gesture.propose({
            start: [String(a.x), String(a.y)],
            end: [String(b.x), String(b.y)],
            contents,
            pointer_grid: a.grid ? [{ field: 'start', capture: a.grid, translate: ['end'] }] : [],
          }),
        async () => {
          if (!(await this.gesture.ready())) return false;
          await this.finish(true);
          return true;
        },
        () => this.cancel(),
        this.model?.fields ?? [],
      );
      return;
    }

    const p = editorGridPoint(this.preview.svg, e, templateGridContext);
    if (p) this.propose(p);
    await this.finish(p !== null);
  }
  private paintAnchor() {
    const svg = this.preview.svg;
    svg.querySelector('[data-artwork-anchor]')?.remove();
    const start = this.shape?.start ?? this.drag?.start;
    if (!start || this.tool?.kind === 'move' || this.tool?.kind === 'text') return;
    const anchor = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
    anchor.setAttribute('data-artwork-anchor', '');
    anchor.setAttribute('cx', String(start.x / 1000));
    anchor.setAttribute('cy', String(start.y / 1000));
    anchor.setAttribute('r', String(4 / Math.max(0.000001, Math.abs(svg.getScreenCTM()?.a ?? 1))));
    anchor.setAttribute('fill', 'none');
    anchor.setAttribute('stroke', '#2383bf');
    anchor.setAttribute('stroke-width', '1');
    anchor.setAttribute('vector-effect', 'non-scaling-stroke');
    anchor.setAttribute('pointer-events', 'none');
    svg.append(anchor);
  }
  key(event: KeyboardEvent) {
    if (!this.path) return false;
    this.path.key(event);
    return true;
  }
  async cancel() {
    if (this.ending) this.stopAfterCommit = true;
    else if (this.active) await this.finish(false);
  }
  private async finish(commit: boolean) {
    this.stopAfterCommit = false;
    this.ending = true;
    const id = this.tool?.id;
    const kind = this.tool?.kind;
    const repeatKind = this.shape ? kind : null;
    const variant = this.model?.id;
    try {
      await this.gesture.finish(commit);
    } finally {
      const pointer = this.drag?.pointer;
      this.shape?.close();
      this.shape = null;
      this.path?.close();
      this.path = null;
      this.textPlacement?.close();
      this.textPlacement = null;
      this.drag = null;
      this.tool = null;
      this.grip = null;
      if (pointer != null && this.preview.svg.hasPointerCapture(pointer))
        this.preview.svg.releasePointerCapture(pointer);
      delete this.preview.svg.dataset.artworkTool;
      delete this.preview.svg.dataset.artworkPhase;
      this.preview.svg.querySelector('[data-artwork-anchor]')?.remove();
      this.preview.svg.classList.remove('artwork-invalid');
      this.preview.locked = false;
      this.ending = false;
      this.changed();
      if (commit && id && this.model?.graphics.some((g) => g.id === id)) {
        if (kind && kind !== 'text' && kind !== 'polyline' && kind !== 'move')
          rememberShape('template', kind);
        this.select(id, true);
        if (
          repeatKind && !this.stopAfterCommit &&
          this.model.id === variant &&
          this.preview.svg.getClientRects().length &&
          this.canStart()
        )
          this.start(repeatKind);
      }
    }
  }
}
