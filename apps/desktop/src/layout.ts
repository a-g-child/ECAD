import { CanvasToolPanel, exactPositionFields } from './shared/tools/canvas-tool-panel';
/** Reviewed exact layout; Rust owns pivots, alignment, spacing and proposed geometry. */
import { dimension, readDimension, writeDimension } from './shared/controls/dimensions';
import type { Context, Reply, TransformRow } from './bridge/types';
import type { Shell } from './workspace/shell';
import type { DrawingCanvas } from './canvas';
import { element } from './shared/controls/ui';
import { send, inputId, errorText } from './bridge/transport';
export class LayoutTool {
  active = false;
  private generation = 0;
  private row: TransformRow | null = null;
  private kind = 'rotate';
  private valid = false;
  private pumping = false;
  private committing = false;
  private pending: object | null = null;
  private bar = element('div', 'move-bar layout-bar moving');
  private x = element('input', 'move-coordinate');
  private y = element('input', 'move-coordinate');
  private coordinates = exactPositionFields(this.x, this.y, 'Exact pivot');
  private panel: CanvasToolPanel;
  private errorMessage = '';
  private previewMessage = '';
  private operation = element('select', 'layout-operation');
  private applyButton = element('button', 'plain', 'Apply');
  private cancelButton = element('button', 'plain', 'Cancel');
  constructor(
    private shell: Shell,
    private drawing: DrawingCanvas,
    private apply: (reply: Reply) => Promise<void>,
    private status: (text: string, error?: boolean) => void,
    private changed: () => void,
    private cancelAction: () => void,
  ) {
    dimension(this.x, 'Pivot X (µm)');
    dimension(this.y, 'Pivot Y (µm)');
    this.operation.setAttribute('aria-label', 'Transform operation');
    for (const input of [this.x, this.y]) {
      input.inputMode = 'numeric';
      const edited = () => {
        this.errorMessage = '';
        this.queue();
      };
      input.addEventListener('input', (event) => {
        if (!(event as InputEvent).isComposing) edited();
      });
      input.addEventListener('compositionend', edited);
      input.addEventListener('keydown', (e) => {
        if (e.isComposing) return;
        if (e.repeat && ['Enter', 'Escape'].includes(e.key)) {
          e.preventDefault();
          return;
        }
        if (e.key === 'Enter') {
          e.preventDefault();
          void this.commit();
        }
        if (e.key === 'Escape' && !this.committing) {
          e.preventDefault();
          this.cancelAction();
        }
      });
    }
    this.operation.addEventListener('change', () => {
      this.errorMessage = '';
      this.queue();
    });
    this.applyButton.addEventListener('click', () => void this.commit());
    this.cancelButton.addEventListener('click', () => this.cancelAction());
    const operation = element('label', 'placement-coordinate-fields', 'Operation');
    operation.append(this.operation);
    this.panel = new CanvasToolPanel(this.bar, {
      content: [operation, this.coordinates],
      fields: [this.operation, this.x, this.y],
      actions: [this.applyButton, this.cancelButton],
      hint: 'Enter: Apply · Escape: Cancel',
    });
    shell.placement.append(this.bar);
    this.controls();
  }
  private controls() {
    this.bar.hidden = !this.active;
    this.shell.placement.classList.toggle('layout-active', this.active);
    this.shell.app.querySelector('[data-tool="select"]')?.classList.toggle('active', !this.active);
    for (const name of ['rotate', 'mirror', 'align', 'distribute'])
      this.shell.app
        .querySelector(`.tool[data-action="drawing.selection.${name}"]`)
        ?.classList.toggle('active', this.active && this.kind === name);
    for (const node of [this.x, this.y, this.operation, this.cancelButton])
      node.disabled = this.committing || !this.row;
    this.applyButton.disabled = !this.valid || this.pumping || !!this.pending || this.committing;
    const labels: Record<string, string> = {
      rotate: 'rotation',
      mirror: 'mirror',
      align: 'origin alignment',
      distribute: 'origin distribution',
    };
    const checking = this.pumping || !!this.pending;
    const instructions: Record<string, string> = {
      rotate: 'Choose a quarter-turn and an explicit pivot, then review the preview and Apply.',
      mirror: 'Choose an axis through the explicit pivot, then review the preview and Apply.',
      align: 'Choose the axis and exact coordinate for the selected origins, then Apply.',
      distribute:
        'Choose the axis. Origins are spaced equally between the retained outermost origins.',
    };
    this.panel.update({
      active: this.active,
      stage: !this.row
        ? 'Preparing layout'
        : this.committing
          ? 'Applying layout'
          : this.errorMessage
            ? 'Check the layout'
            : this.valid && !this.row.changed
              ? 'Layout already matches'
              : `Review ${labels[this.kind]}`,
      instruction: this.errorMessage
        ? 'Correct the exact coordinates or operation, or cancel.'
        : this.committing
          ? 'Finishing the captured layout…'
          : this.valid && !this.row?.changed
            ? 'Apply to close without changing the document, or adjust the operation.'
            : instructions[this.kind],
      error: this.errorMessage,
      feedback: checking
        ? 'Checking the latest layout…'
        : this.valid
          ? this.row?.changed
            ? 'Preview only · Apply commits one undo operation'
            : 'No document changes · redo is preserved'
          : '',
    });
    this.applyButton.title =
      this.errorMessage ||
      (this.committing
        ? 'Applying the captured layout'
        : checking
          ? 'Checking the latest layout'
          : !this.valid
            ? 'Prepare a valid layout first'
            : 'Apply the captured layout preview');
    this.applyButton.setAttribute('aria-description', this.applyButton.title);
    if (this.active) {
      this.shell.inspector.inert = true;
    }
    this.changed();
  }
  async begin(context: Context, kind: string) {
    this.clear();
    this.active = true;
    this.kind = kind;
    const generation = this.generation;
    const policies: Record<string, string[][]> = {
      rotate: [
        ['rotate_90', '90° clockwise'],
        ['rotate_180', '180°'],
        ['rotate_270', '90° anticlockwise'],
      ],
      mirror: [
        ['mirror_vertical', 'Vertical axis'],
        ['mirror_horizontal', 'Horizontal axis'],
      ],
      align: [
        ['align_x', 'X origins'],
        ['align_y', 'Y origins'],
      ],
      distribute: [
        ['distribute_x', 'X spacing'],
        ['distribute_y', 'Y spacing'],
      ],
    };
    const options = policies[kind];
    const arrange = kind === 'align' || kind === 'distribute';
    this.bar.dataset.kind = kind;
    this.operation.setAttribute(
      'aria-label',
      kind === 'align'
        ? 'Alignment axis'
        : kind === 'distribute'
          ? 'Distribution axis'
          : 'Transform operation',
    );
    dimension(this.x, kind === 'align' ? 'Alignment coordinate (µm)' : 'Pivot X (µm)');
    this.coordinates.hidden = kind === 'distribute';
    this.coordinates.querySelector('summary')!.textContent = arrange
      ? 'Exact alignment coordinate'
      : 'Exact pivot';
    this.y.parentElement!.hidden = arrange;
    this.operation.replaceChildren(
      ...options.map(([value, text]) => {
        const option = element('option', '', text);
        option.value = value;
        return option;
      }),
    );
    this.controls();
    try {
      const reply = await send({
        type: 'begin_transform',
        context,
        reference: context.selection[0],
        kind,
      });
      if (generation !== this.generation) return;
      this.accept(reply);
      this.shell.canvas.focus();
      this.drawing.movement = { point: () => {}, commit: () => void this.commit() };
    } catch (error) {
      if (generation === this.generation) {
        this.clear();
        this.status(errorText(error), true);
      }
    }
  }
  private queue() {
    if (!this.active || !this.row || this.committing) return;
    this.valid = false;
    this.pending = {
      type: 'preview_transform',
      session: this.row.session,
      x: readDimension(this.x),
      y: readDimension(this.y),
      operation: this.operation.value,
    };
    this.controls();
    void this.pump();
  }
  private async pump() {
    if (this.pumping) return;
    this.pumping = true;
    const generation = this.generation;
    try {
      while (this.pending && generation === this.generation) {
        const request = this.pending;
        this.pending = null;
        try {
          const reply = await send(request);
          if (generation === this.generation && !this.pending) this.accept(reply);
        } catch (error) {
          if (generation === this.generation && !this.pending) {
            this.valid = false;
            this.drawing.clearPreview();
            this.errorMessage = errorText(error);
            this.previewStatus(this.errorMessage, true);
          }
        }
      }
    } finally {
      this.pumping = false;
      this.controls();
      if (this.pending) void this.pump();
    }
  }
  private accept(reply: Reply) {
    if (!reply.transform) throw new Error('Missing transform preview');
    this.row = reply.transform;
    this.valid = this.row.valid;
    this.errorMessage = this.valid ? '' : (reply.message ?? 'The proposed layout is invalid');
    if (document.activeElement !== this.x) writeDimension(this.x, this.row.x);
    if (document.activeElement !== this.y) writeDimension(this.y, this.row.y);
    const pivot = this.kind === 'rotate' || this.kind === 'mirror';
    this.drawing.preview(
      this.row.scene,
      pivot && this.row.valid
        ? { position: [Number(this.row.x) / 1000, Number(this.row.y) / 1000] }
        : undefined,
    );
    const labels: Record<string, string> = {
      rotate: 'Rotation',
      mirror: 'Mirror',
      align: 'Origin alignment',
      distribute: 'Origin distribution',
    };
    this.previewStatus(
      reply.message ??
        (this.row.changed
          ? `${labels[this.kind]} preview · Apply or Escape to cancel`
          : 'Layout already matches · Apply to close without document changes'),
      !this.row.valid,
    );
    this.controls();
  }
  private previewStatus(message: string, error = false) {
    const key = `${error}:${message}`;
    if (key === this.previewMessage) return;
    this.previewMessage = key;
    this.status(message, error);
  }
  async commit() {
    if (!this.active || !this.valid || this.pumping || this.pending || !this.row || this.committing)
      return;
    const changed = this.row.changed;
    const kind = this.kind;
    this.committing = true;
    this.controls();
    try {
      const reply = await send({
        type: 'commit_transform',
        token: this.row.token,
        input: inputId(),
      });
      this.clear();
      await this.apply(reply);
      this.status(
        !changed
          ? 'Layout already matches · no document changes'
          : kind === 'align'
            ? 'Origins aligned · one undo operation'
            : kind === 'distribute'
              ? 'Origins distributed · one undo operation'
              : 'Selection transformed · one undo operation',
      );
    } catch (error) {
      this.clear();
      this.status(errorText(error), true);
    }
    this.shell.canvas.focus();
  }
  key(event: KeyboardEvent): boolean {
    if (!this.active) return false;
    if (this.committing) {
      event.preventDefault();
      return true;
    }
    if (event.key === 'Escape') {
      event.preventDefault();
      this.cancelAction();
    }
    if (event.key === 'Enter') {
      event.preventDefault();
      void this.commit();
    }
    return true;
  }
  clear() {
    const wasActive = this.active;
    this.generation++;
    this.active = false;
    this.row = null;
    this.valid = false;
    this.committing = false;
    this.pending = null;
    this.errorMessage = this.previewMessage = '';
    if (wasActive) {
      this.drawing.movement = null;
      this.drawing.clearPreview();
      this.shell.inspector.inert = false;
    }
    this.controls();
  }
}
