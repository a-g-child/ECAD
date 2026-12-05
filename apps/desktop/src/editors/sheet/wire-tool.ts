import { WireToolPanel } from './wire-tool-panel';
import { gridInput } from '../../shared/drawing/grid';
/** Real pin selection and ordered click intent adapt the common preview/key pipeline to wiring. */
import type { Context, Reply, WireRow, WireJoinInput } from '../../bridge/types';
import type { Shell } from '../../workspace/shell';
import type { DrawingCanvas } from '../../canvas';
import type { PointerPosition, DragPlacement } from '../../canvas-input';
import { element } from '../../shared/controls/ui';
import { PreviewQueue } from '../../shared/tools/preview-queue';
import { pathCommand } from '../../shared/tools/path-keys';
import { ConnectorHighlight, connectorToleranceUm } from '../../shared/tools/connector-highlight';
import { send, inputId, errorText } from '../../bridge/transport';
interface Cursor {
  label?: string | null;
  point: PointerPosition;
  anchor: string | null;
  symbol?: string | null;
  suppressed: boolean;
}
interface Waypoint {
  label?: string;
  point: [string, string];
  vertical_first: boolean;
}
export class WireTool {
  active = false;
  private overview = false;
  get actionId() {
    if (this.routing) return 'drawing.route.create';
    return this.overview ? 'drawing.cable.create' : 'drawing.conductor.create';
  }
  private row: WireRow | null = null;
  private generation = 0;
  private source: string | null = null;
  private sourceLabel: string | null = null;
  private sourceConnector: string | null = null;
  private destinationSymbol: string | null = null;
  private origin: [string, string] | null = null;
  private get started() {
    return !!this.source || !!this.sourceConnector || !!this.origin;
  }
  private destination: string | null = null;
  private join: WireJoinInput | null = null;
  private points: Waypoint[] = [];
  private cursor: Cursor | null = null;
  private vertical = false;
  private suppressed = false;
  private choice: string | null = null;
  private intents: Promise<void> = Promise.resolve();
  private pending = 0;
  private committing = false;
  private highlight: ConnectorHighlight;
  private inside = false;
  private hover: Cursor | null = null;
  private previews: PreviewQueue<object, Reply>;
  private bar = element('div', 'move-bar wire-bar moving');
  private panel: WireToolPanel;
  private errorMessage = '';
  private previewMessage = '';
  private flip = element('button', 'plain', 'Flip bend');
  private back = element('button', 'plain', 'Back');
  private finishButton = element('button', 'plain', 'Finish');
  private cancelButton = element('button', 'plain', 'Cancel');
  private choices = element('select', 'wire-choice');
  private conductors = element('select', 'route-conductor');
  private routing = false;
  constructor(
    private owner: {
      shell: Shell;
      drawing: DrawingCanvas;
      apply: (reply: Reply) => Promise<void>;
      controls: () => void;
      status: (s: string, error?: boolean) => void;
      cancel: () => void;
    },
  ) {
    this.highlight = new ConnectorHighlight(owner.shell.svg);
    this.choices.setAttribute('aria-label', 'Connection choice');
    this.conductors.setAttribute('aria-label', 'Existing conductor');
    this.conductors.addEventListener('change', () => this.enqueue(() => this.chooseConductor()));
    this.panel = new WireToolPanel(this.bar, [this.conductors, this.choices], this.finishButton, [
      this.flip,
      this.back,
      this.finishButton,
      this.cancelButton,
    ]);
    owner.shell.placement.append(this.bar);
    this.previews = new PreviewQueue(
      send,
      (reply) => {
        if (!this.active || !reply.wire) return;
        this.row = reply.wire;
        this.errorMessage = '';
        if (this.row.removed?.length)
          owner.drawing.previewReplacement(this.row.scene, this.row.removed);
        else owner.drawing.preview(this.row.scene);
        if (this.inside && !this.join) this.highlight.render(this.row.connector, this.started);
        this.report(this.row.message);
        this.controls();
      },
      (error) => {
        if (this.row) this.row.valid = false;
        owner.drawing.clearPreview();
        this.highlight.clear();
        this.errorMessage = errorText(error);
        this.report(this.errorMessage, true);
        this.controls();
      },
      () => this.controls(),
    );
    this.flip.addEventListener('click', () => {
      this.vertical = !this.vertical;
      this.queue();
      this.focus();
    });
    this.back.addEventListener('click', () => this.enqueue(() => this.previous()));
    this.finishButton.addEventListener('click', () => this.enqueue(() => this.finish()));
    this.cancelButton.addEventListener('click', () => this.cancel());
    this.choices.addEventListener('change', () => {
      this.choice = this.choices.value || null;
      this.queue();
    });
    owner.shell.svg.addEventListener(
      'pointerdown',
      (event) => {
        if (!this.active || event.button !== 0) return;
        event.preventDefault();
        event.stopImmediatePropagation();
        if (!this.ready || this.committing) return;
        const cursor = this.capture(event);
        if (!cursor) return;
        this.enqueue(() => this.click(cursor));
        this.focus();
      },
      true,
    );
    owner.shell.svg.addEventListener(
      'dblclick',
      (event) => {
        if (!this.active || event.button !== 0) return;
        event.preventDefault();
        event.stopImmediatePropagation();
        // PointerEvent.detail stays zero; the dedicated mouse event follows both
        // captured click intents. Finish only after those previews have drained.
        if (!this.routing && !this.committing) this.enqueue(() => this.finish());
        this.focus();
      },
      true,
    );
    owner.shell.svg.addEventListener(
      'pointermove',
      (event) => {
        if (!this.active || !this.ready || this.destination || this.join || this.committing) return;
        const cursor = this.capture(event);
        if (cursor) {
          this.inside = true;
          if (this.pending) {
            this.hover = cursor;
            this.highlight.clear();
            return;
          }
          this.cursor = cursor;
          this.queue();
        }
      },
      true,
    );
    owner.shell.svg.addEventListener('pointerleave', () => {
      this.inside = false;
      this.hover = null;
      this.highlight.clear();
    });
    this.controls();
  }
  private cancel() {
    this.clear();
    this.owner.cancel();
  }
  private focus() {
    this.owner.shell.canvas.focus();
  }
  private capture(event: PointerEvent): Cursor | null {
    const point = this.owner.drawing.pointerPosition(event);
    if (!point) return null;
    point.tolerance = connectorToleranceUm(this.owner.shell.svg);
    const hit = (event.target as Element).closest<SVGElement>('[data-object]')?.dataset.object;
    return {
      point,
      label:
        event.altKey || this.routing || (this.overview && !this.sourceConnector)
          ? null
          : ((event.target as Element).closest<SVGElement>('[data-free-label]')?.dataset
              .globalLabel ?? (hit ? null : this.owner.drawing.freeLabelAt(point))),
      anchor: hit?.startsWith('anchor:') ? hit.slice(7) : null,
      symbol: hit?.startsWith('symbol:') ? hit.slice(7) : null,
      suppressed: event.altKey,
    };
  }
  private enqueue(operation: () => Promise<void>) {
    const generation = this.generation;
    this.hover = null;
    this.pending++;
    this.controls();
    this.intents = this.intents
      .then(async () => {
        if (this.active && generation === this.generation) await operation();
      })
      .catch((error) => {
        if (this.active && generation === this.generation) {
          this.errorMessage = errorText(error);
          this.report(this.errorMessage, true);
        }
      })
      .finally(() => {
        if (generation === this.generation) {
          this.pending--;
          if (!this.pending && !this.destination && !this.join && this.hover) {
            this.cursor = this.hover;
            this.hover = null;
            this.queue();
          }
          this.controls();
        }
      });
  }
  private get ready() {
    return !!this.row && (!this.routing || !!this.row.selected_conductor);
  }
  private async chooseConductor() {
    if (!this.row || !this.conductors.value) return;
    const generation = this.generation;
    const reply = await send({
      type: 'wire',
      request: { operation: 'choose', session: this.row.session, conductor: this.conductors.value },
    });
    if (!this.active || generation !== this.generation) return;
    this.row = reply.wire ?? null;
    this.errorMessage = '';
    if (this.row?.existing_route) {
      this.committing = true;
      this.controls();
      try {
        const selected = await send({
          type: 'wire',
          request: { operation: 'commit', token: this.row.token, input: inputId() },
        });
        if (generation !== this.generation) return;
        this.clear();
        await this.owner.apply(selected);
        this.owner.status('Existing route selected · drawing unchanged');
        this.focus();
      } finally {
        if (this.active && generation === this.generation) {
          this.committing = false;
          this.controls();
        }
      }
      return;
    }
    this.source = this.destination = null;
    this.origin = null;
    this.points = [];
    this.report(this.row?.message ?? 'Choose an endpoint pin');
    this.focus();
    this.controls();
  }
  private controls() {
    this.bar.hidden = !this.active;
    this.owner.shell.placement.classList.toggle('wire-active', this.active);
    const locked = !this.ready || this.committing || this.pending > 0;
    this.conductors.hidden = !this.routing;
    this.conductors.disabled = !this.row || !!this.row.selected_conductor || this.pending > 0;
    this.flip.disabled = locked || !this.started;
    this.back.disabled = locked || !this.started;
    this.finishButton.disabled =
      locked ||
      !this.started ||
      (this.routing && !this.destination) ||
      !this.row?.valid ||
      this.previews?.busy ||
      !!this.errorMessage;
    this.cancelButton.disabled = this.committing;
    this.panel.update({
      active: this.active,
      row: this.row,
      routing: this.routing,
      source: this.started,
      destination: !!this.destination || !!this.destinationSymbol || !!this.join,
      join: !!this.join,
      bends: this.points.length,
      choice: this.choice,
      pending: this.pending > 0,
      previewing: !!this.previews?.busy,
      committing: this.committing,
      error: this.errorMessage,
    });
    const matches = this.row?.matches ?? [];
    this.choices.hidden = this.routing || !this.destination || matches.length === 0;
    this.choices.disabled = locked;
    this.owner.controls();
  }
  async begin(context: Context, routeExisting = false, overview = false) {
    this.clear();
    this.active = true;
    this.routing = routeExisting;
    this.overview = overview;
    this.controls();
    const generation = this.generation;
    try {
      const reply = await send({
        type: 'wire',
        request: { operation: 'begin', context, route_existing: routeExisting, overview },
      });
      if (generation !== this.generation) return;
      this.row = reply.wire ?? null;
      this.conductors.replaceChildren();
      const placeholder = element(
        'option',
        '',
        this.row?.route_choices.length ? 'Choose conductor…' : 'No conductors in this project',
      );
      placeholder.value = '';
      this.conductors.append(placeholder);
      for (const choice of this.row?.route_choices ?? []) {
        const option = element(
          'option',
          '',
          `${choice.label}${choice.reason ? ` · ${choice.reason}` : ''}`,
        );
        option.value = choice.id;
        option.disabled = !!choice.reason;
        this.conductors.append(option);
      }
      this.owner.shell.svg.dataset.wireTool = routeExisting ? 'route' : 'connect';
      this.owner.shell.svg.style.cursor = 'crosshair';
      this.owner.shell.inspector.inert = true;
      this.report(this.row?.message ?? 'Click a source pin');
      this.focus();
      this.controls();
    } catch (error) {
      if (generation !== this.generation) return;
      this.clear();
      this.owner.status(errorText(error), true);
    }
  }
  async beginContinuation(
    context: Context,
    target: { id: string },
    end: 'A' | 'B',
    start: PointerPosition,
  ): Promise<DragPlacement | null> {
    this.clear();
    this.active = true;
    this.controls();
    const generation = this.generation;
    try {
      const reply = await send({
        type: 'wire',
        request: {
          operation: 'continue',
          context,
          route: target.id,
          end,
          start: [start.x, start.y],
          tolerance_um: start.tolerance,
        },
      });
      if (generation !== this.generation) return null;
      this.row = reply.wire ?? null;
      this.origin = this.row?.origin ? [...this.row.origin] : null;
      this.owner.shell.svg.dataset.wireTool = 'continue';
      this.owner.shell.svg.style.cursor = 'crosshair';
      this.owner.shell.inspector.inert = true;
      this.controls();
      this.focus();
      const cursor = (p: PointerPosition): Cursor => ({
        label: p.suppressed ? null : (p.freeLabel ?? this.owner.drawing.freeLabelAt(p)),
        point: p,
        anchor: null,
        suppressed: p.suppressed ?? false,
      });
      return {
        point: (p) => {
          if (generation === this.generation) {
            this.inside = true;
            this.cursor = cursor(p);
            this.queue();
          }
        },
        finish: async (p) => {
          if (generation === this.generation) {
            this.enqueue(() => this.click(cursor(p)));
            await this.intents;
          }
        },
        cancel: () => {
          if (generation === this.generation) this.cancel();
        },
      };
    } catch (error) {
      if (generation === this.generation) {
        this.clear();
        this.owner.status(errorText(error), true);
      }
      return null;
    }
  }
  private queue() {
    if (!this.active || !this.ready || !this.row || !this.cursor || this.committing) return;
    this.highlight.clear();
    this.row.valid = false;
    this.row.connector = null;
    this.previews.propose({
      type: 'wire',
      request: {
        operation: 'preview',
        session: this.row.session,
        placement: {
          source: this.source,
          source_label: this.sourceLabel,
          cursor_label: this.cursor.label ?? null,
          source_connector: this.sourceConnector,
          destination_symbol: this.destinationSymbol ?? this.cursor.symbol ?? null,
          ...(this.join ? { join: this.join } : {}),
          origin: this.origin,
          destination: this.destination ?? this.cursor.anchor,
          points: this.points.map((p) => ({ ...p, point: [...p.point] })),
          cursor: {
            grid: gridInput(),
            x: this.cursor.point.x,
            y: this.cursor.point.y,
            tolerance_um: this.cursor.point.tolerance,
            exact: false,
            suppressed: this.cursor.suppressed,
            candidate: null,
          },
          vertical_first: this.vertical,
          choice: this.choice,
        },
      },
    });
    this.controls();
  }
  private async click(cursor: Cursor) {
    const wasStarted = this.started;
    const generation = this.generation;
    // Resolve the captured click itself; a prior hover is never the electrical target.
    this.inside = true;
    this.cursor = cursor;
    this.destination = null;
    this.destinationSymbol = null;
    this.join = null;
    this.choice = null;
    this.queue();
    await this.previews.drain();
    if (!this.active || generation !== this.generation) return;
    const connector = this.row?.connector;
    const target = connector?.target.kind === 'anchor' ? connector.target.id : null;
    const cableTarget =
      connector?.kind === 'cable_connector' && connector.target.kind === 'symbol'
        ? connector.target.id
        : null;
    if (connector?.available === false) {
      this.errorMessage = connector.label;
      this.report(this.errorMessage, true);
      return;
    }
    if (cableTarget) {
      if (!wasStarted) {
        this.sourceConnector = cableTarget;
        this.origin = this.row ? [...this.row.cursor] : null;
      } else this.destinationSymbol = cableTarget;
      this.queue();
      await this.previews.drain();
      if (
        this.active &&
        generation === this.generation &&
        this.destinationSymbol &&
        this.row?.valid
      )
        await this.finish();
      return;
    }
    if (this.sourceConnector) {
      if (this.row && wasStarted) {
        const previous = this.points.at(-1)?.point ?? this.origin;
        if (JSON.stringify(previous) !== JSON.stringify(this.row.cursor))
          this.points.push({
            point: [...this.row.cursor],
            vertical_first: this.vertical,
            label: cursor.label ?? undefined,
          });
      }
      this.queue();
      await this.previews.drain();
      return;
    }

    if (this.row?.cable && !wasStarted) return;
    if (wasStarted && connector?.target.kind === 'route') {
      this.hover = null;
      this.join =
        connector.kind === 'free_end' && connector.end
          ? {
              kind: 'free_end',
              route: connector.target.id,
              end: connector.end,
              position: [...connector.position],
            }
          : {
              kind: 'section',
              route: connector.target.id,
              segment: connector.segment!,
              position: [...connector.position],
            };
      this.queue();
      await this.previews.drain();
      if (this.active && generation === this.generation && this.row?.valid) await this.finish();
      return;
    }
    if (!this.started) {
      if (!target && this.routing) {
        this.errorMessage = 'Click a real source terminal pin';
        this.report(this.errorMessage, true);
        return;
      }
      this.sourceLabel = cursor.label ?? null;
      this.source = target;
      this.origin = this.row ? [...this.row.cursor] : null;
      this.cursor = { ...cursor };
    } else if (target) {
      this.destination = target;
      this.choice = null;
    } else {
      this.destination = null;
      this.choice = null;
    }
    this.queue();
    await this.previews.drain();
    if (!this.active || generation !== this.generation) return;
    if (wasStarted && cursor.label && this.row?.valid) {
      await this.finish();
      return;
    }
    if (this.destination) {
      if (this.destination === this.source) {
        this.destination = null;
        return;
      }
      if (this.row?.valid && (this.routing || !this.row.matches.length)) await this.finish();
    } else if (wasStarted && !target && this.row) {
      this.points.push({ point: [...this.row.cursor], vertical_first: this.vertical });
    }
  }
  private async previous() {
    if (this.join) {
      this.join = null;
      this.queue();
      await this.previews.drain();
      return;
    }
    this.destination = null;
    this.destinationSymbol = null;
    this.choice = null;
    if (this.points.length) this.points.pop();
    else if (!this.row?.continuing) {
      this.sourceLabel = null;
      this.source = null;
      this.sourceConnector = null;
      this.origin = null;
    }
    if (this.cursor) {
      this.cursor.anchor = null;
      this.cursor.symbol = null;
    }
    this.queue();
    await this.previews.drain();
  }
  private async finish() {
    if (!this.active || !this.started || (this.routing && !this.destination) || this.committing)
      return;
    const generation = this.generation;
    await this.previews.drain();
    if (!this.active || generation !== this.generation || !this.row?.valid || this.errorMessage)
      return;
    this.committing = true;
    this.controls();
    const token = this.row.token;
    const cable = this.row.cable;
    const continuing = this.row.continuing;
    const notices = this.row.join_notices ?? [];
    const joined = !!this.join;
    const existing = this.row.matches.some((match) => match.id === this.choice && match.route);
    try {
      const reply = await send({
        type: 'wire',
        request: { operation: 'commit', token, input: inputId() },
      });
      if (generation !== this.generation) return;
      this.clear();
      await this.owner.apply(reply);
      this.owner.status(
        cable
          ? 'Cable connected'
          : joined
            ? `Wires connected · one undo operation${notices.length ? ` · ${notices.join(' ')}` : ''}`
            : existing
              ? 'Existing route selected · drawing unchanged'
              : continuing
                ? 'Wire continued · one undo operation'
                : 'Wire created · one undo operation',
      );
    } catch (error) {
      if (generation !== this.generation) return;
      this.errorMessage = errorText(error);
      this.report(this.errorMessage, true);
    } finally {
      if (this.active && generation === this.generation) {
        this.committing = false;
        this.controls();
      }
    }
  }
  key(event: KeyboardEvent) {
    if (!this.active) return false;
    if (this.committing) {
      event.preventDefault();
      return true;
    }
    const command = pathCommand(event);
    if (command === 'cancel' && !this.committing) this.cancel();
    else if (command === 'back') this.enqueue(() => this.previous());
    else if (command === 'finish') this.enqueue(() => this.finish());
    if (event.key === 'Alt') {
      this.suppressed = true;
      if (!this.pending && this.cursor) {
        this.cursor = { ...this.cursor, suppressed: true };
        this.queue();
      }
    }
    return true;
  }
  releaseAlt() {
    if (this.active && this.suppressed) {
      this.suppressed = false;
      if (!this.pending && this.cursor) {
        this.cursor = { ...this.cursor, suppressed: false };
        this.queue();
      }
    }
  }
  private report(message: string, error = false) {
    const key = `${error}:${message}`;
    if (key !== this.previewMessage) {
      this.previewMessage = key;
      this.owner.status(message, error);
    }
  }
  clear() {
    const active = this.active;
    this.generation++;
    this.active = false;
    this.overview = false;
    this.routing = false;
    this.committing = false;
    this.errorMessage = this.previewMessage = '';
    this.row = null;
    this.sourceLabel = null;
    this.source = null;
    this.sourceConnector = null;
    this.destinationSymbol = null;
    this.origin = null;
    this.destination = null;
    this.join = null;
    this.points = [];
    this.cursor = null;
    this.choice = null;
    this.vertical = false;
    this.suppressed = false;
    this.pending = 0;
    this.inside = false;
    this.hover = null;
    this.highlight?.clear();
    this.previews?.reset();
    delete this.owner.shell.svg.dataset.wireTool;
    this.owner.shell.svg.style.cursor = '';
    if (active) {
      this.owner.drawing.clearPreview();
      this.owner.shell.inspector.inert = false;
    }
    this.controls();
  }
}
