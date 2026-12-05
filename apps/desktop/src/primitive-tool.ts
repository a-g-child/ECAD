import { paintLineAlignmentGuide } from './shared/drawing/alignment-guide';
import { rememberShape } from './shared/controls/shape-repeat';
import type {
  ContinuationCapture,
  PlacementContinuation,
} from './shared/tools/placement-continuation';
import type { DimensionLocks } from './shared/controls/live-dimensions';
import { polygonSidesControl, lineSnapControl } from './shared/controls/primitive-dimensions';
import { gridInput } from './shared/drawing/grid';
/** Sheet adapter for the shared gesture and Rust primitive/path proposal pipeline. */
import { TwoPointTool } from './shared/tools/two-point-tool';
import { PreviewQueue } from './shared/tools/preview-queue';
import { inputId, send, errorText } from './bridge/transport';
import type { Context, PathRow, Reply, Target } from './bridge/types';
import type { PointerPosition } from './canvas-input';
import type { DrawingCanvas } from './canvas';
import type { Shell } from './workspace/shell';
export class PrimitiveTool {
  active = false;
  private gesture: TwoPointTool<PointerPosition> | null = null;
  private row: PathRow | null = null;
  private generation = 0;
  private tail: Promise<void> = Promise.resolve();
  private valid = false;
  get actionId() {
    return 'drawing.' + this.kind + '.create';
  }
  private kind: 'line' | 'rectangle' | 'circle' | 'ellipse' | 'polygon' = 'line';
  private previewMessage = '';
  private capture: ContinuationCapture | null = null;
  private polygonSides = polygonSidesControl();
  private lineSnap = lineSnapControl();
  private committing = false;
  private previews: PreviewQueue<
    PointerPosition & { exact?: boolean; offsets?: DimensionLocks },
    Reply
  >;
  constructor(
    private shell: Shell,
    private drawing: DrawingCanvas,
    private apply: (reply: Reply) => Promise<void>,
    private changed: () => void,
    private select: (target: Target) => void,
    private status: (message: string, error?: boolean) => void,
    private cancel: () => void,
    private continuation: PlacementContinuation,
  ) {
    this.previews = new PreviewQueue(
      async (point) => {
        const generation = this.generation,
          session = this.row!.session,
          tail = this.tail;
        await tail;
        if (generation !== this.generation || !this.active)
          throw new Error('Shape placement was replaced');
        return this.preview(point, session);
      },
      (reply) => this.accept(reply),
      (error) => {
        this.valid = false;
        this.drawing.clearPreview();
        this.report(errorText(error), true);
      },
      () => this.changed(),
    );
  }
  private report(message: string, error = false) {
    const key = `${error}:${message}`;
    if (key === this.previewMessage) return;
    this.previewMessage = key;
    this.status(message, error);
  }
  private async preview(
    point: PointerPosition & { exact?: boolean; offsets?: DimensionLocks },
    session = this.row!.session,
  ): Promise<Reply> {
    if (
      (this.kind === 'rectangle' || this.kind === 'circle' || this.kind === 'ellipse') &&
      point.offsets &&
      this.row?.vertices[0]
    ) {
      const { offsets, ...pointer } = point;
      const start = this.row.vertices[0];
      const free = offsets.includes(null) ? (await this.preview(pointer, session)).path : null;
      point = {
        ...pointer,
        exact: true,
        x: offsets[0] === null ? free!.x : String(BigInt(start[0]) + BigInt(offsets[0])),
        y: offsets[1] === null ? free!.y : String(BigInt(start[1]) + BigInt(offsets[1])),
      };
    }
    return send({
      type: 'preview_path',
      session,
      placement: {
        ...(this.kind === 'line' &&
        this.lineSnap.value &&
        !point.suppressed &&
        !point.exact &&
        this.row?.vertices.length
          ? { line_snap: { mode: this.lineSnap.value, tolerance_um: point.tolerance } }
          : {}),
        ...(this.kind === 'polygon' ? { sides: Number(this.polygonSides.value) } : {}),
        ...((this.kind === 'line' || this.kind === 'polygon') && point.offsets
          ? { line_dimensions: point.offsets }
          : {}),
        grid: gridInput(),
        x: point.x,
        y: point.y,
        exact: point.exact ?? false,
        suppressed: point.suppressed ?? false,
        candidate: null,
        tolerance_um: point.tolerance,
      },
    });
  }
  async begin(
    context: Context,
    primitive: 'line' | 'rectangle' | 'circle' | 'ellipse' | 'polygon',
  ) {
    this.clear();
    this.active = true;
    this.kind = primitive;
    this.capture = this.continuation.capture(context);
    this.changed();
    const generation = this.generation;
    try {
      const reply = await send({ type: 'begin_path', context, primitive });
      if (generation !== this.generation) return;
      this.row = reply.path;
      this.shell.inspector.inert = true;
      this.gesture = new TwoPointTool(this.shell.svg, {
        parameter:
          primitive === 'polygon'
            ? this.polygonSides
            : primitive === 'line'
              ? this.lineSnap
              : undefined,
        dimensionShape: primitive,
        dimensionPoint: (p) => [p.x, p.y],
        point: (event) => this.drawing.pointerPosition(event),
        begin: (point) => {
          this.tail = this.preview(point)
            .then(async (reply) => {
              if (generation !== this.generation) return;
              this.row = reply.path;
              const added = await send({ type: 'add_path_vertex', token: this.row!.token });
              if (generation === this.generation) this.accept(added);
            })
            .catch((error) => {
              if (generation !== this.generation || !this.active) return;
              this.valid = false;
              this.drawing.clearPreview();
              this.report(errorText(error), true);
              this.changed();
            });
          this.changed();
        },
        preview: (_start, end, offsets) => {
          if (this.committing) return;
          this.valid = false;
          this.previews.propose({ ...end, offsets });
        },
        finish: () => this.finish(generation),
        cancel: () => {
          if (!this.committing) this.cancel();
        },
        phase: () => {
          this.report(
            primitive === 'rectangle'
              ? 'Click the opposite corner or type width · Tab for height · Enter places'
              : primitive === 'line'
                ? 'Click the endpoint or type length · Tab for angle · Enter places'
                : primitive === 'circle'
                  ? 'Click the rim or type radius · Tab for diameter · Enter places'
                  : primitive === 'polygon'
                    ? 'Click the first vertex or type radius · Tab for angle · Enter places'
                    : 'Click the finish point · Tab for dimensions · Escape cancels',
          );
          this.changed();
        },
      });
      this.shell.svg.dataset.primitiveTool = primitive;
      this.status(`Click start, then finish ${primitive} · Drag also works · Escape cancels`);
      this.changed();
      this.shell.canvas.focus();
    } catch (error) {
      if (generation === this.generation) {
        this.clear();
        this.status(errorText(error), true);
      }
    }
  }
  private async finish(generation: number) {
    this.committing = true;
    this.changed();
    try {
      await this.previews.drain();
      if (!this.active || generation !== this.generation || !this.valid || !this.row?.can_add)
        return false;
      const added = await send({ type: 'add_path_vertex', token: this.row.token });
      if (generation !== this.generation || !this.active) return false;
      this.accept(added);
      if (!this.row?.can_finish) return false;
      const target = this.row.scene[0].target;
      const reply = await send({
        type: 'commit_path',
        token: this.row.token,
        input: inputId(),
      });
      if (generation !== this.generation || !this.active) return false;
      rememberShape('sheet', this.kind);
      const capture = this.capture;
      this.clear();
      await this.apply(reply);
      if (this.active) return true;
      this.select(target);
      this.status(
        `${this.kind[0].toUpperCase() + this.kind.slice(1)} created · one undo operation`,
      );
      const next = capture && this.continuation.resume(capture, reply);
      if (next) await this.begin(next.context, this.kind);
      return true;
    } catch (error) {
      if (generation === this.generation) {
        this.report(errorText(error), true);
      }
      return false;
    } finally {
      if (generation === this.generation) {
        this.committing = false;
        this.changed();
      }
    }
  }
  private accept(reply: Reply) {
    if (!this.active || !reply.path) return;
    this.row = reply.path;
    this.valid = true;
    if (this.row.vertices[0])
      this.gesture?.showDimensions(this.row.vertices[0], [this.row.x, this.row.y]);
    this.drawing.previewPlacement(this.row);
    if (this.row.snap) this.report(this.row.snap + ' snap');
    if (this.kind === 'line' && this.row.vertices[0]) {
      paintLineAlignmentGuide(this.shell.svg, this.row.vertices[0], [this.row.x, this.row.y]);
    }
    this.changed();
  }
  key(event: KeyboardEvent) {
    if (!this.active) return false;
    if (event.key === 'Escape') {
      event.preventDefault();
      if (this.committing) this.capture = null;
      else this.cancel();
    }
    return true;
  }
  clear() {
    this.lineSnap = lineSnapControl();
    delete this.shell.svg.dataset.primitiveTool;
    this.generation++;
    this.gesture?.close();
    this.gesture = null;
    const active = this.active;
    this.active = false;
    this.row = null;
    this.capture = null;
    this.valid = false;
    this.committing = false;
    this.previewMessage = '';
    this.tail = Promise.resolve();
    this.previews.reset();
    if (active) {
      this.shell.inspector.inert = false;
      this.drawing.clearPreview();
    }
    this.changed();
  }
}
