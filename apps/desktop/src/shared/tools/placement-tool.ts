import type { PlacementContinuation } from './placement-continuation';
import { PlacementPanel } from './placement-panel';
import { gridInput } from '../drawing/grid';
/** Transient new-text placement; the bridge owns identity, validation, defaults and snapping. */
import { dimension, readDimension, writeDimension } from '../controls/dimensions';
import type { TextPlacementRow, Context, Reply, Target } from '../../bridge/types';
import type { Shell } from '../../workspace/shell';
import type { DrawingCanvas } from '../../canvas';
import { element } from '../controls/ui';
import { applyTextKey } from '../../text';
import { TextContentEditor } from '../text/text-content';
import { PreviewQueue } from './preview-queue';
import { send, inputId, errorText } from '../../bridge/transport';
export interface PlacementStart {
  text: string;
  position: [string, string];
  device?: string | null;
  connector?: string | null;
  symbol?: string | null;
  mapping?: import('../../bridge/types').PinBinding[];
}
export interface PlacementOptions {
  kind: 'annotation' | 'symbol';
  name: string;
  field: string;
  action: string;
}
const annotationOptions: PlacementOptions = {
  kind: 'annotation',
  name: 'Annotation',
  field: 'Annotation text',
  action: 'drawing.label.create',
};
/** Shared text-bearing placement interaction for sheet annotations and device symbols. */
export class PlacementTool {
  active = false;
  get actionId() {
    return this.options.kind === 'symbol' && this.initial?.device
      ? 'drawing.symbol.place'
      : this.options.action;
  }
  private generation = 0;
  private row: TextPlacementRow | null = null;
  private previews: PreviewQueue<object, Reply>;
  private committing = false;
  private composing = false;
  private initial: PlacementStart | undefined;
  private valid = false;
  private errorMessage = '';
  private previewMessage = '';
  private panel: PlacementPanel;
  private suppressed = false;
  private pointer: { x: string; y: string; tolerance: number } | null = null;
  private bar = element('div', 'move-bar annotation-bar moving');
  private text: HTMLInputElement | HTMLTextAreaElement;
  private x = element('input', 'move-coordinate');
  private y = element('input', 'move-coordinate');
  private applyButton = element('button', 'plain', 'Apply');
  private cancelButton = element('button', 'plain', 'Cancel');
  private anotherButton = element('button', 'plain', 'Place another');
  constructor(
    private shell: Shell,
    private drawing: DrawingCanvas,
    private apply: (reply: Reply) => Promise<void>,
    private status: (text: string, error?: boolean) => void,
    private changed: () => void,
    private select: (target: Target) => void,
    private cancelAction: () => void,
    private options: PlacementOptions = annotationOptions,
    private continuation?: PlacementContinuation,
  ) {
    this.previews = new PreviewQueue(
      send,
      (reply) => this.accept(reply),
      (error) => {
        this.valid = false;
        this.errorMessage = errorText(error);
        this.drawing.clearPreview();
        this.previewStatus(errorText(error), true);
      },
      () => this.controls(),
    );
    this.bar.className = `move-bar single-placement-bar ${options.kind}-bar moving`;
    this.text =
      options.kind === 'symbol'
        ? element('input')
        : new TextContentEditor([{ kind: 'literal', value: '' }], () => {}, {
            literal: true,
            label: 'Annotation text',
            className: 'annotation-text',
            rows: 2,
          }).textarea;
    this.text.className = `placement-text ${options.kind === 'annotation' ? 'annotation-text' : 'symbol-designation-input'}`;
    this.text.setAttribute('aria-label', options.field);
    this.text.placeholder = options.field;
    dimension(this.x, `${options.name} X (µm)`);
    dimension(this.y, `${options.name} Y (µm)`);
    for (const input of [this.text, this.x, this.y]) {
      if (input !== this.text) input.inputMode = 'numeric';
      input.addEventListener('input', (e) => {
        if ((e as InputEvent).isComposing) return;
        if (input !== this.text) this.pointer = null;
        this.errorMessage = '';
        this.queue();
      });
      input.addEventListener('compositionstart', () => {
        this.composing = true;
        this.controls();
      });
      input.addEventListener('compositionend', () => {
        this.composing = false;
        this.errorMessage = '';
        this.queue();
      });
      input.addEventListener('keydown', (raw) => {
        const e = raw as KeyboardEvent;
        if (e.isComposing) return;
        if (
          e.repeat &&
          (e.key === 'Escape' ||
            (e.key === 'Enter' &&
              (input !== this.text || options.kind === 'symbol' || e.ctrlKey || e.metaKey)))
        ) {
          e.preventDefault();
          return;
        }
        if (
          (input === this.text && applyTextKey(e)) ||
          ((input !== this.text || options.kind === 'symbol') && e.key === 'Enter')
        ) {
          e.preventDefault();
          void this.commit();
        }
        if (e.key === 'Escape' && !this.committing) {
          e.preventDefault();
          this.cancelAction();
        }
      });
    }
    this.applyButton.addEventListener('click', () => void this.commit());
    this.anotherButton.title =
      'Place this preview and prepare another. Apply places once and finishes.';
    this.anotherButton.addEventListener('click', () => void this.commit(true));
    this.anotherButton.addEventListener('keydown', (e) => {
      if ((e.repeat || e.isComposing) && ['Enter', ' '].includes(e.key)) e.preventDefault();
    });
    this.cancelButton.addEventListener('click', () => this.cancelAction());
    this.panel = new PlacementPanel(
      this.bar,
      this.text,
      this.x,
      this.y,
      this.applyButton,
      this.cancelButton,
      options.kind === 'symbol',
      this.anotherButton,
    );
    shell.placement.append(this.bar);
    this.controls();
  }
  private controls() {
    this.bar.hidden = !this.active;
    this.shell.placement.classList.toggle('single-placement-active', this.active);
    for (const node of [this.text, this.x, this.y, this.cancelButton])
      node.disabled = this.committing || !this.row;
    this.applyButton.disabled =
      !this.valid || this.previews.busy || this.committing || this.composing;
    this.anotherButton.disabled = this.applyButton.disabled || !this.continuation;
    this.panel.update({
      active: this.active,
      ready: !!this.row,
      content: !!this.text.value.trim(),
      valid: this.valid,
      previewing: this.previews.busy,
      committing: this.committing,
      error: this.errorMessage,
      snap: this.row?.snap
        ? `${this.row.snap} snap · ${(this.row.chosen ?? 0) + 1}/${this.row.candidates}`
        : null,
    });
    if (this.errorMessage && !this.text.value.trim())
      this.text.setAttribute('aria-invalid', 'true');
    else this.text.removeAttribute('aria-invalid');
    this.applyButton.title =
      this.errorMessage ||
      (!this.row
        ? 'Preparing placement'
        : this.committing
          ? 'Finishing placement'
          : this.previews.busy
            ? 'Checking the latest placement'
            : !this.valid
              ? 'Complete valid content and position first'
              : 'Place the current preview');
    this.applyButton.setAttribute('aria-description', this.applyButton.title);
    if (this.active) {
      this.shell.inspector.inert = true;
    }
    this.changed();
  }
  async begin(context: Context, initial?: PlacementStart) {
    this.clear();
    this.active = true;
    this.initial = initial;
    this.text.value = initial?.text ?? '';
    this.text.readOnly = this.options.kind === 'symbol' && !!initial?.device;
    writeDimension(this.x, initial?.position[0] ?? '0');
    writeDimension(this.y, initial?.position[1] ?? '0');
    const generation = this.generation;
    this.controls();
    try {
      const reply = await send(
        this.options.kind === 'annotation'
          ? { type: 'begin_annotation', context }
          : {
              type: 'begin_symbol',
              context,
              device: initial?.device ?? null,
              designation: initial?.text ?? '',
              symbol: initial?.symbol ?? null,
              connector: initial?.connector ?? null,
              mapping: initial?.mapping ?? null,
              position: initial?.position ?? ['0', '0'],
            },
      );
      if (generation !== this.generation) return;
      this.accept(reply);
      if (this.options.kind === 'annotation') {
        this.text.focus();
        if (initial) this.queue();
      } else {
        this.shell.canvas.focus();
        this.queue();
      }
      this.drawing.movement = {
        point: (x, y, tolerance) => {
          if (this.pointer?.x === x && this.pointer.y === y && this.pointer.tolerance === tolerance)
            return;
          this.pointer = { x, y, tolerance };
          this.queue();
        },
        commit: () => void this.commit(this.options.kind === 'symbol' && !this.initial?.device),
      };
    } catch (error) {
      if (generation === this.generation) {
        this.clear();
        this.status(errorText(error), true);
      }
    }
  }
  private queue(candidate: number | null = null) {
    if (!this.active || !this.row || this.committing) return;
    this.valid = false;
    this.previews.propose({
      type: `preview_${this.options.kind}`,
      session: this.row.session,
      placement: {
        grid: gridInput(),
        text: this.text.value,
        x: this.pointer?.x ?? readDimension(this.x),
        y: this.pointer?.y ?? readDimension(this.y),
        exact: !this.pointer,
        suppressed: this.suppressed,
        candidate,
        tolerance_um: this.pointer?.tolerance ?? 0,
      },
    });
    this.controls();
  }
  private accept(reply: Reply) {
    const row = this.options.kind === 'annotation' ? reply.annotation : reply.symbol_placement;
    if (!row) throw new Error(`Missing ${this.options.name} proposal`);
    this.row = row;
    this.errorMessage = '';
    this.valid = this.row.valid;
    if (document.activeElement !== this.x) writeDimension(this.x, this.row.x);
    if (document.activeElement !== this.y) writeDimension(this.y, this.row.y);
    this.drawing.previewPlacement(this.row);
    this.previewStatus(
      !this.row.valid
        ? `Enter ${this.options.field.toLowerCase()}, then position it`
        : this.row.snap
          ? `${this.row.snap} snap · ${(this.row.chosen ?? 0) + 1}/${this.row.candidates}`
          : this.options.kind === 'symbol'
            ? 'Symbol preview · Click the drawing sheet to place · Escape cancels'
            : `${this.options.name} preview · Apply or Escape to cancel`,
    );
    this.controls();
  }
  private previewStatus(message: string, error = false) {
    const key = `${error}:${message}`;
    if (key === this.previewMessage) return;
    this.previewMessage = key;
    this.status(message, error);
  }
  async commit(another = false) {
    if (!this.active || !this.row || this.committing || this.composing) return;
    const generation = this.generation;
    this.committing = true;
    this.controls();
    await this.previews.drain();
    if (generation !== this.generation || !this.active) return;
    if (!this.valid || !this.row) {
      this.committing = false;
      this.controls();
      return;
    }
    this.controls();
    const target = this.row.scene[0].target;
    const initial = this.initial;
    const text = this.text.value;
    const position: [string, string] = [this.row.x, this.row.y];
    const capture = another ? (this.continuation?.capture() ?? null) : null;
    try {
      const reply = await send({
        type: `commit_${this.options.kind}`,
        token: this.row.token,
        input: inputId(),
      });
      if (generation !== this.generation) {
        await this.apply(reply);
        return;
      }
      this.clear();
      await this.apply(reply);
      this.select(target);
      this.status(`${this.options.name} created · one undo operation`);
      if (another && this.continuation) {
        const next = this.continuation.resume(capture, reply);
        if (next)
          await this.begin(
            next.context,
            this.options.kind === 'symbol'
              ? this.continuation.symbol(initial, text, position, next.snapshot)
              : { text, position },
          );
      }
    } catch (error) {
      this.clear();
      this.status(errorText(error), true);
    }
    this.shell.canvas.focus();
  }
  key(event: KeyboardEvent): boolean {
    if (!this.active || event.isComposing || this.composing) return false;
    if (event.repeat) {
      event.preventDefault();
      return true;
    }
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
    if (event.key === 'Tab' && this.pointer) {
      event.preventDefault();
      if (this.valid && this.row?.candidates)
        this.queue(((this.row.chosen ?? -1) + 1) % this.row.candidates);
    }
    if (event.key === 'Alt' && !this.suppressed) {
      this.suppressed = true;
      this.queue();
    }
    return true;
  }
  releaseAlt() {
    if (this.suppressed) {
      this.suppressed = false;
      this.queue();
    }
  }
  clear() {
    const wasActive = this.active;
    this.generation++;
    this.active = false;
    this.row = null;
    this.initial = undefined;
    this.previews.reset();
    this.committing = false;
    this.composing = false;
    this.valid = false;
    this.errorMessage = '';
    this.previewMessage = '';
    this.suppressed = false;
    this.pointer = null;
    if (wasActive) {
      this.drawing.movement = null;
      this.drawing.clearPreview();
      this.shell.inspector.inert = false;
    }
    this.controls();
  }
}
