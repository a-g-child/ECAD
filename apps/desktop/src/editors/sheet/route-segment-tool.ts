import { CanvasToolPanel, exactCoordinateFields } from '../../shared/tools/canvas-tool-panel';
import { gridInput } from '../../shared/drawing/grid';
/** Transient segment editing; the application owns geometry and the closed commit proposal. */
import type { Context, Reply, RouteSegmentRow } from '../../bridge/types';
import type { Shell } from '../../workspace/shell';
import type { DrawingCanvas } from '../../canvas';
import type { DragPlacement, PointerPosition } from '../../canvas-input';
import { element } from '../../shared/controls/ui';
import { dimension, readDimension, writeDimension } from '../../shared/controls/dimensions';
import { PreviewQueue } from '../../shared/tools/preview-queue';
import { send, inputId, errorText } from '../../bridge/transport';
export class RouteSegmentTool {
  active = false;
  private generation = 0;
  private row: RouteSegmentRow | null = null;
  private valid = false;
  private committing = false;
  private dragging = false;
  private choosing = false;
  private errorMessage = '';
  private previewMessage = '';
  private removing = false;
  private selectionPoints: [number, number][] = [];
  private panel: CanvasToolPanel;
  private bar = element('div', 'move-bar route-segment-bar moving');
  private segment = element('select', 'move-reference');
  private coordinate = element('input', 'move-coordinate');
  private axis = element('span');
  private y = element('input', 'move-coordinate');
  private coordinatesPanel = exactCoordinateFields('Exact geometry', [
    { label: this.axis, input: this.coordinate },
    { label: 'Y', input: this.y },
  ]);
  private applyButton = element('button', 'plain', 'Apply');
  private removeButton = element('button', 'plain', 'Collapse section');
  private cancelButton = element('button', 'plain', 'Cancel');
  private previews: PreviewQueue<object, Reply>;
  constructor(
    private owner: {
      shell: Shell;
      drawing: DrawingCanvas;
      apply: (reply: Reply) => Promise<void>;
      controls: () => void;
      status: (text: string, error?: boolean) => void;
      cancel: () => void;
    },
  ) {
    dimension(this.coordinate, 'Wire segment coordinate (µm)');
    this.segment.setAttribute('aria-label', 'Wire segment');
    dimension(this.y, `${this.noun} vertex Y (µm)`);
    this.previews = new PreviewQueue(
      send,
      (reply) => this.accept(reply),
      (error) => {
        this.valid = false;
        owner.drawing.clearPreview();
        this.errorMessage = errorText(error);
        this.report(this.errorMessage, true);
      },
      () => this.controls(),
    );
    for (const input of [this.coordinate, this.y]) {
      input.addEventListener('input', (event) => {
        if (!(event as InputEvent).isComposing) this.coordinates();
      });
      input.addEventListener('compositionend', () => this.coordinates());
    }
    this.y.addEventListener('keydown', (event) => {
      if (!event.isComposing) this.key(event);
    });
    this.coordinate.addEventListener('keydown', (event) => {
      if (!event.isComposing) this.key(event);
    });
    this.segment.addEventListener('change', () => {
      void this.choose();
    });
    this.removeButton.addEventListener('click', () => void this.remove());
    this.applyButton.addEventListener('click', () => void this.commit());
    this.cancelButton.addEventListener('click', () => {
      if (!this.committing) owner.cancel();
    });
    const selection = element('label', 'placement-coordinate-fields', 'Part');
    selection.append(this.segment);
    this.panel = new CanvasToolPanel(this.bar, {
      content: [selection, this.coordinatesPanel],
      fields: [this.segment, this.coordinate, this.y],
      actions: [this.removeButton, this.applyButton, this.cancelButton],
      hint: 'Drag: release to apply · Enter: Apply · Escape: Cancel · Pins stay fixed',
    });
    owner.shell.placement.append(this.bar);
    this.controls();
  }
  private get noun() {
    return this.row?.cable ? 'Cable' : 'Wire';
  }
  private controls() {
    this.bar.hidden = !this.active || this.dragging;
    this.owner.shell.placement.classList.toggle('route-segment-active', this.active);
    this.owner.shell.inspector.inert = this.active;
    this.segment.disabled =
      this.coordinate.disabled =
      this.y.disabled =
        this.dragging || this.choosing || this.committing || !this.row;
    this.segment.disabled ||= !!this.row?.group_count;
    this.applyButton.disabled =
      !this.valid || this.previews.busy || this.choosing || this.committing;
    this.cancelButton.disabled = this.committing;
    this.removeButton.disabled =
      !this.row ||
      this.row.vertex !== null ||
      !!this.row.group_count ||
      this.dragging ||
      this.choosing ||
      this.committing ||
      this.previews.busy;

    const vertex = this.row?.vertex != null || !!this.row?.group_count;
    const checking = this.previews.busy || this.choosing;
    this.panel.update({
      active: this.active,
      hint: `Drag: release to apply · Enter: Apply · Escape: Cancel · ${this.row?.cable ? 'Connector ends' : 'Pins'} stay fixed`,
      stage: !this.row
        ? `Preparing ${this.noun.toLowerCase()} path`
        : this.committing
          ? `Applying ${this.noun.toLowerCase()} path`
          : this.errorMessage
            ? 'Check the geometry'
            : this.removing
              ? 'Review segment removal'
              : this.row.group_count
                ? 'Review segment group'
                : vertex
                  ? 'Review interior vertex'
                  : 'Review segment',
      instruction: this.dragging
        ? 'Release to apply the latest valid preview, or Escape to cancel.'
        : this.row?.group_count
          ? 'Set shared X/Y offsets, then Apply. Horizontal spans shift vertically; vertical spans shift horizontally. Pins stay fixed.'
          : this.removing
            ? `Review the reconnected path, then Apply. Both ${this.row?.cable ? 'connector' : 'terminal'} positions stay fixed.`
            : vertex
              ? `Set the interior vertex X/Y position, then Apply. ${this.row?.cable ? 'Connector ends' : 'Attached endpoint pins'} stay fixed.`
              : `Set the segment ${this.row?.horizontal ? 'Y' : 'X'} coordinate, then Apply. Only drawing geometry changes.`,
      error: this.errorMessage,
      feedback: checking
        ? `Checking the latest ${this.noun.toLowerCase()} path…`
        : this.valid
          ? `Preview only · ${this.row?.cable ? 'cable and core mappings' : 'conductor identity and electrical endpoints'} stay unchanged`
          : '',
    });
    this.applyButton.title =
      this.errorMessage ||
      (this.committing
        ? `Applying the captured ${this.noun.toLowerCase()} path`
        : checking
          ? 'Checking the latest geometry'
          : !this.valid
            ? 'Prepare valid route geometry first'
            : 'Apply the captured route preview');
    this.applyButton.setAttribute('aria-description', this.applyButton.title);
    this.owner.controls();
  }
  async begin(context: Context, start?: PointerPosition) {
    this.clear();
    this.active = true;
    this.dragging = !!start;
    const generation = this.generation;
    this.controls();
    try {
      const reply = await send({
        type: 'route_segment',
        request: {
          operation: 'begin',
          context,
          start: start ? [start.x, start.y] : null,
          reference: start?.routeReference ?? null,
          vertex: start?.routeVertex ?? null,
          tolerance_um: start?.tolerance ?? 0,
        },
      });
      if (generation !== this.generation) return;
      this.accept(reply, true);
      this.owner.shell.canvas.focus();
    } catch (error) {
      if (generation !== this.generation) return;
      this.clear();
      this.owner.status(errorText(error), true);
    }
  }
  async beginDrag(context: Context, start: PointerPosition): Promise<DragPlacement | null> {
    const begun = this.begin(context, start);
    const generation = this.generation;
    await begun;
    if (!this.active || generation !== this.generation || !this.row) return null;
    const point = (p: PointerPosition) => {
      if (generation === this.generation)
        this.propose({
          kind: 'pointer',
          point: [p.x, p.y],
          grid: gridInput(),
          suppressed: p.suppressed ?? false,
          tolerance_um: p.tolerance,
        });
    };
    return {
      point,
      finish: async (p) => {
        if (generation !== this.generation) return;
        point(p);
        await this.previews.drain();
        if (generation !== this.generation) return;
        if (!this.valid) {
          const message = this.errorMessage || 'The wire cannot be moved there.';
          this.owner.cancel();
          this.owner.status(message, true);
        } else await this.commit();
      },
      cancel: () => {
        if (generation === this.generation) this.owner.cancel();
      },
    };
  }
  private coordinates() {
    this.errorMessage = '';
    this.removing = false;
    this.propose(
      this.row?.group_count
        ? { kind: 'position', point: [readDimension(this.coordinate), readDimension(this.y)] }
        : this.row?.vertex !== null && this.row?.vertex !== undefined
          ? {
              kind: 'position',
              point: [readDimension(this.coordinate) ?? '', readDimension(this.y) ?? ''],
            }
          : { kind: 'coordinate', value: readDimension(this.coordinate) ?? '' },
    );
  }
  private async remove() {
    if (this.removeButton.disabled || this.removing) return;
    this.errorMessage = '';
    this.removing = true;
    const generation = this.generation;
    this.propose({ kind: 'remove' });
    await this.previews.drain();
    if (generation === this.generation) await this.commit();
  }
  private propose(placement: object) {
    if (!this.active || !this.row || this.choosing || this.committing) return;
    this.valid = false;
    this.previews.propose({
      type: 'route_segment',
      request: { operation: 'preview', session: this.row.session, placement },
    });
  }
  private async choose() {
    if (!this.row || this.dragging || this.choosing || this.committing) return;
    const generation = this.generation,
      chosen = this.segment.value;
    this.valid = false;
    this.choosing = true;
    this.removing = false;
    this.errorMessage = '';
    this.controls();
    try {
      await this.previews.drain();
      if (generation !== this.generation || !this.row) return;
      const reply = await send({
        type: 'route_segment',
        request: {
          operation: 'choose',
          session: this.row.session,
          index: Number(chosen.replace('v:', '')),
          vertex: chosen.startsWith('v:'),
        },
      });
      if (generation === this.generation) this.accept(reply, true);
    } catch (error) {
      if (generation === this.generation) {
        this.valid = false;
        this.errorMessage = errorText(error);
        this.owner.drawing.clearPreview();
        this.report(this.errorMessage, true);
      }
    } finally {
      if (generation === this.generation) {
        this.choosing = false;
        this.controls();
      }
    }
  }
  private accept(reply: Reply, capture = false) {
    if (!reply.route_segment) throw new Error('Missing wire segment preview');
    this.row = reply.route_segment;
    this.segment.setAttribute('aria-label', `${this.noun} segment`);
    if (capture)
      this.selectionPoints =
        !this.row.group_count && this.row.vertex === null
          ? (this.row.scene[0]?.points.slice(this.row.segment, this.row.segment + 2) ?? [])
          : [];
    this.errorMessage = '';
    this.valid = true;
    this.segment.replaceChildren(
      ...Array.from({ length: this.row.segments }, (_, i) => {
        const option = element('option', '', `Segment ${i + 1}`);
        option.value = String(i);
        option.selected = i === this.row!.segment;
        return option;
      }),
      ...Array.from({ length: Math.max(0, this.row.segments - 1) }, (_, i) => {
        const option = element('option', '', `Vertex ${i + 2}`);
        option.value = `v:${i + 1}`;
        option.selected = this.row!.vertex === i + 1;
        return option;
      }),
    );
    if (this.row.group_count)
      this.segment.replaceChildren(
        element('option', '', `${this.row.group_count} selected segments`),
      );
    if (this.row.vertex !== null) this.segment.value = `v:${this.row.vertex}`;
    this.y.parentElement!.hidden = this.row.vertex === null && !this.row.group_count;
    if (this.row.group_count) this.segment.disabled = true;
    this.axis.textContent =
      this.row.vertex !== null || this.row.group_count ? 'X' : this.row.horizontal ? 'Y' : 'X';
    dimension(
      this.coordinate,
      this.row.group_count
        ? 'Segment group X (µm)'
        : this.row.vertex !== null
          ? `${this.noun} vertex X (µm)`
          : `${this.noun} segment ${this.axis.textContent} (µm)`,
    );
    if (document.activeElement !== this.coordinate)
      writeDimension(
        this.coordinate,
        this.row.vertex !== null || this.row.group_count
          ? this.row.position[0]
          : this.row.coordinate,
      );
    if (document.activeElement !== this.y) writeDimension(this.y, this.row.position[1]);
    dimension(this.y, this.row.group_count ? 'Segment group Y (µm)' : `${this.noun} vertex Y (µm)`);
    this.owner.drawing.preview(this.row.scene);
    if (this.selectionPoints.length === 2) {
      const marker = document.createElementNS('http://www.w3.org/2000/svg', 'polyline');
      marker.setAttribute('points', this.selectionPoints.map((point) => point.join(',')).join(' '));
      marker.setAttribute('class', 'route-segment-selection');
      const title = document.createElementNS(marker.namespaceURI, 'title');
      title.textContent = 'Original selected wire segment';
      marker.append(title);
      this.owner.shell.svg.append(marker);
    }
    this.report(
      this.dragging
        ? this.row.group_count
          ? `${this.row.group_count} connection segments · Release to apply together · Escape cancels`
          : `${this.noun} path preview · Release to apply · Escape cancels`
        : `${this.noun} path preview · Apply or Escape to cancel`,
    );
    this.controls();
  }
  private report(message: string, error = false) {
    const key = `${error}:${message}`;
    if (key !== this.previewMessage) {
      this.previewMessage = key;
      this.owner.status(message, error);
    }
  }
  private async commit() {
    if (
      !this.active ||
      !this.valid ||
      !this.row ||
      this.previews.busy ||
      this.choosing ||
      this.committing
    )
      return;
    const generation = this.generation;
    this.committing = true;
    this.controls();
    try {
      const reply = await send({
        type: 'route_segment',
        request: { operation: 'commit', token: this.row.token, input: inputId() },
      });
      if (generation !== this.generation) return;
      const noun = this.noun;
      this.clear();
      await this.owner.apply(reply);
      this.owner.status(`${noun} path updated`);
    } catch (error) {
      if (generation !== this.generation) return;
      this.clear();
      this.owner.status(errorText(error), true);
    }
    this.owner.shell.canvas.focus();
  }
  key(event: KeyboardEvent) {
    if (!this.active || event.isComposing) return false;
    const canvasKey =
      event.target === this.owner.shell.canvas || event.target === this.owner.shell.svg;
    if (canvasKey && ['Delete', 'Backspace'].includes(event.key)) {
      event.preventDefault();
      if (!event.repeat)
        this.owner.status(
          `Finish or cancel the ${this.noun.toLowerCase()} path edit before deleting.`,
        );
      return true;
    }
    if (event.repeat && ['Enter', 'Escape'].includes(event.key)) {
      event.preventDefault();
      return true;
    }
    if (event.key === 'Escape' && !this.committing) {
      event.preventDefault();
      this.owner.cancel();
    }
    if (event.key === 'Enter') {
      event.preventDefault();
      void this.commit();
    }
    return true;
  }
  clear() {
    this.generation++;
    this.previews.reset();
    this.active = false;
    this.row = null;
    this.selectionPoints = [];
    this.valid = false;
    this.committing = false;
    this.dragging = false;
    this.removing = false;
    this.choosing = false;
    this.errorMessage = this.previewMessage = '';
    this.owner.drawing.clearPreview();
    this.controls();
  }
}
