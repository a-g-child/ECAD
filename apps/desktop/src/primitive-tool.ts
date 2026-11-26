import { paintLineAlignmentGuide } from './shared/drawing/alignment-guide';
import { rememberShape, shapeRepeat } from './shared/controls/shape-repeat';
import type {
  ContinuationCapture,
  PlacementContinuation,
} from './shared/tools/placement-continuation';
import { CanvasToolPanel } from './shared/tools/canvas-tool-panel';
import type { DimensionLocks } from './shared/controls/live-dimensions';
import { PrimitiveDimensions } from './shared/controls/primitive-dimensions';
import { element } from './shared/controls/ui';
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
  private kind: 'line' | 'rectangle' | 'circle' | 'ellipse' | 'polygon' = 'line';
  private phase: 'start' | 'finish' = 'start';
  private errorMessage = '';
  private previewMessage = '';
  private bar = element('div', 'move-bar primitive-bar moving');
  private cancelButton = element('button', 'plain', 'Cancel');
  private repeat: HTMLInputElement;
  private capture: ContinuationCapture | null = null;
  private panel: CanvasToolPanel;
  private committing = false;
  private dimensions: PrimitiveDimensions;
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
        this.errorMessage = errorText(error);
        this.drawing.clearPreview();
        this.report(this.errorMessage, true);
      },
      () => this.controls(),
    );
    this.cancelButton.addEventListener('click', () => {
      if (!this.committing) this.cancel();
    });
    this.dimensions = new PrimitiveDimensions(
      () => void this.placeDimensions(),
      () => this.cancel(),
      () => this.toggleDimensions(),
    );
    const repeat = shapeRepeat('sheet', () => this.shell.canvas.focus());
    this.repeat = repeat.input;
    this.panel = new CanvasToolPanel(this.bar, {
      content: [
        this.dimensions.polygonSides,
        this.dimensions.lineSnap,
        this.dimensions.root,
        repeat.label,
      ],
      actions: [this.dimensions.toggle, this.cancelButton],
      hint: 'Click–click or drag · Escape: Cancel',
    });
    shell.placement.append(this.bar);
    this.controls();
  }
  private controls() {
    const radial = this.kind === 'circle' || this.kind === 'polygon';
    this.dimensions.polygonSides.hidden = this.kind !== 'polygon';
    this.bar.hidden = !this.active;
    this.repeat.disabled = this.committing;
    this.cancelButton.disabled = !this.row || this.committing;
    this.dimensions.lineSnap.hidden =
      this.kind !== 'line' || !this.dimensions.root.hidden || !this.row?.vertices.length;
    this.dimensions.toggle.hidden =
      this.kind === 'line' ||
      this.kind === 'rectangle' ||
      this.kind === 'circle' ||
      this.kind === 'polygon' ||
      !this.row?.vertices.length;
    this.dimensions.toggle.disabled = this.committing;
    this.dimensions.root.inert = this.committing;
    const name = this.kind[0].toUpperCase() + this.kind.slice(1);
    const stage = !this.row
      ? 'Preparing shape'
      : this.committing
        ? 'Finishing shape'
        : this.errorMessage
          ? 'Check the shape'
          : this.phase === 'start'
            ? `1 · ${name} ${radial ? 'centre' : 'start'}`
            : this.kind === 'line'
              ? '2 · Line finish'
              : radial
                ? '2 · ' + name + ' radius'
                : '2 · Opposite corner';
    const instruction = !this.row
      ? 'Wait for the shape controls.'
      : this.committing
        ? 'Checking and placing the final shape…'
        : !this.dimensions.root.hidden
          ? this.kind === 'line'
            ? 'Enter length and angle. Positive angles turn counterclockwise from the right.'
            : this.kind === 'polygon'
              ? 'Enter the radius and angle to the first vertex.'
              : this.kind === 'circle'
                ? 'Enter the radius from the centre.'
                : 'Enter width and height. Negative values extend left or up from the first corner.'
          : this.errorMessage
            ? 'Cancel and restart if the start point could not be accepted.'
            : this.phase === 'start'
              ? radial
                ? 'Click the centre or drag from centre to rim.'
                : 'Click the start point, or drag to the finish point.'
              : this.kind === 'polygon'
                ? 'Click the first vertex or enter a radius and angle.'
                : this.kind === 'circle'
                  ? 'Click the rim or enter a radius.'
                  : 'Click the finish point or enter dimensions.';
    this.panel.update({
      active: this.active,
      stage,
      instruction,
      error: this.errorMessage,
      feedback: this.previews.busy
        ? 'Checking the latest point…'
        : this.row?.snap
          ? `${this.row.snap} snap`
          : '',
    });
    this.changed();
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
      (this.kind === 'rectangle' || this.kind === 'circle') &&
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
        this.dimensions.lineSnap.value &&
        !point.suppressed &&
        !point.exact &&
        this.row?.vertices.length
          ? { line_snap: { mode: this.dimensions.lineSnap.value, tolerance_um: point.tolerance } }
          : {}),
        ...(this.kind === 'polygon' ? { sides: Number(this.dimensions.polygonSides.value) } : {}),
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
    this.controls();
    const generation = this.generation;
    try {
      const reply = await send({ type: 'begin_path', context, primitive });
      if (generation !== this.generation) return;
      this.row = reply.path;
      this.shell.inspector.inert = true;
      this.gesture = new TwoPointTool(this.shell.svg, {
        polygonSides: primitive === 'polygon' ? this.dimensions.polygonSides : undefined,
        dimensionShape: primitive !== 'ellipse' ? primitive : undefined,
        dimensionPoint: primitive !== 'ellipse' ? (p) => [p.x, p.y] : undefined,
        point: (event) => this.drawing.pointerPosition(event),
        begin: (point) => {
          this.phase = 'finish';
          this.errorMessage = '';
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
              this.errorMessage = errorText(error);
              this.drawing.clearPreview();
              this.report(this.errorMessage, true);
              this.controls();
            });
          this.controls();
        },
        preview: (_start, end, offsets) => {
          if (!this.dimensions.root.hidden || this.committing) return;
          this.valid = false;
          this.previews.propose({ ...end, offsets });
        },
        finish: () =>
          this.dimensions.root.hidden ? this.finish(generation) : Promise.resolve(true),
        cancel: () => {
          if (!this.committing) this.cancel();
        },
        phase: () => {
          this.phase = 'finish';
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
          this.controls();
        },
      });
      this.shell.svg.dataset.primitiveTool = primitive;
      this.status(`Click start, then finish ${primitive} · Drag also works · Escape cancels`);
      this.controls();
      this.shell.canvas.focus();
    } catch (error) {
      if (generation === this.generation) {
        this.clear();
        this.status(errorText(error), true);
      }
    }
  }
  private toggleDimensions() {
    if (!this.row?.vertices[0] || this.committing) return;
    this.errorMessage = '';
    if (this.dimensions.root.hidden) {
      this.dimensions.open(this.kind, this.row.vertices[0], [this.row.x, this.row.y]);
    } else {
      this.dimensions.close();
      this.shell.canvas.focus();
    }
    this.controls();
  }
  private async placeDimensions() {
    if (!this.row?.vertices[0] || this.committing) return;
    try {
      const [x, y] = this.dimensions.endpoint(this.row.vertices[0]);
      this.valid = false;
      this.previews.propose({ x, y, exact: true, tolerance: 0 });
      await this.finish(this.generation);
    } catch (error) {
      this.errorMessage = errorText(error);
      this.controls();
    }
  }
  private async finish(generation: number) {
    this.committing = true;
    this.controls();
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
      const repeat = this.repeat.checked;
      const capture = this.capture;
      this.clear();
      await this.apply(reply);
      if (this.active) return true;
      this.select(target);
      this.status(
        `${this.kind[0].toUpperCase() + this.kind.slice(1)} created · one undo operation`,
      );
      if (repeat) {
        const next = this.continuation.resume(capture, reply);
        if (next) await this.begin(next.context, this.kind);
      }
      return true;
    } catch (error) {
      if (generation === this.generation) {
        this.errorMessage = errorText(error);
        this.report(this.errorMessage, true);
      }
      return false;
    } finally {
      if (generation === this.generation) {
        this.committing = false;
        this.controls();
      }
    }
  }
  private accept(reply: Reply) {
    if (!this.active || !reply.path) return;
    this.row = reply.path;
    this.errorMessage = '';
    this.valid = true;
    if (this.row.vertices[0])
      this.gesture?.showDimensions(this.row.vertices[0], [this.row.x, this.row.y]);
    this.drawing.previewPlacement(this.row);
    if (this.kind === 'line' && this.row.vertices[0]) {
      paintLineAlignmentGuide(this.shell.svg, this.row.vertices[0], [this.row.x, this.row.y]);
    }
    this.controls();
  }
  key(event: KeyboardEvent) {
    if (!this.active) return false;
    if (
      this.kind !== 'rectangle' &&
      this.kind !== 'line' &&
      this.kind !== 'circle' &&
      this.kind !== 'polygon' &&
      event.key === 'Tab' &&
      !event.shiftKey &&
      !event.repeat &&
      this.dimensions.root.hidden &&
      this.phase === 'finish' &&
      !this.committing
    ) {
      event.preventDefault();
      const generation = this.generation;
      void this.tail.then(() => {
        if (generation === this.generation && this.dimensions.root.hidden) this.toggleDimensions();
      });
      return true;
    }
    if (event.key === 'Escape' && !this.committing) {
      event.preventDefault();
      this.cancel();
    }
    return true;
  }
  clear() {
    this.dimensions.close();
    this.dimensions.resetLineSnap();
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
    this.phase = 'start';
    this.errorMessage = '';
    this.previewMessage = '';
    this.tail = Promise.resolve();
    this.previews.reset();
    if (active) {
      this.shell.inspector.inert = false;
      this.drawing.clearPreview();
    }
    this.controls();
  }
}
